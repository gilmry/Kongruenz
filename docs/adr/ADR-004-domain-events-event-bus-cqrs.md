# ADR-004 — Domain Events, Event Bus et CQRS opt-in

## Statut

Accepté.

## Date

2026-05-14.

## Contexte

L'audit de l'ancêtre KoproGo (<https://github.com/gilmry/koprogo>) a révélé
**l'absence totale** :

- de Domain Events sérialisables ;
- d'Event Bus (in-memory ou broker) ;
- de séparation CQRS (Commands / Queries).

La conséquence : pour exprimer qu'« une AG terminée déclenche la mise à jour
de la comptabilité », le seul mécanisme disponible était un appel inter-use-case
direct → couplage fort entre futures bounded contexts.

L'Explicit Architecture (Graça) et la Méthode Maury exigent un découplage
explicite : chaque bounded context publie ses changements ; les autres
s'abonnent **s'ils en ont besoin**.

## Décision

Kongruenz adopte, **dès le jour 1** :

1. **Domain Events sérialisables** : un enum `<Module>Event` par bounded
   context, sérialisé via `serde` en JSON. Nommage canonique
   `<module>.<aggregate>.<EventName>` (ex. `koprogo.meeting.QuorumReached`).
2. **`EventBus` trait** (`kongruenz-kernel::event_bus`) avec deux
   implémentations vivant dans des crates dédiés :
   - `kongruenz-event-bus-inmemory` — synchrone (mono + tests) ;
   - `kongruenz-event-bus-broker` (à venir) — asynchrone (NATS / RabbitMQ /
     Redis Streams) pour le passage en microservices.
3. **CQRS** : traits `Command`/`CommandHandler`/`CommandBus` et
   `Query`/`QueryHandler`/`QueryBus` dans le kernel.
   - **Opt-in** : un module peut ne pas exposer de bus tant que sa
     complexité ne le justifie pas (YAGNI).
   - Quand la complexité justifie : on sépare *write* (mutent l'agrégat,
     publient des Application Events) et *read* (read models locaux,
     DTOs optimisés).
4. **Communication inter-modules** : exclusivement via Application Events
   sur l'`EventBus`. **Pas d'import direct** d'un module vers un autre.
5. **Event Sourcing** : opt-in **par bounded context** (et non par projet
   entier). Activé pour les domaines à audit total (AG, votes, mouvements
   comptables). Non activé pour le CRUD trivial.

## Alternatives écartées

- **Garder l'approche KoproGo (appels directs entre use cases)** —
  empêche le découpage en microservices, complique les tests, mélange
  les frontières.
- **Event Sourcing systématique** — overkill pour les bounded contexts
  CRUD (sur-ingénierie, viole YAGNI).
- **Un seul broker imposé dès le départ** — couplage prématuré à une
  techno. Le trait `EventBus` rend le choix tardif.

## Conséquences

### Positives

- Découplage temporel : un subscriber peut crasher sans bloquer l'émetteur
  (avec broker async).
- Audit naturel : tout changement métier est traçable via l'historique
  d'events publiés.
- Migration monolithe → microservices = remplacement de l'`InMemoryEventBus`
  par le `MessageBrokerEventBus`. Aucun changement métier.
- Tests faciles : un `InMemoryEventBus` + assertions sur les events
  publiés.

### Négatives / risques

- Sérialisation JSON systématique : surcoût négligeable en mono, mais
  réel en micro (à benchmarker).
- Cohérence éventuelle (asynchrone) : les UI doivent gérer le délai entre
  une action et la projection des read models.
- Évolution des schémas d'events : versionnage à anticiper (champ
  `version` dans `EventEnvelope` réservé à cela).

### Suivi

- ADR à venir : choix du broker (NATS vs RabbitMQ vs Redis Streams).
- ADR à venir : stratégie de versionnage des events (upcasting, schemas).
- Mesurer la sérialisation/désérialisation aux benchmarks Criterion à
  partir du Jalon 2.
