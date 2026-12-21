//! OS d'entité, adaptateur primaire (ADR-022, architecture § 1) : l'entrée par la route des
//! commandes existante (`POST /v1/commandes`, ADR-013) viendra ici. Seul crate de l'entité, avec
//! le domaine et les cas d'usage, que le binaire de la tranche peut lier (règle V5, A-3).
//!
//! Story E0.1 : squelette vide, aucune route montée. Aucun nom de type ni de flux n'est figé avant
//! le contrat 0.5.0 (story E0.2, A-2).
