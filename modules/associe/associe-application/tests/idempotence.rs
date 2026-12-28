//! TE-E09, SEC-011 (décisions du PO des 2026-12-28 et 2026-12-29) : un `message_id` déjà traité ne rend
//! l'accusé d'origine qu'à la personne qui l'a envoyé, pour la même commande. Sinon le refus est
//! `conflit_de_version` : acquittée `doublon`, une objection se croirait enregistrée.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "cible de test : un échec est l'échec voulu"
)]

mod commun;

use std::sync::Arc;

use associe_application::memoire::JournalAuditMemoire;
use associe_application::{
    Accuse, Emetteur, ErreurJournal, JournalAudit, Politique, ServiceAssocie,
};
use async_trait::async_trait;
use commun::*;
use kongruenz_contrat::CodeRefus;
use kongruenz_kernel::audit::EntreeAudit;
use kongruenz_kernel::enveloppe::{MessageId, NatureActeur::Personne};
use kongruenz_kernel::event_store::{Hash32, StreamId, Version};
use kongruenz_kernel::time::FixedClock;
use serde_json::Value;

/// `commande`, envoyée par `e` sous un message déjà traité, est refusée, et rien n'est ajouté.
async fn refusee(b: &Banc, commande: Value, e: &Emetteur, cas: &str) {
    let avant = b.journal.len();
    let r = b.executer(commande, e).await;
    assert!(r.is_err(), "{cas} : {r:?}");
    assert_eq!(code(r), Some(CodeRefus::ConflitDeVersion), "{cas}");
    assert_eq!(b.journal.len(), avant, "{cas} : une entrée");
}

/// Le journal du banc, qui cède la main avant chaque accès : deux commandes s'y entrelacent.
struct Entrelace(Arc<JournalAuditMemoire>);

#[async_trait]
impl JournalAudit for Entrelace {
    async fn charger(&self, flux: &StreamId) -> Result<Vec<EntreeAudit>, ErreurJournal> {
        tokio::task::yield_now().await;
        self.0.charger(flux).await
    }
    async fn deja_traite(&self, commande: MessageId) -> Result<Option<Accuse>, ErreurJournal> {
        tokio::task::yield_now().await;
        self.0.deja_traite(commande).await
    }
    async fn ajouter(
        &self,
        entree: EntreeAudit,
        commande: MessageId,
        accuse: Accuse,
    ) -> Result<u64, ErreurJournal> {
        tokio::task::yield_now().await;
        self.0.ajouter(entree, commande, accuse).await
    }
    async fn marquer(&self, commande: MessageId, accuse: Accuse) -> Result<(), ErreurJournal> {
        tokio::task::yield_now().await;
        self.0.marquer(commande, accuse).await
    }
    async fn lire(
        &self,
        apres: u64,
        limite: usize,
    ) -> Result<Vec<(u64, EntreeAudit)>, ErreurJournal> {
        self.0.lire(apres, limite).await
    }
}

/// Deux envois sous le même message, en concurrence : un seul est acquitté, l'autre refusé ; `faits`
/// entrées ajoutées en tout.
async fn un_seul_acquitte(b: &Banc, envois: [(Value, &Emetteur); 2], faits: usize, cas: &str) {
    let service = ServiceAssocie::new(
        Arc::new(Entrelace(b.journal.clone())),
        b.habilitations.clone(),
        b.revocations.clone(),
        b.signataire.clone(),
        Arc::new(FixedClock::new(maintenant())),
        Politique::default(),
    )
    .unwrap();
    let avant = b.journal.len();
    let [(c1, e1), (c2, e2)] = envois;
    let (r1, r2) = tokio::join!(
        service.executer(b.commande(c1, e1)),
        service.executer(b.commande(c2, e2))
    );
    assert_eq!(b.journal.len(), avant + faits, "{cas}");
    assert!(r1.is_ok() != r2.is_ok(), "{cas} : {r1:?} {r2:?}");
    let perdu = if r1.is_ok() { r2 } else { r1 };
    assert_eq!(code(perdu), Some(CodeRefus::ConflitDeVersion), "{cas}");
}

// @security — SEC-011 : l'objection de 2 sous le message du consentement de 1 n'est pas acquittée ; sous son
// propre message, elle s'enregistre.
#[tokio::test]
async fn sec_011_objection_sous_le_message_du_consentement_d_autrui_refusee() {
    let b = Banc::new();
    let (p, m) = (id(), id());
    let (a1, a2) = (b.emetteur(1, Personne).await, b.emetteur(2, Personne).await);
    b.executer(proposer(id(), p), &a1).await.unwrap();
    b.executer(consentir(m, p), &a1).await.unwrap();
    refusee(&b, objecter(m, p, "doctrine"), &a2, "objection de 2").await;
    let a = b.executer(objecter(id(), p, "doctrine"), &a2).await;
    assert_eq!(a.map(|a| (a.version, a.doublon)), Ok((Version(3), false)));
}

