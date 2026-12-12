//! # associe-application
//!
//! Cas d'usage du rôle d'associé (épopée 2) : proposer, consentir, objecter, signaler un conflit,
//! décider l'escalade. Ils ne connaissent que des ports : habilitations et signataire du noyau,
//! journal d'audit ([`ports::JournalAudit`], en attendant le magasin du noyau, attente-associe
//! B-2).
//!
//! L'état d'un agrégat est le repli de ses faits audités ([`repli`]) ; les décisions sont celles
//! du domaine (`associe-domain`). La vue ([`lecture`]) est un abonné qui vérifie chaque fait avant
//! de l'appliquer ; elle n'a aucun accès aux commandes.

pub mod commande;
pub mod lecture;
pub mod memoire;
pub mod ports;
pub mod repli;
pub mod service;

pub use commande::{CommandeRecue, Emetteur};
pub use lecture::{Lecture, Projection};
pub use ports::{AbonneFaits, Accuse, ErreurJournal, JournalAudit};
pub use service::{ErreurCommande, Politique, ServiceAssocie};

/// Nom du module, repris du domaine.
pub const MODULE: &str = associe_domain::MODULE;
