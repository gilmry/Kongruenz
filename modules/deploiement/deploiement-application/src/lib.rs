//! # deploiement-application
//!
//! Cas d'usage du déploiement consenti (ADR-019, story L.2) : demander, autoriser, constater
//! l'application ou l'échec. Ils ne connaissent que des ports du noyau : habilitations et
//! révocations (ADR-012), signataire et magasin d'audit (ADR-011), horloge.
//!
//! L'état d'une demande est le repli de ses faits audités ([`repli`]) ; les décisions sont celles
//! du domaine (`deploiement-domain`) ; les portées exigées sont dans [`portees`] ; la vue des
//! demandes, repliée des faits audités et servie en lecture, est [`vue`] (story L.3b). Aucun
//! adaptateur ici : l'entrée par la route des commandes est `deploiement-http`, le magasin
//! d'audit PostgreSQL est celui du noyau, branché par le binaire de la tranche (story L.3, règle
//! V5 élargie par décision du PO du 2026-12-14).

pub mod commande;
pub mod portees;
pub mod repli;
pub mod service;
pub mod vue;

pub use commande::{CommandeRecue, Emetteur};
pub use service::{ErreurCommande, Politique, ServiceDeploiement, flux};
pub use vue::{
    AbonneDemandes, ErreurLectureDeploiement, LectureDeploiements, SourceTrousseau, VueDeploiements,
};

/// Nom du module, repris du domaine.
pub const MODULE: &str = deploiement_domain::MODULE;
