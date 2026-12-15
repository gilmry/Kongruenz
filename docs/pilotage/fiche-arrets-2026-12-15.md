# Fiche de décision : arrêts en attente du PO, Kongruenz et Sluis Lite

- **Date** : 2026-12-15
- **Pour** : le PO (Gilles)
- **Objet** : relire en une fois les arrêts encore ouverts des stories L.2 à L.4b, de la story 4.5b
  (E-7 à E-14), du terrain (A-1 à A-7, retenus par défaut) et les deux amendements d'ADR de la
  story 4.6.
- **Nombre de points** : 41, en 6 thèmes.
- **Mode d'emploi** : répondez par le numéro et l'option (ex. « 3 : garder », « 4 : option 2 »).
  **Sans réponse, l'option appliquée reste** (sauf n° 40 et 41 : sans signature, l'amendement
  reste proposé). Tout ce qui figure ici est déjà en place dans le code ou la grappe de dev ; rien
  n'est en production.
- **Colonne « Irréversible »** : aucun point ne l'est aujourd'hui, mais chaque registre dit quand
  cela cesse : L.2 et L.3, au premier fait d'audit `deploiement.demande` écrit hors des tests ; L.3b,
  dès qu'un client lit le contrat 0.4.0 (c'est déjà le cas : l'exécutant de Sluis) ; L.4 et L.4b, au
  premier compte rendu réel. **L.5 franchit les deux derniers seuils.**
- **À trancher en priorité avant L.5** : n° 1, 2, 3, 11 et 26. À noter aussi : la fusion de la
  branche Sluis `story/L4c-epingler-etiquette-commit` sur `main` de Sluis est une décision du PO
  attendue avant L.5 (registre `PROJET.md`) ; ce n'est pas un arrêt de cette fiche.

Sources (chemins relatifs à chaque dépôt) :

- Kongruenz (`/home/user/kongruenz`) : `docs/pilotage/attente-l2.md`, `attente-l3.md`,
  `attente-l3b.md`, `attente-4.5.md`, `attente-terrain.md` ; `docs/adr/ADR-014-…`, `ADR-018-…`.
- Sluis (`/home/user/sluis`, branche `story/L4c-epingler-etiquette-commit`) :
  `docs/bmad/attente-l4.md`, `attente-l4b.md`.

Déjà tranchés, donc absents de la fiche : L2-5, L3-2 et L3-7 (option 2, 2026-12-14, contrat
0.4.0) ; L4b-5 (étiquette par commit, 2026-12-15) ; ADR-048 accepté (couvre L4b-1, -2, -3, -4,
-6, -7b, -8, -10 et le refus d'ajouter `flux` à l'allowlist, L4-7) ; A-5 (A11) ; A1 à A12 ;
k3s pion/dtls (attendre la stable).

---

## 1. Grappe, Flux et exécutant : ce qui pèse sur L.5 (bout en bout sur poste-k3d)

