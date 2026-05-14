---
titre: Manifeste Maury — proposition d'évolution v0.10 → v0.11
auteurs: Gilles Maury & Farah Maury
date_proposition: 2026-05-14
version_cible: v0.11
licence: CC BY-SA 4.0
statut: Proposition de PR pour le dépôt gilmry/manifest
références_d_audit:
  - https://github.com/gilmry/koprogo
  - https://github.com/gilmry/BANKO
  - https://herbertograca.com/2017/11/16/explicit-architecture-01-ddd-hexagonal-onion-clean-cqrs-how-i-put-it-all-together/
  - https://anthropic.skilljar.com/
---

# Proposition d'évolution du Manifeste Maury — v0.10 → v0.11

> Document destiné à être soumis en pull-request sur le dépôt
> [gilmry/manifest](https://github.com/gilmry/manifest). Il propose une
> consolidation v0.11 issue de l'expérience opérationnelle accumulée
> depuis la publication de v0.10 (KoproGo : 1 031+ commits, 110 000+
> lignes Rust ; BANKO : 113 commits, 31 bounded contexts ; Kongruenz :
> scaffold complet en une journée).
>
> **Esprit de la proposition** : v0.11 *ne touche pas* aux sections
> philosophiques (0 à 3) qui sont stables sur l'horizon 30 ans. Elle
> enrichit la **section 4 (La Méthode Maury)** et ajoute trois sections
> opérationnelles (5, 6, 7) qui matérialisent ce que la v0.10 laissait
> implicite.

---

## Sommaire des évolutions proposées

| § | Changement | Justification |
|---|---|---|
| 0-3 | **Inchangées** | La doctrine philosophique reste stable. |
| 4 | Ajout : §4.6 « Doctrine vs sucre » | Garantir la transmissibilité 30 ans face à l'évolution des runtimes IA. |
| 4 | Ajout : §4.7 « Cowork Bootstrap — Phase 0 » | Expliciter ce qui était implicite : préparer le filet avant le travail. |
| 4 | Ajout : §4.8 « Hybrid Domain-Driven » | Nuancer « legal-first » qui était implicitement universel. |
| 4 | Ajout : §4.9 « Event Sourcing — critères YAGNI » | Codifier l'arbitrage observé sur Koprogo vs Banko. |
| **5** | **Nouvelle section** « Le contrat Maury-conforme » | Rendre la méthode testable, pas juste descriptible. |
| **6** | **Nouvelle section** « CSI matérialisée » | Donner des outils concrets à la boucle d'amélioration continue. |
| **7** | **Nouvelle section** « Formation des superviseurs » | Adresser la lacune signalée en §4.6 de v0.10 sur la formation. |
| Gouvernance | Ajout : `EVOLUTION-LOG.md` | Tracer chaque évolution de version du manifeste. |

---

## §4 — La Méthode Maury (enrichissements proposés)

### §4.6 (nouveau) — Distinction « doctrine » vs « sucre »

La Méthode Maury vise un horizon de **trente ans** (§3 conviction n°1). Or
les runtimes IA évoluent vite : ce qui s'appelle aujourd'hui « Claude
Code skill », « MCP server », « subagent », « hook », « .claude/ », peut
être renommé, remplacé ou rendu obsolète d'ici cinq ans.

**Règle absolue** : la méthode distingue deux strates.

1. **La doctrine** — portable, 30 ans stable :
   - Les 7 convictions (§3).
   - Les invariants de qualité (SOLID, DDD, BDD, TDD, Hexagonale, YAGNI, DRY).
   - Les principes d'architecture (Explicit Architecture de Graça,
     bounded contexts, ports & adapters).
   - Le découpage Tier 1 / Tier 2.
   - Le format des ADR, des stories BDD, des activity logs.
   - Tout cela s'exprime en **markdown + YAML + shell standards**.
2. **Le sucre opérationnel** — vendor-actuel, peut changer :
   - Le packaging *skill* Claude Code (frontmatter + `references/`).
   - Le format des hooks dans `settings.json` Claude Code.
   - Le protocole MCP comme intégration runtime.
   - Le format `<persona>.memory.md` de Claude Code.

