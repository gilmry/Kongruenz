//! # koprogo-application
//!
//! Couche **Application** du module Koprogo (Ring 1 de l'Explicit Architecture).
//!
//! - `ports/` : traits (interfaces) que l'infrastructure implémente.
//! - `commands/` : Commands + `CommandHandlers` (CQRS write).
//! - `queries/` : Queries + `QueryHandlers` (CQRS read).
//! - `events.rs` : Application Events (résultats des use cases).
//!
//! Aucune dépendance sur un adapter concret.

pub mod commands;
pub mod ports;
pub mod queries;
