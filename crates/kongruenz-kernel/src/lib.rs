//! # kongruenz-kernel
//!
//! Shared Kernel de l'écosystème Kongruenz.
//!
//! Ce crate fournit les **abstractions minimales** partagées par tous les
//! OS de l'écosystème (l'associé d'abord). Il est volontairement **frugal** : tout ce qu'il contient
//! devient un point de couplage entre modules ; chaque ajout doit être
//! justifié par un ADR.
//!
//! ## Modules
//!
//! - [`ids`] — identifiants typés (`TenantId`, `AggregateId<T>`, `EventId`).
//! - [`time`] — horloge injectable (`Clock`, `SystemClock`, `FixedClock`).
//! - [`money`] — value object `Money` (montant + devise).
//! - [`email`] — value object `EmailAddress` validé.
//! - [`page`] — pagination transverse (`Page<T>`, `PageRequest`).
//! - [`i18n`] — `Language` + `TranslationKey` (transverse multilingue).
//! - [`result`] — types d'erreur du kernel.
//! - [`faits`] — faits audités, magasin d'audit, abonnés lecteurs vérifiants (FR-002, `DoD` 2).
//! - [`publication`] — ajout à l'audit et publication sérialisés par flux (B-8) : les faits d'un flux partent dans l'ordre.
//! - [`habilitation`] — habilitations relues par `jti`, plafond le plus strict (ADR-012).
//! - [`revocation`] — port `Revocations` alimenté par la déconnexion back-channel (ADR-012, story 1.10).
//! - [`audit`] — audit chaîné signé (ADR-011) : `EntreeAudit`, port `Signataire`, `Trousseau`.
//! - [`cles`] — registre des clés publiques en ajout seul et ancre de zone 3 : la vérification ne dépend pas du signataire en ligne.
//! - [`command_bus`] — CQRS write : `Command`, `CommandHandler`, `CommandBus`.
//! - [`query_bus`] — CQRS read : `Query`, `QueryHandler`, `QueryBus`.
//! - [`enveloppe`] — enveloppe complétée d'un message (FR-001) : acteur, rôle, jeton (`jti` seul), trace, cause.
//! - [`event_bus`] — `DomainEvent`, `EventEnvelope`, `EventBus`, `EventSubscriber`.
//! - [`event_store`] — Event Sourcing (opt-in) : `EventStore`, `StreamId`, `Version`, chaînage cryptographique `Hash32`, port `EventSigner`.
//! - [`idempotence`] — ce qui est gardé d'un message traité, et la comparaison qui décide d'un doublon (SEC-011).
//! - [`vocabulaire`] — table type → vocabulaire (ADCON/OPCON), trait `Charge` des charges fermées (FR-005).
//! - [`repository`] — trait `Repository<A, Id>` générique.
//!
//! ## Règle d'or
//!
//! Les dépendances pointent **toujours vers le centre**. Aucun bounded context
//! ne dépend d'un autre directement ; ils communiquent par `DomainEvent`s
//! publiés sur l'`EventBus`.

#![cfg_attr(docsrs, feature(doc_cfg))]

pub mod audit;
pub mod cles;
pub mod command_bus;
pub mod email;
pub mod enveloppe;
pub mod event_bus;
pub mod event_store;
pub mod faits;
pub mod habilitation;
pub mod i18n;
pub mod idempotence;
pub mod ids;
pub mod money;
pub mod page;
pub mod publication;
pub mod query_bus;
pub mod repository;
pub mod result;
pub mod revocation;
pub mod time;
pub mod vocabulaire;

/// Re-exports pratiques.
pub mod prelude {
    pub use crate::command_bus::{Command, CommandBus, CommandHandler};
    pub use crate::email::EmailAddress;
    pub use crate::event_bus::{DomainEvent, EventBus, EventEnvelope, EventSubscriber};
    pub use crate::event_store::{
        ChainBreakReason, ChainVerification, EventChainMetadata, EventSigner, EventStore,
        ExpectedVersion, Hash32, StoredEvent, StreamId, Version,
    };
    pub use crate::i18n::{Language, TranslationKey};
    pub use crate::ids::{AggregateId, EventId, TenantId};
    pub use crate::money::{Currency, Money};
    pub use crate::page::{Page, PageRequest};
    pub use crate::query_bus::{Query, QueryBus, QueryHandler};
    pub use crate::repository::Repository;
    pub use crate::result::{KernelError, KernelResult};
    pub use crate::time::{Clock, OccurredAt, SystemClock};
}
