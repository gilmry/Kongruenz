//! Faits audités, magasin d'audit et abonnés lecteurs (FR-002, `DoD` 2 et 5, ADR-011).
//!
//! Un fait ne voyage sur le bus d'événements que **scellé et ajouté** à l'audit : [`FaitAudite`]
//! ne se construit que par [`auditer`] (après l'ajout au magasin) ou par le rejeu d'une chaîne
//! vérifiée. Les adaptateurs du magasin vivent hors du noyau ; ils ne rendent que des
//! [`EntreeAudit`], jamais un `FaitAudite`.
//!
//! L'ajout d'une entrée et la mémoire du message traité forment **un seul appel** du port
//! ([`MagasinAudit::ajouter`]) : l'adaptateur PostgreSQL les écrit dans une seule transaction.
//! Écart de signature avec la table de l'architecture, consigné (A-8).
//!
//! Un abonné lecteur ([`AbonneLecteur`]) revérifie chaque fait (hachages, signature) avant de
//! l'appliquer, refuse un fait hors d'ordre puis rejoue son flux depuis l'audit, et compte ses
//! refus par raison.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use async_trait::async_trait;
use serde::Serialize;
use thiserror::Error;

use crate::audit::{
    EntreeAudit, ErreurAudit, RaisonRupture, Signataire, Trousseau, Verdict, sceller,
    verifier_chaine, verifier_entree,
};
use crate::enveloppe::{Enveloppe, MessageId};
use crate::event_bus::EventSubscriber;
use crate::event_store::{Hash32, StreamId, Version};
use crate::result::KernelResult;
use crate::vocabulaire::Charge;

/// Un message de commande traité : son identifiant et son résultat sérialisé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageTraite {
    pub message_id: MessageId,
    pub resultat: Vec<u8>,
}

/// Refus ou panne du magasin d'audit.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ErreurMagasin {
    #[error("conflit de version : {} attendue, {} reçue", attendue.0, recue.0)]
    ConflitDeVersion { attendue: Version, recue: Version },
    #[error("message déjà traité")]
    DejaTraite,
    #[error("magasin d'audit indisponible")]
    Indisponible,
    /// Une ligne stockée ne se relit pas en entrée (forme cassée) : rien n'est rendu.
    #[error("entrée d'audit illisible")]
    Illisible,
}

/// Lecture de l'audit : ce qu'un abonné lecteur peut faire, et rien d'autre.
#[async_trait]
pub trait LectureAudit: Send + Sync {
    /// Les entrées d'un flux, dans l'ordre des versions.
    async fn charger(&self, flux: &StreamId) -> Result<Vec<EntreeAudit>, ErreurMagasin>;
}

/// Mémoire des messages traités (FR-002) : la clé d'idempotence survit au processus.
#[async_trait]
pub trait MessagesTraites: Send + Sync {
    /// Le résultat d'un message déjà traité, s'il l'a été.
    async fn deja_traite(&self, id: MessageId) -> Result<Option<Vec<u8>>, ErreurMagasin>;

    /// Marque traité un message qui n'ajoute aucune entrée (acte sans effet) : le résultat
    /// rendu la première fois l'est encore au rejeu.
    ///
    /// # Errors
    /// [`ErreurMagasin::DejaTraite`] (le premier résultat est gardé),
    /// [`ErreurMagasin::Indisponible`].
    async fn marquer(&self, traite: MessageTraite) -> Result<(), ErreurMagasin>;
}

/// Magasin d'audit (ADR-011) : ajout seul, jamais de modification.
#[async_trait]
pub trait MagasinAudit: LectureAudit + MessagesTraites {
    /// Ajoute l'entrée suivante de son flux **et** marque le message traité, atomiquement.
    ///
    /// La version attendue est celle de l'entrée : le magasin refuse si le flux n'est pas à la
    /// version précédente.
    ///
    /// # Errors
    /// [`ErreurMagasin::ConflitDeVersion`], [`ErreurMagasin::DejaTraite`] (rien n'est écrit),
    /// [`ErreurMagasin::Indisponible`].
    async fn ajouter(
        &self,
        entree: EntreeAudit,
        traite: MessageTraite,
    ) -> Result<(), ErreurMagasin>;
}

