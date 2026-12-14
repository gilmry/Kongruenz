//! # deploiement-application
//!
//! Cas d'usage du déploiement consenti (ADR-019, story L.2) : demander, autoriser, constater
//! l'application ou l'échec. Ils ne connaissent que des ports du noyau : habilitations et
//! révocations (ADR-012), signataire et magasin d'audit (ADR-011), horloge.
//!
//! L'état d'une demande est le repli de ses faits audités ([`repli`]) ; les décisions sont celles
//! du domaine (`deploiement-domain`) ; les portées exigées sont dans [`portees`]. Aucun
//! adaptateur ici : HTTP, PostgreSQL et le lien au binaire de la tranche viennent avec la story
//! L.3 (règle V5 du gate `verify`, décision du PO).

pub mod commande;
pub mod portees;
pub mod repli;
pub mod service;

pub use commande::{CommandeRecue, Emetteur};
pub use service::{ErreurCommande, Politique, ServiceDeploiement, flux};

/// Nom du module, repris du domaine.
pub const MODULE: &str = deploiement_domain::MODULE;
