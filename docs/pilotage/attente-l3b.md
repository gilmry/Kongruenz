# Attente de la story L.3b : contrat 0.4.0, vue des demandes de déploiement et codes de refus (ADR-019)

Ce registre est tenu par le fabricant de la story L.3b, au même format qu'`attente-l3.md`. Chaque
entrée donne le contexte, deux options et l'option appliquée. Aucun agent ne tranche ici : le PO
décide, puis l'entrée passe en « décidé », avec sa date. L'option appliquée est la plus proche
d'ADR-019, d'ADR-013 et de la décision du PO qui ouvre la story ; elle est réversible tant que le
contrat 0.4.0 n'est lu par aucun client (l'exécutant de L.4 n'existe pas encore).

**Décision du PO du 2026-12-14 qui ouvre la story** : attente-l3 L3-7, option 2 (l'exécutant de
L.4 lit la cible autorisée dans le fait signé lui-même, ADR-019 § 3 ; Kongruenz expose les
demandes, leur état et leur cible, par l'API) et attente-l2 L2-5 / attente-l3 L3-2, option 2 (codes
de refus propres au déploiement), dans une seule version mineure du contrat, **0.4.0**, additive
(ADR-013 § 5).

Périmètre de L.3b : `docs/contrat/` (openapi 0.4.0, schéma `Deploiement.1.json`, codes ajoutés à
`Refus.1.json`, exemples et contre-exemples), `kongruenz-contrat` (types `Deploiement`,
`CibleDeploiement`, `AutorisationDeploiement`, `EtatDeploiement`, quatre `CodeRefus`), la vue des
demandes (`deploiement-application/src/vue.rs`), le port `LectureDeploiement` et la route de
l'adaptateur HTTP (`associe-http`), le pont et la reconstruction au démarrage du binaire
(`apps/kongruenz-monolith/src/aiguillage.rs`, `branchement.rs`, `main.rs`), et la vue de l'associé
(`associe-application/src/lecture.rs`, L3-8). `harness/contrat-schemas.py` reçoit la racine
`Deploiement`. Aucune dépendance nouvelle : `uuid`, déjà au workspace et dépendance de
développement du binaire, devient une dépendance du binaire (pont de lecture).

## L3b-1 — Forme de la lecture des demandes · [à confirmer] par le PO

**Contexte.** La lettre de L3-7, option 2, nomme deux formes : une vue des demandes dans
`GET /v1/faits` (états `demandee`, `autorisee`, `appliquee`, `echouee` ; rôles `agent` et
`executant` ajoutés à `Fait`), ou un abonné sur un bus. ADR-019 § 3 demande que l'exécutant lise la
cible autorisée dans le fait signé et vérifie la signature et le chaînage de `Autorisee` avant
d'agir. Or `Fait` ne porte ni cible, ni version du fait `Autorisee` lue à part, ni hachage
d'entrée, et se dit « ni charge brute » : l'étendre ne suffirait pas à l'exécutant.

- **Option 1 (appliquée)** : une ressource de lecture dédiée, `GET /v1/deploiements/{demande_id}`,
  type `Deploiement` : `etat`, `version` (dernier fait), `cible` (demandée, charge de `Demandee`),
  `autorisation` dès l'autorisation (`cible` lue dans la charge de `Autorisee` elle-même, `version`
  et `hash_entree` de ce fait), `chaine` (état de la chaîne de la seule demande, rejouée à l'instant
  de la lecture). Même vérification de jeton que les autres lectures, sans portée ; demande
  inconnue ou identifiant hors forme : 404 `objet_inconnu`. L'exécutant confronte
  `autorisation.hash_entree` à `GET /v1/audit/deploiement.demande/{id}/verification` (même
  hachage tant qu'aucun constat n'est écrit). `Fait` et `GET /v1/faits` ne changent pas. Écart avec
  la lettre de L3-7, option 2, qui citait `GET /v1/faits` : le PO le confirme ou le renvoie.
- **Option 2** : états et rôles ajoutés à `Fait`, et la vue des demandes dans `GET /v1/faits`. Pas
  de nouvelle route, mais l'exécutant ne lit ni la cible ni le hachage de `Autorisee` : il faudrait
  en plus ajouter ces champs à `Fait`, qui deviendrait une charge par type.