/// Un fait scellé et ajouté à l'audit : la seule forme qu'un abonné reçoit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaitAudite {
    entree: EntreeAudit,
}

impl FaitAudite {
    /// Réservé au noyau : après l'ajout au magasin, ou au rejeu d'une chaîne vérifiée (et dans
    /// les tests du noyau, pour forger des faits invalides).
    pub(crate) const fn nouveau(entree: EntreeAudit) -> Self {
        Self { entree }
    }

    /// L'entrée d'audit (enveloppe, charge, hachages, signature).
    #[must_use]
    pub const fn entree(&self) -> &EntreeAudit {
        &self.entree
    }

    /// L'enveloppe du fait.
    #[must_use]
    pub const fn enveloppe(&self) -> &Enveloppe {
        &self.entree.enveloppe
    }

    /// Nom qualifié du type (`module.agregat.Nom`), clé de routage du bus.
    #[must_use]
    pub fn type_nom(&self) -> String {
        self.entree.enveloppe.type_message().nom_qualifie()
    }

    /// Relit la charge fermée.
    ///
    /// # Errors
    /// [`ErreurAudit::Serialisation`] si la charge n'est pas de ce type.
    pub fn charge<C: Charge>(&self) -> Result<C, ErreurAudit> {
        serde_json::from_slice(&self.entree.charge).map_err(|_| ErreurAudit::Serialisation)
    }
}

/// Refus de [`auditer`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ErreurAuditer {
    #[error(transparent)]
    Audit(#[from] ErreurAudit),
    #[error(transparent)]
    Magasin(#[from] ErreurMagasin),
}

/// Scelle le fait suivant de son flux, l'ajoute au magasin avec le message traité (la commande
/// `commande` et son `resultat`), puis rend le fait audité, seul publiable.
///
/// # Errors
/// Scellement refusé (version, signataire), sérialisation du résultat, magasin en conflit ou
/// indisponible : rien n'est publiable.
pub async fn auditer<C: Charge, R: Serialize + Sync>(
    magasin: &dyn MagasinAudit,
    signataire: &dyn Signataire,
    enveloppe: Enveloppe,
    charge: &C,
    commande: MessageId,
    resultat: &R,
) -> Result<FaitAudite, ErreurAuditer> {
    let resultat = serde_json::to_vec(resultat).map_err(|_| ErreurAudit::Serialisation)?;
    let flux = crate::audit::flux_de(&enveloppe);
    let entrees = magasin.charger(&flux).await?;
    let entree = sceller(entrees.last(), enveloppe, charge, signataire).await?;
    magasin
        .ajouter(
            entree.clone(),
            MessageTraite {
                message_id: commande,
                resultat,
            },
        )
        .await?;
    Ok(FaitAudite::nouveau(entree))
}

/// Une projection en lecture (`DoD` 5).
///
/// Elle n'a **aucune poignée** sur le bus de commandes, par le typage : `appliquer` est une
/// fonction sans `self`, qui ne reçoit que son état et le fait ; l'état naît de `Default`, sans
/// paramètre, et l'abonné ne le prête qu'en lecture. Rien ne peut donc y glisser un bus.
/// (Limite : une variable globale resterait possible ; le noyau n'en expose aucune.)
///
/// Une projection qui compile :
///
/// ```
/// use kongruenz_kernel::faits::{FaitAudite, Lecteur};
/// struct Compteur;
/// impl Lecteur for Compteur {
///     type Etat = u64;
///     const TYPES: &'static [&'static str] = &["associe.rfc.ConsentementDonne"];
///     fn appliquer(etat: &mut u64, _fait: &FaitAudite) {
///         *etat += 1;
///     }
/// }
/// ```
///
/// La même, qui chercherait une poignée sur elle-même : refusée à la compilation.
///
/// ```compile_fail
/// use kongruenz_kernel::faits::{FaitAudite, Lecteur};
/// struct Compteur;
/// impl Lecteur for Compteur {
///     type Etat = u64;
///     const TYPES: &'static [&'static str] = &["associe.rfc.ConsentementDonne"];
///     fn appliquer(etat: &mut u64, _fait: &FaitAudite) {
///         *etat += 1;
///         let _poignee = &self;
///     }
/// }
/// ```
pub trait Lecteur: Send + Sync + 'static {
    /// L'état de la projection, né vide.
    type Etat: Default + Send;
    /// Les types de faits lus (noms qualifiés).
    const TYPES: &'static [&'static str];
    /// Applique un fait vérifié et à sa place dans son flux.
    fn appliquer(etat: &mut Self::Etat, fait: &FaitAudite);
}

