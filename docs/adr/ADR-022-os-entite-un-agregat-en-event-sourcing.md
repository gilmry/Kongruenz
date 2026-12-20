# ADR-022 — OS d'entité : un agrégat par entité en event sourcing, plafond de chaîne sans changer le noyau

## Statut

**Accepté** par le PO le 2026-12-20, tel quel, avec les points irréversibles A-1 (un agrégat en event sourcing), A-2 (noms des types et du flux figés à la story E0.2), A-3 (seuls `entite-domain`, `entite-application`, `entite-http` s'ajoutent au binaire, règle V5) et A-5 (aucun fait réel dans la chaîne pendant cette release). La signature est celle du PO, consignée par l'agent. Proposé le même jour par l'agent (persona 03-architecte).

## Date

2026-12-20.

## Contexte

- Le PO a ouvert l'OS d'entité dans la porte `release` : la structure seule d'une ASBL de droit
  belge fictive, un seul OS, aucune règle de droit codée (brief v0.2, Q1 à Q10 ; PRD v0.2, QP1 à
  QP6). Le module est lié au binaire et livré en grappe (QP6), ce qui demande d'élargir la règle V5
  du gate `verify`.
- Les invariants qui comptent **traversent** les objets de l'entité : une voix n'est admise que
  sous un mandat ouvert à cet instant ; l'admission d'un membre cite une décision adoptée et close de
  la même entité ; un organe ne peut pas affaiblir le plafond de l'entité.
- La tranche fournit déjà tout le nécessaire : l'audit chaîné signé au noyau et l'event sourcing
  (ADR-011), le plafond le plus strict (ADR-012 § 3, `Plafonds { role, entite }`), le contrat
  matérialisé (ADR-013), et un modèle de module récent et sobre, le déploiement consenti (ADR-019 :
  table des actes au domaine, aiguillage par la route des commandes, vue reconstruite depuis
  l'audit, aucun crate de persistance propre).

## Décision proposée

1. **Un agrégat racine `Entite` par entité, un flux d'audit par entité** (`entite.entite/{entite_id}`).
   Organes, qualités de membre, mandats, décisions d'organe et voix en sont des entités internes.
   L'ordre d'un fait est sa version dans le flux ; la concurrence passe par le contrôle optimiste
   existant (`UNIQUE(flux_type, flux_id, version)`).
2. **Event sourcing**, comme l'associé (ADR-011 § 4) : l'état est le repli du flux ; pas de table
   d'état ; **aucune migration** ; rôle applicatif inchangé (`SELECT`, `INSERT`). La vue est
   reconstruite au démarrage depuis l'audit et vérifie signature et chaînage avant d'appliquer.
3. **Plafond de chaîne sans changer le noyau** : le module replie `min(plafond de l'entité, plafond
   de l'organe)` et le passe comme `Plafonds.entite` ; le noyau, l'associé et le déploiement ne
   changent pas de comportement.
4. **Trois crates**, sur le modèle du déploiement : `entite-domain` (pur : noyau et `thiserror`),
   `entite-application`, `entite-http` (entrée par `POST /v1/commandes`). **Règle V5 élargie à ces
   trois crates, et à rien d'autre.** Aucune dépendance nouvelle (ADR-016).
5. **Noms** : types `entite.entite.<Nom>` (onze commandes, onze faits), flux `entite.entite`,
   ajoutés au contrat 0.5.0 en ajout seul (ADR-013), prouvé par un test de non-rupture contre une
   copie figée de 0.4.0.

## Alternatives écartées

- **Deux agrégats, `Entite` et `DecisionOrgane`, chacun son flux.** Plus fin, mais la voix et
  l'enregistrement d'une décision jugent l'état d'un autre agrégat : sans transaction commune, une
  voix pourrait être admise contre un mandat clos au même instant. Il faudrait un verrou par entité
  en mémoire du processus, qui ne tiendrait plus le jour où l'OS tourne en plusieurs processus
  (même limite que le registre d'habilitations, ADR-012, conséquences). Reste l'option si la
  contention mesurée l'exige un jour.
- **Une table d'état à côté de l'audit** : deux sources qui peuvent diverger (ADR-011, alternatives ;
  défaut relevé par l'ADR-008) ; et une migration de plus.
- **Un troisième champ `organe` dans `Plafonds` du noyau** : changerait un type partagé par
  l'associé et le déploiement, pour ce qu'un repli local fait sans risque.
- **Un crate `entite-postgres`** : sans objet sans table d'état.
- **Une commande générique « exécuter la décision »** au lieu d'un enregistrement par objet : plus
  court, mais l'humain qui enregistre ne nomme plus ce qu'il enregistre ; on garde la répétition de
  l'objet et la garde « objet identique », comme la cible identique du déploiement (attente-l1,
  L1-3).

## Conséquences

- Une seule chaîne prouve toute l'histoire d'une entité (`GET /v1/audit/entite.entite/{id}/verification`).
- Deux votants simultanés : l'un reçoit `409 conflit_de_version` et renvoie sa voix.
- Le repli relit tout le flux à chaque commande ; un instantané signé viendra si la mesure de
  sobriété (NFR-E13) le demande.
- Les `match` exhaustifs de l'associé et du déploiement sur `TypeMessage` et `Charge` reçoivent les
  nouvelles variantes dans leur bras sans effet.
- **Irréversible** : une fois des faits écrits, le découpage en flux, la forme de l'état et les noms
  des types (qui entrent dans le hachage des entrées) ne changent plus sans migration signée ou
  nouvelle genèse (ADR-011, conséquences). D'où l'arbitrage du PO avant la première story qui écrit
  un fait de l'entité.

Racine : DDD ↔ Ubuntu (la frontière de l'agrégat est celle de la cohérence que les membres se
doivent) ; YAGNI ↔ mottainai (ni table, ni verrou, ni crate de plus).
