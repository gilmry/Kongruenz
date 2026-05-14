# `.claude/` Kongruenz — guardrails Cowork

Ce dossier configure le comportement de Claude Code (et de tout agent IA
Cowork) travaillant sur Kongruenz. Architecture **à 4 couches** héritée de
la pratique éprouvée sur l'ancêtre [KoproGo](https://github.com/gilmry/koprogo/tree/main/.claude).

> Le hook `userprompt-inject-rules.sh` est **l'ingrédient secret** : il
> prepend `rules/CRITICAL.md` à chaque message user → la mémoire de l'agent
> ne dérive pas après 20-30 tours.

## Structure

```
.claude/
├── README.md                    # ce fichier
├── settings.json                # L1 — permissions + hooks bindings
├── rules/
│   └── CRITICAL.md              # règles Maury injectées à chaque prompt
├── hooks/                       # L2 — shell scripts de garde-fou
│   ├── pretool-deny-secret-write.sh
│   ├── pretool-deny-prod-action.sh
│   ├── pretool-deny-hexagonal-violation.sh
│   ├── posttool-warn-unwrap.sh
│   ├── userprompt-inject-rules.sh   ← LE HOOK MAGIQUE
│   ├── stop-leak-scan.sh
│   └── session-start.sh
└── agents/                      # L3 — personas Tier 2
    ├── rust-expert.md
    ├── code-reviewer.md
    └── sre-platform.md
```

## Tier 1 vs Tier 2

| Tier | Définition | Exemples |
|---|---|---|
| **Tier 1** | Validation humaine **avant** action | Merge prod, release tag, secret rotation, `kubectl apply`, force push, édit `CLAUDE.md`/`.claude/`, ajout crate au workspace |
| **Tier 2** | Audit a posteriori | Refacto fichier interne, ajout test, doc, formatage, suggestion en commentaire PR — logué dans `docs/agent-activity/YYYY-MM-DD-<persona>.md` |

## Référence

- Skill : `~/.claude/skills/methode-maury/references/claude-guardrails.md`
- Mémoire : `feedback_koprogo_claude_guardrails.md`
- Source : <https://github.com/gilmry/koprogo/tree/main/.claude>
