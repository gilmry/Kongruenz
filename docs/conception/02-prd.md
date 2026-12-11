---
livrable: prd
projet: Kongruenz, première tranche verticale (kit coopératif de Foyer)
persona: 02-product-manager (BMAD, TOGAF phases B-C)
version: 0.2
date: 2026-12-10
redige_par: agent (rôle conception-bmad, persona 02-product-manager)
entree: docs/conception/01-product-brief.md v0.1 (validé par le PO le 2026-12-10)
archetype: stateful api-first (§ 8 Frontend UX hors scope ; § 9bis contrat API de premier rang)
signature_humaine:
  nom: —
  role: PO
  date: —
statut: NON VALIDÉ, v0.2 en attente de signature (v0.1 signée par le PO le 2026-12-10)
revision_0_2: "2026-12-11, rebouclage du validateur : I-1 refus d'un fait non signé à la réception (FR-002), I-2 révocation (FR-006), I-3 vocabulaire de l'escalade"
---

# PRD : Kongruenz, première tranche verticale

*Livrable du Product Manager · TOGAF phases B-C. Chaque exigence renvoie à une capacité du Brief (§ 7) et, quand il y en a un, à un lot ou à un critère de la définition du fini de la lettre (DoD-n). Les rattachements aux chaînes ADCON et OPCON relèvent du domaine : ils restent `[hypothèse à valider]` jusqu'à la phase B.*

## 1. Résumé exécutif

La tranche doit prouver une boucle complète sur la machine d'un associé. Un associé émet une commande. Elle descend par le bus de commandes, où ses droits sont vérifiés. Le fait qui en résulte remonte par le bus d'événements et laisse une entrée d'audit chaînée et signée. Le fait est enfin publié dans un contrat de vue en lecture seule. Le terrain (k3d, Kustomize, Helm, Flux, OpenBao, Keycloak, CloudNativePG, Garage) est cloisonné par défaut et se reconstruit depuis Git.

## 2. Objectifs produit (mesurables)

| # | Objectif | Mesure | DoD |
|---|---|---|---|
| O1 | Toute retouche de l'audit se voit | le test de falsification passe pour chaque champ couvert par le hachage | 1 |
| O2 | Rien n'entre sans preuve ni droit | 0 fait accepté sans signature valide ; 0 commande acceptée avec un jeton expiré, hors portée ou de niveau insuffisant | 2 |
| O3 | Le réseau est fermé par défaut | un test dans le cluster tente chaque flux non déclaré de la matrice et constate l'échec | 3 |
| O4 | Le socle ne s'assouplit pas | un rendu Helm qui affaiblit un garde-fou du socle fait échouer le gate | 4 |
| O5 | Pas de double effet | rejouer N fois un même message laisse exactement un fait et une entrée d'audit | 5 |
| O6 | Pas d'escalade sans humain | 0 fait ADCON issu d'un conflit sans décision humaine nommée | 6 |
| O7 | Reconstructible | la reconstruction depuis Git, base restaurée et chaîne vérifiée, réussit sur les machines de 32 Go et de 16 Go | 7 |
| O8 | Pas de fuite | gate secrets vert ; test de journaux et de métriques sans donnée personnelle | 8 |

## 3. Périmètre : MVP et hors scope

**MVP** : § 11 du Brief, soit le terrain, les briques, le noyau (lots 1 à 4), l'OS rôle d'associé et le contrat de vue.

**Hors scope** : bus à broker, cockpit Rust, OS d'entité, moteur de règles par juridiction, MLOps, K3s natif, vote entre coopératives, chiffrement des preuves vers les clés des associés, YubiKeys, données réelles, modules existants (koprogo, banko, gestudio, taginy, digital-flows). Le **côté cockpit** de la vue est aussi hors scope : le cockpit est un produit Foyer, et la tranche lui adresse une proposition (R1 du Brief).

## 4. Glossaire DDD

Le glossaire du Brief (§ 8) est repris **sans le figer** : ses termes juridiques restent à confirmer en phase B. Deux précisions opérationnelles :

