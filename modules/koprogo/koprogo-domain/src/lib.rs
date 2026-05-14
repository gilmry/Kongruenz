//! # koprogo-domain
//!
//! Domaine de **Koprogo** — gestion de copropriétés en droit belge
//! (Code civil Livre 3, art. 3.84 et suivants).
//!
//! Cette couche est l'**anneau le plus interne** de l'Explicit Architecture :
//! aucune dépendance sur l'infrastructure, aucun import HTTP/SQL/Tauri.
//!
//! ## Bounded Context
//!
//! Le contexte délimité Koprogo couvre :
//! - les **immeubles** (`Building`) et leurs **lots** (`Unit`) ;
//! - les **copropriétaires** (`Owner`) et le **syndic** ;
//! - les **assemblées générales** (`Meeting`), **votes** (`Vote`) et
//!   **résolutions** (`Resolution`) ;
//! - le **conseil de copropriété** ;
//! - la **comptabilité** (PCMN belge) — éventuellement déléguée à Banko.
//!
//! ## Invariants critiques (codés dans les constructeurs)
//!
//! - La somme des **tantièmes** d'un immeuble = 10000 (100,00 % en
//!   centièmes-mille-ièmes).
//! - Une assemblée générale requiert un **quorum** légal ; une décision
//!   exige une **majorité qualifiée** définie par le Code civil.
//! - Un copropriétaire ne peut détenir plus de **trois procurations**.
//!
//! Voir `docs/architecture.md` pour le détail.

pub mod building;
pub mod error;
pub mod events;
pub mod meeting;
pub mod resolution;
pub mod vote;

// Re-exports principaux
pub use building::*;
pub use error::*;
pub use events::*;
pub use meeting::*;
pub use resolution::*;
pub use vote::*;
