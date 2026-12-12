//! # associe-domain
//!
//! Domaine du rôle d'associé (épopée 2) : les agrégats `Proposition` et `Conflit`, reconstruits
//! par repli de leurs faits, et leurs fonctions de décision (architecture § 3, ADR-011).
//!
//! Squelette de la story 0.3 : le crate existe pour que le gate `verify` (V2) tienne sa pureté
//! dès le premier jour. Il ne dépend que de `kongruenz-kernel` ; `thiserror` et `serde` sont
//! permis, aucun adaptateur ne l'est.

/// Nom du module tel que le binaire de la tranche l'annonce au démarrage.
pub const MODULE: &str = "associe";
