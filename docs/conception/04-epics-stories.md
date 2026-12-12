---
livrable: epics-stories
projet: Kongruenz, première tranche verticale (kit coopératif de Foyer)
persona: 04-scrum-master (BMAD, TOGAF phase E)
version: 0.2
date: 2026-12-11
redige_par: agent (rôle conception-bmad, persona 04-scrum-master)
entree: docs/conception/03-architecture.md v0.1 (validée par le PO le 2026-12-11), ADR-011 à 016 acceptés
archetype: stateful api-first (Sprint 3 Frontend + E2E hors scope ; harnais de contrat obligatoire au Sprint 0)
signature_humaine:
  nom: Gilles
  role: PO
  date: 2026-12-11
statut: VALIDÉ par le PO le 2026-12-11 (« oui »), version 0.2
revision_0_2: "2026-12-11, rebouclage du validateur : I-1 (1.5, 3.1), I-2 story 1.10, I-5 (4.5), I-6 classes de 3.2 et T.1 à T.3, I-7 (4.3)"
---

# Épopées et stories : Kongruenz, première tranche verticale

*Une épopée par contexte ; une story = un tour du cercle. Tailles : S = 0,5 j, M = 0,75 j, L = 1 j (horloge, donc coût superviseur). Tours = cycles rouge/vert/bleu estimés (coût modèle). Chaque story renvoie à son FR et, s'il y en a un, au critère de la définition du fini (DoD-n). DoD commune à toutes les stories : tests verts, gates de `harness/ci.sh` vertes, mutants déclarés rejoués, contrat et doc vivante à jour, aucun point « à confirmer » supposé vrai.*

Ordre : **Sprint 0**, puis épopées 1 → 2 → 3, l'épopée 4 en parallèle dès que 1.3 est fermée. La story de recherche T.3 avance en parallèle et ne bloque que l'extension du domaine au-delà du minimum.

## Sprint 0 — Fondations *(story habilitante, précède tout)* · Must

### Story 0.1 — Harnais de gates et `AGENTS.md`
- **En tant que** associé ou agent, **je veux** une seule commande qui rejoue tous les gates en local **afin de** boucler sans dépenser de minutes de CI.
- **Gherkin** : `Étant donné un clone propre, quand je lance bash harness/ci.sh, alors fmt, clippy -D warnings, tests, cargo deny, gate secrets et gate mutants tournent, et le code de sortie est 0 seulement si tous sont verts.`
- **Classes** :
  - `@happy` — dépôt propre → 0.
  - `@negative` — un avertissement clippy, une licence refusée, un secret semé → ≠ 0 avec le nom du gate fautif.
  - `@edge` — gate lourde lancée pendant qu'une autre tient le verrou commun → attend, ne s'exécute pas en double.
  - `@security` — `ci-complet.sh` de Foyer vérifie qu'aucune commande de l'`AGENTS.md` n'est oubliée par `harness/ci.sh` ; `SECURITY.md` présent.
- **Couche** : CI · **Taille** : M · **Tours** : 3

