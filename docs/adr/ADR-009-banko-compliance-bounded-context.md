# ADR-009 — `banko-compliance` bounded context séparé (policies YAML)

## Statut

Accepté.

## Date

2026-05-14.

## Contexte

L'audit BANKO révèle un anti-pattern : `crates/domain/src/invariants.rs` contient **toutes** les règles régulatoires comme **constants Rust** :

```rust
pub const SOLVENCY_RATIO_MIN: Decimal = dec!(0.10);
pub const TIER1_MIN: Decimal = dec!(0.07);
pub const CASH_THRESHOLD: Decimal = dec!(5000);
pub const TRAVEL_RULE: Decimal = dec!(250000);
// ... (≥ 30 const BCT/Bâle III/GAFI)
```

Conséquence : si la BCT publie demain la circulaire 2027-01 modifiant Tier 1 à 8 %, il faut **patcher Rust + redeploy + perdre la trace** (qui a changé quoi quand, sur la base de quelle circulaire).

L'analyse comparative Grok confirme : « ce qui fonctionne pour la copropriété (règles absolues Art. 577-2 §4 CC) devient trop rigide pour la banque (règles contextuelles, évolution réglementaire) ». FinAegis sépare explicitement un bounded context RegTech configurable.

Le `crates/domain/src/compliance/` de BANKO existe **mais gère la conformité formelle** (ISO 27001 Annex A 93 controls, INPDP, PCI DSS, biométrie e-KYC). Il ne contient pas de rules engine pour ratios métier évolutifs.

## Décision

Kongruenz crée un **nouveau bounded context `banko-compliance`** (crate `modules/banko/banko-compliance/`) avec :

### 1. Policies YAML versionnées

Layout :

```
modules/banko/banko-compliance/policies/
├── tunisia/
│   ├── bct-2018-06-solvency.yaml
│   ├── bct-2025-08-tier1-update.yaml
│   ├── bct-2025-17-aml-cash-threshold.yaml
│   ├── workflow-payment-large.yaml
│   └── ...
├── belgium/
│   ├── bnb-basel-iii-lcr.yaml
│   ├── fsma-aml-thresholds.yaml
│   └── ...
└── shared/
    ├── basel-iii-base.yaml
    └── gafi-r16-travel-rule.yaml
```

Chaque policy est un YAML versionné, signé par PR Git (audit trail = git log + PR review).

### 2. `RuleEngine` minimaliste

Trait dispatcher par `RuleKind` (`PrudentialRatio`, `AmlThreshold`, `KycLevel`, `WorkflowApproval`, `CreditProvisionClass`, `ProductConstraint`). Évaluation simple, pas de DSL exotique (mottainai — si OPA/Rego s'impose un jour, ADR séparé).

```rust
match engine.evaluate(&policy_id, &ctx)? {
    Decision::Allow => domain.execute(...),
    Decision::Block(reason) => publish(PaymentRejectedByCompliance { ... }),
    Decision::RequireApproval(scope) => publish(PaymentRequestedByMaker { ... }),
    Decision::Warn(msg) => { log::warn!("{msg}"); domain.execute(...) }
}
```

### 3. Multi-juridictions natif

`Customer.jurisdiction: Jurisdiction { TN | BE | EU | SHARED }` résout la policy au runtime. Une policy `SHARED` est évaluable depuis toute juridiction. Une policy juridiction-spécifique refuse l'évaluation depuis une autre (cf. `RuleEngine::evaluate` qui retourne `JurisdictionMismatch`).

### 4. Hierarchy des couches

```
banko-application
    │
    │ évalue policies (compliance) AVANT
    │
    │ d'invoquer les use cases du
    ▼
banko-domain  ← ne contient QUE les hard invariants minimaux
                (balance ≥ 0, double-entry, status machine)
                Aucun import de banko-compliance.
```

`banko-compliance` ne dépend **pas** de `banko-domain` (évite couplage circulaire ; le compliance n'a pas besoin des entités, il consomme un `EvaluationContext` neutre).

### 5. Test discriminant en code review

Quand une PR ajoute une règle métier, le reviewer applique :

> « Cette règle peut-elle être modifiée par le régulateur (BCT, BNB, FATF, EBA, ECB) via une simple circulaire ? »

- **Oui** → policy YAML dans `banko-compliance/policies/<juridiction>/`.
- **Non** → hard invariant dans `banko-domain/`, avec citation de l'article de loi.

KPI cible : **70 % soft (compliance) / 30 % hard (domain)** sur banko. L'inverse sur koprogo (30 % soft, 70 % hard).

## Alternatives écartées

- **Tout en `domain/invariants.rs`** : status quo BANKO, l'anti-pattern à fuir.
- **OPA / Rego** : DSL externe, complexité ajoutée, dépendance runtime. À envisager seulement si le `RuleEngine` Rust devient ingérable (5 ans+).
- **Drools / rule engine commerciaux** : vendor lock-in, JVM, écosystème étranger.
- **Camunda DMN tables** : possible mais surdimensionné pour démarrer.

## Conséquences

### Positives

- **Évolution réglementaire = PR YAML**, pas de redeploy Rust.
- **Audit trail** des changements de seuils via `git log policies/`.
- **Multi-juridictions** native (Tunisie + Belgique + UE).
- **Externalité régulateur facilitée** : un auditeur BCT peut lire les YAML directement.
- **i18n natif** des messages compliance (FR + AR + NL).

### Négatives / risques

- Surface d'attaque YAML (injection ? typo ?). Mitigé par parsing Rust strict (`serde_yaml` + validation des paramètres) + tests BDD par policy.
- Risque de policies orphelines (non utilisées par aucun use case). Audit annuel (`make compliance-audit`).

### Suivi

- Tests BDD obligatoires : `@bct-circular-2018-06`, `@bct-circular-2025-17`, `@basel-iii-lcr`, etc. — au moins un scénario par circulaire active.
- Job CI `policies-lint.yml` : valide chaque YAML contre le schéma, refuse les policies invalides.
- ADR-010 : Maker-Checker via events (workflow_approval policies).
- ADR-012 (futur) : extension Belgique (`policies/belgium/`).

## Référence

- Mémoire : `feedback_banko_audit.md` (Phase 0 du Plan Strangler Fig).
- Skill : `~/.claude/skills/methode-maury/references/hybrid-domain-driven.md`.
- Crate : `modules/banko/banko-compliance/` (créé 2026-05-14).
