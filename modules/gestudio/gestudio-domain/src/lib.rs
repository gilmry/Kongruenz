//! # gestudio-domain
//!
//! Domaine de **Gestudio** — gestion d'école / ASBL belge. Cas-pilote :
//! l'école de pole dance d'Amandine.
//!
//! Bounded Context. Squelette — à étoffer.

/// Marker pour l'agrégat `Course`.
pub struct Course;

pub type CourseId = kongruenz_kernel::ids::AggregateId<Course>;