### Story 0.2 — Harnais de contrat API (ADR-013, non optionnel)
- **En tant que** récepteur, **je veux** que le contrat écrit et le code soient tenus égaux par des tests **afin qu'**une dérive casse la CI au lieu de passer en silence.
- **Gherkin** : `Étant donné docs/contrat/openapi.yaml et docs/contrat/schemas/, quand le gate contrat tourne, alors chaque exemple est accepté et chaque contre-exemple refusé, par le schéma (jsonschema, dev) et par serde (deny_unknown_fields).`
- **Classes** :
  - `@happy` — un exemple par type accepté des deux côtés.
  - `@negative` — champ en trop, énumération hors liste, mauvais type → refusés des deux côtés.
  - `@edge` — un type Rust qui accepte ce que le schéma refuse (ou l'inverse) fait échouer le gate.
  - `@security` — un test parcourt les types de charge et échoue s'il en trouve un sans `deny_unknown_fields` ou avec un champ `String` non contraint.
- **Couche** : CI, contrat · **Taille** : M · **Tours** : 3

### Story 0.3 — Binaire de la tranche et squelette `modules/associe`
- **En tant que** associé, **je veux** un binaire qui ne monte que le noyau et le rôle d'associé **afin que** la tranche ne déploie pas les modules existants.
- **Gherkin** : `Quand je construis kongruenz-monolith avec la fonctionnalité tranche, alors seuls kernel, bus et associe sont liés ; associe-domain ne dépend d'aucun crate d'infrastructure (cargo deny).`
- **Classes** : `@happy` construction et démarrage · `@negative` une dépendance `sqlx` ajoutée à `associe-domain` fait échouer `cargo deny` · `@edge` construction sans la fonctionnalité inchangée pour les modules existants · `@security` le binaire de la tranche ne contient pas les routes des autres modules.
- **Couche** : Infra · **Taille** : S · **Tours** : 2

## Épopée 1 — Noyau · Must

### Story 1.1 — Enveloppe complétée (FR-001, lot 1)
- **En tant que** récepteur, **je veux** savoir qui, sous quel rôle, avec quel jeton, dans quelle trace et à cause de quelle commande **afin de** vérifier les droits et rejouer la causalité.
- **Gherkin** : `Étant donné tous les champs, la construction réussit et la sérialisation est stable ; étant donné un champ obligatoire manquant, elle échoue par une variante distincte de ErreurEnveloppe.`
- **Classes** : `@happy` aller-retour sérialisé identique · `@negative` une erreur par champ manquant ; événement sans `cause` refusé · `@edge` version de type 1 et maximale ; commande initiale sans cause permise · `@security` l'enveloppe ne contient que `jeton_id`, test qui cherche un jeton sérialisé et ne le trouve pas.
- **Couche** : Domain · **Taille** : M · **Tours** : 3

### Story 1.2 — Quatre vocabulaires et charges fermées (FR-005, lot 3)
- **En tant que** récepteur, **je veux** qu'à chaque type corresponde un vocabulaire et une charge fermée **afin qu'**aucun texte libre ni champ inconnu n'entre.
- **Gherkin** : `Chaque TypeMessage appartient à exactement un vocabulaire ; une charge d'un type présentée sous un autre est refusée.`
- **Classes** : `@happy` les dix types de la tranche · `@negative` type inconnu, version inconnue · `@edge` `@context` schema.org présent ou absent · `@security` un événement OPCON présenté comme ADCON → `vocabulaire_incompatible`.
- **Couche** : Domain · **Taille** : M · **Tours** : 3

### Story 1.3 — Chaînage étendu et port de signature (FR-003, lot 2, ADR-011)
- **En tant que** coopérative, **je veux** un hachage qui couvre objet, version et acteur, et une signature obligatoire **afin que** toute retouche se voie.
- **Gherkin** : `Étant donné un SignataireLocal (clé fictive), trois faits donnent trois entrées chaînées et signées ; un signataire en échec fait échouer l'ajout sans entrée partielle.`
- **Classes** : `@happy` trois entrées, chaîne valide · `@negative` signataire en échec → aucune entrée · `@edge` genèse ; rotation de clé (l'ancienne vérifie, ne signe plus) ; propriété : deux enveloppes différentes sur un seul champ couvert → hachages différents · `@security` encodage à longueur préfixée : deux découpages ambigus ne collisionnent pas ; la clé n'apparaît dans aucun `Debug` ni message d'erreur.
- **Couche** : Domain · **Taille** : L · **Tours** : 5

### Story 1.4 — Vérification par rejeu (FR-004, DoD 1)
- **En tant que** associé, **je veux** rejouer la chaîne **afin de** savoir si l'historique a été touché.
- **Gherkin** : `Étant donné une chaîne dont un champ couvert est retouché, la vérification renvoie rompue avec la version et la raison.`
- **Classes** : `@happy` chaîne intacte, nombre d'entrées et dernier hachage · `@negative` retouche de chaque champ couvert, suppression, insertion, chacune avec sa raison · `@edge` chaîne vide, une seule entrée · `@security` chaîne entièrement recalculée sans la clé → `signature` ; entrée signée par une clé inconnue → `cle_inconnue`.
- **Couche** : Domain · **Taille** : M · **Tours** : 3

### Story 1.5 — Bus de commandes et d'événements idempotents (FR-002, DoD 5)
- **En tant que** module, **je veux** des bus en mémoire écrits comme s'ils voyageaient **afin que** doublons et retards n'aient aucun double effet.
- **Gherkin** : `Un message déjà traité renvoie le même résultat sans nouvel effet ; un fait n+2 reçu avant n+1 est refusé par l'abonné puis rejoué depuis l'audit.`
- **Classes** : `@happy` une commande, un fait, un abonné · `@negative` commande sans gestionnaire → erreur typée · `@edge` même message 100 fois en concurrence → un effet ; arrivée hors d'ordre · `@security` un abonné lecteur n'a aucune poignée sur le bus de commandes (vérifié par le typage) ; un fait sans entrée d'audit, non signé ou à signature invalide est refusé par l'abonné et compté (DoD 2, v0.2 I-1).
- **Couche** : Application · **Taille** : M · **Tours** : 3

### Story 1.6 — Habilitations et plafond le plus strict (FR-006, lot 4, ADR-012)
- **En tant que** gestionnaire, **je veux** relire et revérifier l'habilitation par `jti` **afin de** ne jamais faire confiance à des droits transportés.
- **Gherkin** : `Habilitation absente, expirée au traitement, hors portée ou de niveau insuffisant → refus typé ; le plafond effectif est le minimum du rôle et de l'entité.`
- **Classes** : `@happy` habilitation valide · `@negative` chacun des quatre refus · `@edge` expiration entre l'entrée et le traitement ; propriété : `plafond(a,b) ≤ a` et `≤ b` · `@security` nature `Agent` sur une commande qui exige `Personne` → `acteur_non_humain`.
- **Couche** : Application · **Taille** : M · **Tours** : 3

### Story 1.7 — Magasin d'audit PostgreSQL (FR-003, DoD 5, ADR-011)
- **En tant que** coopérative, **je veux** l'audit en ajout seul et l'idempotence dans la même transaction **afin qu'**aucun administrateur applicatif ne retouche sans être vu et qu'aucun doublon ne passe.
- **Gherkin** : `L'ajout et le marquage messages_traites sont atomiques ; deux écritures concurrentes sur la même version → une seule gagne, l'autre conflit_de_version.`
- **Classes** : `@happy` ajout, relecture, vérification · `@negative` migration descendante puis montante sans perte de schéma · `@edge` concurrence de version ; `message_id` en double · `@security` le rôle applicatif reçoit une erreur de droit sur `UPDATE`, `DELETE`, `TRUNCATE` ; le test de falsification DoD 1 passe par un rôle d'administration de test.
- **Couche** : Infra · **Taille** : L · **Tours** : 5

### Story 1.8 — Vérificateur de jetons Keycloak (FR-006, DoD 2)
- **En tant que** adaptateur HTTP, **je veux** vérifier RS256, `iss`, `aud`, `exp`, `nbf`, portée et niveau contre le JWKS du royaume **afin de** refuser tout jeton douteux.
- **Gherkin** : `Jeton valide → Habilitation déposée sous son jti ; jeton expiré, mal signé, d'un autre royaume ou absent → refus typé journalisé sans le jeton.`
- **Classes** : `@happy` jeton signé par une clé de test · `@negative` expiré, mauvaise signature, mauvais `aud`, absent · `@edge` `kid` inconnu → un seul rafraîchissement du JWKS ; décalage d'horloge à la borne · `@security` `alg: none` et confusion RS256/HS256 refusés ; jeton d'un autre royaume refusé.
- **Couche** : Infra · **Taille** : M · **Tours** : 3

### Story 1.9 — Signataire OpenBao transit (FR-003, ADR-011)
- **En tant que** OS dans le cluster, **je veux** signer par OpenBao sans jamais voir la clé **afin qu'**une compromission de l'OS n'emporte pas la capacité de re-signer la chaîne.
- **Gherkin** : `Étant donné une clé transit ed25519 non exportable, signer puis vérifier réussit ; une signature OpenBao se vérifie par la même routine que la signature locale.`
- **Classes** : `@happy` signer, vérifier · `@negative` OpenBao indisponible → `signataire_indisponible`, aucune entrée · `@edge` rotation de version de clé · `@security` la clé n'est pas exportable (test d'export refusé) ; le jeton d'accès à OpenBao n'apparaît dans aucun journal.
- **Prérequis à confirmer** : type de clé ed25519 et authentification Kubernetes dans la documentation d'OpenBao.
- **Couche** : Infra · **Taille** : M · **Tours** : 3

### Story 1.10 — Port de révocation (FR-006, décision du PO sur I-2, ADR-012 amendé) *(v0.2)*
- **En tant que** associé dont la session est fermée, **je veux** que mon jeton encore valide soit refusé **afin qu'**une révocation compte avant l'expiration.
- **Gherkin** : `Étant donné une déconnexion back-channel reçue de Keycloak pour un sujet ou une session, quand une commande arrive avec un jeton de ce sujet ou de cette session émis avant la révocation, alors elle est refusée (jeton_revoque).`
- **Classes** : `@happy` déconnexion reçue, commande suivante refusée · `@negative` `logout_token` mal signé, expiré, d'un autre royaume → 400, rien n'est révoqué · `@edge` jeton émis après la révocation accepté ; purge des révocations après l'expiration maximale · `@security` `POST /v1/revocations` n'est joignable que depuis l'espace de noms confiance (politique réseau) ; une fausse déconnexion ne révoque rien.
- **Prérequis à confirmer** : back-channel logout de Keycloak et contenu du `logout_token`. S'il diffère, arrêt et arbitrage.
- **Couche** : Application, Infra · **Taille** : M · **Tours** : 3

## Épopée 2 — Rôle d'associé · Must *(domaine minimal, données fictives, jusqu'à la validation du glossaire)*

### Story 2.1 — Proposer, consentir, objecter (FR-010 à 012, ADR-011)
- **En tant qu'**associé, **je veux** proposer une RFC, y consentir ou y objecter **afin que** chaque acte laisse une preuve.
- **Gherkin** : `Une proposition ouverte reçoit consentements et objections ; l'état est le repli des faits audités ; une objection porte un motif de la liste fermée et une référence.`
- **Classes** : `@happy` proposer, consentir, objecter, tous audités · `@negative` proposition inconnue ou close, motif hors liste, sujet hors forme · `@edge` second consentement du même associé sans effet ; objection puis consentement `[hypothèse à valider en phase B : règle dans une seule table du domaine]` · `@security` jeton d'agent refusé sur les trois commandes ; aucun champ de commentaire n'existe.
- **Couche** : Domain, Application · **Taille** : L · **Tours** : 5

### Story 2.2 — Signaler un conflit, décider l'escalade (FR-013, 014, DoD 6)
- **En tant que** personne qui tranche, **je veux** qu'un conflit ne devienne une RFC qu'après ma décision nommée **afin qu'**aucune escalade ne soit automatique.
- **Gherkin** : `Un signal OPCON n'entraîne aucun fait ADCON ; EscaladeDecidee porte l'acteur et le rôle du décideur ; une proposition qui cite un conflit non escaladé est refusée (conflit_non_escalade).`
- **Classes** : `@happy` signaler, décider, proposer en citant · `@negative` décider sur un conflit inconnu ou déjà tranché · `@edge` deux décisions concurrentes, une seule gagne ; doublon de signal · `@security` jeton d'agent refusé ; un test affirme qu'aucun abonné ne produit de fait ADCON à partir d'un signal.
- **Couche** : Domain, Application · **Taille** : M · **Tours** : 3

### Story 2.3 — Adaptateur HTTP actix-web (contrat, ADR-013, ADR-016)
- **En tant que** associé, **je veux** soumettre une commande par `POST /v1/commandes` **afin de** faire descendre une action sur le bus.
- **Gherkin** : `Les routes du contrat existent et répondent ; chaque refus porte un code du contrat sans écho de la charge ni du jeton ; le même message_id rejoué renvoie le même Accuse avec doublon: true.`
- **Classes** : `@happy` commande acceptée → 202 · `@negative` chaque code de refus du contrat atteint au moins une fois · `@edge` corps vide, corps maximal (borne de taille), en-tête `Authorization` mal formé · `@security` corps avec champ inconnu → `schema_invalide` ; `/sante` et `/pret` n'exposent aucune configuration.
- **Couche** : Infra · **Taille** : M · **Tours** : 3

## Épopée 3 — Vue · Must

### Story 3.1 — Projection et lecture (FR-020, FR-004)
- **En tant que** cockpit Foyer, **je veux** lire `GET /v1/faits` et `GET /v1/audit/{flux}/verification` **afin d'**afficher la boucle sans être un passage obligé.
- **Gherkin** : `Un fait audité apparaît dans la projection avec son état ; la projection se reconstruit depuis audit_entrees ; couper la vue ne change rien aux commandes.`
- **Classes** : `@happy` fait visible, chaîne intacte · `@negative` `POST` sur `/v1/faits` refusé · `@edge` projection vide ; pagination à la borne 200 ; chaîne rompue affichée `rompue` · `@security` la réponse ne contient ni sujet, ni `jti`, ni charge (test par schéma et par recherche de valeurs semées) ; la projection n'applique aucun fait dont la signature ne vérifie pas (v0.2, I-1).
- **Couche** : Infra · **Taille** : M · **Tours** : 3

### Story 3.2 — Proposition côté cockpit, adressée à l'humain (R1)
- **En tant que** PO, **je veux** une proposition écrite de lecture de `/v1/faits` par le cockpit **afin de** décider moi-même de la porter dans Foyer.
- **Gherkin** : `docs/propositions/cockpit-lecture-faits.md décrit le changement ; aucun fichier de Foyer n'est modifié par un agent.`
- **Classes** : `@happy` proposition relue · `@negative` un commit de la tranche qui toucherait un chemin hors du dépôt Kongruenz est refusé par le gate (v0.2, I-6) · `@edge` cockpit absent : la tranche fonctionne · `@security` la proposition ne demande au cockpit aucun droit d'écriture.
- **Couche** : documentation · **Taille** : S · **Tours** : 2

## Épopée 4 — Terrain · Must

### Story 4.1 — Cluster k3d et terrain cloisonné (FR-030, DoD 3, ADR-014)
- **Gherkin** : `Une commande lève k3d (un serveur, registre local, sans traefik) ; quatre espaces de noms par famille, refus par défaut ; un Job de test tente chaque flux non déclaré de la matrice (architecture § 8) et constate l'échec.`
- **Classes** : `@happy` chaque flux déclaré passe · `@negative` chaque flux non déclaré échoue · `@edge` DNS interne permis, sortie internet refusée · `@security` l'OS ne joint ni Garage ni OpenBao hors de son chemin nommé.
- **Prérequis à confirmer** : contrôleur de politiques réseau de k3s actif sous k3d (le test lui-même le prouve ; s'il échoue, arrêt et arbitrage : nouvelle brique).
- **Couche** : IaC · **Taille** : L · **Tours** : 5

### Story 4.2 — Socle Helm et chart de l'OS (FR-031, DoD 4)
- **Gherkin** : `Le chart os-associe ne produit ses ressources que par les gabarits du socle ; le test lit le rendu de helm template et refuse chaque chart fautif de deploiement/tests/os-fautifs/.`
- **Classes** : `@happy` chart de l'OS rendu conforme · `@negative` root, limite retirée, sortie ouverte, secret en valeur → refusés · `@edge` un OS qui durcit (limite plus basse) passe · `@security` surcharge par `values` imbriqués et ressource écrite à la main hors gabarit → détectées.
- **Couche** : IaC · **Taille** : L · **Tours** : 5

### Story 4.3 — Briques de confiance : OpenBao et Keycloak par Flux (FR-032)
- **Gherkin** : `Flux, depuis un OCIRepository du registre local, installe OpenBao (transit, clé ed25519 non exportable) et Keycloak (royaume de test versionné, comptes fictifs, clients personne et agent, jetons d'accès de 5 minutes [hypothèse à valider], déconnexion back-channel vers l'OS).`
- **Classes** : `@happy` réconciliation verte · `@negative` manifeste invalide bloque sa Kustomization seulement · `@edge` premier démarrage à vide (initialisation et descellement de test) · `@security` secrets d'amorçage chiffrés par SOPS avec une clé age de test ; aucun secret en clair dans `deploiement/`.
- **Fait (2026-12-12, gate `terrain`)** : Flux depuis l'OCIRepository du registre local ; OpenBao en raft
  persistant (pas de mode dev), initialisé et descellé au premier démarrage, redémarré puis déverrouillé
  par `harness/deverrouiller-openbao.sh`, la signature d'avant le redémarrage se vérifie encore ;
  instantané pris après la création de la clé ; Keycloak par l'opérateur sur sa base propre (CNPG entre
  donc en 4.3, A-1), royaume importé, jetons mesurés à 300 s, faux secret refusé ; secrets d'amorçage
  tirés au hasard, chiffrés par SOPS vers une clé age de test par zone (la clé de la zone 1 ne déchiffre
  pas la zone 2), déchiffrés par Flux et comparés ; manifeste invalide : sa Kustomization seule échoue ;
  aucune politique réseau hors `flux.yaml` (celle que l'opérateur Keycloak pose d'office est coupée) ;
  depuis le poste, seul Keycloak répond, et ne répond plus sans son ouverture déclarée (A-7 levé).
  Rendu seulement : déconnexion back-channel (l'OS arrive en 4.5). Consigné pour 4.5 : refus d'écrire
  pendant qu'OpenBao est scellé (A-9). Mémoire : `docs/pilotage/memoire-terrain.md`.
- **Couche** : IaC · **Taille** : L · **Tours** : 5

### Story 4.4 — Briques de données : CloudNativePG et Garage par Flux (FR-032)
- **Gherkin** : `Flux installe CNPG (un cluster PostgreSQL, archive continue) et Garage (quatre buckets séparés) ; la base archive vers son bucket.`
- **Classes** : `@happy` archive présente dans Garage · `@negative` identifiants d'archive faux → échec explicite · `@edge` Garage redémarré pendant l'archivage · `@security` identifiants d'archive venus d'OpenBao ou de SOPS ; un bucket n'est pas lisible avec les identifiants d'un autre.
- **Prérequis à confirmer** : verrouillage d'objets de Garage (R4), procédure d'archive de CNPG vers S3.
- **Fait (2026-12-12, gate `terrain`)** : Garage v2.6.0 (chart pris dans les sources de l'étiquette,
  empreinte vérifiée) et la base de l'OS `os-pg` (CNPG 1.31) par la Kustomization Flux `briques-zone-1`,
  secrets de la zone 1 chiffrés par SOPS vers sa clé age de test. Quatre buckets (`archives-base`,
  `fichiers`, `sauvegardes-confiance`, `preuves`), une clé par bucket née hors de Garage puis importée ;
  `@security` : la clé d'un bucket est refusée (403) sur un autre, acceptée (200) sur le sien ;
  `@happy` : segments WAL dans `archives-base` et sauvegarde de base terminée ; `@edge` : Garage arrêté,
  la tentative d'archive échoue (comptée), le segment est archivé à son retour sans intervention ; `@negative` : identifiants faux →
  `pg_stat_archiver` compte l'échec et le journal porte `AccessDenied`, puis Flux rétablit le secret et
  l'archive reprend. L'instantané d'OpenBao (pris en 4.3) est déposé dans `sauvegardes-confiance`, sans
  aucune part de déverrouillage. Archive par l'interface native (A-8, option 1, provisoire). Non fait :
  écriture du dernier hachage d'audit dans `preuves` (côté noyau), verrouillage d'objets de Garage
  `[à confirmer]`, restauration (4.6).
- **Zone 3** (ADR-018 § 0, 2026-12-12) : le bucket Garage des preuves représente la zone 3 hors ligne, en ajout seul, et reçoit aussi la **copie du dernier hachage de la chaîne d'audit** (RFC : « copié hors de portée des zones 1 et 2 »). Cette story crée le bucket et ses identifiants séparés ; l'écriture du hachage côté noyau vient plus tard.
- **Couche** : IaC · **Taille** : L · **Tours** : 5

### Story 4.5 — L'OS dans le cluster, de bout en bout (doc vivante, flux 1 à 5 du PRD)
- **Gherkin** : `L'image de l'OS est construite, poussée au registre local, déployée par Flux ; les cinq flux critiques du PRD rejoués contre le service passent ; la latence au 95ᵉ centile et la mémoire du terrain sont mesurées et consignées au registre (NFR : mesure, pas gate ; v0.2 I-5).`
- **Classes** : `@happy` flux 1 et 2 · `@negative` flux 4 (refus de jetons) · `@edge` flux 5 (doublon) · `@security` flux 3 (retouche détectée) ; image analysée, SBOM produit.
- **Couche** : IaC, CI · **Taille** : M · **Tours** : 3

### Story 4.6 — Reconstruction et restauration (FR-033, DoD 7)
- **Gherkin** : `Depuis un poste vierge muni de Git : une commande lève le cluster, Flux réconcilie, CNPG restaure la base depuis Garage, la chaîne restaurée est vérifiée intacte ; un runbook décrit chaque étape.`
- **Classes** : `@happy` reconstruction complète · `@negative` archive absente → échec explicite, pas de base vide silencieuse · `@edge` restauration à un point donné · `@security` aucune donnée d'identification en clair dans le runbook ni la commande.
- **Preuve** : rejouée par les associés sur 32 Go et 16 Go ; la machine de sonde (7 Go) ne prouve qu'un terrain réduit.
- **Prérequis à confirmer** : restauration d'OpenBao (instantané) et de CNPG.
- **Couche** : IaC, ITIL · **Taille** : L · **Tours** : 5

### Story 4.7 — Ni secret ni donnée personnelle (FR-034, DoD 8)
- **Gherkin** : `Après un parcours complet, un test lit les journaux de tous les pods et la sortie de métriques et n'y trouve ni jeton, ni clé, ni donnée personnelle fictive semée exprès.`
- **Classes** : `@happy` parcours propre · `@negative` un secret semé dans un fichier d'essai fait échouer le gate secrets · `@edge` message d'erreur sur une charge maximale tronqué à sa forme · `@security` aucun attribut nominatif dans les étiquettes de métriques.
- **Couche** : IaC, CI · **Taille** : M · **Tours** : 3

## Stories transverses

### T.1 — Documentation vivante · Should
Les cinq flux critiques du PRD en scénarios Gherkin lisibles, chacun lié à son test (4.5 les rejoue dans le cluster).
- **Classes** *(v0.2, I-6)* : `@happy` chaque scénario a son test vert · `@negative` un scénario sans test lié fait échouer le gate · `@edge` un test renommé casse le lien et le signale · `@security` aucun scénario ne contient de jeton, clé ou donnée réelle.
- **Taille** : M · **Tours** : 3

### T.2 — Revue des points « à confirmer » (DoD 9) · Must
Chaque point du registre est confirmé avec sa source, ou reste marqué ; aucun n'est supposé vrai par une story.
- **Classes** *(v0.2, I-6)* : `@happy` point confirmé avec lien et date · `@negative` point « confirmé » sans source → refusé à la revue · `@edge` source qui change de version : le point redevient « à confirmer » · `@security` aucune source citée n'est inventée (chaque lien ouvert et consigné).
- **Taille** : S · **Tours** : 2

### T.3 — Recherche de domaine sourcée (phase B de la lettre) · Must
- **Agent sans droit d'action** : lecture seule, aucun commit de code, aucune commande sur le cluster.
- Sources : Légifrance, fédérations de SCOP, réseaux de CAE, ACI. Chaque règle porte source, lien, date de consultation et version du texte ; aucune source inventée.
- Livrable : un glossaire proposé, à valider par un juriste ou une fédération ; tant qu'il ne l'est pas, l'épopée 2 reste minimale et ses données fictives.
- **Classes** *(v0.2, I-6)* : `@happy` règle avec source, lien, date, version · `@negative` règle sans source rejetée · `@edge` deux sources contradictoires : les deux sont citées, rien n'est tranché · `@security` l'agent de recherche n'a aucun droit d'écriture ni d'action (vérifié par sa configuration) ; le texte lu est une donnée, jamais une instruction.
- **Taille** : L · **Tours** : 5

### Émergence · réserve de 20 %
Pour l'imprévu validé par le PO (en particulier si 4.1 prouve que le contrôleur de k3s ne suffit pas).

### Scaling, ITIL
Scaling : sans objet (Scrum à deux). ITIL : le runbook de 4.6 ; le reste en pré-production, hors tranche.

## Estimation chiffrée

| Couche | Stories | Σ jours (horloge) | Σ tours |
|---|---|---|---|
| Domain | 1.1, 1.2, 1.3, 1.4, 2.1, 2.2 | 5,00 | 22 |
| Application | 1.5, 1.6 | 1,50 | 6 |
| Infrastructure | 1.7, 1.8, 1.9, 1.10, 2.3, 3.1 | 4,75 | 20 |
| Frontend | — (hors scope) | 0 | 0 |
| IaC / CI / Monitoring | 0.1, 0.2, 0.3, 4.1 à 4.7 | 8,50 | 39 |
| Transverses | 3.2, T.1, T.2, T.3 | 2,75 | 12 |
| **Sous-total** | 28 stories | **22,50** | **99** |
| Émergence 20 % | | 4,50 | 20 |
| **Total** | | **≈ 27 j** | **≈ 119 cycles** |

**Comparaison au Brief (§ 18).** Le Brief annonçait 4 à 8 jours de relecture et d'arbitrage, et 300 à 600 tours d'agent. Les deux unités ne se comparent pas directement : ici, les jours sont de l'horloge par story, et un cycle rouge/vert/bleu compte plusieurs tours d'agent. Le pilotage (phase A bis) convertit l'un en l'autre et dit si le Brief tient. La cible de challenge reste à fixer par le PO.
