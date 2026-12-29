//! # entite-domain
//!
//! Domaine de l'OS d'entité (ADR-022, architecture `docs/conception/os-entite/03-architecture.md`
//! § 2) : l'agrégat [`Entite`], reconstruit par repli de ses faits, et ses fonctions de décision.
//! La structure seule : aucune règle de droit (ni minimum, ni quorum, ni majorité) n'est ici.
//!
//! Le domaine est pur : `kongruenz-kernel` et `thiserror` seulement (gate `verify`, V2), aucun
//! texte libre.

use kongruenz_kernel::event_store::Version;
use thiserror::Error;

pub mod constitution;
pub mod decision;
pub mod entite;
pub mod regles;

pub use constitution::{
    AdministrateurInitial, Constitution, EntiteId, Forme, MandatId, OrganeId, Pays, QualiteId,
    TypeForme, TypeOrgane,
};
pub use decision::{
    Constat, DecisionId, DecisionOrgane, EtatDecision, Objet, Proposition, ResultatDecision, Titre,
    ValeurVoix, Voix,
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
    /// R-21 : une seconde voix, différente, sous le même titre.
    #[error("voix déjà exprimée sous ce titre")]
    VoixDejaExprimee,
    /// R-17, R-18 : la personne tient déjà cette qualité, ou un mandat dans cet organe.
    #[error("titre déjà ouvert pour cette personne")]
    TitreDejaOuvert,
    /// R-19 : un mandat demandé dans un organe qui n'en porte pas.
    #[error("organe sans mandat")]
    OrganeInadmis,
    /// R-20 : une voix ou un second constat sur une décision close.
    #[error("décision close")]
    ObjetClos,
    /// Rouge de E3.2 : signature sans règle. Retiré au vert.
    #[error("pas encore écrit")]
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
    /// Rouge de E3.2 : le fait d'un constat ne se replie pas encore. Retiré au vert.
    #[error("pas encore écrit")]
    PasEncoreEcrit,
}

/// Résultat d'une décision : un nouveau fait, ou aucun effet (l'acte est déjà tenu par le fait de
/// version `version`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision<F> {
    Fait(F),
    SansEffet { version: Version },
}
