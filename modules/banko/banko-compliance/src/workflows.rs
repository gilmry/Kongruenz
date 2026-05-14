//! Workflows Maker-Checker — modélisés comme **events** côté domain.
//!
//! Ce module ne fait que définir les types (DTO, scopes) et la résolution RBAC.
//! Les events `*RequestedByMaker` / `*ApprovedByChecker` / `*RejectedByChecker`
//! / `*ExecutedFinal` vivent dans `banko-domain::events`.

use crate::policy::ApprovalScope;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Erreur de violation de workflow (à transformer en event
/// `*RejectedByCompliance` côté domain).
#[derive(Debug, Error, Serialize, Deserialize, PartialEq, Eq)]
pub enum WorkflowViolation {
    #[error("self-approval interdite : maker_id == checker_id")]
    SelfApproval,

    #[error("rôle checker non autorisé : '{role}' (rôles autorisés : {allowed:?})")]
    CheckerRoleNotAllowed {
        role: String,
        allowed: Vec<String>,
    },

    #[error("double vote interdit : ce checker a déjà voté sur la requête")]
    DoubleVote,

    #[error("requête expirée : timeout {timeout_hours}h dépassé")]
    Expired { timeout_hours: u32 },

    #[error("approbations insuffisantes : {got}/{required}")]
    InsufficientApprovals { got: u8, required: u8 },
}

/// Vérifie qu'un checker satisfait les conditions du scope.
pub fn check_approval(
    scope: &ApprovalScope,
    maker_id: &str,
    checker_id: &str,
    checker_roles: &[String],
    previous_checker_ids: &[String],
) -> Result<(), WorkflowViolation> {
    if scope.anti_self_approval && maker_id == checker_id {
        return Err(WorkflowViolation::SelfApproval);
    }

    if !scope.allowed_checker_roles.is_empty() {
        let has_allowed_role = checker_roles
            .iter()
            .any(|r| scope.allowed_checker_roles.contains(r));
        if !has_allowed_role {
            return Err(WorkflowViolation::CheckerRoleNotAllowed {
                role: checker_roles.first().cloned().unwrap_or_default(),
                allowed: scope.allowed_checker_roles.clone(),
            });
        }
    }

    if previous_checker_ids.iter().any(|c| c == checker_id) {
        return Err(WorkflowViolation::DoubleVote);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scope_four_eyes() -> ApprovalScope {
        ApprovalScope {
            required_approvals: 2,
            allowed_checker_roles: vec!["supervisor".into(), "treasury_manager".into()],
            anti_self_approval: true,
            timeout_hours: 24,
        }
    }

    #[test]
    fn allowed_checker_passes() {
        let scope = scope_four_eyes();
        let result = check_approval(
            &scope,
            "maker-1",
            "checker-1",
            &["supervisor".into()],
            &[],
        );
        assert!(result.is_ok());
    }

    #[test]
    fn self_approval_is_rejected() {
        let scope = scope_four_eyes();
        let result = check_approval(
            &scope,
            "alice",
            "alice",
            &["supervisor".into()],
            &[],
        );
        assert!(matches!(result, Err(WorkflowViolation::SelfApproval)));
    }

    #[test]
    fn unauthorized_role_is_rejected() {
        let scope = scope_four_eyes();
        let result = check_approval(
            &scope,
            "maker-1",
            "checker-1",
            &["agent_commercial".into()],
            &[],
        );
        assert!(matches!(
            result,
            Err(WorkflowViolation::CheckerRoleNotAllowed { .. })
        ));
    }

    #[test]
    fn double_vote_is_rejected() {
        let scope = scope_four_eyes();
        let result = check_approval(
            &scope,
            "maker-1",
            "checker-1",
            &["supervisor".into()],
            &["checker-1".into()],
        );
        assert!(matches!(result, Err(WorkflowViolation::DoubleVote)));
    }
}