/// Raison d'un fait refusé par un abonné (`faits_refuses_total{raison}`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RaisonRefus {
    /// Le fait seul ne se vérifie pas (charge, entrée, signature, clé) ou ne suit pas le
    /// précédent appliqué.
    Rupture(RaisonRupture),
    /// Version en avance sur la projection : refusé, puis le flux est rejoué depuis l'audit.
    HorsOrdre,
    /// L'audit n'a pas pu être relu pour le rejeu.
    AuditIndisponible,
}

struct EtatAbonne<E> {
    flux: HashMap<StreamId, (Version, Hash32)>,
    etat: E,
}

/// Abonné qui vérifie, ordonne et applique les faits d'une projection [`Lecteur`].
pub struct AbonneLecteur<L: Lecteur> {
    trousseau: Trousseau,
    audit: Arc<dyn LectureAudit>,
    interne: Mutex<EtatAbonne<L::Etat>>,
    refus: Mutex<HashMap<RaisonRefus, u64>>,
}

impl<L: Lecteur> AbonneLecteur<L> {
    /// Un abonné, à état vide, qui vérifie par `trousseau` et rejoue depuis `audit`.
    #[must_use]
    pub fn new(trousseau: Trousseau, audit: Arc<dyn LectureAudit>) -> Self {
        Self {
            trousseau,
            audit,
            interne: Mutex::new(EtatAbonne {
                flux: HashMap::new(),
                etat: L::Etat::default(),
            }),
            refus: Mutex::new(HashMap::new()),
        }
    }

    /// Lit l'état de la projection.
    pub fn lire<R>(&self, f: impl FnOnce(&L::Etat) -> R) -> R {
        f(&self
            .interne
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .etat)
    }

    /// Nombre de faits refusés pour `raison`.
    #[must_use]
    pub fn refus(&self, raison: RaisonRefus) -> u64 {
        self.refus
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&raison)
            .copied()
            .unwrap_or(0)
    }

    /// Version appliquée d'un flux (`Version::INITIAL` s'il n'a rien appliqué).
    #[must_use]
    pub fn version(&self, flux: &StreamId) -> Version {
        self.interne
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .flux
            .get(flux)
            .map_or(Version::INITIAL, |(v, _)| *v)
    }

    fn compter(&self, raison: RaisonRefus) {
        *self
            .refus
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(raison)
            .or_insert(0) += 1;
    }

    /// Applique `fait` s'il est le suivant de son flux. `Ok(true)` : appliqué ou déjà appliqué ;
    /// `Ok(false)` : en avance ; `Err` : ne suit pas le précédent appliqué.
    fn placer(&self, fait: &FaitAudite) -> Result<bool, RaisonRupture> {
        let e = fait.entree();
        let mut g = self.interne.lock().unwrap_or_else(PoisonError::into_inner);
        let (courante, dernier) = g
            .flux
            .get(&e.flux())
            .copied()
            .unwrap_or((Version::INITIAL, Hash32::GENESIS));
        if e.version() <= courante {
            return Ok(true);
        }
        if e.version() != courante.next() {
            return Ok(false);
        }
        if e.hash_precedent != dernier {
            return Err(RaisonRupture::Precedent);
        }
        L::appliquer(&mut g.etat, fait);
        g.flux.insert(e.flux(), (e.version(), e.hash_entree));
        drop(g);
        Ok(true)
    }

    /// Reconstruit un flux depuis l'audit, dans l'ordre des versions, après vérification de sa
    /// chaîne : ce qui manque est appliqué, ce qui l'est déjà est ignoré. Une chaîne rompue ou
    /// un audit illisible est compté, rien n'est appliqué.
    pub async fn rejouer(&self, flux: &StreamId) {
        let Ok(entrees) = self.audit.charger(flux).await else {
            self.compter(RaisonRefus::AuditIndisponible);
            return;
        };
        if let Verdict::Rompue { raison, .. } = verifier_chaine(flux, &entrees, &self.trousseau) {
            self.compter(RaisonRefus::Rupture(raison));
            return;
        }
        for e in entrees {
            // Chaîne vérifiée de bout en bout : chaque entrée suit la précédente.
            let _ = self.placer(&FaitAudite::nouveau(e));
        }
    }

    /// Reçoit un fait : vérifie, place ou refuse et rejoue.
    pub async fn recevoir(&self, fait: &FaitAudite) {
        if let Err(r) = verifier_entree(fait.entree(), &self.trousseau) {
            self.compter(RaisonRefus::Rupture(r));
            return;
        }
        match self.placer(fait) {
            Ok(true) => {}
            Ok(false) => {
                self.compter(RaisonRefus::HorsOrdre);
                self.rejouer(&fait.entree().flux()).await;
            }
            Err(r) => self.compter(RaisonRefus::Rupture(r)),
        }
    }
}

