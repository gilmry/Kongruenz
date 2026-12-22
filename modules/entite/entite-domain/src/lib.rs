//! # entite-domain
//!
//! Domaine de l'OS d'entité (ADR-022, architecture `docs/conception/os-entite/03-architecture.md`
//! § 2) : l'agrégat [`Entite`], reconstruit par repli de ses faits, et ses fonctions de décision.
//! La structure seule : aucune règle de droit (ni minimum, ni quorum, ni majorité) n'est ici.
//!
//! Le domaine est pur : `kongruenz-kernel` et `thiserror` seulement (gate `verify`, V2), aucun
//! texte libre.
//!
//! Story E1.1, rouge : types et signatures posés, aucune règle. Toute décision et tout repli
//! échouent par `PasEncoreEcrit`, qui disparaît au vert.

use kongruenz_kernel::event_store::Version;
use thiserror::Error;

pub mod constitution;
pub mod entite;
pub mod regles;

pub use constitution::{
    AdministrateurInitial, Constitution, EntiteId, Forme, MandatId, OrganeId, Pays, QualiteId,
    TypeForme, TypeOrgane,
};
pub use entite::{Entite, FaitEntite, Mandat, Organe, QualiteDeMembre, SituationEntite};
pub use regles::Acte;

/// Nom du module.
pub const MODULE: &str = "entite";

/// Refus d'une décision du domaine. Ne porte jamais la charge reçue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Error)]
pub enum ErreurDomaine {
    /// L'acte n'est pas admis de cette nature d'acteur (I-1, SEC-014).
    #[error("acte non admis de cette nature d'acteur")]
    NatureNonAdmise,
    /// R-8.
    #[error("entité inconnue")]
    ObjetInconnu,
    /// R-6.
    #[error("entité déjà proposée sous cet identifiant")]
    ObjetExistant,
    /// R-9 : l'acteur n'est pas un fondateur cité.
    #[error("acteur sans titre pour cet acte")]
    SansTitre,
    /// R-7 : la charge est bien formée, la structure proposée se contredit.
    #[error("constitution incohérente")]
    ConstitutionIncoherente,
    /// Rouge de E1.1 : aucune règle n'est écrite. À retirer au vert.
    #[error("règle pas encore écrite")]
    PasEncoreEcrit,
}

/// Suite de faits qui ne se replie pas : la chaîne lue n'est pas celle d'une entité valide.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Error)]
pub enum ErreurRepli {
    #[error("le premier fait d'une entité doit la proposer")]
    PremierFaitAttendu,
    #[error("une entité ne se propose qu'une fois")]
    SecondeProposition,
    /// I-2 : un fait porte un autre identifiant d'entité que celui de son flux.
    #[error("fait d'une autre entité")]
    AutreEntite,
    #[error("transition hors de la table des actes")]
    TransitionInvalide,
    /// Rouge de E1.1 : aucun repli n'est écrit. À retirer au vert.
    #[error("repli pas encore écrit")]
    PasEncoreEcrit,
}

/// Résultat d'une décision : un nouveau fait, ou aucun effet (l'acte est déjà tenu par le fait de
/// version `version`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision<F> {
    Fait(F),
    SansEffet { version: Version },
}
