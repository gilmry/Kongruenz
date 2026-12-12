//! # associe-application
//!
//! Cas d'usage du rôle d'associé (épopée 2) : proposer, consentir, objecter, signaler un
//! conflit, décider l'escalade. Ils passent par les bus du noyau (commandes, requêtes,
//! événements : Explicit Architecture) et ne connaissent que des ports.
//!
//! Squelette de la story 0.3.

/// Nom du module, repris du domaine.
pub const MODULE: &str = associe_domain::MODULE;
