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
    Accuse, CommandeRecue, Emetteur, ErreurJournal, JournalAudit, Politique, ServiceAssocie,
};
use async_trait::async_trait;
use commun::*;
use kongruenz_contrat::CodeRefus;
use kongruenz_kernel::audit::EntreeAudit;
use kongruenz_kernel::enveloppe::{MessageId, NatureActeur::Personne, TraceId};
use kongruenz_kernel::event_store::{Hash32, StreamId, Version};
use kongruenz_kernel::faits::MessageTraite;
use kongruenz_kernel::time::{FixedClock, OccurredAt};
use serde_json::Value;

/// `commande`, envoyée par `e` sous un message déjà traité, est refusée, et rien n'est ajouté.
async fn refusee(b: &Banc, commande: Value, e: &Emetteur, cas: &str) {
    let avant = b.journal.len();
    let r = b.executer(commande, e).await;
    assert!(r.is_err(), "{cas} : {r:?}");
    assert_eq!(code(r), Some(CodeRefus::ConflitDeVersion), "{cas}");
    assert_eq!(b.journal.len(), avant, "{cas} : une entrée");
}

/// Garde `resultat` au registre des messages traités, sous `message_id`.
async fn garder(b: &Banc, message_id: MessageId, resultat: Vec<u8>) {
    let traite = MessageTraite {
        message_id,
        resultat,
    };
    b.journal.marquer(traite).await.unwrap();
}

/// Le journal du banc, qui cède la main avant chaque accès : deux commandes s'y entrelacent.
struct Entrelace(Arc<JournalAuditMemoire>, Ordre);

/// Ce que le journal juge d'abord à l'ajout, quand la version et le message sont tous deux pris.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ordre {
    VersionPuisMessage,
    MessagePuisVersion,
}

#[async_trait]
impl JournalAudit for Entrelace {
    async fn charger(&self, flux: &StreamId) -> Result<Vec<EntreeAudit>, ErreurJournal> {
        tokio::task::yield_now().await;
        self.0.charger(flux).await
    }
    async fn deja_traite(&self, commande: MessageId) -> Result<Option<Vec<u8>>, ErreurJournal> {
        tokio::task::yield_now().await;
        self.0.deja_traite(commande).await
    }
    async fn ajouter(
        &self,
        entree: EntreeAudit,
        traite: MessageTraite,
    ) -> Result<u64, ErreurJournal> {
        tokio::task::yield_now().await;
        if self.1 == Ordre::MessagePuisVersion
            && self.0.deja_traite(traite.message_id).await?.is_some()
        {
            return Err(ErreurJournal::DejaTraite);
        }
        self.0.ajouter(entree, traite).await
    }
    async fn marquer(&self, traite: MessageTraite) -> Result<(), ErreurJournal> {
        tokio::task::yield_now().await;
        self.0.marquer(traite).await
    }
    async fn lire(
        &self,
        apres: u64,
        limite: usize,
    ) -> Result<Vec<(u64, EntreeAudit)>, ErreurJournal> {
        self.0.lire(apres, limite).await
    }
}

