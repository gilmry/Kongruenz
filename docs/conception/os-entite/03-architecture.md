---
livrable: architecture
projet: Kongruenz, OS d'entité (l'entité et ses organes), au-dessus de l'OS d'associé
persona: 03-architecte (BMAD, TOGAF phases C-D)
version: 0.1
date: 2026-12-20
redige_par: agent (rôle conception-bmad, persona 03-architecte)
entree:
  - docs/conception/os-entite/01-product-brief.md v0.2 (validé par le PO le 2026-12-20, Q1 à Q10)
  - docs/conception/os-entite/02-prd.md v0.2 (validé par le PO le 2026-12-20, QP1 à QP6)
archetype: stateful api-first (inchangé ; couche 4 Frontend hors scope)
porte: release (ouverte au tag de clôture de la tranche, Q1)
livrables_lies:
  - docs/adr/ADR-022-os-entite-un-agregat-en-event-sourcing.md (proposé)
  - docs/contrat/openapi.yaml (0.4.0 aujourd'hui ; 0.5.0 écrit par la story E0.2, avant tout code du module)
  - docs/conception/03b-plan-vulnerabilites.md (inchangé, s'applique)
signature_humaine:
  nom: —
  role: PO
  date: —
statut: VALIDÉ par le PO le 2026-12-20, v0.2 (§ « Décisions du PO »)
---

# Architecture technique : l'OS d'entité de Kongruenz (v0.1)

*Livrable de l'architecte. Sept couches, données et flux, menaces, contrat, ADR. Ce document
**prolonge** l'architecture de la tranche (`docs/conception/03-architecture.md`, v0.2, validée) : ce
qui n'est pas redit ici est inchangé. Il ne code aucune règle de droit (Q2) ; les règles nommées du
brief (§ 10ter) restent hors du code. Les points irréversibles sont **listés en arbitrage** (§ 14),
aucun n'est tranché ici. L'ADR-022 est **proposé**, pas accepté.*

## Décisions du PO (2026-12-20)

- **ADR-022 accepté** tel quel (A-1 : un agrégat `Entite` en event sourcing sur l'audit chaîné).
- **A-2, A-3, A-5 acceptés** : noms des 22 types et du flux `entite.entite` figés à la story E0.2 ; seuls les trois crates `entite-*` s'ajoutent au binaire (V5) ; données fictives seulement pendant cette release. A-4 et A-6 : rien à trancher (aucune rupture ni migration prévue ; un test de non-rupture rouge reste un arrêt).
- **QA-1** : l'entité est constituée au dernier `ConstitutionConsentie` (état dérivé ; FR-E01 se prouve par la chaîne de faits).
- **QA-2** : toute personne ayant voix dans l'organe qui a décidé enregistre l'exécution d'une décision adoptée.
- **QA-3** : administrateurs initiaux pris parmi les fondateurs cités, liste vide admise.
- **QA-4** : le plafond d'un organe ne fait que descendre, borné en bas pour que l'organe ne se verrouille pas.
- **QA-5** : rattachement ADCON pour les 22 types.

## 0. Archétype et vue d'ensemble

**Archétype : stateful api-first, celui de la tranche, inchangé.** L'OS d'entité possède un état
persisté (l'histoire de l'entité, ses mandats, ses décisions) et n'a pas d'interface à lui : ses
consommateurs lisent le contrat (le cockpit Foyer, la ligne de commande, les tests). Passer en
*full-stack* ferait entrer une couche Frontend que le PRD exclut (§ 8 : la vue est le cockpit,
produit Foyer) ; passer en *stateless* est impossible (invariants sur un état). Les gates
conditionnels de l'archétype ne changent donc pas : migrations réversibles (`plancher`), contrat
(`contrat`), concurrence en `@edge`, abus du contrat en `@security`.

```
                    Keycloak (jetons courts, portées entite:*)      OpenBao (transit : signer)
                               │ JWKS                                        ▲
                               ▼                                             │
 personne ──HTTP──▶ [adaptateur HTTP de l'OS : associe-http]                 │
  (jeton)          vérifie le jeton, dépose l'habilitation sous son jti      │
                   POST /v1/commandes ── aiguillage par type ──┐             │
                                                               ▼             │
                         ┌──────────── entite-http (entrée des commandes de l'entité)
                         ▼
                 entite-application : relit l'habilitation, replie l'entité depuis l'audit,
                         │            calcule le plafond de la chaîne, juge par la table des actes
                         ▼
                 entite-domain (pur) : décide ── un fait ──▶ magasin d'audit du noyau
                                                             hache, signe, ajoute (audit_entrees)
                                                                     │
                                                                     ▼
                                              abonnés du processus : VueEntites (vérifie
                                              signature et chaînage avant d'appliquer)
                                                                     │
       cockpit, CLI (lecture seule) ◀── GET /v1/entites/{entite_id}[/decisions/{decision_id}]
```

Dépendances vers l'intérieur : `entite-domain` ne connaît que `kongruenz-kernel` (et `thiserror`) ;
`entite-application` connaît le domaine, le noyau et le contrat ; `entite-http` connaît
l'application ; seul le binaire `kongruenz-monolith` connaît à la fois l'adaptateur HTTP de la
tranche et le module d'entité. **L'OS d'associé ne dépend pas de l'OS d'entité**, ni l'inverse
(brief § 16) ; le déploiement consenti non plus. Le cockpit n'est sur aucun chemin d'écriture.

## 1. Placement du module dans l'ordre des couches

Un module `modules/entite`, sur le modèle exact du déploiement consenti (`modules/deploiement`,
stories L.2 à L.3b), le plus récent et le plus sobre des deux modules livrés :

| Couche | Crate | Contient | Dépend de |
|---|---|---|---|
| Domaine | `modules/entite/entite-domain` | l'agrégat `Entite` (organes, qualités de membre, mandats, décisions, voix), la **table des actes** (natures admises, effet selon la situation, gardes, source de chaque ligne), le plafond de la chaîne | `kongruenz-kernel`, `thiserror` (règle V2 du gate `verify`) |
| Cas d'usage | `modules/entite/entite-application` | un traitement par commande, le repli depuis l'audit, la table des portées, la vue `VueEntites` et sa lecture | `kongruenz-kernel`, `kongruenz-contrat`, `entite-domain`, `serde_json`, `thiserror`, `uuid` (toutes déjà au workspace) |
| Adaptateur primaire | `modules/entite/entite-http` | `prend(type)` et `executer(commande, émetteur…)` : l'entrée par la route des commandes existante | `entite-application`, `kongruenz-contrat`, `kongruenz-kernel` |
| Contrat | `crates/kongruenz-contrat` (existant) | les types de transport de l'entité, la table type → vocabulaire `table_vocabulaires_entite` | inchangé |
| Assemblage | `apps/kongruenz-monolith` (existant) | `PontEntite` (port `ModuleCommandes`) et `PontLectureEntite` (nouveau port de lecture), câblés aux **mêmes** habilitations, révocations, signataire, horloge et magasin d'audit que l'associé et le déploiement | + `entite-application`, `entite-http` |

**Pas de crate `entite-postgres`.** Comme le déploiement, l'entité persiste par le magasin d'audit
du noyau (`kongruenz-postgres`, port `MagasinAudit`), et sa vue est reconstruite au démarrage depuis
l'audit (§ 3). Aucune table d'état, donc aucun adaptateur de persistance propre.

**Points de contact avec l'existant, sans changement de comportement :**

- `associe-http` reçoit un port de lecture `LectureEntite` et deux routes `GET` (§ 9), exactement
  comme la story L.3b a ajouté `LectureDeploiement`. L'adaptateur HTTP de la tranche vit dans le
  crate de l'associé : c'est une **dette de nommage** connue (c'est l'adaptateur HTTP de l'OS, pas
  celui du seul associé), qu'on ne rembourse pas dans cette release.
- Les `match` exhaustifs sur `TypeMessage` et `Charge` de `associe-application`
  (`portee_exigee`) et de `deploiement-application` (`portees.rs`) reçoivent les nouvelles variantes
  dans leur bras `None` : c'est voulu (l'exhaustivité est la protection), et c'est la seule
  retouche de ces deux crates. Leurs tests et mutants restent verts (NFR-E11).
- **Règle V5** du gate `verify` : la liste des crates que le binaire peut lier s'élargit de
  `entite-domain`, `entite-application`, `entite-http`, et de rien d'autre. Le principe est décidé
  par le PO (QP6) ; la liste exacte est l'objet de l'arbitrage A-3 (§ 14) et de l'ADR-022.

## 2. Couche Domain *(SRP, DIP ; racine : Ubuntu)*

### 2.1 Un seul agrégat : l'entité

**Décision proposée (ADR-022) : un agrégat racine `Entite` par entité, un flux d'audit par entité
(`entite.entite/{entite_id}`), dont les organes, qualités de membre, mandats, décisions et voix sont
des entités internes.** Raison : les invariants qui comptent traversent ces objets (une voix n'est
admise que sous un mandat ouvert **à cet instant** ; un enregistrement d'admission cite une décision
adoptée et close **de la même entité**). Les mettre dans une seule frontière de cohérence donne :

- l'ordre exact par la version du flux : « le mandat était-il ouvert au moment de la voix ? » se
  rejoue sans horloge, sur la seule chaîne ;
- la concurrence par le contrôle optimiste déjà en place (`UNIQUE(flux_type, flux_id, version)`) :
  deux constats concurrents, un seul gagne (FR-E12), une voix concurrente à la clôture de son
  mandat est jugée avant ou après, jamais entre ;
- une seule chaîne à vérifier pour « l'histoire de l'entité a-t-elle été touchée ? » (FR-E31) ;
- aucun verrou en mémoire ni dépendance de plus.

Coût accepté : deux personnes qui votent au même instant, l'une reçoit `409 conflit_de_version` et
renvoie sa voix (même comportement que deux consentements simultanés sur une RFC). Le repli relit
tout le flux à chaque commande : à l'échelle visée (deux associés, quelques décisions par mois),
c'est négligeable ; un instantané signé s'ajoutera le jour où la mesure (NFR-E13) le demandera
(YAGNI). L'alternative à deux agrégats est décrite dans l'ADR-022.

### 2.2 Entités internes et value objects

| Objet | Identité | Contenu (forme fermée seulement) |
|---|---|---|
| `Entite` | `entite_id` (UUID fourni par le proposant, opaque) | situation (`absente`, `en_constitution`, `constituee`), forme courante et ses versions, plafond de l'entité, fondateurs cités et leurs consentements, deux organes, organe désigné |
| `Forme` (value object) | — | `pays` ∈ {`be`}, `type` ∈ {`asbl`} (Q10) ; une `version` entière, 1 à la constitution, +1 à chaque réécriture |
| `Organe` | `organe_id` (UUID) | `type` ∈ {`assemblee_generale`, `organe_administration`} (exactement un de chaque, FR-E03), plafond propre dans l'agrégat (absent = celui de l'entité) ; la vue rend toujours la valeur effective (§ 9.2, décision du PO du 2026-12-22) |
| `QualiteDeMembre` | `qualite_id` (UUID) | `personne`, ouverte à la version *v*, close à la version *w* ou ouverte |
| `Mandat` | `mandat_id` (UUID) | `personne`, `organe_id` (organe d'administration seulement, QP3), ouvert à *v*, clos à *w* ou ouvert |
| `DecisionOrgane` | `decision_id` (UUID) | `organe_id`, `objet` (liste fermée, § 2.4), `corrige` (décision antérieure, facultatif), état (`proposee`, `close`), voix, résultat constaté |
| `Voix` (value object) | (décision, titre) | `valeur` ∈ {`pour`, `contre`, `abstention`}, `titre` sous lequel elle est exprimée |
| `Titre` (value object) | — | ce qui donne voix dans un organe : `qualite_de_membre` (assemblée générale, QP3) ou `mandat` (organe d'administration) ; un identifiant de qualité ou de mandat |
| `Personne` (value object) | — | identifiant opaque, le sujet d'un jeton du royaume (`ActeurId` du noyau, même forme) ; jamais un nom (Q9) |

Les dates ne sont **jamais** fournies par le client : la date d'un fait est `survenu_le` de son
enveloppe (horloge du serveur), et l'ordre est la version du flux. Une ouverture ou une clôture
« antidatée » n'est donc pas exprimable.

### 2.3 Invariants structurels (et seulement eux)

Chaque invariant est une ligne ou une garde de la **table des actes** (`entite-domain/src/regles.rs`,
sur le modèle de `deploiement-domain/src/regles.rs`) : changer une règle, c'est changer une ligne.
Aucun ne porte un nombre légal ni la compétence d'un organe.

| # | Invariant | Source |
|---|---|---|
| I-1 | Tout acte (les onze commandes) n'est admis que d'une nature `Personne` ; l'exigence `personne_seulement` du noyau est tirée de la table, sans seconde source | brief inv. 1 ; NFR-E01 ; ADR-012 § 4 |
| I-2 | L'identifiant de l'entité ne change jamais ; aucun fait ne porte un autre `entite_id` que celui de son flux | FR-E02 ; Q8 |
| I-3 | Une entité `en_constitution` n'accepte que les consentements de ses fondateurs cités ; elle est `constituee` au consentement du dernier d'entre eux ; aucun nombre minimal de fondateurs (un seul est admis) | QP1 ; FR-E01 `@edge` |
| I-4 | Un consentement n'est admis que d'un fondateur cité, une fois (le second est sans effet) | FR-E01 `@security` |
| I-5 | Les administrateurs initiaux sont pris parmi les fondateurs cités `[hypothèse à valider, question QA-3]` ; aucun minimum (liste vide admise) | FR-E06 hyp. ; RP3 |
| I-6 | Exactement deux organes typés, un de chaque type ; l'organe désigné est l'un d'eux, fixé à la constitution, et ne déclenche rien | FR-E03 ; Q4 |
| I-7 | Une personne a au plus une qualité de membre **ouverte** ; une personne retirée puis réadmise a deux qualités distinctes | FR-E04 |
| I-8 | Une personne a au plus un mandat ouvert par organe ; un mandat ne s'ouvre que dans l'organe d'administration | FR-E06 ; QP3 |
| I-9 | Voter, proposer, constater dans un organe exige un **titre ouvert dans cet organe, appartenant à l'acteur de l'enveloppe**, à la version courante du flux : qualité de membre ouverte pour l'assemblée générale, mandat ouvert pour l'organe d'administration | brief inv. 2 ; QP3 ; FR-E10 à E12 |
| I-10 | Une voix par titre et par décision : la même valeur renvoyée est sans effet, une valeur différente est refusée (la première voix est définitive) | QP5 ; FR-E11 |
| I-11 | Une décision `close` n'accepte plus ni voix ni constat ; le résultat constaté ne se modifie pas, une correction est une nouvelle décision qui cite la première (`corrige`) | brief inv. 4 ; FR-E12 |
| I-12 | Le résultat constaté est tracé à côté des voix, **jamais comparé** à elles ; aucune commande ni abonné ne produit un résultat sans constat humain ; aucune décision ne se clôt par le temps | Q5 ; FR-E13 |
| I-13 | Un enregistrement (admettre, retirer, ouvrir, clore, réécrire la forme, durcir) cite une décision **de la même entité**, `close`, au résultat `adoptee`, dont l'objet est identique champ à champ à l'enregistrement ; une décision ne s'exécute qu'une fois ; la compétence de l'organe n'est pas jugée | QP2 ; FR-E04 à E07, E21 |
| I-14 | Le plafond d'un organe est au plus celui de l'entité (une fille durcit, jamais n'affaiblit) et au moins le niveau requis par les commandes de l'organe (sinon l'organe se verrouillerait sans retour) ; une fois durci, il ne remonte pas dans cette release `[hypothèse à valider, question QA-4]` | Q6 ; FR-E21 ; brief inv. 5 |
| I-15 | Le retrait d'un membre ne clôt aucun mandat et n'en exige pas la clôture ; le retrait du dernier membre et la clôture du dernier mandat sont admis | FR-E05, E07 `@edge` |
| I-16 | Aucune charge en texte libre ; aucune valeur ne vient d'un champ non fermé | brief inv. 8 ; NFR-E06 |

**Ce qui n'est pas un invariant, volontairement** (et que les scénarios `@edge` prouvent absent,
RP1) : un minimum de membres ou d'administrateurs, un quorum, une majorité, un délai, une
compétence d'organe, une durée de mandat, un montant.

### 2.4 Objets d'une décision (liste fermée, FR-E10)

| `objet.type` | Champs | Enregistrement qui l'exécute |
|---|---|---|
| `admettre_membre` | `personne`, `qualite_id` | `AdmettreMembre` |
| `retirer_membre` | `qualite_id` | `RetirerMembre` |
| `ouvrir_mandat` | `organe_id`, `personne`, `mandat_id` | `OuvrirMandat` |
| `clore_mandat` | `mandat_id` | `CloreMandat` |
| `reecrire_forme` | `forme` (`be` / `asbl`, QP4) | `ReecrireForme` |
| `durcir_plafond` | `organe_id`, `plafond` | `DurcirPlafond` |
| `reference` | `reference` (le type `Reference` existant du contrat ; espace `document` et empreinte d'un document hors du bus) | aucun : la décision est son propre effet |

Les identifiants de la qualité ou du mandat à créer sont choisis **dès la proposition** : ainsi
l'objet décidé et l'objet enregistré sont le même, champ à champ (I-13), sur le modèle de la cible
identique du déploiement (attente-l1, L1-3).

### 2.5 Événements (faits) du domaine

Une commande → un fait, dont la charge est celle de la commande (convention de la tranche,
`vocabulaires.rs`). Onze commandes, onze faits, tous dans le flux `entite.entite` :

| Commande | Fait | Effet sur l'agrégat |
|---|---|---|
| `ProposerConstitution` | `ConstitutionProposee` | entité `en_constitution` : forme v1, plafond, fondateurs cités, organes, organe désigné, administrateurs initiaux |
| `ConsentirConstitution` | `ConstitutionConsentie` | consentement du fondateur ; au dernier, l'entité passe `constituee`, une qualité de membre s'ouvre par fondateur et un mandat par administrateur initial `[question QA-1 : état dérivé ou fait distinct]` |
| `AdmettreMembre` | `MembreAdmis` | qualité ouverte |
| `RetirerMembre` | `MembreRetire` | qualité close |
| `OuvrirMandat` | `MandatOuvert` | mandat ouvert |
| `CloreMandat` | `MandatClos` | mandat clos |
| `ReecrireForme` | `FormeReecrite` | forme version *n*+1, la *n* reste lisible |
| `DurcirPlafond` | `PlafondDurci` | plafond de l'organe abaissé |
| `ProposerDecision` | `DecisionProposee` | décision `proposee` |
| `Voter` | `VoixExprimee` | voix sous un titre |
| `ConstaterResultat` | `ResultatConstate` | décision `close`, résultat tracé |

Les identifiants des qualités et mandats ouverts à la constitution sont fournis dans
`ProposerConstitution` (même raison qu'au § 2.4).

### 2.6 Plafond de la chaîne, sans toucher au noyau

Le noyau calcule déjà `effectif = min(niveau du jeton, plafond du rôle, plafond de l'entité)`
(`Plafonds { role, entite }`, ADR-012 § 3). L'OS d'entité **replie** la chaîne parent → fille avant
de l'appeler : `Plafonds.entite = min(plafond de l'entité, plafond de l'organe concerné)`. Le
noyau ne change ni de type ni de comportement ; l'associé et le déploiement gardent leur constante
(`Niveau(3)`, FR-E20). L'organe concerné est celui de la décision (proposer, voter, constater) ou
de la décision citée (enregistrements) ; pour les actes de constitution, c'est le plafond proposé.
Le plafond est **relu** de l'agrégat replié, jamais pris de l'enveloppe (ADR-012 § 2). La fonction
`plafond_de_chaine` est pure et testée par propriétés (`proptest`, déjà au workspace) : le résultat
n'excède aucun maillon et égale l'un d'eux.

## 3. Couche Application *(ISP, OCP, DRY)*

**Ports utilisés, tous existants** : `MagasinAudit` et `LectureAudit` (noyau, adaptateur
`kongruenz-postgres`), `Habilitations`, `Revocations`, `Signataire`, `Clock`, et le trousseau
(`Trousseau`) pour la vérification à la réception. **Aucun port nouveau au noyau.** Un seul port
nouveau, côté adaptateur HTTP : `LectureEntite` (§ 1).

**Traitement d'une commande** (ordre du déploiement, `deploiement-application/src/service.rs`) :
forme (type de l'entité, vocabulaire, charge du type, concordance type ↔ charge) ; habilitation
relue par `jti`, revérifiée avec la portée de la commande, la règle de nature tirée de la table et
le **plafond de la chaîne** (§ 2.6), puis confrontée aux révocations ; idempotence par
`message_id` ; repli de l'entité depuis le flux ; décision du domaine (table des actes, puis
gardes) ; enveloppe du fait (`cause` = la commande) ; scellé (haché, signé, ADR-011) ; ajout au
magasin d'audit avec le message traité, dans la même transaction ; puis remise aux abonnés du
processus. Les droits se jugent une première fois avant toute lecture du flux, sous le seul
plafond du rôle, puis une seconde après le repli, sous le plafond de l'entité, et l'idempotence se
lit ensuite ; aucune écriture n'a lieu avant que tout soit jugé.

**Bus de commandes.** La route `POST /v1/commandes` existante est le bus de commandes de la
tranche : elle aiguille sur le type (`ModuleCommandes::prend`), comme pour le déploiement. Aucun
nouveau point d'entrée en écriture.

**Bus d'événements.** Le fait audité (`FaitAudite`) est remis aux abonnés du processus ; le seul
abonné est `VueEntites`, qui **vérifie hachage, signature et chaînage** avant d'appliquer (SEC-012,
inchangé), refuse et compte un fait qui échoue, ignore les faits d'un autre flux. Aucun abonné ne
produit de commande : personne ne transforme le silence en décision (I-12, test qui l'affirme,
comme FR-013 de la tranche). La projection de l'associé (`GET /v1/faits`) ignore les faits de
l'entité, comme elle ignore ceux du déploiement (attente-l3b, L3b-2).

**Audit chaîné signé.** Inchangé : chaque fait est une entrée d'`audit_entrees` sous
`flux_type = entite.entite`, chaînée, signée par OpenBao transit en grappe, vérifiable par
`GET /v1/audit/entite.entite/{entite_id}/verification`. Signataire indisponible : rien n'est écrit
(NFR-E03).

**Vue.** `VueEntites` garde en mémoire, par entité, des valeurs de forme fermée (identifiants
opaques, types, états, versions, dates de fait) ; elle est reconstruite au démarrage par rejeu de
l'audit (`rejouer`, comme `VueDeploiements`) : la vue n'est jamais une source. `LectureEntites`
sert les deux routes de lecture et joint l'état de la chaîne de l'entité, vérifiée à l'instant de
la lecture.

**Jetons et portées.** Le rôle du jeton reste `associe` (Q7 : « membre » et « administrateur » sont
des **qualités dans l'entité**, lues dans l'agrégat, pas des rôles du royaume). Portées nouvelles,
au format du déploiement :

| Portée | Commandes | Nature | Niveau requis |
|---|---|---|---|
| `entite:constituer` | `ProposerConstitution`, `ConsentirConstitution` | `Personne` | celui de la tranche, `Niveau(1)` `[hypothèse à valider, ADR-012 § 5]` |
| `entite:proposer` | `ProposerDecision` | `Personne` | idem |
| `entite:voter` | `Voter` | `Personne` | idem |
| `entite:constater` | `ConstaterResultat` | `Personne` | idem |
| `entite:enregistrer` | `AdmettreMembre`, `RetirerMembre`, `OuvrirMandat`, `CloreMandat`, `ReecrireForme`, `DurcirPlafond` | `Personne` | idem |
| *(aucune)* | lectures `GET /v1/entites/…` | toute nature, lecture seule | — |

La portée dit qu'un jeton **peut utiliser** l'OS d'entité ; le titre (§ 2.3, I-9) dit si cette
personne **a voix** dans cet organe. Les deux sont exigés. Aucun client d'agent ni de service du
royaume de test ne reçoit une portée `entite:*` ; et même s'il la recevait, la nature est refusée
au domaine (NFR-E01). Relever le niveau requis d'un acte est un changement de politique, réversible.

## 4. Couche Infrastructure backend *(LSP, DIP)* · persistance

- **Base** : la base de l'OS (`os-pg`, CNPG) ; tables `audit_entrees` et `messages_traites`
  existantes. Aucune contrainte de `flux_type` n'énumère les flux : le nouveau flux s'y écrit tel
  quel.
- **Migrations : aucune.** Ni table, ni colonne, ni index. Si une story en découvrait le besoin
  (un index de lecture par flux, par exemple), elle serait **additive** avec sa descente (gate
  `plancher`, NFR-E12), et toute migration non additive serait un arrêt (§ 14).
- **Rôle applicatif** : `kongruenz_app`, inchangé : `SELECT` et `INSERT` seulement ; ni `UPDATE`,
  ni `DELETE`, ni `TRUNCATE` (ADR-011 § 3). Les migrations restent jouées par le propriétaire.
- **Persistance de l'état : event sourcing** (ADR-011 § 4, étendu à l'entité par l'ADR-022) : pas
  de table d'état en double ; l'état est le repli du flux. C'est le choix irréversible de la couche
  (arbitrage A-1).
- **Dépendances : aucune nouvelle.** Tout ce qu'utilisent les trois crates est déjà au workspace
  et dans `ADR-016` (`serde_json`, `thiserror`, `uuid` ; `proptest` en développement).

## 5. Couche Frontend

Hors scope (archétype). Le cockpit lit les routes de lecture ; une proposition de lecture côté
cockpit sera rédigée pour l'humain en fabrication, comme pour la tranche, jamais appliquée par un
agent dans Foyer.

## 6. Couche IaC · livraison en grappe (QP6)

- **Même binaire, même image, même chart.** Le module est lié au binaire `kongruenz-monolith` ;
  l'image de l'OS est celle du `Containerfile` de la racine (`harness/image-os.sh`), analysée par
  le plancher (Trivy, nomenclature). Le chart `deploiement/applicatif/os-associe` **hérite du socle
  Helm** (`deploiement/applicatif/socle`, gabarits non assouplissables) et **ne change pas** : pas
  de nouveau `Deployment`, pas de nouveau Service, pas de valeur nouvelle. Le gate `rendu` le juge
  à l'identique.
- **Aucun flux réseau nouveau** : `deploiement/plomberie/flux.yaml` est inchangé ; l'OS parle déjà à
  `os-pg`, OpenBao et Keycloak. **Aucun secret nouveau.**
- **Royaume de test** : cinq portées `entite:*` ajoutées au modèle `harness/keycloak/royaume.json.modele`
  et accordées aux seules personnes fictives (jamais au client d'agent) ; configuration versionnée,
  réversible.
- **Livraison** : `bash harness/livrer-local.sh` rejoue en plus les flux de l'entité contre l'OS
  livré (`harness/flux-os.py` étendu : constitution, décision complète, refus d'un jeton d'agent,
  durcissement puis affaiblissement refusé), puis la recherche de secrets et de données
  personnelles dans les journaux et les métriques (`harness/journaux-propres.sh`, NFR-E08) sur ce
  parcours. Mémoire : inchangée à l'ordre de grandeur près (RP7).
- **Dette de nommage** : le chart, l'étiquette `app.kubernetes.io/name: os-associe` et l'espace `os`
  portent désormais deux OS. Renommer toucherait la plomberie et ses politiques : hors release.

**Mapping ISO 27001 → IaC, delta** (le reste : architecture de la tranche § 5)

| Contrôle | Ce que l'OS d'entité ajoute |
|---|---|
| A.5.15 / A.8.3 contrôle d'accès | portées `entite:*` + titre lu dans l'agrégat + plafond de la chaîne (fille ≤ parent) |
| A.5.9 inventaire | aucun actif nouveau ; une ligne de données nouvelle (§ 8) |
| A.8.15 journalisation | faits de l'entité dans l'audit chaîné signé ; journaux sans charge ni personne (SEC-020) |
| A.8.9 configuration | portées dans le modèle du royaume, versionné |

## 7. Couche CI/CD · gates touchés

Aucun gate nouveau. Les commandes restent celles d'`AGENTS.md`, rejouées par `bash harness/ci.sh`.

| Gate | Ce qui change |
|---|---|
| `verify` | V2 juge `entite-domain` (pur) ; **V5 élargie** aux trois crates (arbitrage A-3), le libellé de la règle et d'`AGENTS.md` suivent ; V1 formate les nouveaux crates |
| `lint`, `unit` | trois crates de plus, jugés dès le squelette (story E0.1) ; propriétés du plafond de chaîne ; concurrence (`@edge`) sur le magasin en mémoire |
| `contrat` | schémas et exemples de l'entité ; **test de non-rupture contre 0.4.0** (§ 9.4) ; exclusivité deux à deux des charges |
| `mutants` | mutants déclarés des § 11, avec leur CWE (clé `cwe` du catalogue, lue par la veille de Foyer, ignorée par le gate) |
| `doc-vivante` | `docs/vivante/os-entite.feature` : les sept flux du PRD § 9, chacun lié à un test |
| `a-confirmer` | la liste des règles nommées (`docs/domaine/regles-nommees.md`, story E6.1) a ses lignes à l'inventaire |
| `services` | la vue de l'entité reconstruite à l'identique au redémarrage sur PostgreSQL ; vérification de chaîne retouchée en base |
| `plancher` | inchangé dans ses règles ; il juge la nouvelle image (aucune migration, aucune dépendance) |
| `terrain`, livraison | flux de l'entité et journaux propres contre l'OS livré (QP6) |
| `rendu`, `l5`, `reconstruction`, `applications` | inchangés ; `reconstruction` relit des faits de l'entité si la preuve en contient, sans changement de règle |

## 8. Couche Monitoring & Sécurité

Pas de brique nouvelle (sobriété ; ADR-007 inchangé). Le compteur de refus par code reçoit les
nouveaux codes comme valeurs d'étiquette (aucune étiquette nominative). Plan de gestion des
vulnérabilités : `03b-plan-vulnerabilites.md` s'applique sans changement (même image, aucune
dépendance nouvelle) ; une faille qui toucherait le contrôle du titre ou du plafond monte d'un cran,
comme celles de la chaîne et des jetons (03b § 3).

## 9. Contrat API 0.5.0 · ajout seul (ADR-013)

### 9.1 Où et quand

Le fichier de contrat est `docs/contrat/openapi.yaml` (0.4.0 aujourd'hui), avec ses schémas fermés
`docs/contrat/schemas/` et ses exemples. **La version 0.5.0 est écrite par la story E0.2, première
story après le squelette et avant tout code de domaine** : le code rejoint le fichier, jamais
l'inverse (ADR-013 § 1). Ce paragraphe en fixe le contenu ; l'ADR-013 en fixe la matérialisation
(annotation par schémas écrits à la main, types Rust `deny_unknown_fields`, pas de génération
depuis le code, pas de client généré, tests de contrat en CI). Pas d'ADR de matérialisation
nouveau : l'ADR-013 couvre l'entité telle quelle.

### 9.2 Ajouts

- **`TypeMessage`** : 22 valeurs `entite.entite.<Nom>` (§ 2.5), chacune avec son type parent
  (décision « type parent ») et son vocabulaire. Proposition : **ADCON** pour les 22
  (l'entité, ses organes et ses mandats relèvent du contrôle administratif) `[hypothèse à valider
  par le PO, comme A5 le prévoit pour chaque rattachement]`.
- **`FluxType`** : `entite.entite`.
- **Charges** (11, toutes `additionalProperties: false`, aucune chaîne libre) :

  | Charge | Champs requis |
  |---|---|
  | `ChargeProposerConstitution` | `entite_id`, `forme` {`pays`: `be`, `type`: `asbl`}, `plafond` (entier 1 à 3), `fondateurs` (1 à 16 `Personne`, uniques), `organes` {`assemblee_generale`, `organe_administration`} (UUID), `organe_designe` (type d'organe), `qualites` (une `qualite_id` par fondateur), `administrateurs_initiaux` (0 à 16 {`personne`, `mandat_id`}) |
  | `ChargeConsentirConstitution` | `entite_id`, `consentement`: const `consentir_constitution` |
  | `ChargeAdmettreMembre` | `entite_id`, `decision_id`, `titre`, `personne`, `qualite_id` |
  | `ChargeRetirerMembre` | `entite_id`, `decision_id`, `titre`, `qualite_id` |
  | `ChargeOuvrirMandat` | `entite_id`, `decision_id`, `titre`, `organe_id`, `personne`, `mandat_id` |
  | `ChargeCloreMandat` | `entite_id`, `decision_id`, `titre`, `mandat_id` |
  | `ChargeReecrireForme` | `entite_id`, `decision_id`, `titre`, `forme` |
  | `ChargeDurcirPlafond` | `entite_id`, `decision_id`, `titre`, `organe_id`, `plafond` |
  | `ChargeProposerDecision` | `entite_id`, `decision_id`, `organe_id`, `titre`, `objet` (oneOf du § 2.4) ; `corrige` facultatif |
  | `ChargeVoter` | `entite_id`, `decision_id`, `titre`, `voix` ∈ {`pour`, `contre`, `abstention`} |
  | `ChargeConstaterResultat` | `entite_id`, `decision_id`, `titre`, `resultat` ∈ {`adoptee`, `rejetee`, `sans_suite`} |

  `Personne` : la forme d'`ActeurId` du noyau (`^[A-Za-z0-9._:-]{1,128}$`). `Titre` :
  {`type` ∈ {`qualite_de_membre`, `mandat`}, `id` (UUID)}. `entite_id` est porté par toutes les
  charges : il désigne le flux sans lecture préalable. Les bornes (16 fondateurs) sont des limites
  de taille contre l'abus (CWE-770), pas une règle de droit `[hypothèse à valider : valeur]`.
  `qualites` est une liste de 1 à 16 UUID qui **suit l'ordre de `fondateurs`** : la *n*-ième
  qualité est celle du *n*-ième fondateur (précision du 2026-12-22, reprise en `description` au
  contrat).
- **Exclusivité des charges.** `Commande.charge` est un `oneOf` reconnu par sa forme (`Charge` est
  `#[serde(untagged)]`) : chaque nouvelle charge doit être **exclusive deux à deux** de toutes les
  autres (ensemble de champs requis distinct, champs inconnus refusés). Le gate `contrat` le prouve
  par un test dédié : l'exemple de chaque charge est refusé par chacun des autres schémas. Le cas
  d'usage vérifie en plus que le `type` de la commande et la variante de la charge concordent.
- **Lecture** (deux routes, même jeton que les autres lectures, sans portée ; inconnu ou hors
  forme : 404) :
  - `GET /v1/entites/{entite_id}` → `Entite` : `entite_id`, `situation`, `version`, `forme`
    {courante, versions (bornées)}, `plafond`, `organes` [{`organe_id`, `type`, `plafond`,
    `designe`}], `fondateurs` [{`personne`, `consenti`}], `qualites` [{`qualite_id`, `personne`,
    `ouverte_le`, `close_le`?}], `mandats` [{`mandat_id`, `organe_id`, `personne`, `ouvert_le`,
    `clos_le`?}], `decisions` [{`decision_id`, `organe_id`, `etat`}], `chaine`
    {`derniere_verification`, `resultat`} ; listes à `maxItems` (200).
    *Précisions du 2026-12-22 (renvoi du gardien de tags, E0.2), reprises en `description` au
    contrat :* `organes[].plafond` est **requis** et porte la valeur effective, celle de l'organe
    s'il est durci, sinon celle de l'entité (décision du PO) ; `forme.courante` et chaque élément de
    `forme.versions` portent {`version`, `pays`, `type`}, et `forme.versions` ne porte que les
    versions **anciennes**, jamais la courante ; `situation` vaut `en_constitution` ou
    `constituee`, jamais `absente` (une entité inconnue rend 404).
  - `GET /v1/entites/{entite_id}/decisions/{decision_id}` → `DecisionOrgane` : `decision_id`,
    `organe_id`, `objet`, `corrige`?, `etat`, `voix` [{`titre`, `valeur`, `version`}], `constat`
    {`resultat`, `titre`, `version`}?, `executee_a`? (version de l'enregistrement).
  Ni acteur d'enveloppe, ni `jti`, ni charge brute (comme `Deploiement`) ; qui a voté ou constaté
  se lit par le **titre** (mandat ou qualité, qui nomme la personne par son identifiant opaque).
- **Codes de refus** (ajout seul ; les existants servent partout où ils suffisent : `objet_inconnu`,
  `objet_clos`, `conflit_de_version`, `acteur_non_humain`, `nature_non_admise`, `hors_portee`,
  `niveau_insuffisant`, `schema_invalide`, `cible_differente` pour un objet enregistré différent de
  l'objet décidé) :

  | Code nouveau | Sens |
  |---|---|
  | `sans_titre` | l'acteur ne tient pas de titre ouvert qui lui donne voix pour cet acte dans cet organe (ou n'est pas un fondateur cité) |
  | `voix_deja_exprimee` | une seconde voix différente sur la même décision (QP5) |
  | `decision_non_adoptee` | la décision citée n'est pas close au résultat `adoptee`, ou déjà exécutée |
  | `plafond_affaibli` | le plafond demandé est plus lâche que celui de l'entité, ou sous le niveau requis |
  | `titre_deja_ouvert` | invariants I-7 et I-8 : la qualité ou le mandat est déjà ouvert pour cette personne (jugé à la proposition et à l'enregistrement, QS-2) — *amendement du 2026-12-20, table des refus des stories v0.2 (C-3)* |
  | `organe_inadmis` | un mandat demandé dans un organe qui n'en porte pas (l'assemblée générale, QP3) — *amendement du 2026-12-20, C-3* |

### 9.3 Ce qui ne change pas

Aucun type, champ, valeur, code, route, paramètre ou statut de 0.4.0 ne change ni ne disparaît.
`Fait.role` reste `[associe]` et `PageFaits.chaine` garde son sens (ne rejoue que les flux de
l'associé). Les routes existantes (`/v1/commandes`, `/v1/audit/…/verification`,
`/v1/schemas/{type}/{version}`) servent l'entité par l'extension de leurs énumérations, selon le
précédent accepté de 0.3.0 et 0.4.0 (ajout de valeurs à `TypeMessage`, `FluxType` et
`Refus.code`).

### 9.4 Test de non-rupture contre 0.4.0 (NFR-E05)

Une copie figée du contrat 0.4.0 entre au dépôt (`docs/contrat/reference/openapi-0.4.0.yaml`) avec
son empreinte SHA-256, égale à celle du fichier au tag de clôture de la tranche. Le gate `contrat`
compare 0.5.0 à cette copie et **rougit** sur :

- un chemin, une opération, un paramètre ou un code de statut retiré ou changé ;
- un schéma retiré ; une propriété retirée, renommée, ou dont le type, le format, le motif, la
  constante ou les bornes changent ; un champ requis ajouté à un schéma existant ;
- une valeur d'énumération retirée ou renommée ; un `additionalProperties` changé ; une branche de
  `oneOf` retirée ou changée.

Sont admis : des chemins, schémas et propriétés **nouveaux**, des valeurs d'énumération
**ajoutées**, des branches de `oneOf` **ajoutées** (et exclusives, § 9.2). Les exemples et
contre-exemples de 0.4.0 passent inchangés. Le test sait rougir : une mutation par règle (gate
`mutants`, `script:` ou crate de test).

## 10. Glossaire DDD → code

| Terme (brief § 8, PRD § 4) | Type Rust | Crate |
|---|---|---|
| Entité, forme juridique, version de forme | `Entite`, `Forme`, `Pays`, `TypeForme` | `entite-domain` |
| Organe, organe désigné | `Organe`, `TypeOrgane` | `entite-domain` |
| Qualité de membre, mandat, titre | `QualiteDeMembre`, `Mandat`, `Titre` | `entite-domain` |
| Décision d'organe, objet, voix, résultat constaté | `DecisionOrgane`, `Objet`, `Voix`, `Resultat` | `entite-domain` |
| Fondateur, consentement à la constitution | `Fondateur` (personne + consenti) | `entite-domain` |
| Personne | `ActeurId` (noyau) | `kongruenz-kernel` |
| Plafond, plafond effectif, plafond de la chaîne | `Niveau`, `Plafonds` (noyau) ; `plafond_de_chaine` | `kongruenz-kernel` ; `entite-domain` |
| Acte, situation, garde, table des actes | `Acte`, `Situation`, `Garde`, `TABLE_DES_ACTES` | `entite-domain` |
| Règle nommée | aucun type : une ligne de `docs/domaine/regles-nommees.md`, lue par aucune commande | — |

## 11. Stratégie de tests et classes 4×N

| Couche | Moyen | Cible |
|---|---|---|
| Domaine | TDD ; table des actes exhaustive (une ligne par acte, une case par situation) ; `proptest` pour le plafond de chaîne | I-1 à I-16 |
| Application | TDD, adaptateurs en mémoire (`kongruenz-memoire`) | idempotence (100 rejeux concurrents, un fait), concurrence de version, plafond relu, révocation |
| Contrat | schémas, exemples et contre-exemples ; exclusivité ; non-rupture | § 9 |
| Services | PostgreSQL éphémère | reconstruction de la vue, vérification après retouche |
| Bout en bout | OS livré, `flux-os.py` | flux de l'entité, journaux propres |

Conditionnement de l'archétype : `@edge` stateful = concurrence (deux voix, deux constats, voix
contre clôture du mandat) et base ; `@security` api-first = abus du contrat (champ inconnu, charge
d'une autre forme sous un type, titre d'autrui, jeton d'agent porteur de la portée). Les scénarios
`@edge` de FR-E01, E05, E06 et E13 **prouvent l'absence** de règle de droit (un fondateur seul, le
dernier membre retiré, un administrateur seul, une décision adoptée à une voix sur deux).

## 12. Données et flux

**Données stockées** (une ligne nouvelle ; le reste : tranche § 8)

| Donnée | Classification | Personnelle (RGPD) | Où | Chiffrée au repos |
|---|---|---|---|---|
| Structure de l'entité : fondateurs, qualités, mandats, décisions, voix, constats | confidentiel | **oui, pseudonyme** : identifiants opaques de personnes (sujets du royaume) dans les **charges** et non plus seulement dans l'enveloppe ; données fictives seulement (Q9, NFR-E07) | PostgreSQL (`audit_entrees`), archive Garage, vue en mémoire | non dans cette release (comme l'audit de la tranche) ; à reprendre au palier RGPD (ADR-021, 3R) avec la règle `traces-et-effacement` |

**Flux internes** : aucun nouveau. Les commandes de l'entité passent par `POST /v1/commandes`
(poste → OS, HTTP 8080), les lectures par les deux routes nouvelles du même Service ; l'OS joint
`os-pg`, OpenBao et Keycloak par les flux déjà déclarés dans `deploiement/plomberie/flux.yaml`.

**Flux externes** : aucun.

## 13. Modèle de menaces (delta)

Frontières de confiance inchangées (poste ↔ grappe ; OS ↔ OpenBao ; OS ↔ base ; administrateur
de base ↔ audit). Éléments nouveaux : les charges de l'entité, le titre cité, le plafond de la
chaîne, la vue qui expose des pseudonymes.

| Élément / flux | STRIDE | Certitude | Exigence | CWE citable par le mutant | Vérifiée par |
|---|---|---|---|---|---|
| Acte de l'entité | E : un agent constitue, propose, vote, constate ou durcit | avérée (règle de la lettre) | **SEC-014** nature `Personne` au domaine pour les onze actes, tirée de la table des actes ; portée de l'acte exigée | CWE-862, CWE-863 | `@security` FR-E01 à E21 ; mutant qui ajoute `Agent` à une ligne de la table |
| Titre cité | E/S : une personne vote sous le mandat ou la qualité d'une autre, ou sous un titre clos, ou dans un autre organe | plausible | **SEC-015** le titre appartient à l'acteur de l'enveloppe, est ouvert à la version courante, dans l'organe de la décision | CWE-639, CWE-863 | `@security` FR-E11 ; mutants qui retirent chacune des trois comparaisons |
| Décision | T : voix ou second constat après la clôture ; seconde voix qui change le résultat apparent | plausible | **SEC-016** décision close fermée ; une voix par titre, la première définitive | CWE-863, CWE-362 | `@negative`, `@edge` FR-E11, E12 ; mutant qui accepte une voix en situation `close` |
| Plafond d'organe | E : une fille affaiblit le plafond du parent, ou se verrouille sous le niveau requis | plausible | **SEC-017** plafond d'organe dans [niveau requis, plafond de l'entité] ; plafond relu de l'agrégat, jamais de la charge pour le contrôle | CWE-284, CWE-863 | `@security` FR-E21 ; mutant qui inverse ou retire la comparaison |
| Enregistrement | T/E : admission ou mandat sans décision adoptée, avec une décision d'un autre objet, ou exécutée deux fois | plausible | **SEC-018** décision de la même entité, close, `adoptee`, objet identique, une seule exécution | CWE-863, CWE-345 | `@negative` FR-E04, E06 ; mutants sur chaque garde |
| Charges | T/R : date, acteur ou plafond fournis par le client ; antidater une ouverture de mandat | plausible | **SEC-019** aucune date ni acteur dans les charges ; date = horloge du serveur, ordre = version ; acteur = sujet du jeton | CWE-20, CWE-345 | `@security` contre-exemples du contrat (champ `date` refusé) |
| Charges | T : texte libre porteur d'instruction ; charge d'une forme acceptée sous un autre type | plausible | **SEC-021** charges fermées, exclusives deux à deux, concordance type ↔ charge (prolonge SEC-003) | CWE-20 | gate `contrat` ; mutant qui retire la concordance |
| Vue, journaux, métriques | I : fuite de pseudonymes hors de la vue, de charges ou de `jti` dans les journaux ; listes non bornées | plausible | **SEC-020** pas d'écho de charge ni de `jti` ; pseudonymes fictifs seulement ; listes et tableaux bornés | CWE-532, CWE-200, CWE-770 | `journaux-propres.sh` sur le parcours de l'entité (NFR-E08) ; contre-exemples `maxItems` |
| Bus d'événements | T/S : fait de l'entité forgé injecté dans la vue | plausible | SEC-012 (inchangé) : vérification à la réception | CWE-345 | test de la vue, comme L.3b |
| Silence | E : un abonné ou une échéance tranche à la place d'un humain | avérée (règle de la RFC et Q4) | SEC-010 étendu : aucun résultat sans constat humain | CWE-862 | `@negative` FR-E13 |

**Scénarios d'abus** (plan du pentesteur) : voter avec le `mandat_id` d'un autre administrateur ;
voter dans l'organe d'administration avec une qualité de membre ; durcir à 0 puis tenter de
remonter ; enregistrer une admission en citant une décision rejetée, ou adoptée pour une autre
personne ; constituer en se citant seul puis consentir pour un fondateur fictif ; glisser un champ
`commentaire` ou `survenu_le` dans une charge ; soumettre une charge de vote sous le type
`ProposerDecision` ; envoyer 10 000 fondateurs.

**Aucune donnée personnelle réelle** (Q9, NFR-E07) : personnes fictives du royaume de test,
identifiants opaques, entité fictive. Le premier fait réel serait irréversible dans une chaîne en
ajout seul (arbitrage A-5).

## 14. Points irréversibles : arbitrages, non tranchés

| # | Point | Pourquoi irréversible | Option recommandée | Alternative |
|---|---|---|---|---|
| A-1 | **Persistance de l'OS d'entité** (ADR-022) | une fois des faits écrits, la forme de l'état (repli d'un flux) et le découpage en flux ne changent plus sans migration signée ou nouvelle genèse (ADR-011, conséquences) | event sourcing, **un agrégat et un flux par entité**, sur l'audit du noyau, sans table d'état | deux agrégats (entité, décision) avec un verrou par entité en mémoire du processus ; ou une table d'état à côté de l'audit (écartée par ADR-011) |
| A-2 | **Noms des types et du flux** (`entite.entite.*`, `entite.entite`) | ils entrent dans le hachage de chaque entrée : les renommer après écriture casse la vérification des anciennes | les noms du § 2.5 et du § 9.2 | un agrégat nommé par sous-objet (`entite.decision.Voter`…), si A-1 retient deux agrégats |
| A-3 | **Règle V5 élargie** (binaire de tranche borné) | décision du PO exigée par le gate (QP6 en a décidé le principe) | exactement `entite-domain`, `entite-application`, `entite-http` | les mêmes plus un `entite-postgres` (table d'état), si A-1 retient une table |
| A-4 | **Contrat 0.5.0** | une rupture serait irréversible pour le cockpit (ADR-013 § 5) | ajout seul, prouvé par le test de non-rupture (§ 9.4) ; **aucune rupture n'est prévue** : si le test rougit, arrêt et arbitrage | — |
| A-5 | **Premier fait réel** dans la chaîne | une personne réelle dans une chaîne en ajout seul ne s'efface plus (règle `traces-et-effacement`, juriste) | aucune donnée réelle dans cette release (Q9) ; gate `plancher` et journaux propres | — |
| A-6 | Migration non additive, dépendance hors ADR-016 | lettre de mission | **aucune n'est nécessaire** à cette architecture ; toute story qui en découvrirait le besoin s'arrête | — |

Ces points sont posés au PO avec la validation de ce document ; l'ADR-022 les porte (A-1 à A-3).

## 15. ADR

| ADR | Objet | Statut | Irréversible ? |
|---|---|---|---|
| ADR-011 | audit chaîné signé au noyau ; event sourcing | accepté ; **étendu à l'entité par l'ADR-022** si le PO l'accepte | oui |
| ADR-012 | identifiant de jeton, habilitations, plafond le plus strict | accepté ; inchangé (le plafond de chaîne se replie dans `Plafonds.entite`) | non |
| ADR-013 | matérialisation du contrat | accepté ; couvre 0.5.0 sans ADR nouveau | non |
| ADR-016 | dépendances par lot | accepté ; aucune dépendance nouvelle | — |
| ADR-019 | déploiement consenti | accepté ; modèle suivi pour le module (table des actes, aiguillage, vue) | — |
| **ADR-022** | OS d'entité : un agrégat par entité en event sourcing, plafond de chaîne sans changer le noyau, trois crates au binaire | **proposé** | **oui** (A-1 à A-3) |

Racine (ADR-022) : DDD ↔ Ubuntu : la frontière de l'agrégat est celle de la cohérence que les
membres se doivent (« je suis parce que nous sommes » : une voix n'existe que sous le mandat que
l'entité lui reconnaît) ; YAGNI ↔ mottainai : ni table, ni verrou, ni crate de plus.

## 16. Questions pour le PO

Seulement ce que le brief et le PRD ne tranchent pas. Option recommandée en premier.

| # | Question | Option recommandée | Alternative |
|---|---|---|---|
| QA-1 | Comment la constitution apparaît-elle dans la chaîne ? (FR-E01 parle d'un fait « entité constituée ») | **État dérivé** : `ConstitutionProposee` porte la structure, chaque fondateur produit un `ConstitutionConsentie` ; l'entité est `constituee` au dernier, la vue le montre avec la version ; une commande → un fait, dont la charge est celle de la commande (convention de la tranche) | un fait distinct `Constituee` produit par le dernier consentement, au prix d'une exception à la convention « une commande → un type de fait » |
| QA-2 | Qui enregistre l'exécution d'une décision adoptée (admission, retrait, mandat, forme, plafond) ? | **Toute personne qui a voix dans l'organe qui a décidé**, au moment de l'enregistrement (qualité ouverte pour l'assemblée générale, mandat ouvert pour l'organe d'administration) | seulement la personne qui a constaté le résultat |
| QA-3 | Les administrateurs initiaux doivent-ils être des fondateurs cités ? | **Oui** : personne ne reçoit un mandat sans avoir consenti à la constitution ; la liste peut être vide (aucun minimum) | toute personne citée, qui doit alors consentir comme un fondateur |
| QA-4 | Un plafond d'organe durci peut-il remonter ? | **Non dans cette release** : il ne fait que descendre, borné en bas par le niveau requis (aucun verrouillage possible) ; une remontée sera une story à elle | remontée permise jusqu'au plafond de l'entité, par une décision adoptée de l'assemblée générale (le parent) |
| QA-5 | Rattachement des 22 types | **ADCON** pour tous (contrôle administratif de la structure) | OPCON pour la décision d'organe et ses voix, ADCON pour la structure |
| QA-6 | ADR-022 (A-1 à A-3) | **accepté tel que proposé** : un agrégat par entité, event sourcing, trois crates au binaire | deux agrégats et un verrou par entité (voir l'ADR) |
