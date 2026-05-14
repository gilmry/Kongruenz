# Méthode Maury appliquée à Kongruenz

Ce dossier contient les **artefacts vivants** de la Méthode Maury tels qu'elle
est *opérationnellement* appliquée à Kongruenz, en parallèle du dépôt source
[gilmry/manifest](https://github.com/gilmry/manifest) (Manifeste Maury v0.10).

Pattern hérité du dépôt ancêtre [KoproGo](https://github.com/gilmry/koprogo)
(dossier `Maury/` à la racine), mais enrichi par l'expérience BANKO + audits
de la journée du 2026-05-14.

## Documents

- [JOURNAL-2026-05-14.md](JOURNAL-2026-05-14.md) — journal réflexif de la
  démarche du jour : 4 audits parallèles du prédécesseur KoproGo + audit
  BANKO + distillation → application au scaffold Kongruenz. Boucle CSI /
  TOGAF Phase H en pratique.
- [EVOLUTION-v0.11-proposal.md](EVOLUTION-v0.11-proposal.md) — proposition
  formelle d'évolution du Manifeste Maury v0.10 → v0.11, prête à être
  soumise en PR sur le dépôt source. Ajoute 10 sections opérationnelles
  tirées des leçons KoproGo + BANKO.

## Lien avec le skill local

Le skill `methode-maury` (sur `~/.claude/skills/methode-maury/`) **incorpore
ces évolutions** dès aujourd'hui dans ses références (`hybrid-domain-driven.md`,
`claude-guardrails.md`, `devsecops-iac.md`, `frontend-architecture.md`). Le
skill = l'opérationnel **maintenant**. Le manifeste source = la doctrine
**publiable**. La PR vers `gilmry/manifest` propagera les apprentissages.

## Convention de versionnage

- Manifeste source : `v0.10` → proposition `v0.11` (cf. document EVOLUTION).
- Skill local : `v1.0` → `v1.4` (au 2026-05-14, 8 références + 7 mémoires
  feedback).
- Kongruenz lui-même : `v0.1.0` (initial scaffold).