// @security — SEC-011 : un seul écart suffit : la même commande d'une autre personne, ou la même personne pour
// un autre acte, un autre motif, un autre objet.
#[tokio::test]
async fn sec_011_autre_personne_ou_autre_commande_refusee() {
    let b = Banc::new();
    let (p, m, n) = (id(), id(), id());
    let (a1, a2) = (b.emetteur(1, Personne).await, b.emetteur(2, Personne).await);
    b.executer(proposer(m, p), &a1).await.unwrap();
    b.executer(objecter(n, p, "doctrine"), &a1).await.unwrap();
    refusee(&b, proposer(m, p), &a2, "proposition de 2").await;
    refusee(&b, proposer(m, id()), &a1, "autre objet").await;
    refusee(&b, objecter(n, p, "doctrine"), &a2, "objection de 2").await;
    refusee(&b, objecter(n, p, "alterite"), &a1, "autre motif").await;
    refusee(&b, consentir(n, p), &a1, "autre acte").await;
}

// @security — SEC-011, R-25 : la même règle pour qui perd la course à l'écriture, que l'acte ajoute un fait
// ou reste sans effet.
#[tokio::test]
async fn sec_011_meme_message_en_concurrence() {
    let b = Banc::new();
    let (a1, a2) = (b.emetteur(1, Personne).await, b.emetteur(2, Personne).await);
    let (p, q, m) = (id(), id(), id());
    let envois = [(proposer(m, p), &a1), (proposer(m, q), &a1)];
    un_seul_acquitte(&b, envois, 1, "deux commandes").await;
    let (tenue, m) = (id(), id());
    b.executer(proposer(id(), tenue), &a1).await.unwrap();
    let envois = [(consentir(m, tenue), &a1), (consentir(m, tenue), &a2)];
    un_seul_acquitte(&b, envois, 1, "deux personnes").await;
    b.executer(consentir(id(), tenue), &a1).await.unwrap();
    b.executer(consentir(id(), tenue), &a2).await.unwrap();
    let m = id();
    let envois = [(consentir(m, tenue), &a1), (consentir(m, tenue), &a2)];
    un_seul_acquitte(&b, envois, 0, "sans effet, deux personnes").await;
    let autre = id();
    b.executer(proposer(id(), autre), &a1).await.unwrap();
    b.executer(consentir(id(), autre), &a1).await.unwrap();
    let m = id();
    let envois = [(consentir(m, tenue), &a1), (consentir(m, autre), &a1)];
    un_seul_acquitte(&b, envois, 0, "sans effet, deux commandes").await;
}

// @security — SEC-011 : le registre des messages est commun aux trois OS. L'accusé d'un autre OS, ou un accusé
// sans origine sur le flux visé, n'acquitte rien. Le code n'est pas fixé ici (registre, `PROJET.md`).
#[tokio::test]
async fn sec_011_accuse_sans_origine_n_acquitte_rien() {
    let b = Banc::new();
    let a1 = b.emetteur(1, Personne).await;
    let p = id();
    for flux in [
        flux_rfc(p),
        StreamId::new("deploiement.demande", id()),
        StreamId::new("entite.entite", id()),
    ] {
        let m = MessageId(id());
        let accuse = Accuse {
            message_id: m,
            fait_id: MessageId(id()),
            flux: flux.clone(),
            version: Version(1),
            hash_entree: Hash32([7; 32]),
            doublon: false,
        };
        b.journal.marquer(m, accuse).await.unwrap();
        let r = b.executer(proposer(m.0, p), &a1).await;
        assert!(r.is_err(), "{flux:?} : {r:?}");
        assert!(b.journal.is_empty(), "{flux:?}");
    }
}

// @edge — SEC-011 : la même personne, sous un jeton renouvelé, renvoie la même commande : un doublon.
// Non-régression, verte dès le rouge.
#[tokio::test]
async fn sec_011_meme_personne_sous_un_autre_jeton_reste_un_doublon() {
    let b = Banc::new();
    let (p, m) = (id(), id());
    let a1 = b.emetteur(1, Personne).await;
    let origine = b.executer(proposer(m, p), &a1).await.unwrap();
    let renouvele = b.emetteur_avec(1, Personne, &PORTEES[..2]).await;
    let rejeu = b.executer(proposer(m, p), &renouvele).await.unwrap();
    assert!(rejeu.doublon);
    assert_eq!(rejeu.fait_id, origine.fait_id);
    assert_eq!(b.journal.len(), 1);
}
