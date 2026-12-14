//! Vue des demandes de déploiement et sa lecture (story L.3b ; ADR-019 § 3, contrat v0.4.0).
//!
//! La [`VueDeploiements`] est un abonné aux faits audités du flux `deploiement.demande`, sur le
//! modèle de la projection de l'associé : avant d'appliquer un fait, elle recalcule son hachage de
//! charge et son hachage d'entrée, vérifie sa signature par le trousseau, puis son chaînage sur le
//! fait précédent de la même demande. Un fait qui échoue est refusé, non appliqué, et compté. Les
//! faits d'un autre flux sont ignorés sans être comptés. Elle se reconstruit depuis le magasin
//! d'audit au démarrage ([`VueDeploiements::rejouer`]) : la vue n'est jamais une source.
//!
//! Elle ne garde que des valeurs de forme fermée : état, version, cible demandée (charge du fait
//! `Demandee`) et, dès l'autorisation, la cible lue dans la charge du fait `Autorisee` **lui-même**,
//! avec sa version et son hachage d'entrée. Jamais l'acteur, le `jti` ni la charge brute.
//! L'exécutant confronte ce hachage à la vérification de la chaîne avant d'agir (ADR-019 § 3).
//!
//! La vue ne rejuge pas les règles du domaine (cible identique, maker-checker) : elle montre ce
//! qui est signé et chaîné, dans l'ordre des faits d'une demande (`Demandee`, `Autorisee`, puis
//! `Appliquee` ou `Echouee`). Une autorisation signée d'une autre cible que la demande, que le cas
//! d'usage n'écrit jamais, y apparaît telle qu'elle est signée, à côté de la cible demandée.
//!
//! [`LectureDeploiements`] sert `GET /v1/deploiements/{demande_id}` : la ligne de la vue, jointe à
//! l'état de la chaîne de la seule demande, vérifiée à l'instant de la lecture.

use std::collections::HashMap;
use std::num::NonZeroU64;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use kongruenz_contrat as contrat;
use kongruenz_kernel::audit::{EntreeAudit, Trousseau, Verdict, verifier_chaine, verifier_entree};
use kongruenz_kernel::event_store::{Hash32, Version, date_canonique};
use kongruenz_kernel::faits::LectureAudit;
use kongruenz_kernel::time::Clock;
use thiserror::Error;
use uuid::Uuid;

use crate::service::{FLUX, flux};

/// Source du trousseau : les clés publiques qui vérifient les signatures (la rotation ajoute des
/// clés, d'où une fonction plutôt qu'une valeur ; même forme que celle de l'associé).
pub type SourceTrousseau = Arc<dyn Fn() -> Trousseau + Send + Sync>;

/// Un abonné aux faits que le cas d'usage vient d'écrire (publication après l'ajout au magasin).
pub trait AbonneDemandes: Send + Sync {
    /// Reçoit un fait audité ; un refus est l'affaire de l'abonné.
    fn recevoir(&self, entree: &EntreeAudit);
}

/// Raison d'un fait refusé par la vue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Error)]
pub enum RefusVue {
    #[error("charge, entrée ou signature qui ne se vérifient pas")]
    Verification,
    #[error("fait hors d'ordre ou mal chaîné dans sa demande")]
    HorsOrdre,
    #[error("fait illisible ou hors de l'ordre des faits d'une demande")]
    Illisible,
}

/// La ligne d'une demande dans la vue.
#[derive(Debug, Clone)]
struct Ligne {
    /// Dernière version appliquée et son hachage d'entrée.
    version: Version,
    dernier: Hash32,
    etat: contrat::EtatDeploiement,
    cible: contrat::CibleDeploiement,
    autorisation: Option<contrat::AutorisationDeploiement>,
}

/// Ce que la vue sait d'une demande.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VueDemande {
    pub etat: contrat::EtatDeploiement,
    pub version: NonZeroU64,
    pub cible: contrat::CibleDeploiement,
    pub autorisation: Option<contrat::AutorisationDeploiement>,
}

/// La cible d'une demande, lue dans la charge de son fait `Demandee`.
fn cible_demandee(c: &contrat::ChargeDemander) -> contrat::CibleDeploiement {
    contrat::CibleDeploiement {
        application: c.application,
        revision: c.revision.clone(),
        environnement: c.environnement,
        substrat: c.substrat,
    }
}

/// La cible consentie, lue dans la charge du fait `Autorisee` lui-même.
fn cible_autorisee(c: &contrat::ChargeAutoriser) -> contrat::CibleDeploiement {
    contrat::CibleDeploiement {
        application: c.application,
        revision: c.revision.clone(),
        environnement: c.environnement,
        substrat: c.substrat,
    }
}