#[async_trait]
impl<L: Lecteur> EventSubscriber for AbonneLecteur<L> {
    fn subscribed_to(&self) -> &[&'static str] {
        L::TYPES
    }

    /// Un refus n'arrête pas le bus : il est compté, le fait n'est pas appliqué.
    async fn handle(&self, fait: &FaitAudite) -> KernelResult<()> {
        self.recevoir(fait).await;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audit::essai::{ChargeEssai, SignataireEssai, chaine};
    use crate::event_store::sha256;

    struct Audit(Vec<EntreeAudit>);

    #[async_trait]
    impl LectureAudit for Audit {
        async fn charger(&self, flux: &StreamId) -> Result<Vec<EntreeAudit>, ErreurMagasin> {
            Ok(self
                .0
                .iter()
                .filter(|e| e.flux() == *flux)
                .cloned()
                .collect())
        }
    }

    struct AuditEnPanne;

    #[async_trait]
    impl LectureAudit for AuditEnPanne {
        async fn charger(&self, _flux: &StreamId) -> Result<Vec<EntreeAudit>, ErreurMagasin> {
            Err(ErreurMagasin::Indisponible)
        }
    }

    /// Projection d'essai : les rangs appliqués, dans l'ordre.
    struct Rangs;

    impl Lecteur for Rangs {
        type Etat = Vec<u32>;
        const TYPES: &'static [&'static str] = &["associe.rfc.ConsentementDonne"];
        fn appliquer(etat: &mut Vec<u32>, fait: &FaitAudite) {
            etat.push(fait.charge::<ChargeEssai>().unwrap().rang);
        }
    }

    async fn monter(n: u64) -> (SignataireEssai, Vec<EntreeAudit>, AbonneLecteur<Rangs>) {
        let s = SignataireEssai::new();
        let c = chaine(&s, n).await;
        let a = AbonneLecteur::new(s.trousseau(), Arc::new(Audit(c.clone())));
        (s, c, a)
    }

    fn fait(e: &EntreeAudit) -> FaitAudite {
        FaitAudite::nouveau(e.clone())
    }

    // @happy — un fait, un abonné : appliqué, routé sous son type.
    #[tokio::test]
    async fn un_fait_un_abonne() {
        let (_, c, a) = monter(1).await;
        assert_eq!(a.subscribed_to(), Rangs::TYPES);
        assert_eq!(fait(&c[0]).type_nom(), Rangs::TYPES[0]);
        a.handle(&fait(&c[0])).await.unwrap();
        assert_eq!(a.lire(Clone::clone), vec![1]);
        assert_eq!(a.version(&c[0].flux()), Version(1));
    }