| n° | Réf. (source) | Question | Option appliquée | Alternative | Recommandation | Irréversible |
|---|---|---|---|---|---|---|
| 1 | L3-5 (attente-l3.md) | La personne qui consent reçoit-elle la portée `deploiement:autoriser:dev` à la demande, dans le même royaume ? | Portée **optionnelle**, demandée au moment de consentir ; même royaume `kongruenz-tranche`. La grappe livrée `kongruenz-livre` ne voit **pas** les deux clients machine tant qu'elle n'est pas relevée. | Portée par défaut et royaume renommé (comme E-9) pour converger sur la grappe livrée. | **Garder**, et décider où joue L.5 : sur une grappe neuve (gate `terrain`) ou après avoir relevé `kongruenz-livre`. Sinon L.5 échouerait faute de clients (déduction, à vérifier). | non |
| 2 | E-12 (attente-4.5.md) | Une pile Helm repoussée sous la même version (0.1.0) : Flux garde l'ancienne. Comment forcer la nouvelle ? | La livraison du harnais retire le `HelmChart` et force la réconciliation. Taginy et Carnet ont sans doute le même défaut, non observé. | Une version de pile par commit (`0.1.0-<commit>`) et une plage de versions dans la HelmRelease. | **Changer avant L.5 (option 2)**, ou au moins le vérifier en L.5. L'exécutant ne fait pas le geste du harnais : un constat « appliqué » pourrait porter sur une pile ancienne (déduction, à prouver). | non |
| 3 | L4b-7 (attente-l4b.md) | Un seul délai borne-t-il l'attente de la source et celle de la `Kustomization` ? | Oui, `delai_reconciliation_secondes` (300 s par défaut) pour les deux. | Un délai par attente. | **Garder**, mais régler le délai de L.5 à 900 s au moins : Taginy et Carnet déclarent `timeout: 15m`. Sinon faux `reconciliation_echouee`. | non |
| 4 | L4-9 et L4b-9 (attente-l4.md, attente-l4b.md) | Après un `reconciliation_echouee`, la source reste-t-elle épinglée ? | Oui. Flux continue d'essayer : l'application peut finir appliquée plus tard, alors que l'audit dit `echouee`. (Depuis L.4c, après `revision_introuvable`, la source ne revient plus à `dev`.) | Rétablir la référence d'avant, puis réconcilier. C'est une mutation de plus, qui peut échouer et qu'il faut constater. | **Garder pour L.5**, et mesurer l'écart audit / grappe en L.5. Rouvrir si L.5 le montre. | non avant le premier compte rendu réel de l'exécutant, donc L.5 |
| 5 | L4-5 (attente-l4.md) | Le dépôt jugé est-il une copie locale déjà à la révision autorisée ? | Oui : copie déclarée dans la configuration, son `HEAD` doit valoir le commit, sinon `revision_introuvable`. L'exécutant ne lance pas `git`. (La partie « contrat v1 » est réglée par ADR-048.) | L'exécutant amène la copie lui-même (`git fetch`), ce qui ajoute `git` aux moteurs autorisés. | **Garder** : pas de `git` dans les droits de l'exécutant. Pour L.5, préparer la copie à la révision. | non avant le premier compte rendu réel de l'exécutant, donc L.5 |
| 6 | L4-4 (attente-l4.md) | Un exécutant d'un autre substrat rend-il `substrat_different` ? | Oui. La demande passe `echouee` ; l'exécutant du bon substrat ne l'appliquera plus. Il faut donc lancer chaque demande sur l'exécutant de son substrat. | S'abstenir sans rien rendre. | **Garder** : un seul substrat en L.5, et le refus reste tracé. | non avant le premier compte rendu réel de l'exécutant, donc L.5 |
| 7 | L4-1 (attente-l4.md) | Comment l'exécutant reçoit-il l'identifiant de la demande ? | En argument : `sluis executer-demande <id>`. Pas de processus permanent ni de port. | Une file locale relevée en continu, ou un bus quand il existera. | **Garder** : surface minimale, l'exécutant ne croit que Kongruenz. | non avant le premier compte rendu réel de l'exécutant, donc L.5 |
| 8 | L4-8 (attente-l4.md) | Une panne d'infrastructure après le consentement clôt-elle la demande ? | Oui : erreur du juge → `depot_non_conforme` ; erreur du réconciliateur → `reconciliation_echouee`. Il faut redéposer une demande. | Ne rien rendre et laisser la demande `autorisee` pour une relance. | **Garder** : chaque essai laisse une trace (ADR-047 : jamais de nouvelle tentative silencieuse). | non avant le premier compte rendu réel de l'exécutant, donc L.5 |
| 9 | L4-10 (attente-l4.md) | Comment est tiré l'identifiant du message de compte rendu ? | UUID v8 dérivé du contenu : relancé, le même compte rendu reçoit `doublon`, sans second fait. | UUID v7 tiré à chaque envoi et gardé dans un fichier local. | **Garder** : pas d'état local à tenir. | non avant le premier compte rendu réel de l'exécutant, donc L.5 |
| 10 | L4-11 (attente-l4.md) | Quels codes de sortie pour `sluis executer-demande` ? | 0 appliqué ou rien à faire ; 2 échec constaté et accusé ; 1 erreur, rien rendu. | 0 dès qu'un compte rendu est accusé. | **Garder** : un échec reste visible pour un minuteur ou un script. | non avant le premier compte rendu réel de l'exécutant, donc L.5 |

## 2. Consentement, jetons et sécurité