Pas de liste des demandes (le cockpit, ADR-019 § 5, en aura besoin) : un ajout au contrat
(version mineure) quand il viendra.

## L3b-2 — La vue de l'associé et les faits du déploiement · [à confirmer] par le PO

**Contexte.** attente-l3, L3-8 (option 1 appliquée en L.3) : la vue de l'associé refusait chaque
fait de déploiement et le comptait dans son compteur de refus (SEC-012) ; l'état des chaînes joint
à `GET /v1/faits` rejouait tous les flux, si bien qu'une chaîne de déploiement rompue y rendait
`rompue`. La mission de L.3b demande que la vue de l'associé ne compte plus ces faits, et qu'une
chaîne de déploiement rompue reste visible sans rendre « rompue » la vue de l'associé, ou que les
deux états soient exposés séparément. `PageFaits.chaine` est un objet fermé (contre-exemple
`invalide-chaine-en-trop.json`) : y ajouter un second état serait un changement du contrat.

- **Option 1 (appliquée)** : la vue de l'associé ignore, sans les vérifier ni les compter, les faits
  des flux `deploiement.demande` (un flux inconnu reste refusé et compté) ; l'état des chaînes de
  `GET /v1/faits` ne rejoue que les flux de l'associé. La chaîne d'une demande se lit séparément :
  `chaine` de `GET /v1/deploiements/{id}` (200 `rompue`, jamais 404 ni 500) et
  `GET /v1/audit/deploiement.demande/{id}/verification`. La vue des demandes compte ses propres
  refus. Test `vue_de_l_associe_non_affectee_par_le_deploiement` ; mutants `M-R-L3b-3-1` et
  `M-R-L3b-3-2`. Le sens de `PageFaits.chaine` se restreint aux flux de l'associé : même schéma,
  sens précisé dans la description du contrat 0.4.0 (cockpit à prévenir). Conséquence : **plus aucun
  signal d'ensemble** ne dit qu'une chaîne de déploiement est rompue ; on ne le voit qu'en lisant
  la demande (vue ou vérification de son flux).
- **Option 2** : garder l'état global dans `PageFaits.chaine` (rompu si une demande l'est) et
  n'écarter que le comptage. Le cockpit de l'associé verrait alors rouge pour une demande de
  déploiement altérée, sans pouvoir dire laquelle.

## L3b-3 — Codes de refus du déploiement et leur statut HTTP · [à confirmer] par le PO

**Contexte.** attente-l2 L2-5, option 2, décidée : `nature_non_admise`, `non_autorisee`,
`cible_differente`, `meme_demandeur`. Le statut HTTP d'un code n'est pas au contrat (attente-associe
B-6) ; la route des commandes déclare déjà 400, 401, 403, 409, 422 et 503.

- **Option 1 (appliquée)** : les quatre codes ajoutés en fin de l'énumération `Refus.code`, aucun
  retiré ni renommé ; `nature_non_admise` et `meme_demandeur` en 403 (l'acte n'est pas permis à cet
  acteur), `non_autorisee` et `cible_differente` en 422 (l'état ou la cible de la demande ne le
  permettent pas). `cible_differente` passe donc de 400 (`schema_invalide`) à 422 : la commande
  est bien formée. Restent inchangés : `RevisionHorsForme` → `schema_invalide` (faute de forme),
  `ObjetExistant` → `conflit_de_version`, `ObjetInconnu` et `ObjetClos`, et le refus du jeton
  d'agent qui autorise, rendu par le noyau avant le domaine (`acteur_non_humain`). Tests de la route
  `meme_demandeur_refuse_par_la_route_avec_son_code`,
  `cible_differente_refusee_par_la_route_avec_son_code`,
  `constat_avant_autorisation_et_service_qui_demande_ont_leur_code` ; mutants `M-R-L3b-2-1`,
  `M-R-L3b-2-2`. Additif au schéma ; un client à énumération fermée bâti sur 0.3.0 refuserait ces
  codes : aucun client du déploiement n'existe encore (L.4).
- **Option 2** : les quatre codes en 422, comme `objet_clos` ; ou `nature_non_admise` rabattu sur
  `acteur_non_humain` quand l'acteur est un agent. Moins de statuts, mais 403 ne dirait plus seul
  « cet acteur ne peut pas ».

