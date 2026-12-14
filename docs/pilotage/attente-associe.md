# Attente du rôle d'associé : arrêts et écarts consignés (épopée 2, story 3.1)

Ce registre est tenu par le fabricant du rôle d'associé, au même format qu'`attente-noyau.md`.
Chaque entrée donne le contexte, deux options et une recommandation. Aucun agent ne tranche ici :
le PO ou l'architecte décide, puis l'entrée passe en « décidé », avec sa date. Une entrée marquée
« faite » décrit l'option réversible retenue pour continuer le travail qui n'est pas bloqué.

## B-1 — actix-web ne passe pas `cargo deny` sous Rust 1.85 (story 2.3) · arrêt

**Tranché le 2026-12-12** : le PO a amendé ADR-002, la MSRV passe à 1.89 (`main`, ba378c4).
La story 2.3 résout actix-web 4.22.0, actix-http 3.22.5 et time 0.3.55 ; `cargo deny` est vert
sans nouvelle exception.

**Contexte.** ADR-016 accepte `actix-web` et le dépôt épingle Rust 1.85 (`rust-toolchain.toml`).
Sous 1.85, le résolveur MSRV retient `actix-web` 4.12.1 et `actix-http` 3.11.2. J'ai lancé un
essai hors dépôt, le 2026-12-12, avec le `deny.toml` du dépôt. `cargo deny check` y rougit sur
huit alertes de vulnérabilité :