**Conséquence pratique** : chaque artefact opérationnel doit pouvoir être
lu et appliqué *à la main* par un humain en cas de disparition du
runtime IA actuel. Un `SKILL.md` se lit comme un manuel ; un
`.claude/agents/rust-expert.md` est un cahier des charges ; un
`CRITICAL.md` est une checklist d'audit. Aucun de ces fichiers ne *requiert*
un agent IA pour avoir du sens. C'est l'incarnation du principe « sept
générations » dans l'outillage.

### §4.7 (nouveau) — Phase 0 : Cowork Bootstrap

La v0.10 décrit le pipeline `TOGAF → BMAD → Scrum → Nexus → SAFe → ITIL`.
La pratique a montré qu'**il manque une phase amont** : *préparer le
terrain à l'IA supervisée avant d'écrire la première ligne de code*.

**Phase 0 — Cowork Bootstrap** est ajoutée et précède TOGAF Phase A :

```
Phase 0   →   TOGAF A   →   BMAD   →   Scrum   →   Nexus   →   SAFe   →   ITIL
Cowork
Bootstrap
```

**Contenu de la Phase 0** :

1. **Installer `.claude/`** (ou équivalent runtime IA actuel) avec quatre couches :
   - `rules/CRITICAL.md` : les 12 règles non-négociables, injectées à chaque interaction.
   - `settings.json` : permissions deny/ask/allow granulaires.
   - `hooks/` : garde-fous bloquants (deny secret, deny prod action, deny hexagonal violation) + chaînage signature pré-sortie.
   - `agents/` : 3 personas minimum (un expert langage, un reviewer cross-layer, un SRE/platform).
2. **Lier le skill `methode-maury`** (ou forker explicite) dans `~/.claude/skills/` ou équivalent.
3. **Initialiser `docs/agent-activity/`** prêt pour les logs Tier 2.
4. **Définir le ratio Tier 1 / Tier 2** du projet et le documenter dans CLAUDE.md ou équivalent.
5. **Auditer le prédécesseur** s'il existe : produire les memos `feedback_<projet>_*.md` indexés dans la mémoire structurée du projet.

Sans Phase 0 explicite, la supervision humaine n'est pas matérialisée et
l'IA peut produire avant que le filet soit posé.

### §4.8 (nouveau) — Hybrid Domain-Driven

La v0.10 promeut un principe que nous appellerons rétrospectivement
*legal-first universel* : encoder les règles légales en invariants durs
dans le constructeur des entités du domaine, « pour que l'illégal ne
compile pas ».

**Cette approche est vertueuse pour les domaines à règles absolues
multi-décennales** (Koprogo : Art. 577-2 §4 CC belge « Σ tantièmes
= 1000 »). Elle devient **rigide pour les domaines à règles contextuelles
évolutives** (Banko : ratios prudentiels Bâle III qui changent à chaque
circulaire BCT ; plafonds AML qui varient par juridiction et par mise à
jour GAFI).

**v0.11 introduit la distinction *hard invariant* vs *soft rule*** :

| Caractéristique | Hard invariant | Soft rule |
|---|---|---|
| **Lieu** | Constructeur de l'entité (`<module>-domain/`) | Policy YAML (`<module>-compliance/policies/`) |
| **Évolution** | Stable > 30 ans (loi-cadre, principe comptable structurel) | Évolue avec circulaires/règlements |
| **Modification** | Patch + redeploy | PR YAML + déploiement config |
| **Exemple Koprogo** | Σ tantièmes = 10 000 (Art. 577-2 §4) | (rare en copropriété) |
| **Exemple Banko** | Balance ≥ 0 ; double-entry égalité | Ratio LCR Bâle III, plafond AML cash, KYC level |

**Test discriminant** : « Si le régulateur (BCT, BNB, FATF, EBA, ECB)
change ce paramètre demain par circulaire, faut-il un patch Rust et un
redéploiement ? » Si oui, c'est un hard invariant. Si non — juste une PR
YAML — c'est une soft rule.

**Architecture v0.11 d'un module à règles évolutives** (banking, santé,
juridique, élections) :

```
<module>-domain          ← agrégats event-sourced + hard invariants minimaux
<module>-compliance      ← rule engine + policies YAML versionnées
<module>-application     ← use cases qui évaluent compliance AVANT domain
<module>-infrastructure  ← adapters secondaires
```

**KPI cible** :
- Domaines à règles absolues (copropriété, état civil) : 70 % hard / 30 % soft.
- Domaines à règles évolutives (banking, santé) : 30 % hard / 70 % soft.