| n° | Réf. (source) | Question | Option appliquée | Alternative | Recommandation | Irréversible |
|---|---|---|---|---|---|---|
| 11 | L2-1 (attente-l2.md) | Celui qui demande peut-il aussi autoriser ? | Non pour une personne : une **autre** personne autorise. Une demande d'agent s'autorise par toute personne habilitée. | Pas de maker-checker : une personne demande puis autorise seule. | **Garder** (ADR-010). Avec deux associés, une demande d'une personne exige l'autre. Le scénario L.5 doit le prévoir. | non tant qu'aucun fait d'audit `deploiement.demande` n'est écrit hors des tests ; L.5 peut écrire les premiers (voir n° 1) |
| 12 | L2-2 (attente-l2.md) | Une personne peut-elle déposer une demande ? | Oui, comme un agent ; jamais un service. Même portée `deploiement:demander`. | Demande réservée aux agents. La ligne de commande et le cockpit ne déposent plus rien. | **Garder** : ADR-019 § 5 prévoit ces deux entrées. | non tant qu'aucun fait d'audit `deploiement.demande` n'est écrit hors des tests ; L.5 peut écrire les premiers (voir n° 1) |
| 13 | L2-3 (attente-l2.md) | Que fait une seconde autorisation ? | Identique : sans effet (`doublon`). Autre cible : refusée. Par le demandeur : refusée. Après clôture : refusée. | Toute seconde autorisation refusée. | **Garder** : un consentement rejoué ne doit pas échouer. | non tant qu'aucun fait d'audit `deploiement.demande` n'est écrit hors des tests ; L.5 peut écrire les premiers (voir n° 1) |
| 14 | L2-4 (attente-l2.md) | Le constat de l'exécutant est-il borné à la cible autorisée ? | Oui pour « appliqué » (révision et substrat autorisés). Non pour « échec », pour que `substrat_different` reste possible. | Les deux constats bornés. `substrat_different` perd son sens. | **Garder**. | non tant qu'aucun fait d'audit `deploiement.demande` n'est écrit hors des tests ; L.5 peut écrire les premiers (voir n° 1) |
| 15 | L4-3 (attente-l4.md) | Quand l'exécutant juge-t-il l'autorisation valide ? | Seulement si vue et rejeu disent `intacte`, et si l'autorisation est la **dernière** entrée vérifiée (hachage et version). Sinon `chaine_rompue`, sans toucher au dépôt ni à la grappe. | Kongruenz rend la liste des hachages (version de contrat de plus). | **Garder** : suffit tant qu'on n'agit que sur une autorisation en tête de chaîne. | non avant le premier compte rendu réel de l'exécutant, donc L.5 |
| 16 | L3b-4 (attente-l3b.md) | La vue des demandes rejuge-t-elle les règles du domaine ? | Non : elle vérifie signature, chaînage et ordre, puis sert la cible **signée** à côté de la cible demandée. Un écart reste visible. | Rejouer le domaine et refuser une autorisation d'une autre cible. L'écart ne se voit plus que par la vérification. | **Garder** : l'exécutant agit sur ce qui est signé (ADR-019 § 3). | déjà coûteux : l'exécutant de Sluis lit 0.4.0 depuis L.4 |
| 17 | L3b-2 (attente-l3b.md ; remplace L3-8) | Une chaîne de déploiement rompue doit-elle rendre « rompue » la vue de l'associé ? | Non : la vue de l'associé ignore ces faits. On voit une chaîne rompue seulement en lisant la demande. **Plus aucun signal d'ensemble.** Le cockpit est à prévenir. | Garder l'état global : le cockpit voit rouge sans savoir quelle demande. | **Garder**, et ouvrir une suite : un signal d'ensemble pour les demandes (liste ou compteur exporté). | déjà coûteux : l'exécutant de Sluis lit 0.4.0 depuis L.4 |
| 18 | L2-6 et L3-3 (attente-l2.md, attente-l3.md) | Les jetons machine ont-ils une politique propre ? | Même politique que l'associé (niveau 1, plafonds 3). Deux clients confidentiels, une seule portée chacun. Le domaine lit la nature, jamais le rôle. Secrets tirés à chaque levée, aucun de production. | Niveau propre et refus du rôle inattendu, ou clients publics à jeton court. | **Garder pour la tranche** ; option 2 à reprendre à M.2. | non tant qu'aucun fait d'audit `deploiement.demande` n'est écrit hors des tests ; L.5 peut écrire les premiers (voir n° 1) |
| 19 | L3-4 (attente-l3.md) | Un `message_id` déjà traité, rejoué sous un autre type, que rend-il ? | L'accusé du premier traitement (`doublon`), rien d'écrit, après la vérification du jeton et de la portée. | Refuser ce rejeu : il faut un code nouveau, donc changer le contrat. | **Garder** (FR-002). | non tant qu'aucun fait d'audit `deploiement.demande` n'est écrit hors des tests ; L.5 peut écrire les premiers (voir n° 1) |
| 20 | E-10 (attente-4.5.md) | Jeton OpenBao de l'OS : quelle durée ? | Jeton orphelin de 768 h, recréé par la livraison suivante. Échu sans relivraison : l'OS refuse toute commande. | Authentification Kubernetes d'OpenBao, pas de jeton long. | **Garder pour poste-k3d**, **changer avant M.2** (VPS) : un jeton de 32 jours est trop long hors poste. | non |
| 21 | E-11 (attente-4.5.md) | Les révocations survivent-elles au redémarrage du pod ? | Non : en mémoire. Un jeton révoqué redevient valide jusqu'à son expiration (5 min au plus). | Révocations persistées dans os-pg. | **Garder pour la tranche** (un pod, jetons de 5 min) ; persister avant plusieurs pods. | non |
| 22 | E-8 (attente-4.5.md) | La règle V5 du gate `verify` peut-elle admettre cinq crates d'adaptateurs ? | Oui, liste blanche élargie ; tout autre module reste refusé. Gate assoupli. | Un seul crate d'assemblage admis par V5. | **Garder** ; l'option 2 est plus étroite mais n'apporte pas de preuve de plus aujourd'hui. | non |

