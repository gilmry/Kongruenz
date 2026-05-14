//! # banko-compliance
//!
//! **Bounded context dédié** aux règles évolutives du domaine banking :
//! ratios prudentiels (Bâle III), plafonds AML/CFT, classes de provisions
//! crédit, niveaux KYC, workflows d'approbation Maker-Checker, etc.
//!
//! ## Pourquoi ce crate
//!
//! Ce que la BCT (banque centrale tunisienne) peut modifier par circulaire ne
//! doit **pas** vivre dans `banko-domain` (anti-pattern observé dans BANKO :
//! `invariants.rs` avec `pub const SOLVENCY_MIN: Decimal = 0.10;`). Si demain
//! la BCT publie 2027-01 et change Tier 1 à 8 %, il faut :
//!
//! - **Mauvais** : patcher Rust + redeploy + perdre la trace.
//! - **Bon** : éditer `policies/tunisia/bct-2027-01-solvency.yaml`, marquer
//!   `effective_from: 2027-01-15`, merger la PR, déployer la config.
//!
//! Voir `references/hybrid-domain-driven.md` du skill `methode-maury` pour
//! la doctrine complète.
//!
//! ## Architecture
//!
//! - [`rule_engine`] — moteur d'évaluation des policies.
//! - [`policy`] — structures de données pour parser une policy YAML.
//! - [`workflows`] — Maker-Checker, RBAC par rôle, n-eyes.
//!
//! Évalué **dans `banko-application`** avant chaque invocation domain :
//! ```ignore
//! match compliance.evaluate(&policy_id, &ctx) {
//!     Decision::Allow => domain.execute(...),
//!     Decision::Block(reason) => publish(PaymentRejectedByCompliance { ... }),
//!     Decision::RequireApproval(scope) => publish(PaymentRequestedByMaker { ... }),
//!     Decision::Warn(msg) => { log::warn!(msg); domain.execute(...) }
//! }
//! ```

pub mod policy;
pub mod rule_engine;
pub mod workflows;

pub use policy::{Decision, EvaluationContext, Policy, PolicyId, RuleKind};
pub use rule_engine::{EngineError, RuleEngine};
