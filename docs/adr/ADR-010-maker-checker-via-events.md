# ADR-010 — Maker-Checker via events (pas de state machine mutable)

## Statut

Accepté.

## Date

2026-05-14.

## Contexte

L'audit BANKO révèle que le workflow Maker-Checker existe (`crates/domain/src/governance/workflow.rs`) avec :

- `ApprovalType::{TwoEyes, FourEyes, SixEyes}`.
- `ApprovalStatus::{Pending → InProgress → Approved | Rejected | Cancelled}`.
- Anti self-approval (`requested_by != approver_id`).
- Anti double-vote (« Approver has already submitted decision »).

**Problèmes** :

- C'est un **state machine mutable**, pas un agrégat event-sourced.
- Pas d'événements `*RequestedByMaker` / `*ApprovedByChecker` / `*RejectedByChecker` / `*ExecutedFinal`. Le workflow ne **rejoue pas** : on perd l'historique exact des décisions.
- Pas de RBAC checker codé (juste anti self-approval), donc on peut potentiellement laisser un agent commercial approuver un paiement de 1 M TND si on ne fait pas de RBAC à un autre niveau.
- Pas de port `ApprovalGateway`, donc le couplage `domain ↔ workflow` est dur à mocker en test.

Le pattern banking standard (et incontournable selon Grok) est **Maker-Checker event-sourced** : chaque décision est un event signé, conservé pour audit régulateur.

## Décision

Kongruenz/`banko` implémente Maker-Checker **via events** (cohérent avec ADR-008 ES intégral) :

### 1. Events Maker-Checker dans `banko-domain::events`

```rust
pub enum BankoEvent {
    PaymentRequestedByMaker {
        request_id: Uuid,
        maker_id: ActorId,
        maker_roles: Vec<String>,
        debit_account: AggregateId<Account>,
        credit_account: AggregateId<Account>,
        amount: Money,
        beneficiary_name: String,
        beneficiary_iban: Rib,
        policy_id: PolicyId,  // référence à la workflow policy compliance
        ts: OccurredAt,
    },
    PaymentApprovedByChecker {
        request_id: Uuid,
        checker_id: ActorId,
        checker_roles: Vec<String>,
        ts: OccurredAt,
    },
    PaymentRejectedByChecker {
        request_id: Uuid,
        checker_id: ActorId,
        reason: String,
        ts: OccurredAt,
    },
    PaymentExecutedFinal {
        request_id: Uuid,
        ts: OccurredAt,
    },
    PaymentRejectedByCompliance {
        request_id: Uuid,
        policy_id: PolicyId,
        reason: String,
        ts: OccurredAt,
    },
    PaymentTimedOut {
        request_id: Uuid,
        timeout_hours: u32,
        ts: OccurredAt,
    },
}
```

### 2. RBAC checker dans `banko-compliance` (policies)

Politique workflow-approval explicite quels rôles peuvent être maker vs checker :

```yaml
# banko-compliance/policies/tunisia/workflow-payment-large.yaml
id: workflow-payment-large-tn
rule_kind: workflow_approval
parameters:
  trigger:
    on_event: PaymentRequestedByMaker
    when:
      amount_min_tnd: 100000
  required_approvals: 2
  allowed_maker_roles: [agent_commercial, treasury_officer]
  allowed_checker_roles: [supervisor, treasury_manager]
  anti_self_approval: true
  anti_double_vote: true
  timeout_hours: 24
```

### 3. Workflow

