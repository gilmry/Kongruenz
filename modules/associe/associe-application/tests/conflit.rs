//! Story 2.2 : signaler un conflit (OPCON), décider l'escalade (FR-013, FR-014, DoD-6).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "cible de test : un échec est l'échec voulu"
)]

mod commun;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use associe_application::ports::AbonneFaits;
use associe_application::{JournalAudit, Politique, ServiceAssocie};
use associe_domain::conflit::EtatConflit;
use async_trait::async_trait;
use commun::*;
use kongruenz_contrat::CodeRefus;
use kongruenz_kernel::audit::{CleId, EntreeAudit, ErreurSignataire, Signataire, SignatureEntree};
use kongruenz_kernel::enveloppe::{NatureActeur, Vocabulaire};
use kongruenz_kernel::event_store::{Hash32, Version};
use kongruenz_kernel::time::FixedClock;
use tokio::sync::Barrier;

// @happy — signaler, décider, proposer en citant : le signal est OPCON, la décision ADCON,
// nommée par l'acteur et le rôle de son enveloppe ; la proposition qui cite le conflit escaladé
// est acceptée.
#[tokio::test]
async fn signaler_decider_puis_proposer_en_citant() {
    let b = Banc::new();
    let c = id();
    let signaleur = b.emetteur(1, NatureActeur::Personne).await;
    let decideur = b.emetteur(2, NatureActeur::Personne).await;
    let signal = b.executer(signaler(id(), c), &signaleur).await.unwrap();
    assert_eq!(signal.flux, flux_conflit(c));
    assert_eq!(
        b.service.conflit(c).await.unwrap().unwrap().etat(),
        EtatConflit::EnAttenteDeDecision
    );
    let decision = b.executer(decider(id(), c), &decideur).await.unwrap();
    assert_eq!(decision.version, Version(2));
    let entrees = b.journal.charger(&flux_conflit(c)).await.unwrap();
    assert_eq!(
        entrees[0].enveloppe.vocabulaire(),
        Vocabulaire::OpconEvenement
    );
    let escalade = &entrees[1].enveloppe;
    assert_eq!(escalade.vocabulaire(), Vocabulaire::AdconEvenement);
    assert_eq!(escalade.type_message().nom.as_str(), "EscaladeDecidee");
    assert_eq!(escalade.acteur(), &decideur.acteur);
    assert_eq!(escalade.role(), &decideur.role);
    assert_eq!(escalade.nature_acteur(), NatureActeur::Personne);
    assert_eq!(
        b.service.conflit(c).await.unwrap().unwrap().etat(),
        EtatConflit::Escalade
    );
    let proposition = id();
    let accuse = b
        .executer(proposer_citant(id(), proposition, c), &decideur)
        .await
        .unwrap();
    assert_eq!(accuse.flux, flux_rfc(proposition));
}

// @security — une proposition qui cite un conflit non escaladé (ou inconnu) est refusée
// `conflit_non_escalade` ; aucune entrée n'est écrite pour elle (DoD 6).
#[tokio::test]
async fn proposition_citant_un_conflit_non_escalade_refusee() {
    let b = Banc::new();
    let c = id();
    let a = b.emetteur(1, NatureActeur::Personne).await;
    b.executer(signaler(id(), c), &a).await.unwrap();
    assert_eq!(
        code(b.executer(proposer_citant(id(), id(), c), &a).await),
        Some(CodeRefus::ConflitNonEscalade)
    );
    assert_eq!(
        code(b.executer(proposer_citant(id(), id(), id()), &a).await),
        Some(CodeRefus::ConflitNonEscalade)
    );
    assert_eq!(b.journal.len(), 1);
}

// @negative — décider sur un conflit inconnu, ou déjà tranché.
#[tokio::test]
async fn decider_sur_inconnu_ou_deja_tranche() {
    let b = Banc::new();
    let a = b.emetteur(1, NatureActeur::Personne).await;
    assert_eq!(
        code(b.executer(decider(id(), id()), &a).await),
        Some(CodeRefus::ObjetInconnu)
    );
    let c = id();
    b.executer(signaler(id(), c), &a).await.unwrap();
    b.executer(decider(id(), c), &a).await.unwrap();
    assert_eq!(
        code(b.executer(decider(id(), c), &a).await),
        Some(CodeRefus::ObjetClos)
    );
    assert_eq!(b.journal.len(), 2);
}

// @edge — doublon de signal : le même message rejoué n'a qu'un effet ; un second signal (autre
// message) sur le même conflit est refusé.
#[tokio::test]
async fn doublon_de_signal() {
    let b = Banc::new();
    let a = b.emetteur(1, NatureActeur::Personne).await;
    let c = id();
    let m = id();
    let premier = b.executer(signaler(m, c), &a).await.unwrap();
    let second = b.executer(signaler(m, c), &a).await.unwrap();
    assert!(second.doublon);
    assert_eq!(second.fait_id, premier.fait_id);
    assert_eq!(
        code(b.executer(signaler(id(), c), &a).await),
        Some(CodeRefus::ConflitDeVersion)
    );
    assert_eq!(b.journal.len(), 1);
}