## L3b-4 — La vue montre ce qui est signé, elle ne rejuge pas le domaine · [à confirmer] par le PO

**Contexte.** Le cas d'usage n'écrit jamais une autorisation d'une autre cible que la demande
(garde `CibleIdentique`) ; le repli du domaine refuserait une telle chaîne (`TransitionInvalide`).
Une telle autorisation ne peut entrer au magasin que par un autre chemin (défaut d'écriture, clé de
signature compromise). ADR-019 § 3 : l'exécutant agit sur le fait `Autorisee` signé.

- **Option 1 (appliquée)** : la vue vérifie charge, entrée, signature, chaînage et l'ordre des faits
  d'une demande (`Demandee`, `Autorisee`, puis `Appliquee` ou `Echouee`), et sert la cible de la
  charge de `Autorisee` telle qu'elle est signée, à côté de la cible demandée : l'écart est visible.
  Test `la_vue_sert_la_cible_signee_de_l_autorisation` ; mutant `M-R-L3b-1-1`. Une autorisation
  signée d'une clé hors du trousseau, ou mal chaînée, est refusée et comptée : la demande reste
  `demandee` et sa chaîne se lit `rompue` (test
  `la_vue_refuse_une_autorisation_non_verifiee_ou_mal_chainee` ; mutants `M-R-L3b-4-1`,
  `M-R-L3b-4-2`).
- **Option 2** : la vue rejoue le domaine (`Demande::replier`) et refuse une autorisation d'une
  autre cible : la demande reste `demandee`. Plus fermé ; l'écart ne se voit plus que par la
  vérification de la chaîne, et la règle « cible lue dans `Autorisee` » ne se prouve plus par un
  mutant (il serait équivalent sur toute chaîne admise par le domaine).

## L3b-5 — Exigences nommées par les mutants de L.3b · [à confirmer] par le PO

**Contexte.** `ADR-019` a atteint le plafond de cinq mutants (`MAX_PAR_EXIGENCE`, attente-l2 L2-9,
attente-l3 L3-6).

- **Option 1 (appliquée)** : quatre règles nommées par cette story. `R-L3b-1`, la cible autorisée
  lue dans `Autorisee` (`M-R-L3b-1-1`) ; `R-L3b-2`, les codes propres (`M-R-L3b-2-1` :
  `meme_demandeur` rabattu sur `acteur_non_humain` ; `M-R-L3b-2-2` : `cible_differente` rabattu sur
  `schema_invalide`) ; `R-L3b-3`, la vue de l'associé séparée (`M-R-L3b-3-1`, `M-R-L3b-3-2`) ;
  `R-L3b-4`, la vue des demandes vérifie signature et chaînage avant d'appliquer (`M-R-L3b-4-1`,
  `M-R-L3b-4-2`).
- **Option 2** : relever le plafond pour ADR-019, ou réétiqueter ses mutants de L.1.

## L3b-6 — Ce que L.3b ne fait pas

**Constat, sans arrêt.**

- Pas d'exécutant (L.4) : la lecture est prête pour lui, rien ne la lit encore hors des tests.
- La vue est en mémoire du processus, reconstruite au démarrage depuis le magasin d'audit, comme
  celle de l'associé (attente-associe B-2). Un fait écrit pendant la reconstruction peut arriver
  avant ses prédécesseurs : refusé et compté, il n'est rattrapé qu'au démarrage suivant (`/pret`
  attend la reconstruction des deux vues). Plus généralement, la vue ne se répare pas seule : un
  fait refusé hors d'ordre la laisse en retard jusqu'au prochain démarrage (pas de rejeu du flux
  depuis le magasin, contrairement à l'`AbonneLecteur` du noyau).
- Une demande dont le premier fait est altéré avant un démarrage est inconnue de la vue (404) ; sa
  chaîne rompue se lit par la vérification du flux. Une altération après le démarrage se lit sur la
  vue (`chaine` : `rompue`).
- La vue ne porte ni le motif d'un échec, ni la nature du demandeur, ni une liste des demandes.
- Non prouvé en grappe : le gate `terrain` n'est pas joué par cette story ; la lecture et la
  reconstruction au redémarrage sont prouvées contre PostgreSQL, OpenBao et Keycloak par le gate
  `services` (`deploiement_branche_sur_les_services`).
