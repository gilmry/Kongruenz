# Attente du noyau — arrêts et écarts consignés (épopée 1)

Tenu par le fabricant du noyau. Chaque entrée : contexte, deux options, recommandation. Rien
ici n'est tranché par un agent : le PO (ou l'architecte) décide, puis l'entrée passe en « décidé »
avec sa date.

## A-1 — `Charge` n'est pas un trait scellé (story 1.2) · écart à l'architecture § 1

**Contexte.** L'architecture (§ 1) veut `Charge` « trait scellé, implémenté seulement par des
types de charge fermés ». En Rust, un trait scellé ne s'implémente que dans son propre crate ;
or les charges du rôle d'associé vivent hors du noyau (`kongruenz-contrat` aujourd'hui,
`associe-domain` ensuite), et le noyau ne porte aucun type métier.

- **Option 1** (faite, réversible) : `Charge` public ; la fermeture est tenue par la forme
  (`deny_unknown_fields`, énumérations, contrôle statique du gate `contrat`) et par les tests de
  contrat, pas par le compilateur.
- **Option 2** : déplacer les charges dans le noyau pour sceller vraiment le trait — le noyau
  connaîtrait alors le métier de l'associé (contraire à la frugalité du noyau, ADR-002).

**Recommandation** : option 1, en étendant le contrôle statique du gate `contrat` à tout crate
qui implémente `Charge` quand `associe-domain` naîtra.

## A-2 — Table des dix types placée dans `kongruenz-contrat` (story 1.2) · hypothèse

**Contexte.** La table type → vocabulaire doit être écrite une seule fois. `associe-domain`
n'existe pas encore (épopée 2). Elle est écrite dans `crates/kongruenz-contrat/src/vocabulaires.rs`
par un `match` exhaustif ; `kongruenz-contrat` dépend désormais du noyau (jamais l'inverse).

- **Option 1** (faite) : la table reste avec les types de transport jusqu'à l'épopée 2, qui la
  déplace dans `associe-domain`.
- **Option 2** : créer dès maintenant un `associe-domain` minimal pour la porter.

**Recommandation** : option 1. Hypothèses marquées dans le code : escalade rangée en ADCON
(I-3) ; la charge d'un événement est celle de sa commande `[à confirmer en épopée 2]` ;
`VersionInconnue` codée `type_inconnu` faute de code dédié au contrat `[à confirmer]`.