## 3. Contrat et API

| n° | Réf. (source) | Question | Option appliquée | Alternative | Recommandation | Irréversible |
|---|---|---|---|---|---|---|
| 23 | L3-1 (attente-l3.md) | Le déploiement passe-t-il par la route existante `POST /v1/commandes` ? | Oui, aiguillé sur le type fermé de la commande. Aucun module ne dépend de l'autre. | Une route propre au déploiement : deux surfaces, version de contrat nouvelle. | **Garder** : une seule vérification de jeton exposée. | non tant qu'aucun fait d'audit `deploiement.demande` n'est écrit hors des tests ; L.5 peut écrire les premiers (voir n° 1) |
| 24 | L3b-1 (attente-l3b.md) | Comment l'exécutant lit-il une demande ? | Une ressource dédiée `GET /v1/deploiements/{id}` (état, cibles, hachage de l'autorisation, chaîne). `GET /v1/faits` ne change pas. **Écart** avec la lettre de L3-7, qui citait `GET /v1/faits`. | États et rôles ajoutés à `Fait` ; il faudrait aussi y ajouter cible et hachage. | **Garder** et confirmer l'écart : `Fait` ne suffit pas à l'exécutant. | déjà coûteux : l'exécutant de Sluis lit 0.4.0 depuis L.4 |
| 25 | L3b-3 (attente-l3b.md) | Quels statuts HTTP pour les quatre codes de refus du déploiement ? | `nature_non_admise` et `meme_demandeur` en 403 ; `non_autorisee` et `cible_differente` en 422. | Les quatre en 422. | **Garder** : 403 dit « cet acteur ne peut pas ». | déjà coûteux : l'exécutant de Sluis lit 0.4.0 depuis L.4 |
| 26 | L4-6 (attente-l4.md) | Deux exemples du contrat de Kongruenz ne décrivent pas la même chaîne. Faut-il corriger ? | Rien changé chez Kongruenz ; l'écart est écrit dans Sluis. | Ajouter chez Kongruenz un exemple `Verification/valide-deploiement-autorisee.json` (ajout seul). | **Changer (option 2)** : ajout sans risque, et le test de contrat de Sluis jouera un chemin heureux réel. | non |
| 27 | L2-7 (attente-l2.md) | Le code de construction de commande de l'associé est-il recopié ou partagé ? | Recopié (une quarantaine de lignes), aucune dépendance entre modules. | Le factoriser au contrat ou au noyau. | **Garder** : modules indépendants. | non tant qu'aucun fait d'audit `deploiement.demande` n'est écrit hors des tests ; L.5 peut écrire les premiers (voir n° 1) |

