//! # entite-application
//!
//! Cas d'usage de l'OS d'entité (ADR-022, architecture § 3) : un traitement par commande, sur le
//! modèle de `deploiement-application`. Ils ne connaissent que des ports du noyau : habilitations
//! et révocations (ADR-012), signataire et magasin d'audit (ADR-011), horloge. Aucun autre OS
//! (gate `verify`, V7) ; la vue de l'entité vient avec la story E5.1.
//!
//! Story E1.1, rouge : signatures posées, aucune commande n'est traitée ([`service`]).

pub mod commande;
pub mod service;

pub use commande::{CommandeRecue, Emetteur};
pub use service::{ErreurCommande, Politique, ServiceEntite, flux};

/// Nom du module, repris du domaine.
pub const MODULE: &str = entite_domain::MODULE;