/// Vue des demandes de déploiement, en mémoire du processus.
pub struct VueDeploiements {
    trousseau: SourceTrousseau,
    lignes: Mutex<HashMap<Uuid, Ligne>>,
    refus: AtomicU64,
}

impl std::fmt::Debug for VueDeploiements {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VueDeploiements")
            .field("refus", &self.refus())
            .finish_non_exhaustive()
    }
}

impl VueDeploiements {
    /// Une vue vide, qui vérifie les signatures par `trousseau`.
    #[must_use]
    pub fn new(trousseau: SourceTrousseau) -> Self {
        Self {
            trousseau,
            lignes: Mutex::new(HashMap::new()),
            refus: AtomicU64::new(0),
        }
    }

    /// Nombre de faits du déploiement refusés depuis la naissance.
    #[must_use]
    pub fn refus(&self) -> u64 {
        self.refus.load(Ordering::Relaxed)
    }

    /// Vérifie puis applique un fait audité. `Ok(true)` : appliqué ; `Ok(false)` : ignoré (fait
    /// d'un autre flux, ou version déjà appliquée).
    ///
    /// # Errors
    /// [`RefusVue`] : le fait n'est pas appliqué et le refus est compté.
    pub fn appliquer(&self, e: &EntreeAudit) -> Result<bool, RefusVue> {
        let r = self.verifier_et_appliquer(e);
        if r.is_err() {
            self.refus.fetch_add(1, Ordering::Relaxed);
        }
        r
    }

    fn verifier_et_appliquer(&self, e: &EntreeAudit) -> Result<bool, RefusVue> {
        if e.version().0 > 0 {
            return Ok(false); // rouge : rien n'est encore appliqué
        }
        if e.flux().aggregate_type != FLUX {
            return Ok(false);
        }
        verifier_entree(e, &(self.trousseau)()).map_err(|_| RefusVue::Verification)?;
        let t = contrat::TypeMessage::depuis_noyau(e.enveloppe.type_message())
            .ok_or(RefusVue::Illisible)?;
        let charge: contrat::Charge =
            serde_json::from_slice(&e.charge).map_err(|_| RefusVue::Illisible)?;
        let version = NonZeroU64::new(e.version().0).ok_or(RefusVue::HorsOrdre)?;
        let hash_entree = contrat::Empreinte::try_from(e.hash_entree.to_string())
            .map_err(|_| RefusVue::Illisible)?;
        let id = e.enveloppe.agregat_id();

        let mut lignes = self.lignes.lock().unwrap_or_else(PoisonError::into_inner);
        let (derniere, precedent) = lignes
            .get(&id)
            .map_or((Version::INITIAL, Hash32::GENESIS), |l| {
                (l.version, l.dernier)
            });
        if e.version() <= derniere {
            // Déjà appliqué (rejeu au démarrage pendant que les faits neufs arrivent).
            return Ok(false);
        }
        if e.version() != derniere.next() || e.hash_precedent != precedent {
            return Err(RefusVue::HorsOrdre);
        }
        use contrat::EtatDeploiement as Et;
        use contrat::TypeMessage as T;
        match (t, &charge, lignes.get_mut(&id)) {
            (T::DeploiementDemandee, contrat::Charge::Demander(c), None) => {
                lignes.insert(
                    id,
                    Ligne {
                        version: e.version(),
                        dernier: e.hash_entree,
                        etat: Et::Demandee,
                        cible: cible_demandee(c),
                        autorisation: None,
                    },
                );
            }
            (T::DeploiementAutorisee, contrat::Charge::Autoriser(c), Some(l))
                if l.etat == Et::Demandee =>
            {
                l.autorisation = Some(contrat::AutorisationDeploiement {
                    cible: cible_autorisee(c),
                    version,
                    hash_entree,
                });
                l.etat = Et::Autorisee;
                l.version = e.version();
                l.dernier = e.hash_entree;
            }
            (T::DeploiementAppliquee, contrat::Charge::ConstaterApplication(_), Some(l))
                if l.etat == Et::Autorisee =>
            {
                l.etat = Et::Appliquee;
                l.version = e.version();
                l.dernier = e.hash_entree;
            }
            (T::DeploiementEchouee, contrat::Charge::ConstaterEchec(_), Some(l))
                if l.etat == Et::Autorisee =>
            {
                l.etat = Et::Echouee;
                l.version = e.version();
                l.dernier = e.hash_entree;
            }
            _ => return Err(RefusVue::Illisible),
        }
        drop(lignes);
        Ok(true)
    }