## 4. Preuves et intégration continue

| n° | Réf. (source) | Question | Option appliquée | Alternative | Recommandation | Irréversible |
|---|---|---|---|---|---|---|
| 28 | L2-9, L3-6, L3b-5 (attente-l2.md, attente-l3.md, attente-l3b.md) | ADR-019 a atteint le plafond de 5 mutants : sous quelle exigence ranger les suivants ? | Chaque mutant nomme une autre exigence ou une règle de story (`SEC-002`, `ADR-010`, `R-L3-1`, `R-L3b-1`…). `SEC-010` est l'étiquette la plus étirée. | Relever le plafond pour ADR-019, ou réétiqueter ses mutants de L.1. | **Garder** ; seulement réétiqueter le mutant rangé sous `SEC-010`, si le gardien le juge trop étiré. | non |
| 29 | L4-2 et L4b-11 (attente-l4.md, attente-l4b.md) | La CI de Sluis doit-elle cloner Kongruenz pour jouer ses deux tests sur le dépôt voisin ? | Non. Sans la variable, les tests sont sautés (« NON JOUÉ ») ; `make contrat-kongruenz` et `make depot-kongruenz` les exigent. | Cloner Kongruenz dans la CI de Sluis ; ou copier les schémas avec leur empreinte (copie écartée par ADR-047 § 6). | **Garder**, et jouer les deux cibles en local avant chaque fusion Sluis et dans L.5. | non |

## 5. Terrain et exploitation (poste-k3d)

