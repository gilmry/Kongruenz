//! # associe-domain
//!
//! Domaine du rôle d'associé (épopée 2) : les agrégats [`Proposition`] et [`Conflit`], reconstruits
//! par repli de leurs faits, et leurs fonctions de décision (architecture § 1, ADR-011).
//!
//! Le domaine est pur : il ne dépend que de `kongruenz-kernel` et de `thiserror` (gate `verify`,
//! V2). Il ne code **aucune règle de droit** : le glossaire du domaine est partiel et le PO l'a
//! accepté tel quel pour la tranche (A12). Une voix par associé, un consentement explicite, un
//! motif d'objection dans une liste fermée ; les données sont fictives.
//!
//! Règles hypothétiques : toutes dans [`regles::TABLE_DES_ACTES`], une seule table.

use kongruenz_kernel::enveloppe::NatureActeur;
use kongruenz_kernel::event_store::Version;
use thiserror::Error;

pub mod conflit;
pub mod proposition;
pub mod regles;

pub use conflit::{Conflit, EtatConflit, FaitConflit};
pub use proposition::{Citation, EtatProposition, FaitProposition, Proposition};
pub use regles::MotifObjection;

/// Nom du module tel que le binaire de la tranche l'annonce au démarrage.
pub const MODULE: &str = "associe";

/// Refus d'une décision du domaine. Ne porte jamais la charge reçue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Error)]
pub enum ErreurDomaine {
    #[error("acte réservé à une personne")]
    ActeurNonHumain,
    #[error("objet inconnu")]
    ObjetInconnu,
    #[error("objet clos")]
    ObjetClos,
    #[error("objet déjà ouvert sous cet identifiant")]
    ObjetExistant,
    #[error("le conflit cité n'a pas été escaladé par une décision humaine")]
    ConflitNonEscalade,
}

/// Suite de faits qui ne se replie pas : la chaîne lue n'est pas celle d'un agrégat valide.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Error)]
pub enum ErreurRepli {
    #[error("le premier fait d'un agrégat doit l'ouvrir")]
    PremierFaitAttendu,
    #[error("un agrégat ne s'ouvre qu'une fois")]
    SecondeOuverture,
    #[error("un conflit ne se tranche qu'une fois")]
    DejaTranche,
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

/// SEC-002 : les cinq commandes du rôle d'associé exigent une personne (ADR-012). Un agent
/// prépare, il n'agit pas.
///
/// # Errors
/// [`ErreurDomaine::ActeurNonHumain`] pour un agent ou un service.
pub const fn exiger_personne(nature: NatureActeur) -> Result<(), ErreurDomaine> {
    match nature {
        NatureActeur::Personne => Ok(()),
        NatureActeur::Agent | NatureActeur::Service => Err(ErreurDomaine::ActeurNonHumain),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // @security — seule une personne passe ; agent et service sont refusés (SEC-002).
    #[test]
    fn seule_une_personne_agit() {
        assert_eq!(exiger_personne(NatureActeur::Personne), Ok(()));
        assert_eq!(
            exiger_personne(NatureActeur::Agent),
            Err(ErreurDomaine::ActeurNonHumain)
        );
        assert_eq!(
            exiger_personne(NatureActeur::Service),
            Err(ErreurDomaine::ActeurNonHumain)
        );
    }
}