- **Message** : une commande ou un événement. Chacun a un `message_id` unique ; c'est la clé d'idempotence.
- **Acteur humain** : le sujet d'un jeton Keycloak dont le type de client est « personne », par opposition à un client « agent » ou « service ». `[hypothèse à valider : la distinction se lit dans un attribut du jeton, à fixer par l'architecte]`

## 5. Bounded contexts → modules

| Contexte | Crates | Rôle |
|---|---|---|
| Noyau | `kongruenz-kernel` (complété), `kongruenz-event-bus-inmemory` (complété), un crate d'adaptateurs de signature, un crate de vérification de jetons, un crate d'audit PostgreSQL `[hypothèse à valider : découpage à fixer par l'architecte, sous la règle de sobriété]` | enveloppe, bus, audit, droits |
| Rôle d'associé | `modules/associe/associe-{domain,application,infrastructure}` + un adaptateur HTTP | les quatre types et l'escalade |
| Assemblage | `apps/kongruenz-monolith` | binaire déployé par le chart de l'OS |
| Terrain | `deploiement/` (Kustomize, socle Helm, chart de l'OS, Flux) `[hypothèse à valider : chemin]` | IaC |

## 6. Exigences fonctionnelles

### Module : Noyau

#### FR-001 : Enveloppe complétée (lot 1)
- **En tant que** récepteur d'un message, **je veux** une enveloppe qui dise qui l'a émis, sous quel rôle, avec quel jeton, dans quelle trace et à cause de quelle commande, **afin de** vérifier les droits et de rejouer la causalité.
- **Critères (Gherkin)** :
  - `Étant donné une commande émise par un associé, quand le fait qui en résulte est publié, alors son enveloppe porte : identifiant, type (module.agrégat.nom), version du type, date, agrégat et version, acteur, rôle, identifiant de jeton, identifiant de trace et identifiant de la commande causante.`
  - `Étant donné une enveloppe sans acteur, sans identifiant de jeton ou sans commande causante, quand on la construit, alors la construction échoue par une erreur typée.`
- **Classes de tests** :
  - `@happy` : enveloppe complète construite, sérialisée puis relue à l'identique.
  - `@negative` : chaque champ obligatoire manquant donne une erreur typée distincte.
  - `@edge` : version de type 1 et version maximale ; type avec un parent déclaré (compatibilité façon schema.org).
  - `@security` : l'enveloppe ne transporte **jamais** les droits ni le jeton lui-même, seulement son identifiant ; un test cherche le jeton sérialisé et ne le trouve pas.
- **Capacité du Brief** : § 7.3.

#### FR-002 : Deux bus en mémoire, tolérants aux doublons et aux retards (DoD 5)
- **En tant que** module, **je veux** un bus de commandes et un bus d'événements en mémoire, écrits comme s'ils devaient voyager, **afin que** le passage futur à un broker ne change que le transport.
- **Critères** :
  - `Étant donné un message déjà traité, quand il est reçu de nouveau, alors aucun nouvel effet ni aucune nouvelle entrée d'audit n'est produit, et la réponse est la même.`
  - `Étant donné un fait reçu sur le bus d'événements dont l'entrée d'audit est absente, non signée ou de signature invalide, alors l'abonné le refuse sans l'appliquer et compte le refus (DoD 2).` *(v0.2, I-1)*
  - `Étant donné un fait de version n+2 reçu avant celui de version n+1 pour le même agrégat, alors il n'est pas appliqué avant n+1.` `[hypothèse à valider : mettre en attente ou refuser puis rejouer, à trancher par l'architecte]`
- **Classes de tests** :
  - `@happy` : une commande, un fait, un abonné notifié.
  - `@negative` : une commande sans gestionnaire donne une erreur typée, pas une panique.
  - `@edge` : le même message rejoué 100 fois, en concurrence ; une arrivée hors d'ordre.
  - `@security` : un abonné ne reçoit que les types auxquels il est abonné ; un abonné « lecteur » n'a aucun accès au bus de commandes.
- **Capacité du Brief** : § 7.2, § 7.3.

#### FR-003 : Audit chaîné et signé (lot 2)
- **En tant que** coopérative, **je veux** que chaque fait critique laisse une entrée chaînée et signée **afin que** toute retouche se voie.
- **Critères** :
  - `Le hachage d'entrée couvre : hachage précédent, hachage de la charge, identifiant et type de l'objet, version, horodatage, type d'événement et acteur.`
  - `Une entrée n'est jamais écrite sans signature : le port de signature est obligatoire, et son échec fait échouer l'écriture.`
  - `En développement, la signature passe par une clé locale fictive ; dans le cluster, par le moteur transit d'OpenBao, sans que l'application voie jamais la clé privée.`
- **Classes de tests** :
  - `@happy` : trois faits donnent trois entrées chaînées et une chaîne vérifiée.
  - `@negative` : un signataire indisponible donne un refus d'écriture, sans entrée partielle.
  - `@edge` : la première entrée (genèse) ; une rotation de clé au milieu de la chaîne, où l'ancienne clé vérifie encore et ne signe plus.
  - `@security` : la clé n'apparaît dans aucun journal ni aucune réponse ; deux écritures concurrentes sur le même flux donnent un conflit de version, pas une fourche de chaîne.
- **Capacité du Brief** : § 7.4.

#### FR-004 : Vérification par rejeu (DoD 1)
- **En tant que** associé, **je veux** vérifier la chaîne en la rejouant **afin de** savoir si l'historique a été touché.
- **Critères** : `Étant donné une chaîne dont un champ couvert d'une entrée a été modifié en base, quand on la vérifie, alors le résultat est « rompue » avec la version et la raison (charge, précédent, entrée, signature, trou de version).`
- **Classes de tests** :
  - `@happy` : la chaîne intacte est vérifiée, avec le nombre d'entrées et le dernier hachage.
  - `@negative` : on retouche successivement chaque champ couvert, on supprime une entrée, on en insère une ; chaque cas est détecté avec la bonne raison.
  - `@edge` : une chaîne vide ; une chaîne d'une seule entrée.
  - `@security` : une entrée re-signée avec une clé inconnue est détectée ; un attaquant qui recalcule tous les hachages en aval sans la clé est détecté par la signature.
- **Capacité du Brief** : § 7.4.

#### FR-005 : Quatre vocabulaires fermés (lot 3)
- **En tant que** récepteur, **je veux** qu'à chaque type corresponde un schéma JSON fermé, avec un contexte schema.org optionnel, **afin qu'**aucun texte libre ni champ inconnu n'entre.
- **Critères** :
  - `Chaque type appartient à un seul des quatre vocabulaires : commandes ADCON, événements ADCON, commandes OPCON, événements OPCON.`
  - `Une charge avec un champ inconnu, une chaîne hors forme ou un type non déclaré est refusée avant tout traitement.`
- **Classes de tests** :
  - `@happy` : chaque type de la tranche est validé par son schéma.
  - `@negative` : un champ en trop (`additionalProperties`), un mauvais type, une énumération hors liste.
  - `@edge` : le champ de contexte schema.org présent ou absent ; une version de type inconnue.
  - `@security` : une charge contenant une instruction en langage naturel dans un champ est refusée par la forme (aucun champ de texte libre n'existe) ; un événement OPCON émis sur un type ADCON est refusé.
- **Capacité du Brief** : § 7.2, § 7.3.

#### FR-006 : Jetons courts et plafond le plus strict (lot 4, DoD 2)
- **En tant que** récepteur, **je veux** vérifier moi-même la signature, la portée et le niveau du jeton dont seul l'identifiant voyage **afin de** ne jamais faire confiance à des droits transportés.
- **Critères** :
  - `Étant donné une commande accompagnée d'un jeton Keycloak valide, de portée et de niveau suffisants, alors elle est acceptée.`
  - `Étant donné un jeton expiré, de signature invalide, hors portée ou de niveau insuffisant, alors la commande est refusée par une erreur typée et le refus est journalisé sans le jeton.`
  - `Le plafond effectif est le plus strict entre celui du rôle et celui de l'entité.`
  - `Étant donné un jeton non expiré dont la session a été révoquée dans Keycloak, alors toute commande qui le porte est refusée (jeton_revoque).` *(v0.2, I-2, décision du PO : port de révocation ; mécanisme Keycloak `[à confirmer]`)*
- **Classes de tests** :
  - `@happy` : un jeton d'associé valide.
  - `@negative` : un jeton expiré, mal signé, hors portée, de niveau trop bas, ou absent.
  - `@edge` : un jeton qui expire pendant le traitement ; un décalage d'horloge à la borne de tolérance.
  - `@security` : un jeton émis par un autre royaume ; le rejeu d'un identifiant de jeton déjà révoqué ; un jeton d'agent sur une commande réservée à un humain (FR-010 à FR-014).
- **Capacité du Brief** : § 7.2.

### Module : Rôle d'associé

Rattachement des types aux chaînes `[hypothèse à valider en phase B]` :

| Type | Commande | Fait | Chaîne |
|---|---|---|---|
| Proposition de RFC | `associe.rfc.Proposer` | `associe.rfc.Proposee` | ADCON |
| Consentement | `associe.rfc.Consentir` | `associe.rfc.ConsentementDonne` | ADCON |
| Objection | `associe.rfc.Objecter` | `associe.rfc.ObjectionLevee` | ADCON |
| Signal de conflit | `associe.conflit.Signaler` | `associe.conflit.Signale` | OPCON |
| Décision d'escalade | `associe.conflit.DeciderEscalade` | `associe.conflit.EscaladeDecidee` | ADCON (la décision ouvre la chaîne administrative) *(v0.2, I-3)* |

#### FR-010 : Proposer une RFC
- **En tant qu'**associé, **je veux** ouvrir une proposition de RFC **afin de** poser une question aux humains avant qu'elle soit tranchée.
- **Critères** : `La proposition porte un sujet de forme fermée (référence à un objet ou à une doctrine), jamais un corps de texte ; le corps éventuel vit hors du bus et n'est référencé que par son empreinte.` `[hypothèse à valider]`
- **Classes de tests** : `@happy` proposition acceptée et auditée · `@negative` sujet hors forme · `@edge` deux propositions sur le même sujet · `@security` un jeton d'agent ne peut que **préparer** (ce n'est pas un acte) : la commande `Proposer` exige un acteur humain `[hypothèse à valider : un agent rédige la RFC, l'humain la propose]`.
- **Capacité du Brief** : § 7.2.

#### FR-011 : Consentir
- **Critères** : `Un associé consent à une proposition ouverte ; un second consentement du même associé sur la même proposition n'a pas de second effet.`
- **Classes de tests** : `@happy` consentement audité · `@negative` proposition inconnue ou close · `@edge` doublon (DoD 5) · `@security` **un agent ne consent jamais** : un jeton d'agent est refusé, même avec la portée.
- **Capacité du Brief** : § 7.2.

#### FR-012 : Objecter
- **Critères** : `Une objection porte un motif dans la liste fermée (altérité, réversibilité, doctrine) et une référence ; tout autre motif est refusé.`
- **Classes de tests** : `@happy` objection recevable auditée · `@negative` motif hors liste · `@edge` objection puis consentement du même associé `[hypothèse à valider : le dernier acte l'emporte, ou l'objection doit être levée explicitement]` · `@security` jeton d'agent refusé ; aucun champ de commentaire.
- **Capacité du Brief** : § 7.2.

#### FR-013 : Signaler un conflit (OPCON)
- **Critères** : `Un signal de conflit est un fait OPCON audité ; il n'entraîne aucun fait ADCON par lui-même.`
- **Classes de tests** : `@happy` signal audité et visible dans le contrat de vue comme « en attente de décision » · `@negative` référence hors forme · `@edge` deux signaux identiques (idempotence) · `@security` aucun abonné ne transforme automatiquement un signal en RFC (test qui l'affirme).
- **Capacité du Brief** : § 7.3, § 7.5.

#### FR-014 : Décider une escalade (DoD 6)
- **En tant que** personne qui tranche, **je veux** décider qu'un conflit passe en RFC **afin que** l'escalade existe seulement par une décision humaine nommée.
- **Critères** : `Étant donné un conflit signalé, quand un humain décide l'escalade, alors le fait EscaladeDecidee porte son identité (acteur et rôle de l'enveloppe) et l'identifiant du conflit, et c'est seulement ensuite qu'une proposition de RFC peut citer ce conflit.`
- **Classes de tests** : `@happy` décision nommée, auditée, suivie d'une proposition · `@negative` décision sur un conflit inconnu ou déjà tranché · `@edge` deux décisions concurrentes (une seule gagne) · `@security` jeton d'agent refusé ; une proposition de RFC qui cite un conflit non escaladé est refusée.
- **Capacité du Brief** : § 7.5.

### Module : Vue

#### FR-020 : Contrat de vue en lecture seule (R1)
- **En tant que** cockpit (produit Foyer), **je veux** lire une projection de forme fermée des faits et de l'état de la chaîne **afin d'**afficher la boucle sans être un passage obligé.
- **Critères** :
  - `La projection n'expose que des valeurs de forme fermée : type, date, chaîne, version, identifiant d'objet, rôle, résultat de la dernière vérification. Ni nom de personne, ni identifiant de jeton, ni charge brute.` `[hypothèse à valider : l'acteur s'affiche-t-il par son rôle seul ?]`
  - `Couper la vue ne change rien aux échanges entre modules.`
- **Classes de tests** : `@happy` un fait apparaît dans la projection · `@negative` une requête d'écriture sur la vue est refusée · `@edge` projection vide ; chaîne rompue affichée comme telle · `@security` aucune donnée personnelle dans la projection ; la vue n'a aucun accès au bus de commandes.
- **Côté cockpit** : une proposition rédigée pour l'humain, appliquée par lui dans Foyer s'il le veut.
- **Capacité du Brief** : § 7.1.

### Module : Terrain (IaC)

#### FR-030 : Terrain Kustomize cloisonné (DoD 3)
- **Critères** : `Un espace de noms par famille (confiance, données, OS, applicatifs) ; une politique réseau qui refuse tout par défaut ; chaque ouverture est nommée et documentée ; un test lancé dans le cluster tente un flux non déclaré et constate qu'il échoue.`
- **Classes de tests** : `@happy` chaque flux déclaré passe · `@negative` chaque flux non déclaré de la matrice échoue · `@edge` résolution DNS interne permise, sortie internet refusée · `@security` l'OS n'atteint pas OpenBao hors de son chemin déclaré ; Garage n'est pas joignable depuis l'OS sauf ouverture nommée.
- **Prérequis à confirmer** : le CNI par défaut de k3d (flannel) n'applique pas les politiques réseau. Il en faut un qui le fasse. `[à confirmer : k3s embarque un contrôleur de politiques réseau, à vérifier dans sa documentation]`
- **Capacité du Brief** : § 7.6.

#### FR-031 : Socle Helm et chart de l'OS (DoD 4)
- **Critères** : `Le chart de l'OS dépend du chart de bibliothèque versionné du socle. Le socle impose les ressources, un réseau sortant borné, un compte de service sans droits superflus, un conteneur non root en lecture seule et des secrets venus d'OpenBao. Un test de rendu refuse tout chart d'OS qui affaiblit l'un de ces garde-fous.`
- **Classes de tests** : `@happy` le chart de l'OS rend et passe · `@negative` un chart d'essai qui retire une limite, lance en root, ouvre la sortie ou met un secret en valeur est refusé · `@edge` l'OS durcit une règle (permis) · `@security` le test lit le rendu final, pas les valeurs : une surcharge par un `values` imbriqué est aussi détectée.
- **Capacité du Brief** : § 7.6.

#### FR-032 : Briques par Flux
- **Critères** : `Flux réconcilie depuis Git le terrain Kustomize, OpenBao, Keycloak, CloudNativePG, Garage et la release Helm de l'OS ; un changement dans Git est appliqué sans commande manuelle.`
- **Classes de tests** : `@happy` réconciliation complète · `@negative` un manifeste invalide bloque sa Kustomization sans casser les autres · `@edge` premier démarrage à vide · `@security` aucun secret en clair dans les manifestes (SOPS ou OpenBao, valeurs fictives).
- **Capacité du Brief** : § 7.6.

#### FR-033 : Reconstruction et restauration (DoD 7)
- **Critères** : `Depuis un poste vierge muni de Git : une commande lève le cluster, Flux réconcilie, CloudNativePG restaure la base depuis son archive dans Garage, et la chaîne d'audit restaurée est vérifiée intacte.`
- **Classes de tests** : `@happy` reconstruction + restauration + chaîne verte · `@negative` archive absente : échec explicite, pas de base vide silencieuse · `@edge` restauration au point d'une entrée donnée · `@security` les identifiants d'archive viennent d'OpenBao ou de SOPS, jamais du dépôt en clair.
- **Prérequis à confirmer** : la procédure de restauration d'OpenBao (instantané) et de CloudNativePG (archive vers un stockage S3) dans leurs documentations.
- **Capacité du Brief** : § 7.6.

#### FR-034 : Ni secret ni donnée personnelle (DoD 8)
- **Critères** : `Le gate secrets est vert sur tout le dépôt ; un test lit les journaux et les métriques d'un parcours complet et n'y trouve ni jeton, ni clé, ni donnée personnelle fictive semée exprès.`
- **Classes de tests** : `@happy` parcours complet propre · `@negative` un secret semé dans un fichier d'essai fait échouer le gate · `@edge` un message d'erreur qui inclurait une charge est tronqué à sa forme · `@security` les traces OpenTelemetry n'ont pas d'attribut nominatif `[hypothèse à valider : OpenTelemetry n'est pas exigé par un lot ; l'identifiant de trace suffit pour la tranche]`.
- **Capacité du Brief** : contraintes § 14.

## 7. Exigences non fonctionnelles

| Domaine | Exigence | Mesure |
|---|---|---|
| Sobriété | aucune dépendance ni service qu'un lot n'exige | revue de `Cargo.toml` et des manifestes ; chaque ajout cite son lot |
| Mémoire | le terrain complet tient dans la machine de 16 Go, avec des limites strictes par espace de noms | somme des limites ≤ `[hypothèse à valider : 10 Go]` ; mesure à la première levée |
| Latence | une commande donne son fait audité en moins de `[hypothèse à valider : 500 ms]` au 95ᵉ centile en local | test de charge léger |
| Sécurité | `unsafe` interdit ; `cargo deny` vert ; images analysées ; SBOM | gates plancher |
| Disponibilité | aucune (une seule machine), assumé (limite de la RFC) | — |
| Conformité | aucune donnée réelle | revue |
| Transmissibilité | un associé qui n'a pas écrit le code reconstruit seul avec `README` et `AGENTS.md` | preuve de l'associé (DoD 7) |

## 8. Frontend UX

Hors scope (archétype api-first ; la vue est le cockpit, produit Foyer).

## 9bis. Contrat API (OpenAPI)

Écrit avant le code par l'architecte (`docs/contrat/openapi.yaml`), source de vérité des tests de contrat. Points d'entrée pressentis :

| Méthode | Chemin | Rôle | FR |
|---|---|---|---|
| POST | `/v1/commandes` | soumettre une commande (type, version, charge fermée, `message_id`) ; jeton porteur requis | FR-001, 002, 005, 006, 010 à 014 |
| GET | `/v1/faits` | lire la projection de vue, paginée, en lecture seule | FR-020 |
| GET | `/v1/audit/{flux}/verification` | rejouer et vérifier une chaîne | FR-004 |
| GET | `/v1/schemas/{type}/{version}` | publier le schéma fermé d'un type | FR-005 |
| GET | `/sante`, `/pret` | sondes | — |

Erreurs : un code par refus (jeton, portée, niveau, schéma, doublon, conflit de version, signature), sans écho de la charge.

## 9. Documentation vivante (tests de contrat)

Flux critiques, chacun un scénario BDD et un test de contrat rejoué contre le binaire déployé :

1. Proposer → consentir → chaîne vérifiée → fait visible dans la vue.
2. Signaler un conflit → vue « en attente » → décision d'escalade nommée → proposition de RFC qui le cite.
3. Retouche en base → vérification « rompue ».
4. Jeton expiré, hors portée, d'agent → refus.
5. Doublon → un seul effet.

## 10. Modèle de données (PostgreSQL)

| Table | Colonnes clés | Contraintes |
|---|---|---|
| `audit_entrees` | `sequence`, `flux_type`, `flux_id`, `version`, `message_id`, `enveloppe` (jsonb), `hash_charge`, `hash_precedent`, `hash_entree`, `signature`, `cle_id` | `UNIQUE(flux_type, flux_id, version)`, `UNIQUE(message_id)` ; ajout seul (pas d'`UPDATE` ni de `DELETE` pour le rôle applicatif) |
| `messages_traites` | `message_id`, `recu_le`, `resultat` | clé primaire `message_id` (idempotence) |
| `vue_faits` | projection de forme fermée | reconstructible depuis `audit_entrees` |
| état des agrégats du rôle d'associé | propositions, conflits | `[hypothèse à valider : état reconstruit par repli des faits (event sourcing opt-in, ADR-008) ou table d'état]` |

Migrations réversibles (gate plancher).

## 11. Intégrations externes

Keycloak (OIDC, clés publiques du royaume), OpenBao (transit : signer, vérifier ; secrets), CloudNativePG (base, archive), Garage (S3 : archive de la base, buckets séparés). Aucune intégration hors du cluster.

## 12. Contraintes et hypothèses

- Les deux RFC restent des brouillons ; ce PRD n'en adopte rien.
- Les rattachements ADCON/OPCON, le sens de « consentement » et « objection », et les termes juridiques sont à confirmer en phase B.
- La machine de sonde (7 Go) ne prouvera pas O7 ; la preuve vient des machines des associés.
- Points « à confirmer » ouverts (registre) : Kustomize/Helm dans les ADR de Sluis, verrouillage d'objets de Garage, restauration d'OpenBao et de CNPG, CNI à politiques réseau sous k3d, tenue en 16 Go.

## 13. Critères de succès MVP

Les neuf critères de la DoD de la lettre, chacun prouvé par un gate rejoué par `harness/ci.sh` (DoD 7 par les associés), puis une gate review Impact → Entreprise → Métier → Produit au verdict lexicographique.