// @security — un jeton d'agent ne signale ni ne décide.
#[tokio::test]
async fn jeton_d_agent_refuse() {
    let b = Banc::new();
    let agent = b.emetteur(9, NatureActeur::Agent).await;
    let humain = b.emetteur(1, NatureActeur::Personne).await;
    let c = id();
    assert_eq!(
        code(b.executer(signaler(id(), c), &agent).await),
        Some(CodeRefus::ActeurNonHumain)
    );
    b.executer(signaler(id(), c), &humain).await.unwrap();
    assert_eq!(
        code(b.executer(decider(id(), c), &agent).await),
        Some(CodeRefus::ActeurNonHumain)
    );
    assert_eq!(b.journal.len(), 1);
}

/// Un abonné espion : il note les vocabulaires qu'il reçoit.
#[derive(Default)]
struct Espion(Mutex<Vec<Vocabulaire>>);

#[async_trait]
impl AbonneFaits for Espion {
    async fn recevoir(&self, _sequence: u64, entree: &EntreeAudit) {
        self.0.lock().unwrap().push(entree.enveloppe.vocabulaire());
    }
}

// @security — aucun abonné ne produit de fait ADCON à partir d'un signal : après un signal,
// tous les abonnés de la tranche notifiés, le journal ne tient qu'un fait OPCON et aucun fait
// ADCON n'existe ; l'escalade n'existe que par la décision d'un humain.
#[tokio::test]
async fn aucun_abonne_ne_produit_de_fait_adcon_a_partir_d_un_signal() {
    let mut b = Banc::new();
    let espion = Arc::new(Espion::default());
    b.abonner(espion.clone());
    let a = b.emetteur(1, NatureActeur::Personne).await;
    let c = id();
    b.executer(signaler(id(), c), &a).await.unwrap();
    assert_eq!(*espion.0.lock().unwrap(), [Vocabulaire::OpconEvenement]);
    let tout = b.journal.lire(0, 1000).await.unwrap();
    assert_eq!(tout.len(), 1);
    assert!(
        tout.iter()
            .all(|(_, e)| e.enveloppe.vocabulaire() == Vocabulaire::OpconEvenement),
        "aucun fait ADCON après un signal"
    );
    assert!(!b.service.conflit(c).await.unwrap().unwrap().est_escalade());
}

/// Signataire qui retient chaque signature à une barrière quand on le lui demande : deux
/// décisions concurrentes lisent la même version avant qu'aucune n'écrive.
struct SignataireRetenu {
    inner: Arc<kongruenz_memoire::SignataireLocal>,
    retenir: AtomicBool,
    barriere: Barrier,
}

#[async_trait]
impl Signataire for SignataireRetenu {
    async fn signer(&self, h: &Hash32) -> Result<SignatureEntree, ErreurSignataire> {
        if self.retenir.load(Ordering::SeqCst) {
            self.barriere.wait().await;
        }
        self.inner.signer(h).await
    }
    fn cle_courante(&self) -> CleId {
        self.inner.cle_courante()
    }
}

// @edge — deux décisions concurrentes sur le même conflit : une seule gagne, l'autre est
// refusée `conflit_de_version` ; la chaîne reste linéaire.
#[tokio::test]
async fn deux_decisions_concurrentes_une_seule_gagne() {
    let mut b = Banc::new();
    let signataire = Arc::new(SignataireRetenu {
        inner: b.signataire.clone(),
        retenir: AtomicBool::new(false),
        barriere: Barrier::new(2),
    });
    b.service = Arc::new(
        ServiceAssocie::new(
            b.journal.clone(),
            b.habilitations.clone(),
            b.revocations.clone(),
            signataire.clone(),
            Arc::new(FixedClock::new(maintenant())),
            Politique::default(),
        )
        .unwrap(),
    );
    let a1 = b.emetteur(1, NatureActeur::Personne).await;
    let a2 = b.emetteur(2, NatureActeur::Personne).await;
    let c = id();
    b.executer(signaler(id(), c), &a1).await.unwrap();
    signataire.retenir.store(true, Ordering::SeqCst);
    let (r1, r2) = tokio::join!(
        b.executer(decider(id(), c), &a1),
        b.executer(decider(id(), c), &a2)
    );
    let gagnants = [&r1, &r2].iter().filter(|r| r.is_ok()).count();
    assert_eq!(gagnants, 1, "{r1:?} {r2:?}");
    let perdant = if r1.is_ok() { r2 } else { r1 };
    assert_eq!(code(perdant), Some(CodeRefus::ConflitDeVersion));
    assert_eq!(b.journal.charger(&flux_conflit(c)).await.unwrap().len(), 2);
    assert!(matches!(
        b.verdict(&flux_conflit(c)).await,
        kongruenz_kernel::audit::Verdict::Intacte { entrees: 2, .. }
    ));
}
