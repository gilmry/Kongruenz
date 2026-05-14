//! Modèle de données d'une policy YAML.

use chrono::{DateTime, Utc};
use kongruenz_kernel::i18n::Language;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Identifiant logique d'une policy (`bct-2018-06-solvency`,
/// `aml-cash-threshold-tn`, etc.).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PolicyId(pub String);

impl PolicyId {
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
}

/// Juridiction d'application d'une policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Jurisdiction {
    /// Tunisie (BCT).
    TN,
    /// Belgique (BNB, FSMA).
    BE,
    /// Union européenne (BCE, EBA).
    EU,
    /// Standard transverse (Bâle III base, GAFI).
    SHARED,
}

/// Catégorie de règle — détermine le dispatcher du `RuleEngine`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleKind {
    /// Ratio prudentiel (solvency, Tier 1, LCR, NSFR, leverage).
    PrudentialRatio,
    /// Seuil AML/CFT (cash, transfer, structuring, travel rule).
    AmlThreshold,
    /// Niveau KYC requis.
    KycLevel,
    /// Workflow d'approbation (Maker-Checker, n-eyes).
    WorkflowApproval,
    /// Classe de provision crédit.
    CreditProvisionClass,
    /// Durée DAT / produits dérivés.
    ProductConstraint,
}

/// Policy complète parsée depuis YAML.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Policy {
    pub id: PolicyId,
    /// Version de la policy (`2018-06`, `v1`, `2025-17`, etc.).
    pub version: String,
    pub jurisdiction: Jurisdiction,
    /// Régulateur émetteur (`BCT`, `BNB`, `FSMA`, `ECB`, `FATF`, `BCBS`).
    pub regulator: String,
    /// Référence textuelle (titre de la circulaire ou article).
    pub reference: String,
    pub effective_from: DateTime<Utc>,
    #[serde(default)]
    pub effective_until: Option<DateTime<Utc>>,
    pub rule_kind: RuleKind,
    /// Paramètres typés selon `rule_kind` (clés libres en YAML, parse-time
    /// validation faite par le dispatcher).
    #[serde(default)]
    pub parameters: HashMap<String, serde_yaml::Value>,
    /// Mapping `condition_name → decision` (ex. `below_block → Block(...)`).
    #[serde(default)]
    pub decisions: HashMap<String, DecisionSpec>,
    /// Message i18n associé à la décision (optionnel).
    #[serde(default)]
    pub messages: HashMap<Language, HashMap<String, String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecisionSpec {
    pub action: ActionKind,
    #[serde(default)]
    pub severity: Option<Severity>,
    #[serde(default)]
    pub notify: Vec<String>,
    #[serde(default)]
    pub message_key: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionKind {
    Allow,
    Warn,
    Block,
    RequireApproval,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}

/// Contexte d'évaluation transmis au `RuleEngine` par le use case.
#[derive(Debug, Clone)]
pub struct EvaluationContext {
    pub jurisdiction: Jurisdiction,
    pub actor_id: Option<String>,
    pub actor_roles: Vec<String>,
    /// Faits métier sérialisés (libres) : `tier1_capital`, `rwa`, `amount`,
    /// `account_balance`, `kyc_level`, etc.
    pub facts: HashMap<String, serde_json::Value>,
}

impl EvaluationContext {
    #[must_use]
    pub fn new(jurisdiction: Jurisdiction) -> Self {
        Self {
            jurisdiction,
            actor_id: None,
            actor_roles: Vec::new(),
            facts: HashMap::new(),
        }
    }

    #[must_use]
    pub fn with_actor(
        mut self,
        actor_id: impl Into<String>,
        roles: impl IntoIterator<Item = String>,
    ) -> Self {
        self.actor_id = Some(actor_id.into());
        self.actor_roles = roles.into_iter().collect();
        self
    }

    pub fn fact(&mut self, key: impl Into<String>, value: impl serde::Serialize) {
        if let Ok(v) = serde_json::to_value(value) {
            self.facts.insert(key.into(), v);
        }
    }

    pub fn fact_decimal(&self, key: &str) -> Option<Decimal> {
        self.facts.get(key).and_then(|v| {
            v.as_str()
                .and_then(|s| s.parse::<Decimal>().ok())
                .or_else(|| v.as_f64().and_then(|f| Decimal::from_f64_retain(f)))
        })
    }
}

/// Décision retournée par le rule engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Allow,
    Warn(String),
    Block(String),
    RequireApproval(ApprovalScope),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalScope {
    pub required_approvals: u8,
    pub allowed_checker_roles: Vec<String>,
    pub anti_self_approval: bool,
    pub timeout_hours: u32,
}