| n° | Réf. (source) | Question | Option appliquée | Alternative | Recommandation | Irréversible |
|---|---|---|---|---|---|---|
| 30 | E-7 (attente-4.5.md) | Le schéma d'audit proposé (noyau, A-9) peut-il être joué sur la base de l'OS de dev ? | Oui, en propriétaire, par le harnais ; l'OS n'a qu'un rôle SELECT et INSERT. Limite : relecture sous écritures concurrentes non prouvée. | Attendre l'acceptation de A-9 ; l'OS reste sans base. | **Garder** : dev, données fictives, réversible. | non |
| 31 | E-9 (attente-4.5.md) | Comment donner au royaume Keycloak les portées et claims de l'OS ? | Royaume renommé `kongruenz-tranche`, importé par Flux. L'ancien reste inutilisé dans la grappe livrée. | Converger par l'API d'administration : configuration hors de Git. | **Garder** : Git reste la source. | non |
| 32 | E-13 (attente-4.5.md) | Où accorder `CONNECT` au rôle applicatif ? | Le harnais l'accorde à chaque passage (idempotent). Le gate `services` ne reproduit pas le défaut de CNPG. | Dans `postInitApplicationSQL` : ne joue qu'à la création. | **Garder**, et corriger le banc : le gate `services` doit retirer `CONNECT` à PUBLIC comme CNPG. | non |
| 33 | E-14 (attente-4.5.md) | Un domaine de recherche muet arrête la résolution DNS de l'OS. Où corriger ? | Sur poste-k3d : CoreDNS répond « inconnu » tout de suite pour ces domaines. L'OS reste fragile ailleurs. | Côté produit : noms absolus ou `ndots` abaissé (touche le socle). | **Garder pour poste-k3d** ; **changer avant M.2** (VPS), où le défaut peut revenir. | non |
| 34 | A-1 (attente-terrain.md) | Quelle base pour le Keycloak de plateforme ? | Base CNPG propre dans `confiance`, distincte de os-pg. | Un seul cluster dans `donnees`, deux bases (flux entre zones). | **Garder** (Sluis ADR-043 § 5.4). | non |
| 35 | A-2 (attente-terrain.md) | Les flux techniques (opérateurs, API) sont-ils déclarés dans la matrice ? | Oui, nommés dans `flux.yaml` et la matrice § 8. | Laisser les espaces techniques hors refus par défaut. | **Garder** : une ouverture absente de la matrice n'existe pas. | non |
| 36 | A-3 (attente-terrain.md) | Zones éclatées et fédération : faut-il rendre les flux entre zones ? | Non, hors tranche ; signalés « NON RENDU ». | Ouvrir vers un point d'entrée WireGuard (brique hors tranche). | **Garder** ; ADR à l'éclatement. | non |
| 37 | A-4 (attente-terrain.md) | Étiquettes et *taints* de nœud sur poste-k3d ? | Étiquettes de zone seulement ; *taints* non rendus pour `grappe-k3s`. | Deux agents k3d pour prouver les *taints* (mémoire). | **Garder**. | non |
| 38 | A-6 (attente-terrain.md) | Keycloak par chart Helm ou par opérateur ? | Opérateur officiel ; la mémoire mesurée tient. | Image en mode dev par un simple `Deployment`. | **Garder** : aligné sur Sluis. | non |
| 39 | A-7 (attente-terrain.md) | Exposition au poste : contrôlée comment, et comment lire la DoD 3 ? | Services en `externalTrafficPolicy: Local`, origine poste `172.28.0.1/32`, contre-épreuve au gate `terrain`. DoD 3 lue « entre espaces de noms ». | (Faux constat de 4.1 corrigé ; pas d'autre option ouverte.) | **Garder**. | non |

## 6. Amendements d'ADR proposés par la story 4.6 (non signés)

| n° | Réf. (source) | Question | Option appliquée | Alternative | Recommandation | Irréversible |
|---|---|---|---|---|---|---|
| 40 | ADR-014, amendement du 2026-12-14 (docs/adr/ADR-014-terrain-k3d-flux-oci-local.md) | Le point 4 dit « la reconstruction part toujours d'un commit ». Le compléter ? | Proposé : « un commit **et le kit de reprise** (identifiants du Garage de sauvegarde, parts d'OpenBao, clé age des associés) ; le commit seul relève une grappe vide ». | Laisser le texte d'origine, devenu inexact depuis ADR-020. | **Signer** : décrit ce que le gate `reconstruction` prouve déjà. | non ; sans réponse, l'amendement reste **proposé, non signé** |
| 41 | ADR-018 § 0, amendement du 2026-12-14 (docs/adr/ADR-018-terrain-fractal-helm-kustomize.md) | `archives-base` et `sauvegardes-confiance` vivent-ils hors de la grappe ? | Proposé : oui, dans le Garage de sauvegarde (ADR-020), par une ouverture déclarée `os-pg` → `sauvegardes`, TCP 3900. `fichiers` et `preuves` restent dans la grappe. | Laisser le § 0 qui les place dans le Garage de la grappe. | **Signer** : suit ADR-020, déjà signé. | non ; sans réponse, l'amendement reste **proposé, non signé** |

---

## Pour information (constats, sans arrêt)

- **L2-8** (attente-l2.md) : L.2 ne publiait rien aux abonnés ; dépassé par L.3b.
- **L3-9** (attente-l3.md) : non prouvés : révocation d'un jeton machine par déconnexion, autorisations
  concurrentes, gate `terrain` pour L.3.
- **L3b-6** (attente-l3b.md) : la vue des demandes vit en mémoire et ne se répare pas seule avant le
  prochain démarrage ; pas de liste des demandes (le cockpit en aura besoin).
- **L4-12** (attente-l4.md) : ni grappe, ni Kongruenz réel en L.4 ; `point_irreversible` jamais
  détecté ; Sluis n'a pas de catalogue de mutants (mutations jouées à la main) ; pas de composition
  Docker de l'exécutant.
- **L4b-10** (attente-l4b.md) : une source sert plusieurs applications ; épingler pour l'une déplace
  les autres. Limite assumée par ADR-048 (accepté) ; à rouvrir seulement si vous voulez une source par
  application.
- **L4b-12 et L4b-13** (attente-l4b.md) : la v2 ne lie pas la configuration de l'exécutant au dépôt ;
  pas de vérification de signature de l'artefact (`spec.verify`) ; la forme des révisions Flux est à
  prouver en grappe (L.5).
- **Terrain, écarts sans décision** (attente-terrain.md) : Garage ne verrouille pas les objets
  (bucket `preuves` pas en ajout seul) ; rotation des identifiants d'archive = redémarrage de
  l'instance ; le client « personne » du royaume de test accepte le mot de passe direct (à retirer hors
  dev).
