//! TE-E09, SEC-011 (décisions du PO des 2026-12-28 et 2026-12-29) : un `message_id` déjà traité ne rend
//! l'accusé d'origine qu'à l'acteur qui l'a envoyé, pour la même commande. Sinon le refus est
//! `conflit_de_version` : acquittée `doublon`, une autorisation passerait pour donnée alors qu'elle n'existe
//! pas.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "cible de test : un échec est l'échec voulu"
)]

mod commun;

use std::sync::Arc;

use async_trait::async_trait;
use commun::{Banc, autoriser, demander, id, maintenant};
use deploiement_application::{Emetteur, Politique, ServiceDeploiement};
use deploiement_domain::EtatDemande;
use kongruenz_contrat::CodeRefus;
use kongruenz_kernel::audit::EntreeAudit;
use kongruenz_kernel::enveloppe::MessageId;
use kongruenz_kernel::enveloppe::NatureActeur::{Agent, Personne};
use kongruenz_kernel::event_store::StreamId;
use kongruenz_kernel::faits::{
    ErreurMagasin, LectureAudit, MagasinAudit, MessageTraite, MessagesTraites,
};
use kongruenz_kernel::time::FixedClock;
use kongruenz_memoire::{MagasinAuditMemoire, RevocationsMemoire};
use serde_json::{Value, json};
use uuid::Uuid;

const DEMANDER: &str = "deploiement:demander";
const PRODUCTION: &str = "deploiement:autoriser:production";
const DEV: &str = "deploiement:autoriser:dev";

/// `commande`, sous le message de `autre`.
fn sous_le_message_de(autre: &Value, mut commande: Value) -> Value {
    commande["message_id"] = autre["message_id"].clone();
    commande
}

/// `commande`, envoyée par `e` sous un message déjà traité, est refusée ; le flux de `demande` garde ses
/// entrées.
async fn refusee(b: &Banc, commande: Value, e: &Emetteur, demande: Uuid, cas: &str) {
    let avant = b.entrees(demande).await;
    let r = b.executer(commande, e).await;
    let refus = r.expect_err(cas);
    assert_eq!(refus.code(), Some(CodeRefus::ConflitDeVersion), "{cas}");
    assert_eq!(b.entrees(demande).await, avant, "{cas} : une entrée");
}

/// Le magasin du banc, qui cède la main avant chaque accès : deux commandes s'y entrelacent.
struct Entrelace(Arc<MagasinAuditMemoire>);

#[async_trait]
impl LectureAudit for Entrelace {
    async fn charger(&self, flux: &StreamId) -> Result<Vec<EntreeAudit>, ErreurMagasin> {
        tokio::task::yield_now().await;
        self.0.charger(flux).await
    }
}

#[async_trait]
impl MessagesTraites for Entrelace {
    async fn deja_traite(&self, id: MessageId) -> Result<Option<Vec<u8>>, ErreurMagasin> {
        tokio::task::yield_now().await;
        self.0.deja_traite(id).await
    }
    async fn marquer(&self, traite: MessageTraite) -> Result<(), ErreurMagasin> {
        tokio::task::yield_now().await;
        self.0.marquer(traite).await
    }
}

#[async_trait]
impl MagasinAudit for Entrelace {
    async fn ajouter(
        &self,
        entree: EntreeAudit,
        traite: MessageTraite,
    ) -> Result<(), ErreurMagasin> {
        tokio::task::yield_now().await;
        self.0.ajouter(entree, traite).await
    }
}

/// Deux envois sous le même message, en concurrence : un seul est acquitté, l'autre refusé.
async fn un_seul_acquitte(b: &Banc, envois: [(&Value, &Emetteur); 2], cas: &str) {
    let service = ServiceDeploiement::new(
        Arc::new(Entrelace(b.magasin.clone())),
        b.habilitations.clone(),
        Arc::new(RevocationsMemoire::new(chrono::Duration::seconds(330))),
        b.signataire.clone(),
        Arc::new(FixedClock::new(maintenant())),
        Politique::default(),
    )
    .unwrap();
    let [(c1, e1), (c2, e2)] = envois;
    let (r1, r2) = tokio::join!(
        service.executer(b.commande(c1.clone(), e1)),
        service.executer(b.commande(c2.clone(), e2))
    );
    assert!(r1.is_ok() != r2.is_ok(), "{cas} : {r1:?} {r2:?}");
    let refus = r1.err().or_else(|| r2.err()).unwrap();
    assert_eq!(refus.code(), Some(CodeRefus::ConflitDeVersion), "{cas}");
}

// @security — SEC-011 : la demande d'un autre agent sous un message connu n'est pas acquittée, pas plus que la
// demande exacte d'autrui ; sous son propre message, elle s'enregistre.
#[tokio::test]
async fn sec_011_demande_d_un_autre_agent_sous_un_message_connu_refusee() {
    let b = Banc::new();
    let (d1, d2) = (id(), id());
    let a1 = b.emetteur("agent-1", Agent, &[DEMANDER]).await;
    let a2 = b.emetteur("agent-2", Agent, &[DEMANDER]).await;
    let c1 = demander(d1);
    b.executer(c1.clone(), &a1).await.unwrap();
    let c2 = demander(d2);
    refusee(
        &b,
        sous_le_message_de(&c1, c2.clone()),
        &a2,
        d2,
        "autre demande",
    )
    .await;
    refusee(&b, c1, &a2, d1, "demande exacte").await;
    b.executer(c2, &a2).await.unwrap();
    assert_eq!(b.entrees(d2).await, 1);
}