/// Deux envois sous le même message, en concurrence : un seul est acquitté, l'autre refusé.
/// `faits` : entrées ajoutées si le premier passe, si le second passe.
async fn un_seul_acquitte(
    b: &Banc,
    ordre: Ordre,
    envois: [(Value, &Emetteur); 2],
    faits: [usize; 2],
    cas: &str,
) {
    let service = ServiceAssocie::new(
        Arc::new(Entrelace(b.journal.clone(), ordre)),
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
    assert!(r1.is_ok() != r2.is_ok(), "{cas} : {r1:?} {r2:?}");
    let (perdu, faits) = if r1.is_ok() {
        (r2, faits[0])
    } else {
        (r1, faits[1])
    };
    assert_eq!(b.journal.len(), avant + faits, "{cas}");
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

// @security — SEC-011, R-25 : la même règle pour qui perd la course à l'écriture : deux commandes d'une personne
// sous le même message, que l'acte ajoute un fait ou reste sans effet.
#[tokio::test]
async fn sec_011_deux_commandes_d_une_personne_en_concurrence() {
    for ordre in [Ordre::VersionPuisMessage, Ordre::MessagePuisVersion] {
        let b = Banc::new();
        let a1 = b.emetteur(1, Personne).await;
        let (p, q, m) = (id(), id(), id());
        let envois = [(proposer(m, p), &a1), (proposer(m, q), &a1)];
        un_seul_acquitte(&b, ordre, envois, [1, 1], "deux faits").await;
        let (p, q, m) = (id(), id(), id());
        for objet in [p, q] {
            b.executer(proposer(id(), objet), &a1).await.unwrap();
            b.executer(consentir(id(), objet), &a1).await.unwrap();
        }
        let envois = [(consentir(m, p), &a1), (consentir(m, q), &a1)];
        un_seul_acquitte(&b, ordre, envois, [0, 0], "sans effet").await;
    }
}

// @security — SEC-011, R-25 : deux personnes envoient ensemble la même commande sous le même message. Quand le
// journal juge la version d'abord, deux faits du même flux n'arrivent pas à la comparaison ; une vraie course en
// base peut buter sur le message d'abord, et c'est là que la personne doit être comparée : les deux ordres.
#[tokio::test]
async fn sec_011_meme_commande_de_deux_personnes_en_concurrence() {
    for ordre in [Ordre::MessagePuisVersion, Ordre::VersionPuisMessage] {
        let b = Banc::new();
        let (a1, a2) = (b.emetteur(1, Personne).await, b.emetteur(2, Personne).await);
        let (p, m, n) = (id(), id(), id());
        b.executer(proposer(id(), p), &a1).await.unwrap();
        let envois = [(consentir(m, p), &a1), (consentir(m, p), &a2)];
        un_seul_acquitte(&b, ordre, envois, [1, 1], "deux faits").await;
        b.executer(consentir(id(), p), &a1).await.unwrap();
        b.executer(consentir(id(), p), &a2).await.unwrap();
        let envois = [(consentir(n, p), &a1), (consentir(n, p), &a2)];
        un_seul_acquitte(&b, ordre, envois, [0, 0], "sans effet").await;
    }
}

// @security — SEC-011, R-25 : la course mixte. 1 a déjà consenti, son envoi est sans effet ; celui de 2, sous
// le même message, ajouterait un fait. Un seul est acquitté, quel que soit le premier parti.
#[tokio::test]
async fn sec_011_meme_message_sans_effet_pour_l_un_fait_pour_l_autre() {
    for ordre in [Ordre::VersionPuisMessage, Ordre::MessagePuisVersion] {
        let b = Banc::new();
        let (a1, a2) = (b.emetteur(1, Personne).await, b.emetteur(2, Personne).await);
        for un_d_abord in [true, false] {
            let (p, m) = (id(), id());
            b.executer(proposer(id(), p), &a1).await.unwrap();
            b.executer(consentir(id(), p), &a1).await.unwrap();
            let ((premier, second), faits, cas) = if un_d_abord {
                ((&a1, &a2), [0, 1], "1 puis 2")
            } else {
                ((&a2, &a1), [1, 0], "2 puis 1")
            };
            let envois = [(consentir(m, p), premier), (consentir(m, p), second)];
            un_seul_acquitte(&b, ordre, envois, faits, cas).await;
        }
    }
}

// @security — SEC-011 : le registre des messages est commun aux trois OS. L'accusé d'un autre OS, ou un accusé
// sans origine sur le flux visé, n'acquitte rien : `conflit_de_version`, et le client relit l'état (PO, 2026-12-29).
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
        let resultat = serde_json::to_vec(&accuse.vers_contrat().unwrap()).unwrap();
        garder(&b, m, resultat).await;
        let cas = format!("{flux:?}");
        refusee(&b, proposer(m.0, p), &a1, &cas).await;
    }
    for octets in [b"{}".as_slice(), b"", b"\xff illisible"] {
        let m = MessageId(id());
        garder(&b, m, octets.to_vec()).await;
        refusee(&b, proposer(m.0, p), &a1, "ligne illisible").await;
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

// @edge — SEC-011, NFR-E04 : un renvoi honnête reste un doublon : même personne, même message, même demande,
// mais une autre trace (l'entrée HTTP en crée une par requête, ou le client la donne) et une autre heure.
// Témoin, vert dès le rouge : il rougit si l'on compare la trace ou l'heure.
#[tokio::test]
async fn nfr_e04_renvoi_sous_une_autre_trace_et_a_une_autre_heure_reste_un_doublon() {
    let b = Banc::new();
    let a1 = b.emetteur(1, Personne).await;
    let plus_tard = OccurredAt(maintenant().0 + chrono::Duration::seconds(30));
    let service = ServiceAssocie::new(
        b.journal.clone(),
        b.habilitations.clone(),
        b.revocations.clone(),
        b.signataire.clone(),
        Arc::new(FixedClock::new(plus_tard)),
        Politique::default(),
    )
    .unwrap();
    let p = id();
    // Le dernier consentement est sans effet : son message garde aussi son origine.
    for (c, cas) in [
        (proposer(id(), p), "proposition"),
        (consentir(id(), p), "consentement"),
        (consentir(id(), p), "sans effet"),
    ] {
        let origine = b.executer(c.clone(), &a1).await.unwrap();
        let avant = b.journal.len();
        let mut tracee = c.clone();
        tracee["trace_id"] = Value::from("0af7651916cd43dd8448eb211c80319c");
        for envoi in [c, tracee] {
            let recue = CommandeRecue::depuis_contrat(
                serde_json::from_value(envoi).unwrap(),
                a1.clone(),
                plus_tard,
                TraceId::try_from("1af7651916cd43dd8448eb211c80319d").unwrap(),
            )
            .unwrap();
            let rejeu = service.executer(recue).await.unwrap();
            assert!(rejeu.doublon, "{cas}");
            assert_eq!(rejeu.fait_id, origine.fait_id, "{cas}");
        }
        assert_eq!(b.journal.len(), avant, "{cas} : une entrée");
    }
}

// @security — SEC-011 : toute la demande compte (PO, 2026-12-29), y compris la cause que le client lui donne.
#[tokio::test]
async fn sec_011_autre_cause_sous_un_message_connu_refusee() {
    let b = Banc::new();
    let a1 = b.emetteur(1, Personne).await;
    let mut c = proposer(id(), id());
    b.executer(c.clone(), &a1).await.unwrap();
    c["cause"] = Value::from(id().to_string());
    refusee(&b, c, &a1, "autre cause").await;
}
