# Inventaire des modules d'exemple retirés

Le 2026-12-12, à la demande du PO : « on peut virer tous les sous-modules qui existent déjà, il faut
juste les OS ; les sous-modules comme banko étaient pour l'exemple ; certaines choses sont utiles pour
la vision ». Les cinq modules du squelette (`koprogo`, `banko`, `gestudio`, `taginy`,
`digital-flows`) sont retirés du workspace. Leur code reste lisible au commit `43db7e7`
(`git show 43db7e7:modules/<chemin>`), et dans l'ancêtre <https://github.com/gilmry/koprogo>.

**Ce qui reste, et qui compte** : le noyau et ses trois bus, selon l'Explicit Architecture
d'Herberto Graça (ADR-002, ADR-004) : `CommandBus`, `QueryBus` et `EventBus` dans
`crates/kongruenz-kernel`, et le bus d'événements en mémoire dans
`crates/kongruenz-event-bus-inmemory`. La tranche fait descendre une action par le bus de commandes
et remonter un fait par le bus d'événements ; la vue lit par le bus de requêtes.

## À reprendre pour la vision

Rien n'est repris tel quel : chaque idée entre par une story, avec ses tests, et sa source juridique
reste « à confirmer » tant qu'aucun juriste ne l'a validée.

| Idée | Où elle était (`43db7e7`) | Pour quoi dans la vision | Quand |
|---|---|---|---|
| Maker-checker : celui qui demande n'est pas celui qui approuve ; événements `*RequestedByMaker`, `*ApprovedByChecker`, `*RejectedByChecker`, `*ExecutedFinal` ; résolution de la portée d'approbation | `modules/banko/banko-compliance/src/workflows.rs`, `policy.rs` (`ApprovalScope`) | Critère 6 de la lettre : une escalade seulement après une décision humaine **nommée** ; un agent ne consent ni n'approuve seul | Tranche, épopée escalade (V5) |
| Régimes de majorité (absolue, deux tiers, quatre cinquièmes, unanimité) et dépouillement en `Decimal` (`VoteTally`) | `modules/koprogo/koprogo-domain/src/resolution.rs` | Décisions d'associés ; le vote entre coopératives reste hors tranche | Après la tranche |
| Quorum de délibération | `modules/koprogo/koprogo-domain/src/meeting.rs` | Assemblées d'associés | Après la tranche |
| Nommage des faits `<module>.<agrégat>.<Événement>` | `modules/koprogo/koprogo-domain/src/events.rs` | Vocabulaire fermé des types de faits (épopée vocabulaires) | Tranche, déjà dans `event_bus.rs` |
| Chaînage par empreinte propre à un module (ADR-008) | `modules/banko` | Déjà remonté au noyau (ADR-011, `event_store.rs`) | Fait |
| Moteur de règles par juridiction (policies YAML) | `modules/banko/banko-compliance/src/rule_engine.rs` | Hors tranche (lettre) ; son test de solvabilité était rouge et `serde_yaml` traînait `unsafe-libyaml` non maintenu | Hors tranche |

`gestudio`, `taginy` et `digital-flows` n'étaient que des coquilles (une douzaine de lignes chacun) :
rien à reprendre.

## Conséquences

- Les gates jugent désormais tout le workspace : `harness/hors-tranche.txt` et
  `harness/ecarts-purete.txt` sont vides (arbitrages A3 et écart `rust_decimal` levés).
- L'alerte RUSTSEC-2024-0449 (unsafe-libyaml) disparaît avec `serde_yaml`.
- ADR-003 (éclatement en bounded contexts) et ADR-008 (event sourcing de banko) nomment des modules
  qui n'existent plus : amendements **proposés** au PO, non adoptés ici (proposition A7 du registre).
