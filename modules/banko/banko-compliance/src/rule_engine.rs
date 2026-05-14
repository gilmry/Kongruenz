//! Moteur d'évaluation des policies.
//!
//! Volontairement simple : pas de Rego/OPA, pas de DSL exotique. Si la
//! complexité dépasse un jour un dispatcher `match`, ADR séparé (mottainai).

use crate::policy::{
    ActionKind, ApprovalScope, Decision, DecisionSpec, EvaluationContext, Policy, PolicyId,
    RuleKind,
};
use rust_decimal::Decimal;
use std::collections::HashMap;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("policy inconnue : {0:?}")]
    UnknownPolicy(PolicyId),

    #[error("paramètre manquant ou invalide dans la policy {policy:?} : {key}")]
    InvalidParameter { policy: PolicyId, key: String },

    #[error("fait manquant dans le contexte d'évaluation : {0}")]
    MissingFact(String),

    #[error("juridiction du contexte ({ctx:?}) ne correspond pas à celle de la policy ({policy:?})")]
    JurisdictionMismatch {
        ctx: crate::policy::Jurisdiction,
        policy: crate::policy::Jurisdiction,
    },
}

/// Moteur de règles : map de policies par id, dispatch par `RuleKind`.
pub struct RuleEngine {
    policies: HashMap<PolicyId, Policy>,
}

impl Default for RuleEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl RuleEngine {
    #[must_use]
    pub fn new() -> Self {
        Self {
            policies: HashMap::new(),
        }
    }

    pub fn register(&mut self, policy: Policy) {
        self.policies.insert(policy.id.clone(), policy);
    }

    /// Évalue une policy contre un contexte.
    pub fn evaluate(
        &self,
        policy_id: &PolicyId,
        ctx: &EvaluationContext,
    ) -> Result<Decision, EngineError> {
        let policy = self
            .policies
            .get(policy_id)
            .ok_or_else(|| EngineError::UnknownPolicy(policy_id.clone()))?;

        if ctx.jurisdiction != policy.jurisdiction
            && policy.jurisdiction != crate::policy::Jurisdiction::SHARED
        {
            return Err(EngineError::JurisdictionMismatch {
                ctx: ctx.jurisdiction,
                policy: policy.jurisdiction,
            });
        }

        match policy.rule_kind {
            RuleKind::PrudentialRatio => self.eval_prudential(policy, ctx),
            RuleKind::AmlThreshold => self.eval_aml(policy, ctx),
            RuleKind::WorkflowApproval => self.eval_workflow(policy, ctx),
            RuleKind::KycLevel => self.eval_kyc(policy, ctx),
            RuleKind::CreditProvisionClass => self.eval_credit_provision(policy, ctx),
            RuleKind::ProductConstraint => self.eval_product(policy, ctx),
        }
    }

    fn eval_prudential(
        &self,
        policy: &Policy,
        ctx: &EvaluationContext,
    ) -> Result<Decision, EngineError> {
        let block = decimal_param(policy, "block_threshold")?;
        let alert = decimal_param(policy, "alert_threshold")?;
        let ratio = ctx
            .fact_decimal("ratio")
            .ok_or_else(|| EngineError::MissingFact("ratio".into()))?;

        if ratio < block {
            Ok(decision_from_spec(
                policy.decisions.get("below_block"),
                "Ratio sous le seuil bloquant",
            ))
        } else if ratio < alert {
            Ok(decision_from_spec(
                policy.decisions.get("below_alert"),
                "Ratio sous le seuil d'alerte",
            ))
        } else {
            Ok(Decision::Allow)
        }
    }

    fn eval_aml(
        &self,
        policy: &Policy,
        ctx: &EvaluationContext,
    ) -> Result<Decision, EngineError> {
        let threshold = decimal_param(policy, "threshold")?;
        let amount = ctx
            .fact_decimal("amount")
            .ok_or_else(|| EngineError::MissingFact("amount".into()))?;

        if amount >= threshold {
            Ok(decision_from_spec(
                policy.decisions.get("above_threshold"),
                "Montant au-dessus du seuil AML",
            ))
        } else {
            Ok(Decision::Allow)
        }
    }

    fn eval_workflow(
        &self,
        policy: &Policy,
        _ctx: &EvaluationContext,
    ) -> Result<Decision, EngineError> {
        let required_approvals = u8_param(policy, "required_approvals")?;
        let timeout_hours = u32_param(policy, "timeout_hours")?;
        let anti_self_approval = bool_param(policy, "anti_self_approval").unwrap_or(true);
        let allowed_roles = string_list_param(policy, "allowed_checker_roles");

        Ok(Decision::RequireApproval(ApprovalScope {
            required_approvals,
            allowed_checker_roles: allowed_roles,
            anti_self_approval,
            timeout_hours,
        }))
    }

    fn eval_kyc(
        &self,
        _policy: &Policy,
        _ctx: &EvaluationContext,
    ) -> Result<Decision, EngineError> {
        // À étoffer : vérifier ctx.fact("customer_kyc_level") vs policy.required_level.
        Ok(Decision::Allow)
    }

    fn eval_credit_provision(
        &self,
        _policy: &Policy,
        _ctx: &EvaluationContext,
    ) -> Result<Decision, EngineError> {
        // À étoffer : retourner la classe (0..4) selon âge des impayés.
        Ok(Decision::Allow)
    }

    fn eval_product(
        &self,
        _policy: &Policy,
        _ctx: &EvaluationContext,
    ) -> Result<Decision, EngineError> {
        // À étoffer : valider durée DAT, montant minimum, etc.
        Ok(Decision::Allow)
    }
}