- `actix-http` 3.11.2 : RUSTSEC-2026-0446, -0447, -0448, -0455, -0552, -0553 et -0554
  (contrebande de requêtes, décompression sans borne, délai d'en-tête contourné) ;
- `time` 0.3.45 : RUSTSEC-2026-0009 (épuisement de pile).

Les versions corrigées exigent une toolchain plus récente : `actix-http` ≥ 3.21.3 et
`actix-web` 4.18.2 demandent Rust 1.89 ; `time` ≥ 0.3.47 demande Rust 1.88. Le gate `plancher`
bloquerait donc toute la CI. Les toolchains 1.85 et 1.97.0 sont installées sur le poste. Je n'ai
rien ajouté au workspace.

- **Option 1** : monter `rust-toolchain.toml` (et `rust-version`) à 1.89 au moins, pour tout le
  workspace. Cela touche aussi le travail du noyau mené en parallèle : c'est une décision du PO,
  puis une story à part (rejouer la CI complète, clippy pédantique d'une version plus récente).
- **Option 2** : épingler `actix-web` 4.12.1 et ignorer les huit alertes dans `deny.toml`, chacune
  avec sa raison. Cela assouplit le gate `plancher` sur des failles réelles du serveur exposé :
  contraire à la lettre.

**Recommandation** : option 1. Sans décision, la story 2.3 ne commence pas. J'ai fait ce qui n'en
dépend pas : les cas d'usage (2.1, 2.2), la projection et la lecture (3.1) et le script
`harness/registre-faits.sh`, prouvé contre un serveur d'essai qui sert une vraie `PageFaits`.

## B-2 — Ports que le noyau n'offre pas encore (stories 2.1 à 3.1) · trait manquant

**Contexte.** L'architecture (§ 2) range ces ports au noyau : `MagasinAudit`, `MessagesTraites`,
`VerificateurJeton`, `Projection`, et le `FaitAudite` porté par le bus. Le noyau de la branche
n'en a aucun (recherche du 2026-12-12). Ils arrivent avec les stories 1.5, 1.7 et 1.8, menées en
parallèle. Je ne touche pas au noyau.

- **Option 1** (faite, réversible) : `associe-application` déclare le port minimal dont il a
  besoin, `JournalAudit`. Ce port ajoute une entrée et marque la commande ensemble, avec une
  concurrence optimiste. Il est implémenté en mémoire par `JournalAuditMemoire`. Quand le noyau
  livrera ses ports, `JournalAudit` deviendra un adaptateur vers eux.
- **Option 2** : attendre les stories 1.5 et 1.7 avant d'écrire les cas d'usage.

**Recommandation** : option 1. À la livraison des stories 1.5 et 1.7, remplacer `JournalAudit`
par les ports du noyau, sans toucher au domaine.

## B-3 — Objection puis consentement ; proposition « close » (story 2.1) · hypothèses

**Contexte.** FR-012 laisse ouverte la règle « objection puis consentement du même associé » :
le dernier acte l'emporte, ou l'objection doit être levée explicitement
`[hypothèse à valider en phase B]`. Par ailleurs, aucun des dix types du contrat ne clôt une
proposition, et FR-011 cite pourtant une « proposition close ».

- **Option 1** (faite) : le dernier acte l'emporte. Toutes les règles du « second acte » tiennent
  dans une seule table, `associe-domain/src/regles.rs` (`TABLE_DES_ACTES`), où chaque ligne
  porte son statut, exigence ou hypothèse. Aucune transition de clôture n'est inventée :
  `objet_clos` n'est atteint que par un conflit déjà tranché (story 2.2). L'état affiché dérive
  des positions courantes : `objectee` s'il reste une objection, `consentie` s'il y a au moins un
  consentement, `ouverte` sinon.
- **Option 2** : l'objection doit être levée explicitement. Il faut alors une commande de plus au
  contrat (changement de forme, arbitrage), et une règle de clôture (unanimité, délai) que le
  glossaire partiel ne donne pas.

**Recommandation** : option 1 pour la tranche, à relire avec le glossaire validé.

## B-4 — Table ADCON/OPCON et charge d'un fait (stories 2.1, 2.2) · reprise d'A-2

**Contexte.** A-2 (attente du noyau) renvoyait deux points à l'épopée 2 : le déplacement de la
table type → vocabulaire de `kongruenz-contrat` vers `associe-domain`, et la charge d'un fait,
qui serait celle de la commande qui l'a causé.

- **Option 1** (faite) : la table reste dans `kongruenz-contrat` ; le domaine ne la recopie pas,
  car deux tables pourraient diverger (un mutant existant, M-FR-005-2, la garde déjà). Le fait
  porte la charge de sa commande : `Charge::convient_a` l'admet déjà, et les cas d'usage la
  relisent pour replier l'état.
- **Option 2** : déplacer la table dans le domaine. Le domaine dépendrait alors des types de
  transport, ou devrait réécrire leurs dix noms.

**Recommandation** : option 1, en gardant la charge d'un fait égale à celle de sa commande
`[à confirmer]`.

## B-5 — Valeurs de la tranche pour l'enveloppe et les droits (stories 2.1, 2.2) · hypothèses

**Contexte.** Ni le contrat ni le royaume ne fixent encore ces valeurs.

- **Option 1** (faite, marquée `[hypothèse à valider]` dans le code) :
  - l'enveloppe d'une commande porte `agregat_version = 0` : la commande ne connaît pas la
    version de l'objet, c'est le fait qui la fixe ;
  - portées exigées : `associe.rfc.proposer`, `associe.rfc.consentir`, `associe.rfc.objecter`,
    `associe.conflit.signaler`, `associe.conflit.decider_escalade` ;
  - niveau exigé 1, plafonds du rôle et de l'entité 3 (`Politique::default`) ;
  - un second `Proposer` ou `Signaler` (nouveau message) sur un objet existant est refusé
    `conflit_de_version` ; un second consentement identique rend l'accusé du premier fait avec
    `doublon: true` (aucun effet, FR-011) ;
  - une proposition qui cite un conflit inconnu est refusée `conflit_non_escalade`, comme un
    conflit non escaladé.
- **Option 2** : fixer ces valeurs dans la configuration du royaume (story 1.8) avant
  l'adaptateur HTTP.

**Recommandation** : option 1, puis les relire à la story 1.8.

## B-6 — Codes de refus et statuts HTTP (stories 2.1 et 2.3) · forme du contrat

**Contexte.** Le contrat énumère les codes de refus et les statuts possibles de chaque route,
sans dire quel code va avec quel statut. Il n'a pas non plus de code pour une panne technique
(journal ou registre d'habilitations indisponible), ni de borne pour la taille du corps.
`PageFaits.chaine` est unique, alors que les chaînes sont tenues par flux.

- **Option 1** (proposée, à appliquer à la story 2.3) :
  - 400 pour `schema_invalide`, `type_inconnu` et `vocabulaire_incompatible` ;
  - 401 pour `jeton_*` ;
  - 403 pour `hors_portee`, `niveau_insuffisant` et `acteur_non_humain` ;
  - 409 pour `conflit_de_version` ;
  - 422 pour `objet_inconnu`, `objet_clos` et `conflit_non_escalade` ;
  - 503 pour `signataire_indisponible` ;
  - une panne technique répond 500 sans corps (`ErreurCommande::code` rend `None`) ;
  - corps borné à 16 Kio, sinon `schema_invalide` ;
  - `PageFaits.chaine.resultat` vaut `rompue` dès qu'un flux l'est.
- **Option 2** : écrire ces correspondances dans `openapi.yaml`. C'est un changement de forme du
  contrat, donc un arbitrage.

**Recommandation** : option 1 dans le code, puis l'option 2 à la prochaine révision du contrat.

**Appliqué à la story 2.3** (consigne du coordinateur, options par défaut) `[à confirmer]` : la
correspondance est `associe_http::statut`, et le test `chaque_code_de_refus_atteint_sans_echo` la
reprend en dur. S'y ajoutent : 404 pour `flux_inconnu` ; un corps sans `Content-Type:
application/json`, un corps vide ou un corps au-delà de 16 Kio sont `schema_invalide` (400) ; un
`type` hors des dix types est `type_inconnu` (400) ; une version inconnue est `type_inconnu` ; un
`Authorization` mal formé est `jeton_invalide` (401). Une méthode non prévue sur une route du
contrat répond 405 sans corps (actix-web), une route inconnue 404 sans corps.

## B-7 — Lecture de la vue (stories 3.1 et 2.3) · hypothèses

**Contexte.** La story 3.1 est faite au niveau des cas d'usage (`associe-application/src/lecture.rs`).
Trois points de forme restent ouverts :

- un flux sans entrée : chaîne vide et intacte (`entrees: 0`), ou bien `404 flux_inconnu` ? Le
  contrat a un exemple `Verification/valide-vide.json` ;
- `Verification.entrees` pour une chaîne rompue : le code y met le nombre d'entrées lues (A-5) ;
- la portée exigée pour lire `/v1/faits` n'est fixée nulle part.

- **Option 1** (faite pour les deux premiers points) : chaîne vide intacte, `entrees` = entrées
  lues. À la story 2.3, `flux_inconnu` ne servira qu'à un `flux_type` ou un `flux_id` hors forme.
  La route exigera un jeton valide, sans portée de lecture dédiée tant que le royaume n'en définit
  pas.
- **Option 2** : `404 flux_inconnu` pour un flux sans entrée, et une portée `associe.vue.lire`
  `[hypothèse à valider]`.

**Recommandation** : option 1.

**Depuis la story 2.3** : les routes sont servies par `associe-http`.
- `POST`, `PUT` et `DELETE` sur `/v1/faits` répondent 405, sans effet ni écho
  (`ecrire_sur_faits_refuse_sans_effet`).
- La page de faits, la vérification d'un flux et l'accusé sont cherchés pour les valeurs semées
  (sujet, `jti`, jeton, charge) : aucune n'y est (`lecture_servie_selon_le_contrat`,
  `commande_acceptee_puis_rejouee_meme_accuse`).
- `harness/registre-faits.sh` tourne contre le vrai `GET /v1/faits`. Le serveur d'essai ne sert
  plus que trois réponses que l'adaptateur ne produit jamais.
- La lecture n'exige toujours qu'un jeton vérifié, sans portée `[à confirmer]`.

## B-8 — Ordre de publication aux abonnés (story 3.1) · hypothèse non prouvée

**Contexte.** `ServiceAssocie` publie un fait aux abonnés juste après `ajouter`. Cette
publication n'est pas sérialisée avec l'écriture. Si deux commandes concurrentes visent le même
flux, la version n+1 peut donc être publiée avant la version n. La `Projection` refuse tout fait
qui n'est pas « tête + 1 » (`HorsOrdre`) et ne réessaie pas. Le fait manque alors à la vue vivante
jusqu'à `reconstruire`, et il est compté comme un refus. Les tests de la 3.1 sont séquentiels : ce
cas n'est pas prouvé. `[à confirmer]`

- **Option 1** : la projection met en attente, par flux, un fait d'avance et l'applique quand le
  trou se comble. Un fait toujours manquant au bout d'un délai déclenche une reconstruction.
  L'alerte reste le compteur `faits_refuses_total`.
- **Option 2** : le port `Projection` du noyau (story 1.7) lit les faits dans l'ordre du journal
  (tirage par séquence) au lieu de recevoir une poussée. L'ordre est alors garanti par
  construction.

**Recommandation** : option 2, quand le port du noyau arrive. D'ici là, l'option 1 est un correctif
local, à faire si la vue vivante sert avant la 1.7.

## B-9 — Adaptateur HTTP : routes et ports encore absents (story 2.3) · hypothèses

**Contexte.** L'adaptateur `associe-http` sert `POST /v1/commandes`, `GET /v1/faits`,
`GET /v1/audit/{flux_type}/{flux_id}/verification`, `/sante` et `/pret`. Plusieurs points restent
ouverts :

- **Routes non servies** : levé par B-10. Les deux routes sont servies, et le Gherkin « les
  routes du contrat existent » est rejoué sur les sept routes d'`openapi.yaml`
  (`chaque_route_du_contrat_existe_et_repond`).
- **Jeton porteur.** Le port `VerificateurJeton` est déclaré dans l'adaptateur (le noyau n'en a
  pas, B-2). Le refus `jeton_revoque` vient de ce port, `jeton_expire` de l'habilitation.
- **Binaire.** Le monolithe sert l'adaptateur sur `KZ_ECOUTE` (défaut `127.0.0.1:8080`). Il
  branche des ports absents qui refusent fermé : aucun jeton accepté, aucun signataire, aucune
  habilitation, `/pret` à 503. Il ne lie pas `kongruenz-memoire`. V5 nomme désormais ses crates,
  et l'adaptateur HTTP de l'associé est le seul ajout.
- **Lecture sans portée.** `GET /v1/faits` et la vérification n'exigent qu'un jeton vérifié (B-7).

- **Option 1** (faite) : servir le contrat en refusant fermé jusqu'aux adaptateurs réels
  (stories 1.7 à 1.10, lot 4), puis brancher ceux-ci dans le binaire sans toucher l'adaptateur.
- **Option 2** : brancher dès maintenant dans le binaire le signataire local et les habilitations
  en mémoire de `kongruenz-memoire`. Le binaire agirait alors avec une clé de démonstration, et V5
  devrait nommer un crate de plus.

**Recommandation** : option 1.

## B-10 — Révocations et schémas servis (story 2.3) · contradiction avec le contrat, hypothèses

**Contexte.** Le coordinateur demande que seul un jeton humain de portée révocation puisse se
servir de `POST /v1/revocations`, et qu'un jeton d'agent y soit refusé. Le contrat déclare cette
route `security: []` : c'est la déconnexion back-channel de Keycloak. Le `logout_token` vient dans
un formulaire et est vérifié comme un jeton, et le flux réseau n'est ouvert que depuis l'espace de
noms confiance (SEC-013, I-2). Exiger un jeton porteur changerait la forme du contrat. Le port
`Revocations` du noyau (story 1.10) n'existe pas sur `main` (72f939c).

- **Option 1** (faite) : servir la route selon le contrat, sans jeton porteur. Le `logout_token`
  est vérifié par le port `Revocations` de l'adaptateur. Le binaire branche
  `RevocationsAbsentes`, qui refuse tout (400 `jeton_invalide`). Un refus répond 400, seul statut
  déclaré, avec le code du refus de jeton `[à confirmer]`. La restriction à un émetteur humain
  repose sur la vérification du `logout_token` (lot 4) et sur le flux réseau.
- **Option 2** : amender le contrat pour exiger un jeton porteur humain de portée
  `associe.revocation` sur cette route, avec refus des agents. C'est un changement de forme du
  contrat, à arbitrer par le PO, et il rompt la déconnexion back-channel de Keycloak, qui
  n'envoie pas de jeton porteur.

**Recommandation** : option 1. L'émetteur d'une révocation est Keycloak, pas une personne.
L'option 2 vaudrait pour une révocation demandée par un humain : ce serait une autre route.

**Schémas.** `GET /v1/schemas/{type}/{version}` sert les schémas générés, embarqués à la
compilation. La requête ne désigne jamais un fichier, et le test de `..` le prouve. Le dépôt n'a pas
de schéma par type de message : une commande rend `Commande.1.json` et un événement
`Fait.1.json` `[à confirmer]`. Un type ou une version inconnus rendent 404 `type_inconnu`, seul
statut d'erreur déclaré pour cette route.