// @security — SEC-011 : la même personne autorise une seconde demande sous le message de la première : refusée,
// la demande reste à autoriser. Sous un message neuf, elle est autorisée.
#[tokio::test]
async fn sec_011_seconde_autorisation_sous_le_meme_message_refusee() {
    let b = Banc::new();
    let (d1, d2) = (id(), id());
    let agent = b.emetteur("agent", Agent, &[DEMANDER]).await;
    let p1 = b.emetteur("1", Personne, &[PRODUCTION]).await;
    for d in [d1, d2] {
        b.executer(demander(d), &agent).await.unwrap();
    }
    let c1 = autoriser(d1);
    b.executer(c1.clone(), &p1).await.unwrap();
    let c2 = autoriser(d2);
    refusee(
        &b,
        sous_le_message_de(&c1, c2.clone()),
        &p1,
        d2,
        "autorisation",
    )
    .await;
    let etat = async || b.service.demande(d2).await.unwrap().unwrap().etat();
    assert_eq!(etat().await, EtatDemande::Demandee);
    b.executer(c2, &p1).await.unwrap();
    assert_ne!(etat().await, EtatDemande::Demandee);
}

// @security — SEC-011, R-25 : la même règle pour qui perd la course à l'écriture, que l'acte ajoute un fait
// ou reste sans effet.
#[tokio::test]
async fn sec_011_meme_message_en_concurrence() {
    let b = Banc::new();
    let a1 = b.emetteur("agent-1", Agent, &[DEMANDER]).await;
    let a2 = b.emetteur("agent-2", Agent, &[DEMANDER]).await;
    let p1 = b.emetteur("1", Personne, &[PRODUCTION]).await;
    let p2 = b.emetteur("2", Personne, &[PRODUCTION]).await;
    let c1 = demander(id());
    let c2 = sous_le_message_de(&c1, demander(id()));
    un_seul_acquitte(&b, [(&c1, &a1), (&c2, &a1)], "deux commandes").await;
    let c = demander(id());
    un_seul_acquitte(&b, [(&c, &a1), (&c, &a2)], "deux agents").await;
    let (d1, d2) = (id(), id());
    for d in [d1, d2] {
        b.executer(demander(d), &a1).await.unwrap();
        b.executer(autoriser(d), &p1).await.unwrap();
    }
    let c1 = autoriser(d1);
    let c2 = sous_le_message_de(&c1, autoriser(d2));
    let envois = [(&c1, &p1), (&c2, &p1)];
    un_seul_acquitte(&b, envois, "sans effet, deux commandes").await;
    let c = autoriser(d1);
    let envois = [(&c, &p1), (&c, &p2)];
    un_seul_acquitte(&b, envois, "sans effet, deux personnes").await;
}

// @security — SEC-011 : le registre des messages est commun aux trois OS. L'accusé d'un autre OS, ou un accusé
// sans origine sur le flux visé, n'acquitte rien. Le code n'est pas fixé ici (registre, `PROJET.md`).
#[tokio::test]
async fn sec_011_accuse_sans_origine_n_acquitte_rien() {
    let b = Banc::new();
    let agent = b.emetteur("agent", Agent, &[DEMANDER]).await;
    let d = id();
    for (flux_type, flux_id) in [
        ("deploiement.demande", d),
        ("entite.entite", id()),
        ("associe.rfc", id()),
    ] {
        let c = demander(d);
        let accuse = json!({
            "message_id": c["message_id"], "fait_id": id().to_string(), "flux_type": flux_type,
            "flux_id": flux_id.to_string(), "version": 1, "hash_entree": "ab".repeat(32),
            "doublon": false });
        let message = Uuid::parse_str(c["message_id"].as_str().unwrap()).unwrap();
        b.magasin
            .marquer(MessageTraite {
                message_id: MessageId(message),
                resultat: serde_json::to_vec(&accuse).unwrap(),
            })
            .await
            .unwrap();
        let r = b.executer(c, &agent).await;
        assert!(r.is_err(), "{flux_type} : {r:?}");
        assert_eq!(b.entrees(d).await, 0, "{flux_type}");
    }
}

// @edge — SEC-011 : la même personne, sous un jeton renouvelé, renvoie la même commande : un doublon.
// Non-régression, verte dès le rouge.
#[tokio::test]
async fn sec_011_meme_personne_sous_un_autre_jeton_reste_un_doublon() {
    let b = Banc::new();
    let d = id();
    let agent = b.emetteur("agent", Agent, &[DEMANDER]).await;
    b.executer(demander(d), &agent).await.unwrap();
    let c = autoriser(d);
    let p1 = b.emetteur("1", Personne, &[PRODUCTION]).await;
    let origine = b.executer(c.clone(), &p1).await.unwrap();
    let renouvele = b.emetteur("1", Personne, &[PRODUCTION, DEV]).await;
    let rejeu = b.executer(c, &renouvele).await.unwrap();
    assert!(rejeu.doublon);
    assert_eq!(rejeu.fait_id, origine.fait_id);
    assert_eq!(b.entrees(d).await, 2);
}
