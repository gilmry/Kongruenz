# ADR-011 — Audit chaîné et signé au noyau ; rôle d'associé en event sourcing

## Statut

Accepté par le PO (Gilles) le 2026-12-11, sur proposition de l'architecte du 2026-12-10. Réponse du PO : Event sourcing (option recommandée).

## Date

2026-12-10.

## Contexte

La lettre de mission (lot 2) exige un audit dont le hachage couvre l'identifiant et la version de l'objet et chaîne l'acteur, avec une signature obligatoire par un port. Le noyau actuel (`compute_entry_hash`) ne couvre ni l'objet, ni la version, ni l'acteur, et la signature y est optionnelle (`Option<Vec<u8>>`). L'ADR-008 annonçait déjà un chaînage « au niveau kernel », pour `banko`.

## Décision proposée

1. Le chaînage vit dans `kongruenz-kernel` : `hash_entree = SHA-256` des champs, encodés avec longueur préfixée : hachage précédent, hachage de la charge, type et identifiant d'agrégat, version, date, type de message, acteur, nature d'acteur, rôle, cause.
2. La signature est obligatoire : un port `Signataire` ; `SignataireLocal` (Ed25519, clé fictive) en développement, `SignataireOpenBao` (transit, clé non exportable) dans le cluster. Une écriture sans signature échoue.
3. PostgreSQL, table `audit_entrees` en ajout seul (le rôle applicatif n'a ni `UPDATE`, ni `DELETE`, ni `TRUNCATE`), `UNIQUE(flux_type, flux_id, version)`, `UNIQUE(message_id)`.
4. **Persistance du rôle d'associé : event sourcing.** L'état de `Proposition` et de `Conflit` est le repli de leurs faits audités ; pas de table d'état en double. La projection de vue est reconstructible depuis l'audit.
5. `EventChainMetadata` et `compute_entry_hash` actuels restent pour les modules existants ; leur migration est une décision séparée.

## Alternatives écartées

- **Table d'état + audit à côté** : deux sources qui peuvent diverger ; c'est exactement le défaut que l'ADR-008 a relevé dans BANKO.
- **Signature optionnelle** : contraire au lot 2.
- **Clé dans l'application en cluster** : une compromission de l'OS emporterait la capacité de re-signer toute la chaîne.

## Conséquences

Un fait non audité n'existe pas. La vérification par rejeu suffit à prouver DoD 1. Le coût : chaque écriture fait un appel à OpenBao ; la latence cible du PRD est à mesurer. **Irréversible** : une fois des entrées écrites, changer la formule du hachage impose une nouvelle genèse ou une migration signée.