```
Maker action (HTTP) →
    Application::request_payment_use_case(...)
        →  RuleEngine.evaluate(workflow-payment-large-tn, ctx)
        →  Decision::RequireApproval(scope)
        →  publish(PaymentRequestedByMaker {...})
        →  EventStore append (signed, hash-chained)

Checker action (HTTP) →
    Application::approve_payment_use_case(...)
        →  workflows::check_approval(scope, maker, checker, prev_checkers)
        →  Si OK :
              publish(PaymentApprovedByChecker {...})
              Si required_approvals atteint :
                  Application::execute_payment(...)
                      →  domain.transfer(...)  ← hard invariants
                      →  publish(PaymentExecutedFinal {...})
        →  Si KO : publish(PaymentRejectedByChecker {reason})

Compliance refusal →
    publish(PaymentRejectedByCompliance {policy_id, reason})

Timeout (background) →
    Job nightly trouve les requests > timeout_hours
        →  publish(PaymentTimedOut {timeout_hours})
```

### 4. Reconstruction d'état (agrégat `PaymentRequest`)

State = `fold(events)` :

```rust
pub struct PaymentRequest {
    pub id: Uuid,
    pub status: PaymentRequestStatus,
    pub maker_id: ActorId,
    pub approvals: Vec<(ActorId, OccurredAt)>,
    pub rejections: Vec<(ActorId, String, OccurredAt)>,
    pub final_decision: Option<FinalDecision>,
}

pub enum PaymentRequestStatus {
    AwaitingApproval,
    Approved,
    Rejected,
    Executed,
    TimedOut,
    RejectedByCompliance,
}
```

### 5. Vérification anti-self / anti-double-vote / RBAC

Implémentée dans `banko-compliance::workflows::check_approval` :

```rust
pub fn check_approval(
    scope: &ApprovalScope,
    maker_id: &str,
    checker_id: &str,
    checker_roles: &[String],
    previous_checker_ids: &[String],
) -> Result<(), WorkflowViolation>;
```

Erreurs typées : `SelfApproval`, `CheckerRoleNotAllowed`, `DoubleVote`, `Expired`, `InsufficientApprovals`.

## Alternatives écartées

- **State machine mutable (BANKO actuel)** : perd l'historique exact des décisions, mauvais pour audit régulateur.
- **Workflow externalisé (Camunda, Temporal)** : surdimensionné pour démarrer, ajoute un middleware. Pourrait être envisagé dans 3-5 ans si > 1 000 workflows simultanés.
- **Tout en `banko-domain` (workflows + events)** : couple le domain à la politique RBAC. Préférer la séparation `compliance` (qui peut approuver) ↔ `domain` (que se passe-t-il).

## Conséquences

### Positives

- **Historique audit régulateur complet** : chaque décision (approbation, rejet, exécution, timeout) est un event signé, chaîné, vérifiable.
- **Rejouabilité** : on peut reconstruire l'état exact à tout instant T.
- **RBAC centralisé** dans les policies YAML versionnées.
- **Tests faciles** : `EventStore` in-memory + scénarios BDD `@maker-checker-four-eyes`.

### Négatives / risques

- Plus d'events à gérer (6+ par paiement vs 1 dans le state machine BANKO).
- Logique de transition à coder dans `apply(event)` : impose discipline TDD.
- Risque d'orphelins (paiements `AwaitingApproval` ad vitam) → job nightly de timeout obligatoire.

### Suivi

- Tests BDD : `@maker-checker-four-eyes`, `@maker-checker-six-eyes`, `@maker-checker-self-approval-refused`, `@maker-checker-double-vote-refused`.
- Workflow GHA `maker-checker-timeout-sweep.yml` cron daily.
- Projector `payment_request_view` : Read Model pour UI superviseur (queue d'approbations en attente).
- Métrique Prometheus : `banko_pending_approvals_count` + alerte si > 50 ou âge > timeout_hours.

## Référence

- Mémoire : `feedback_banko_audit.md` (Phase 5 du Plan Strangler Fig).
- ADR-008 : Event Sourcing + chaînage crypto (fondation).
- ADR-009 : `banko-compliance` bounded context (RBAC dans policies).
- Skill : `~/.claude/skills/methode-maury/references/hybrid-domain-driven.md` (pattern Maker-Checker event-sourced).
