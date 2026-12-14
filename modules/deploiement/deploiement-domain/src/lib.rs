//! # deploiement-domain
//!
//! Domaine du déploiement consenti (ADR-019, story L.2) : l'agrégat [`Demande`], reconstruit par
//! repli de ses faits, et ses fonctions de décision. Une demande passe par
//! `Demandee → Autorisee → Appliquee | Echouee`.
//!
//! - Une demande d'agent est une proposition : elle reste `Demandee` (ADR-019 § 2).
//! - Seule une personne autorise, sur la cible exacte de la demande (attente-l1, L1-3), et jamais
//!   la personne qui a déposé la demande (maker-checker, ADR-010 ; attente-l2, L2-1).
//! - Seul l'exécutant (un service) constate l'application ou l'échec, une fois, après
//!   l'autorisation (ADR-019 § 3).
//!
//! Le domaine est pur : il ne dépend que de `kongruenz-kernel` et de `thiserror` (gate `verify`,
//! V2). Aucun texte libre ; toutes les règles sont dans [`regles::TABLE_DES_ACTES`].

use kongruenz_kernel::event_store::Version;
use thiserror::Error;

pub mod cible;
pub mod demande;
pub mod regles;

pub use cible::{Application, Cible, Environnement, MotifEchec, Revision, Substrat};
pub use demande::{Demande, EtatDemande, FaitDemande};
pub use regles::Acte;

/// Nom du module.
pub const MODULE: &str = "deploiement";

/// Refus d'une décision du domaine. Ne porte jamais la charge reçue. Noms : attente-l2, L2-5.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Error)]
pub enum ErreurDomaine {
    /// L'acte n'est pas admis de cette nature d'acteur (ADR-012, ADR-019 § 2 et § 3).
    #[error("acte non admis de cette nature d'acteur")]
    NatureNonAdmise,
    #[error("demande inconnue")]
    ObjetInconnu,
    #[error("demande déjà ouverte sous cet identifiant")]
    ObjetExistant,
    #[error("demande close")]
    ObjetClos,
    /// Un constat avant l'autorisation.
    #[error("demande non autorisée")]
    NonAutorisee,
    /// La cible consentie ou constatée n'est pas celle de la demande.
    #[error("cible différente de celle de la demande")]
    CibleDifferente,
    /// Maker-checker : la personne qui a demandé n'autorise pas elle-même.
    #[error("le demandeur n'autorise pas sa propre demande")]
    MemeDemandeur,
    #[error("révision hors forme")]
    RevisionHorsForme,
}

/// Suite de faits qui ne se replie pas : la chaîne lue n'est pas celle d'une demande valide.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Error)]
pub enum ErreurRepli {
    #[error("le premier fait d'une demande doit l'ouvrir")]
    PremierFaitAttendu,
    #[error("une demande ne s'ouvre qu'une fois")]
    SecondeOuverture,
    #[error("transition hors de la table des actes")]
    TransitionInvalide,
}

/// Résultat d'une décision : un nouveau fait, ou aucun effet (l'acte est déjà tenu par le fait de
/// version `version`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision<F> {
    Fait(F),
    SansEffet { version: Version },
}

impl<F> Decision<F> {
    /// Transforme le fait décidé, garde l'absence d'effet.
    pub fn map<G>(self, f: impl FnOnce(F) -> G) -> Decision<G> {
        match self {
            Self::Fait(x) => Decision::Fait(f(x)),
            Self::SansEffet { version } => Decision::SansEffet { version },
        }
    }
}