Cette nuance protège la transmissibilité (un règlement change n'oblige
pas à recompiler tout un système) tout en gardant l'esprit Maury
(traçabilité, articles de loi cités).

### §4.9 (nouveau) — Event Sourcing : critères YAGNI

La v0.10 mentionne l'Event Sourcing sans préciser quand il est
indispensable et quand il est de la sur-ingénierie.

**v0.11 énonce 4 critères. Activer l'Event Sourcing si AU MOINS UN est vrai :**

1. **Immutabilité réglementaire incorruptible** : le régulateur (BCT,
   BNB, FATF, AML/CFT, autorité de santé, autorité électorale) exige
   un journal d'événements que **même l'administrateur système ne peut
   pas falsifier**.
2. **Audit métier obligatoire** où chaque changement compte (votes
   d'assemblée générale, mouvements comptables, transmissions
   immobilières, signature de contrats).
3. **Rejouabilité** : besoin de reconstruire un état à un instant T,
   ou de débugger via le journal d'événements.
4. **Analyse temporelle des transitions** : besoin de requêter
   l'évolution d'un agrégat dans le temps (par exemple : trajectoire
   d'un crédit sur 30 mois).

**Ne PAS activer ES si** : CRUD trivial, aucune exigence d'audit, pas
de besoin de rejeu. Le coût ES (versioning d'events, projectors,
upcasting) viole alors mottainai.

**Quand ES est activé : chaînage cryptographique obligatoire** —
`prev_hash + payload_hash + entry_hash = SHA-256(prev || payload || ts ||
type)` + signature ed25519 ou HSM. Un audit log « classique » avec
signatures de lignes reste corruptible (l'admin peut supprimer une ligne
et resigner le bloc). Le chaînage rend toute modification détectable par
rejeu.

---

## §5 (nouvelle section) — Le contrat Maury-conforme

Un projet ne peut se réclamer « Maury-conforme » que s'il satisfait la
checklist suivante. Cette checklist est testable et auditable.

### 5.1 Fondations techniques

- [ ] Architecture **Explicit Architecture (Graça)** : ports & adapters,
  dépendances vers le centre, vérifié par `cargo deny` ou équivalent.
- [ ] Workspace structuré en **bounded contexts** explicites (un crate
  par contexte, pas 60 entités à plat).
- [ ] **Erreurs typées** par crate (`<Module>DomainError`, `KernelError`),
  jamais `Result<_, String>`.
- [ ] **Decimal partout** pour montants monétaires et tantièmes ; `f64`
  banni sauf cas IoT documenté en ADR.
- [ ] **`cargo deny check`** vert : aucune dépendance d'infrastructure
  dans le `*-domain`.

### 5.2 Fondations méthodologiques

- [ ] Phase 0 Cowork Bootstrap réalisée : `.claude/` (ou équivalent
  runtime IA actuel) installé, skill `methode-maury` lié, `docs/agent-activity/`
  initialisé.
- [ ] ADRs numérotés continûment dans `docs/adr/NNNN-<slug>.md`.
- [ ] Au moins un ADR par décision structurelle, avec alternatives
  écartées et conséquences attendues.
- [ ] Conventional Commits dans les titres d'issues et de PRs.

### 5.3 Tests et qualité

- [ ] Pyramide de tests : unitaires domain à 100 % de branche,
  intégration testcontainers, BDD Gherkin par bounded context,
  E2E si workflow multi-acteur.
- [ ] Au moins un test `@negative` qui casserait un stub.
- [ ] Pour chaque endpoint : test `@security` (RBAC) + `@multitenant`.
- [ ] Tests BDD avec tags légaux : `@art-3.87-cc-belgique`,
  `@bct-circular-XXXX`, `@basel-iii-LCR`, `@aml-suspicious-pattern`.

### 5.4 Compliance et conformité

- [ ] Si domaine à règles évolutives : crate `<module>-compliance` avec
  policies YAML versionnées par juridiction.
- [ ] Si exigence réglementaire incorruptible : Event Sourcing avec
  chaînage cryptographique + signature.
- [ ] Mapping ISO 27001 (Annex A) tenu à jour si SaaS.
- [ ] Endpoints GDPR Art. 15-21 implémentés si données personnelles.

### 5.5 DevSecOps et IaC

- [ ] `Makefile.infra` parameter-driven `ENV / ARCH / SITE`.
- [ ] Rôle Ansible `hardening` consolidé (fail2ban + CrowdSec + Suricata
  + rkhunter + Lynis + AIDE + auditd + SSH + sysctl + unattended-upgrades).
- [ ] 9 documents ISO 27001 squelettés (`ISMS-SCOPE`, `RISK-ASSESSMENT`,
  `ACCESS-CONTROL-POLICY`, `INCIDENT-RESPONSE-PLAN`,
  `BUSINESS-CONTINUITY-PLAN`, `PRA`, `GDPR-COMPLIANCE`,
  `SECURITY-CONTROLS-MAPPING`, `README`).
- [ ] CI complète : fmt + clippy + test + audit + deny + dependency
  review + gitleaks + anti-placeholder.
- [ ] Test de restauration backup mensuel automatisé.

### 5.6 Licences

- [ ] Code en **AGPL-3.0-or-later**.
- [ ] Documentation en **CC BY-SA 4.0**.

### 5.7 Transparence

- [ ] Dépôt public dès que possible (sauf phase confidentielle initiale
  documentée).
- [ ] Issues, ADRs, activity logs accessibles publiquement à terme.
- [ ] Co-auteur IA déclaré : `Co-Authored-By: Claude <noreply@anthropic.com>`
  (ou équivalent) dans chaque commit IA-assisté.

Un projet qui coche cette liste publie un **badge Maury-conforme** dans
son README. Toute organisation peut auditer la conformité en clonant le
dépôt.

---

## §6 (nouvelle section) — CSI matérialisée

La v0.10 mentionne la boucle CSI (Continuous Service Improvement) et la
Phase H de TOGAF, mais sans outils concrets. La pratique a montré
**trois mécanismes qui rendent la boucle opérationnelle**.

### 6.1 Audit annuel du prédécesseur

Pour tout projet Maury, si un projet ancêtre existe :

- **Avant** d'écrire la première ligne du nouveau projet, auditer le
  prédécesseur sur 4 dimensions parallèles : code & architecture,
  DevSecOps & IaC, frontend & guardrails Cowork, issues GitHub.
- Chaque dimension produit un memo `feedback_<predecesseur>_<axe>.md`,
  indexé dans la mémoire structurée du projet.
- Les leçons (« patterns à reproduire » + « anti-patterns à éviter »)
  alimentent directement le scaffold du nouveau projet.

C'est ce qui a permis à Kongruenz d'être plus complet le jour 1 que
KoproGo après 6 mois.

### 6.2 Mémoire feedback structurée

Convention :

```
~/.claude/projects/<projet>/memory/
├── MEMORY.md                            # index (≤ 200 lignes)
├── user_<role>.md                       # type: user
├── project_<nom>.md                     # type: project
├── reference_<source>.md                # type: reference
└── feedback_<thème>.md                  # type: feedback (les leçons)
```

Chaque memo a un frontmatter YAML (`name`, `description`, `type`) qui
permet à un agent IA de charger uniquement ce qui est pertinent.

### 6.3 Migration Strangler Fig documentée

Si un pattern du prédécesseur est obsolète (ex : `Result<_, String>`,
dual-track persistence, invariants hard-codés), le nouveau projet
documente dans un ADR un **plan de migration en phases** :

- Chaque phase = un PR + un test BDD vert.
- Pas de big-bang refactor.
- Anti-pattern visible chez le prédécesseur = anti-pattern explicitement
  refusé chez le successeur.

---

## §7 (nouvelle section) — Formation des superviseurs

La v0.10 dit que la méthode forme des « superviseurs humains qui
supervisent les agents IA ». La pratique exige un parcours canonique.

### 7.1 Parcours de certification « Superviseur Méthode Maury »

Parcours gratuit basé sur la plateforme Anthropic Skilljar
(<https://anthropic.skilljar.com/>) :

1. **AI Fluency** (général) — comprendre les LLMs, leurs limites, leurs
   biais.
2. **Building with the Claude API** — savoir prompter sans Claude Code,
   donc en autonomie.
3. **Introduction to Agent Skills** — créer, forker, versionner un skill
   markdown.
4. **Introduction to Subagents** — orchestrer des personas spécialisés,
   gérer le contexte.
5. (Optionnel, niveau avancé) **Introduction to MCP** — étendre
   l'outillage avec des MCP servers déterministes.

À l'issue, un superviseur sait :
- Lire et adapter le skill `methode-maury`.
- Auditer un projet contre le contrat Maury-conforme (§5).
- Animer la CSI (§6).
- Intervenir en Tier 1 sans laisser l'IA dépasser son périmètre Tier 2.

### 7.2 Reconnaissance des cinq mécanismes d'extension

Un superviseur Maury comprend la distinction entre **les cinq pièces**
disponibles dans l'outillage IA actuel :

| Pièce | Rôle | Niveau (cf. §4.6) |
|---|---|---|
| **Manifeste** | Doctrine philosophique et opérationnelle | Doctrine (30 ans) |
| **Skill markdown** | Doctrine partageable, lisible humaine | Doctrine (30 ans) |
| **MCP server** | Outils déterministes (recherche, validation) | Sucre vendor-actuel |
| **Subagent / persona** | Expert spécialisé pour Tier 2 | Sucre vendor-actuel |
| **Hook shell** | Garde-fou bloquant (Tier 1) | Doctrine (shell standard) |

La doctrine est portable. Le sucre est remplaçable. Un projet
Maury-conforme survit au changement de runtime IA.

---

## Gouvernance — ajout proposé

### `EVOLUTION-LOG.md` à la racine du dépôt manifest

Pour rendre la méthode auditable dans le temps long, un journal des
évolutions du manifeste lui-même :

```
# EVOLUTION-LOG

## v0.11 — 2026-XX-XX
- §4.6 Doctrine vs sucre (Maury, Maury) — issue #NN
- §4.7 Phase 0 Cowork Bootstrap (Maury, Maury) — issue #NN
- §4.8 Hybrid Domain-Driven (Maury, Maury) — leçons Banko + Grok
- §4.9 Event Sourcing critères YAGNI (Maury) — décision banko ES
- §5 Contrat Maury-conforme (Maury, Maury)
- §6 CSI matérialisée (Maury) — leçons audit Koprogo
- §7 Formation superviseurs (Maury) — référence Anthropic Skilljar

## v0.10 — 2026-XX-XX
- Version initiale publique (Maury, Maury)
```

---

## Appel à action : la Méthode Maury comme commun numérique européen

La v0.10 mentionne les « communs numériques européens » comme tradition
d'ancrage. La v0.11 propose un pas concret :

1. **Le skill `methode-maury`** (référence opérationnelle complète) est
   publié dans ce dépôt sous CC BY-SA 4.0, dans un sous-dossier
   `methode-maury-skill/`.
2. **Toute organisation européenne** (ASBL, coopérative, école, banque,
   collectivité, association de copropriétaires) peut le **forker**
   pour adapter à son métier sans demande d'autorisation.
3. **Les contributions** (corrections, ajouts, traductions) sont
   bienvenues via PR, avec attribution.
4. **Le manifeste, le glossaire, la méthode, les références**
   constituent ensemble une **infrastructure publique** au service des
   communautés concrètes — pas un produit commercial.

Cette publication crée un précédent : une méthodologie logicielle
complète, opérationnelle, auditable, **publiée comme bien commun**
plutôt que vendue comme service-conseil.

---

## Conclusion

v0.11 ne réinvente pas la Méthode Maury. Elle **consolide** ce que la
pratique a enseigné :

- La doctrine reste stable (sections 0 à 3).
- L'opérationnel gagne en précision (§4.6 à §4.9).
- Le contrat de conformité (§5) rend la méthode auditable.
- La CSI (§6) est outillée, plus seulement nommée.
- La formation (§7) a un parcours canonique.

La proposition reste fidèle au manifeste original :

- **Sobre** : pas d'ajout d'outils inutiles ; chaque évolution est
  justifiée par une leçon de la pratique.
- **Durable** : règle absolue de transmissibilité 30 ans (§4.6).
- **Transmissible** : tout artefact est markdown + YAML + shell.
- **Pour des communautés concrètes** : appel à action communs européens.
- **L'IA propose, l'humain dispose** : Phase 0 + Tier 1 / Tier 2 +
  activity log + 12 règles CRITICAL injectées à chaque interaction.

---

*Proposition rédigée le 2026-05-14 dans le contexte du scaffold initial
de Kongruenz. PR à soumettre quand la communauté du manifeste sera prête
à en débattre. Toute critique, contre-proposition, ajout bienvenu.*