    /// Rejoue des faits audités dans l'ordre (reconstruction au démarrage, depuis le magasin
    /// d'audit) ; rend le nombre de faits refusés. Ce qui est déjà appliqué est ignoré.
    pub fn rejouer<'a>(&self, entrees: impl IntoIterator<Item = &'a EntreeAudit>) -> u64 {
        let mut refuses = 0;
        for e in entrees {
            if self.appliquer(e).is_err() {
                refuses += 1;
            }
        }
        refuses
    }

    /// Ce que la vue sait de la demande `id`, ou `None`.
    #[must_use]
    pub fn demande(&self, id: Uuid) -> Option<VueDemande> {
        let lignes = self.lignes.lock().unwrap_or_else(PoisonError::into_inner);
        let l = lignes.get(&id)?;
        Some(VueDemande {
            etat: l.etat,
            version: NonZeroU64::new(l.version.0)?,
            cible: l.cible.clone(),
            autorisation: l.autorisation.clone(),
        })
    }
}

impl AbonneDemandes for VueDeploiements {
    fn recevoir(&self, entree: &EntreeAudit) {
        // Refus compté dans `refus()` ; un fait refusé n'est jamais appliqué.
        let _ = self.appliquer(entree);
    }
}

/// Échec d'une lecture de demande.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Error)]
pub enum ErreurLectureDeploiement {
    /// La vue ne connaît pas la demande.
    #[error("demande inconnue")]
    Inconnue,
    /// Le magasin d'audit ne répond pas : une panne, pas un refus.
    #[error("magasin d'audit indisponible")]
    Magasin,
}

impl ErreurLectureDeploiement {
    /// Le code de refus du contrat ; `None` pour une panne technique.
    #[must_use]
    pub const fn code(self) -> Option<contrat::CodeRefus> {
        match self {
            Self::Inconnue => Some(contrat::CodeRefus::ObjetInconnu),
            Self::Magasin => None,
        }
    }
}

/// La lecture d'une demande (`GET /v1/deploiements/{demande_id}`).
pub struct LectureDeploiements {
    vue: Arc<VueDeploiements>,
    magasin: Arc<dyn LectureAudit>,
    trousseau: SourceTrousseau,
    horloge: Arc<dyn Clock>,
}

impl std::fmt::Debug for LectureDeploiements {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LectureDeploiements")
            .finish_non_exhaustive()
    }
}

impl LectureDeploiements {
    /// La lecture sur la vue, le magasin d'audit (pour l'état de la chaîne) et le trousseau.
    #[must_use]
    pub fn new(
        vue: Arc<VueDeploiements>,
        magasin: Arc<dyn LectureAudit>,
        trousseau: SourceTrousseau,
        horloge: Arc<dyn Clock>,
    ) -> Self {
        Self {
            vue,
            magasin,
            trousseau,
            horloge,
        }
    }

    /// La demande `id` : la ligne de la vue, et l'état de sa chaîne rejouée à l'instant de la
    /// lecture (une chaîne rompue se lit, elle ne masque pas la demande).
    ///
    /// # Errors
    /// [`ErreurLectureDeploiement::Inconnue`] si la vue ne connaît pas la demande ; magasin
    /// indisponible.
    pub async fn demande(
        &self,
        id: Uuid,
    ) -> Result<contrat::Deploiement, ErreurLectureDeploiement> {
        let vue = self
            .vue
            .demande(id)
            .ok_or(ErreurLectureDeploiement::Inconnue)?;
        let f = flux(id);
        let entrees = self
            .magasin
            .charger(&f)
            .await
            .map_err(|_| ErreurLectureDeploiement::Magasin)?;
        let resultat = match verifier_chaine(&f, &entrees, &(self.trousseau)()) {
            Verdict::Intacte { .. } => contrat::ResultatChaine::Intacte,
            Verdict::Rompue { .. } => contrat::ResultatChaine::Rompue,
        };
        Ok(contrat::Deploiement {
            demande_id: contrat::IdUuid::try_from(id.to_string())
                .map_err(|_| ErreurLectureDeploiement::Inconnue)?,
            etat: vue.etat,
            version: vue.version,
            cible: vue.cible,
            autorisation: vue.autorisation,
            chaine: contrat::EtatChaine {
                derniere_verification: contrat::Horodatage::try_from(date_canonique(
                    self.horloge.now(),
                ))
                .map_err(|_| ErreurLectureDeploiement::Magasin)?,
                resultat,
            },
        })
    }
}