    // @edge — n+2 avant n+1 : refusé et compté, puis le flux est rejoué depuis l'audit ; un fait
    // déjà appliqué, reçu de nouveau, n'a pas de second effet.
    #[tokio::test]
    async fn hors_ordre_refuse_puis_rejoue() {
        let (_, c, a) = monter(3).await;
        a.recevoir(&fait(&c[0])).await;
        a.recevoir(&fait(&c[2])).await;
        assert_eq!(a.refus(RaisonRefus::HorsOrdre), 1);
        assert_eq!(a.lire(Clone::clone), vec![1, 2, 3]);
        a.recevoir(&fait(&c[1])).await;
        a.recevoir(&fait(&c[2])).await;
        assert_eq!(a.lire(Clone::clone), vec![1, 2, 3]);
        assert_eq!(a.version(&c[0].flux()), Version(3));
        assert_eq!(a.refus(RaisonRefus::HorsOrdre), 1);
    }

    // @edge — hors d'ordre et audit indisponible : refusé, compté, rien n'est appliqué.
    #[tokio::test]
    async fn hors_ordre_sans_audit() {
        let s = SignataireEssai::new();
        let c = chaine(&s, 2).await;
        let a = AbonneLecteur::<Rangs>::new(s.trousseau(), Arc::new(AuditEnPanne));
        a.recevoir(&fait(&c[1])).await;
        assert_eq!(a.refus(RaisonRefus::HorsOrdre), 1);
        assert_eq!(a.refus(RaisonRefus::AuditIndisponible), 1);
        assert!(a.lire(Vec::is_empty));
    }

    // @security — non signé, signature invalide, clé inconnue, charge ou entrée retouchées :
    // refusé, non appliqué, compté par raison.
    #[tokio::test]
    async fn fait_non_verifie_refuse_et_compte() {
        let (_, c, a) = monter(1).await;
        let mut non_signe = c[0].clone();
        non_signe.signature.octets.clear();
        let mut fausse = c[0].clone();
        fausse.signature.octets[0] ^= 1;
        let (_, autre, _) = monter(1).await;
        let mut charge = c[0].clone();
        charge.charge = b"{}".to_vec();
        let mut entree = c[0].clone();
        entree.charge = b"{}".to_vec();
        entree.hash_charge = sha256(&entree.charge);
        for f in [non_signe, fausse, autre[0].clone(), charge, entree] {
            a.recevoir(&fait(&f)).await;
        }
        // L'autre signataire réutilise l'identifiant `essai-1` avec une autre clé.
        assert_eq!(a.refus(RaisonRefus::Rupture(RaisonRupture::Signature)), 3);
        assert_eq!(a.refus(RaisonRefus::Rupture(RaisonRupture::Charge)), 1);
        assert_eq!(a.refus(RaisonRefus::Rupture(RaisonRupture::Entree)), 1);
        assert!(a.lire(Vec::is_empty));
    }

    // @security — une chaîne rompue dans l'audit n'est pas rejouée.
    #[tokio::test]
    async fn rejeu_d_une_chaine_rompue_refuse() {
        let s = SignataireEssai::new();
        let mut c = chaine(&s, 3).await;
        c[1].signature.octets[0] ^= 1;
        let a = AbonneLecteur::<Rangs>::new(s.trousseau(), Arc::new(Audit(c.clone())));
        a.recevoir(&fait(&c[2])).await;
        assert_eq!(a.refus(RaisonRefus::HorsOrdre), 1);
        assert_eq!(a.refus(RaisonRefus::Rupture(RaisonRupture::Signature)), 1);
        assert!(a.lire(Vec::is_empty));
    }

    // @security — un fait valide d'une autre chaîne du même flux ne suit pas le précédent.
    #[tokio::test]
    async fn fait_qui_ne_suit_pas_le_precedent_refuse() {
        let (s, c, a) = monter(2).await;
        a.recevoir(&fait(&c[0])).await;
        let mut bis = c[1].clone();
        bis.hash_precedent = Hash32([7; 32]);
        bis.hash_entree = bis.recalculer_hash_entree();
        bis.signature = s.signer(&bis.hash_entree).await.unwrap();
        a.recevoir(&fait(&bis)).await;
        assert_eq!(a.refus(RaisonRefus::Rupture(RaisonRupture::Precedent)), 1);
        assert_eq!(a.lire(Clone::clone), vec![1]);
    }
}