fn decimal_param(policy: &Policy, key: &str) -> Result<Decimal, EngineError> {
    policy
        .parameters
        .get(key)
        .and_then(|v| match v {
            serde_yaml::Value::Number(n) => n.as_f64().and_then(Decimal::from_f64_retain),
            serde_yaml::Value::String(s) => s.parse::<Decimal>().ok(),
            _ => None,
        })
        .ok_or_else(|| EngineError::InvalidParameter {
            policy: policy.id.clone(),
            key: key.into(),
        })
}

fn u8_param(policy: &Policy, key: &str) -> Result<u8, EngineError> {
    policy
        .parameters
        .get(key)
        .and_then(|v| v.as_u64())
        .and_then(|n| u8::try_from(n).ok())
        .ok_or_else(|| EngineError::InvalidParameter {
            policy: policy.id.clone(),
            key: key.into(),
        })
}

fn u32_param(policy: &Policy, key: &str) -> Result<u32, EngineError> {
    policy
        .parameters
        .get(key)
        .and_then(|v| v.as_u64())
        .and_then(|n| u32::try_from(n).ok())
        .ok_or_else(|| EngineError::InvalidParameter {
            policy: policy.id.clone(),
            key: key.into(),
        })
}

fn bool_param(policy: &Policy, key: &str) -> Option<bool> {
    policy.parameters.get(key).and_then(|v| v.as_bool())
}

fn string_list_param(policy: &Policy, key: &str) -> Vec<String> {
    policy
        .parameters
        .get(key)
        .and_then(|v| v.as_sequence())
        .map(|seq| {
            seq.iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

fn decision_from_spec(spec: Option<&DecisionSpec>, default_msg: &str) -> Decision {
    match spec {
        Some(s) => match s.action {
            ActionKind::Allow => Decision::Allow,
            ActionKind::Warn => Decision::Warn(default_msg.to_string()),
            ActionKind::Block => Decision::Block(default_msg.to_string()),
            ActionKind::RequireApproval => Decision::RequireApproval(ApprovalScope {
                required_approvals: 2,
                allowed_checker_roles: vec![],
                anti_self_approval: true,
                timeout_hours: 24,
            }),
        },
        None => Decision::Allow,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::policy::{Jurisdiction, RuleKind};
    use chrono::{TimeZone, Utc};

    fn parse_solvency_policy() -> Policy {
        let yaml = r#"
id: bct-2018-06-solvency
version: "2018-06"
jurisdiction: TN
regulator: BCT
reference: "Circulaire BCT 2018-06 — Ratio de solvabilité Tier 1"
effective_from: 2018-06-01T00:00:00Z
rule_kind: prudential_ratio
parameters:
  ratio_kind: solvency
  tier1_min: 0.07
  alert_threshold: 0.08
  block_threshold: 0.10
decisions:
  below_block:
    action: block
    severity: critical
    notify: [risk_committee, bct_reporting]
  below_alert:
    action: warn
    severity: high
    notify: [risk_committee]
  ok:
    action: allow
"#;
        serde_yaml::from_str(yaml).expect("parse YAML policy")
    }

    #[test]
    fn parses_solvency_policy_yaml() {
        let p = parse_solvency_policy();
        assert_eq!(p.id.0, "bct-2018-06-solvency");
        assert_eq!(p.jurisdiction, Jurisdiction::TN);
        assert_eq!(p.rule_kind, RuleKind::PrudentialRatio);
        assert_eq!(
            p.effective_from,
            Utc.with_ymd_and_hms(2018, 6, 1, 0, 0, 0).unwrap()
        );
    }

    #[test]
    fn evaluates_solvency_below_block_threshold() {
        let mut engine = RuleEngine::new();
        engine.register(parse_solvency_policy());

        let mut ctx = EvaluationContext::new(Jurisdiction::TN);
        ctx.fact("ratio", "0.06");

        let decision = engine
            .evaluate(&PolicyId::new("bct-2018-06-solvency"), &ctx)
            .unwrap();
        assert!(matches!(decision, Decision::Block(_)));
    }

    #[test]
    fn evaluates_solvency_between_alert_and_block() {
        let mut engine = RuleEngine::new();
        engine.register(parse_solvency_policy());

        let mut ctx = EvaluationContext::new(Jurisdiction::TN);
        ctx.fact("ratio", "0.09");

        let decision = engine
            .evaluate(&PolicyId::new("bct-2018-06-solvency"), &ctx)
            .unwrap();
        assert!(matches!(decision, Decision::Warn(_)));
    }

    #[test]
    fn evaluates_solvency_above_threshold_allows() {
        let mut engine = RuleEngine::new();
        engine.register(parse_solvency_policy());

        let mut ctx = EvaluationContext::new(Jurisdiction::TN);
        ctx.fact("ratio", "0.15");

        let decision = engine
            .evaluate(&PolicyId::new("bct-2018-06-solvency"), &ctx)
            .unwrap();
        assert_eq!(decision, Decision::Allow);
    }

    #[test]
    fn refuses_wrong_jurisdiction() {
        let mut engine = RuleEngine::new();
        engine.register(parse_solvency_policy());

        let mut ctx = EvaluationContext::new(Jurisdiction::BE);
        ctx.fact("ratio", "0.05");

        let result = engine.evaluate(&PolicyId::new("bct-2018-06-solvency"), &ctx);
        assert!(matches!(result, Err(EngineError::JurisdictionMismatch { .. })));
    }
}
