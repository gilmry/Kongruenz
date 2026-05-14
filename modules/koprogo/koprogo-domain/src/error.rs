//! Erreurs métier du domaine Koprogo.
//!
//! Toutes les variantes décrivent des **violations d'invariants métier**
//! (droit belge de la copropriété). Aucune erreur d'infrastructure ici :
//! celles-ci appartiennent à `kongruenz_kernel::KernelError`.

use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum KoprogoDomainError {
    // --- Bâtiment / Tantièmes (Art. 3.84 et suivants CC belge) ---
    #[error("tantième hors borne : {value} (attendu : 1..=10000)")]
    TantiemesOutOfRange { value: u32 },

    #[error("la somme des tantièmes doit être 100,00 % (10000), obtenu : {actual_in_basis_points}")]
    TantiemesMustSumTo100Percent { actual_in_basis_points: u32 },

    #[error("un immeuble doit comporter au moins un lot")]
    BuildingMustHaveAtLeastOneUnit,

    // --- Résolution / Vote (Art. 3.87, 3.88 CC belge) ---
    #[error("le titre d'une résolution ne peut pas être vide")]
    ResolutionTitleEmpty,

    // --- Assemblée générale (Art. 3.87 §5 CC belge) ---
    #[error(
        "quorum non atteint : {present_basis_points} tantièmes représentés, \
         requis > 5000 (Art. 3.87 §5 CC)"
    )]
    QuorumNotReached { present_basis_points: u32 },

    #[error("une AG doit avoir au moins un ordre du jour")]
    MeetingMustHaveAgenda,

    // --- Procurations (Art. 3.87 §7 CC belge) ---
    #[error("un copropriétaire ne peut détenir plus de 3 procurations (Art. 3.87 §7 CC)")]
    TooManyProxies,

    #[error("auto-procuration interdite : un copropriétaire ne peut être son propre mandataire")]
    SelfProxy,
}
