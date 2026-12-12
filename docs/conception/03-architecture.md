---
livrable: architecture
projet: Kongruenz, première tranche verticale (kit coopératif de Foyer)
persona: 03-architecte (BMAD, TOGAF phases C-D)
version: 0.2
date: 2026-12-10
redige_par: agent (rôle conception-bmad, persona 03-architecte)
entree: docs/conception/02-prd.md v0.1 (validé par le PO le 2026-12-10)
archetype: stateful api-first (couche 4 Frontend hors scope)
livrables_lies:
  - docs/conception/03b-plan-vulnerabilites.md
  - docs/contrat/openapi.yaml
  - docs/adr/ADR-011 à ADR-016 (acceptés par le PO le 2026-12-11)
signature_humaine:
  nom: Gilles
  role: PO
  date: 2026-12-11
statut: VALIDÉ par le PO le 2026-12-11 (« oui »), version 0.2
revision_0_2: "2026-12-11, rebouclage du validateur : I-1 vérification de signature à la réception, I-2 port Revocations et flux Keycloak → OS, I-4 table glossaire → code, I-7 durée des jetons"
---

# Architecture technique : Kongruenz, première tranche verticale

*Livrable de l'architecte. Sept couches, données et flux, menaces, ADR. Les ADR 011 à 016 sont **proposés** : aucun n'est adopté sans le PO. Rien ici n'amende les ADR 001 à 010 ; quand la tranche les contredit ou les dépasse, une proposition d'amendement est écrite pour l'humain (§ 12).*

## 0. Vue d'ensemble

```
            Keycloak (jetons courts)          OpenBao (transit : signer, vérifier)
                     │ clés publiques               ▲ signer(hachage)
                     ▼                              │
 associé ──HTTP──▶ [adaptateur HTTP de l'OS]──▶ bus de commandes ──▶ gestionnaire (associe-application)
   (jeton)          vérifie le jeton,                 (id de jeton      │ décide (associe-domain)
                    dépose l'habilitation             seul)            ▼
                    sous son jti                               magasin d'audit (noyau)
                                                               hache, signe, ajoute ── PostgreSQL (CNPG)
                                                                       │                    │ archive
                                                                       ▼                    ▼
                                                         bus d'événements ──▶ projection de vue    Garage (S3)
                                                                                  │
                                              cockpit Foyer (lecture seule) ◀─GET /v1/faits
```

Dépendances vers l'intérieur : `associe-domain` ne connaît que `kongruenz-kernel` ; `associe-application` connaît les ports ; l'infrastructure et l'adaptateur HTTP connaissent tout le reste. Le cockpit n'est sur aucun chemin d'écriture : on peut le couper sans rien changer (pas de centre caché).

## 1. Couche Domain *(SRP, DIP ; racine : Ubuntu)*

**Noyau (`kongruenz-kernel`)**, complété :

- `Enveloppe` (remplace l'usage de `EventEnvelope` pour la tranche ; `EventEnvelope` reste compilable pour les modules existants) :
  `message_id`, `type_message` (`TypeMessage { module, agregat, nom, version }`), `vocabulaire` (`AdconCommande | AdconEvenement | OpconCommande | OpconEvenement`), `survenu_le`, `agregat_id`, `agregat_version`, `acteur` (`ActeurId`, opaque), `nature_acteur` (`Personne | Agent | Service`), `role`, `jeton_id` (le `jti`, jamais le jeton), `trace_id`, `cause` (`Option<MessageId>` : `None` seulement pour une commande initiale ; obligatoire pour tout événement).
  Constructeur fallible : chaque champ manquant est une variante de `ErreurEnveloppe`.
- `Charge` : trait scellé, implémenté seulement par des types de charge fermés ; pas de `serde_json::Value` dans l'enveloppe d'un fait audité.
- `EntreeAudit` : `sequence`, `flux` (`agregat_type`, `agregat_id`), `version`, `enveloppe`, `hash_charge`, `hash_precedent`, `hash_entree`, `signature`, `cle_id`.
- `hash_entree = SHA-256(hash_precedent ‖ hash_charge ‖ agregat_type ‖ agregat_id ‖ version ‖ survenu_le ‖ type_message ‖ acteur ‖ nature_acteur ‖ role ‖ cause)`, champs encodés avec longueur préfixée (pas d'ambiguïté de concaténation). L'acteur est donc chaîné (lot 2).
- `Plafond` : `min(plafond_role, plafond_entite)` sur un ordre total de niveaux ; la fonction est pure et testée par propriétés.

**Rôle d'associé (`associe-domain`)** : agrégats `Proposition` et `Conflit`, chacun reconstruit par repli de ses faits (ADR-011). Invariants dans les fonctions de décision :

- `Proposition::consentir(acteur)` : refuse si close, idempotent pour le même acteur.
- `Proposition::objecter(acteur, motif, reference)` : motif dans `MotifObjection { Alterite, Reversibilite, Doctrine }`.
- `Conflit::decider_escalade(decideur)` : refuse si déjà tranché ; produit `EscaladeDecidee { conflit_id }`, le nom du décideur vit dans l'enveloppe.
- `Proposition::proposer(sujet)` avec `Sujet::Escalade(conflit_id)` : l'application vérifie que le conflit est `Escalade` avant d'accepter.
- La **nature d'acteur** est vérifiée dans le domaine : les cinq commandes exigent `Personne`.

Les rattachements ADCON/OPCON et la règle « objection puis consentement » restent `[hypothèse à valider en phase B]` ; ils vivent dans une seule table de correspondance du domaine pour être changés en un point.

## 2. Couche Application *(ISP, OCP, DRY)*

Ports (traits du noyau, implémentés en infrastructure) :

| Port | Méthodes | Adaptateurs |
|---|---|---|
| `Signataire` | `signer(&[u8]) -> Signature`, `verifier(&[u8], &Signature, cle_id)`, `cle_courante()` | `SignataireLocal` (Ed25519, clé fictive de dev), `SignataireOpenBao` (transit) |
| `MagasinAudit` | `ajouter(entree, version_attendue)`, `charger(flux)`, `verifier(flux)` | `MagasinAuditMemoire` (tests), `MagasinAuditPg` |
| `MessagesTraites` | `deja_traite(message_id) -> Option<Resultat>`, `marquer` | mémoire, PostgreSQL (même transaction que l'ajout) |
| `Habilitations` | `deposer(jti, habilitation)`, `lire(jti)` | mémoire, à durée de vie bornée par `exp` |
| `VerificateurJeton` | `verifier(jeton_brut) -> Habilitation` | `VerificateurKeycloak` (JWKS), `VerificateurFictif` (tests) |
| `Projection` | `appliquer(fait)`, `lire(page)` | PostgreSQL |
| `Revocations` *(v0.2, I-2)* | `revoquer(sujet, session, avant)`, `est_revoque(habilitation) -> bool` | mémoire (tranche), alimenté par l'adaptateur de déconnexion Keycloak |

Cas d'usage (un gestionnaire par commande) : lire l'habilitation par `jti` et la revérifier (expiration, portée, niveau, plafond), refuser si `message_id` déjà traité (renvoyer le même résultat), charger l'agrégat, décider, construire l'enveloppe du fait (`cause` = la commande), **ajouter à l'audit (hache + signe) dans la même transaction que `messages_traites`**, puis publier sur le bus d'événements. Publication après validation de la transaction : un abonné ne voit jamais un fait non audité.

**Réception (v0.2, I-1, DoD 2).** Le bus d'événements transporte un `FaitAudite` : l'enveloppe et son `EntreeAudit` (hachages, signature, `cle_id`). Avant d'appliquer, tout abonné recalcule le hachage d'entrée et vérifie la signature par `Signataire::verifier`. Un fait sans entrée, non signé, ou de signature invalide est refusé, non appliqué, et compté (`faits_refuses_total{raison}`). Le type `FaitAudite` ne se construit que par le magasin d'audit : un abonné ne peut pas recevoir un fait brut.

**Révocation (v0.2, I-2).** Le gestionnaire interroge `Revocations::est_revoque` après la revérification de l'habilitation. L'adaptateur reçoit la déconnexion de Keycloak (OIDC back-channel logout : un `logout_token` signé, vérifié comme un jeton, qui désigne un sujet ou une session) et l'inscrit jusqu'à l'expiration maximale des jetons. `[à confirmer : back-channel logout et contenu du logout_token dans la documentation de Keycloak ; si le mécanisme diffère, arrêt et arbitrage avant la story 1.10]`

Retards : un fait de version `n+2` pour un agrégat dont la projection est à `n` est **refusé** par l'abonné puis rejoué depuis l'audit (la projection se reconstruit depuis `audit_entrees`). Pas de file d'attente en mémoire : plus simple, et le bus en mémoire ne réordonne pas. `[hypothèse à valider par la story FR-002]`

## 3. Couche Infrastructure backend *(LSP, DIP) · persistance*

- **PostgreSQL via `sqlx`** (déjà dans le workspace), requêtes SQL écrites à la main, migrations réversibles.
- **Audit** : table `audit_entrees` (§ 10 du PRD), `UNIQUE(flux_type, flux_id, version)` pour la concurrence optimiste, `UNIQUE(message_id)`. Le rôle applicatif n'a que `INSERT` et `SELECT` (révocation de `UPDATE`, `DELETE`, `TRUNCATE` dans la migration). Le test de falsification (DoD 1) se fait avec un rôle d'administration de test, séparé.
- **Adaptateur HTTP** : `actix-web` dans `associe-infrastructure` (ou un crate d'adaptateur, à trancher en story), monté par `apps/kongruenz-monolith`. Pour la tranche, le monolithe ne monte **que** le noyau et `associe` ; les modules existants restent dans le workspace mais hors binaire de la tranche (une fonctionnalité Cargo `tranche` le borne). `[hypothèse à valider : ou un binaire dédié]`
- **Signature OpenBao** : moteur `transit`, clé `ed25519` ; l'application appelle `sign` et `verify`, n'exporte jamais la clé (clé créée non exportable). L'authentification à OpenBao passe par le compte de service Kubernetes. `[à confirmer : type de clé ed25519 et méthode d'authentification kubernetes dans la documentation d'OpenBao]`
- **Jetons** : vérification RS256 contre les clés publiques du royaume (JWKS mis en cache, rafraîchi sur `kid` inconnu), contrôle de `iss`, `aud`, `exp`, `nbf`, portée, niveau. Le niveau est lu dans `acr` et la nature d'acteur dans un attribut de client. `[hypothèse à valider : noms de claims, à fixer dans la configuration du royaume]`

## 4. Couche Frontend

Hors scope. La vue est le cockpit, produit Foyer. La tranche publie `GET /v1/faits` et rédige pour l'humain une proposition de lecture côté cockpit (`docs/propositions/cockpit-lecture-faits.md`, à écrire en fabrication, jamais appliquée par un agent dans Foyer).

## 5. Couche IaC

**Terrain** (ADR-014) :

```
deploiement/
  cluster/k3d.yaml                 # un serveur, registre local, sans traefik
  terrain/                         # Kustomize
    base/                          # espaces de noms par famille + NetworkPolicy refus-tout
    familles/{confiance,donnees,os,applicatifs}/
    ouvertures/                    # une NetworkPolicy par flux déclaré, nommée d'après la matrice § 8
  briques/                         # Flux HelmRelease / manifests : openbao, keycloak, cnpg, garage
  helm/socle/                      # chart de bibliothèque (type: library), versionné
  helm/os-associe/                 # chart d'application, dépend de socle
  flux/                            # OCIRepository + Kustomizations, ordre par dependsOn
  tests/                           # anti-affaiblissement du socle, flux non déclarés, reconstruction
```

- **Familles** : `confiance` (OpenBao, Keycloak), `donnees` (CNPG, Garage), `os` (l'OS associé), `applicatifs` (vide dans la tranche ; le cockpit s'y place s'il tourne dans le cluster). `[hypothèse à valider : Flux dans flux-system, hors familles]`
- **Réseau** : refus par défaut en entrée et en sortie dans chaque espace de noms ; DNS interne ouvert ; chaque autre flux est une politique nommée. k3s embarque un contrôleur de politiques réseau actif par défaut `[à confirmer : documentation de k3s, et prouvé par le test DoD 3 lui-même]`.
- **Socle Helm** : gabarits `socle.deployment`, `socle.service`, `socle.networkpolicy`, `socle.serviceaccount`. Ils imposent `runAsNonRoot`, `readOnlyRootFilesystem`, `allowPrivilegeEscalation: false`, `capabilities.drop: [ALL]`, `seccompProfile: RuntimeDefault`, requêtes et limites, `automountServiceAccountToken` seulement si OpenBao l'exige, aucun `env` en valeur littérale pour une clé déclarée secrète. Le chart de l'OS n'écrit pas de `Deployment` à lui : il appelle le gabarit.
- **Anti-affaiblissement (DoD 4)** : `helm template` du chart de l'OS, puis un test Rust (`serde_yaml`, déjà au workspace) qui vérifie chaque garde-fou **sur le rendu**. Des charts d'essai fautifs (`deploiement/tests/os-fautifs/`) doivent tous être refusés.
- **Flux** : source `OCIRepository` poussée dans le registre local de k3d depuis la copie Git (`flux push artifact`). Pas de serveur Git dans le cluster, pas de poussée vers GitHub (ADR-014).
- **Secrets** : valeurs fictives de dev générées au premier démarrage et rangées dans OpenBao ; pour l'amorçage (avant OpenBao), un fichier SOPS chiffré pour une clé age **de test** `[point irréversible : les vraies clés age sont hors tranche]`. Aucun secret en clair dans `deploiement/`.
- **Mémoire** : limites par espace de noms ; budget cible ≤ 10 Go pour le terrain `[hypothèse à valider à la première levée]`. La machine de sonde (7 Go) lèvera un terrain réduit (sans Keycloak ou sans Garage) pour les tests unitaires d'IaC ; le terrain complet se prouve sur les machines de 16 et 32 Go.

**Mapping ISO 27001 → IaC**

| Contrôle | Mise en œuvre |
|---|---|
| A.5.9 inventaire des actifs | manifestes Kustomize et Flux = inventaire déclaratif |
| A.5.15 / A.8.3 contrôle d'accès | Keycloak, plafond le plus strict, RBAC Kubernetes minimal par compte de service |
| A.8.24 cryptographie | signature Ed25519 via OpenBao transit ; TLS interne `[hypothèse à valider : maillage TLS hors tranche, flux internes en clair au cluster local, cf. § 8]` |
| A.8.15 journalisation | audit chaîné ; journaux sans PII ni secret (DoD 8) |
| A.8.20 / A.8.22 sécurité et cloisonnement réseau | refus par défaut, ouvertures nommées (DoD 3) |
| A.8.13 sauvegarde | archive CNPG vers Garage, restauration prouvée (DoD 7) |
| A.8.9 gestion de configuration | GitOps par Flux, socle non assouplissable (DoD 4) |

## 6. Couche CI/CD

- Gates locales d'abord (minutes GitHub payantes) : `bash harness/ci.sh` rejoue tout ; le workflow GitHub complet ne tourne que sur `main`.
- Gates : `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, `cargo deny check`, gate secrets, gate contrat (§ 9), gate socle (DoD 4), gate mutants (kit Foyer), gate réseau (DoD 3, dans le cluster), gate reconstruction (DoD 7, sur machine d'associé), analyse d'image et SBOM.
- Gates lourdes sous `nice -n 19`, `CARGO_BUILD_JOBS=4` et le verrou commun `flock -o ~/.cache/gates-lourds.lock`.
- Les commandes exactes vivent dans l'`AGENTS.md` du dépôt (à créer en fabrication, story habilitante).

## 7. Couche Monitoring et sécurité

Prometheus, Grafana et Loki sont dans la RFC mais **aucun lot ne les exige** : hors tranche (sobriété). La tranche expose `/sante`, `/pret` et un compteur de refus par code au format texte Prometheus, sans étiquette nominative `[hypothèse à valider : même ce compteur n'est exigé par aucun lot ; il sert la preuve DoD 8]`. Plan de vulnérabilités : `03b-plan-vulnerabilites.md`.

## 8. Données et flux

**Données stockées**

| Donnée | Classification | Personnelle | Où | Chiffrée au repos |
|---|---|---|---|---|
| Entrées d'audit (enveloppe, charge fermée) | confidentiel | oui : identifiant d'acteur pseudonyme (sujet Keycloak) ; données fictives dans la tranche | PostgreSQL, archive Garage | non dans la tranche : disque local ; chiffrement des preuves vers les clés des associés hors tranche (RFC) |
| Projection de vue | interne | non (rôle seul) | PostgreSQL | non |
| Comptes de test | confidentiel | fictifs | Keycloak (sa base sur CNPG) | non |
| Clés de signature | secret | non | OpenBao (transit, non exportable) ; clé locale fictive en dev | OpenBao : scellé |
| Secrets d'amorçage | secret | non | SOPS (clé age de test) | oui |

**Flux internes** (chacun une politique réseau nommée)

| De → vers | Protocole · port | Données | Chiffré | Autorisé par |
|---|---|---|---|---|
| associé (poste) → OS | HTTP 8080 via port local k3d | commande, jeton | non en local `[hypothèse à valider]` | ADR-014 |
| OS → Keycloak | HTTP 8080 (JWKS) | clés publiques | non en local | ADR-012 |
| associé (poste) → Keycloak | HTTP via port local | identifiants de test | non en local | ADR-012 |
| OS → OpenBao | HTTP 8200 | hachage à signer, signature | non en local `[hypothèse à valider : TLS d'OpenBao activé dès la tranche ?]` | ADR-011 |
| OS → PostgreSQL (CNPG) | 5432 | entrées d'audit | TLS (CNPG le fournit par défaut `[à confirmer]`) | ADR-011 |
| Keycloak → OS *(v0.2)* | HTTP 8080 `POST /v1/revocations` | `logout_token` (sujet ou session) | non en local | ADR-012 amendé |
| Keycloak → PostgreSQL (`keycloak-pg`, base propre dans `confiance`, A-1) | 5432 | comptes | TLS `[à confirmer]` | ADR-014 |
| CNPG → Garage | S3 3900 | archive de base | non en local | ADR-014 |
| Flux → registre local | OCI | manifestes | non en local | ADR-014 |
| cockpit → OS | HTTP 8080 `GET /v1/faits` | projection | non en local | R1 |
| import du royaume (Job de l'opérateur Keycloak) → PostgreSQL de Keycloak *(4.3)* | 5432 | royaume de test | non en local | A-2 |
| opérateur Keycloak → API de la grappe *(4.3)* | 6443 (nœud serveur, après traduction) | ressources Keycloak | TLS | A-2 |
| instance CNPG → API de la grappe *(4.3 : `keycloak-pg` ; 4.4 : `os-pg`)* | 6443 (idem) | état de l'instance | TLS | A-2 |
| opérateur CNPG (`cnpg-system`) → instance CNPG *(4.3 : `keycloak-pg` ; 4.4 : `os-pg`)* | 8000 | état de l'instance | TLS | A-2 |

Chaque ligne est déclarée dans `deploiement/plomberie/flux.yaml`, seule source des politiques rendues et du test réseau (gate `terrain`). Les espaces techniques (`cnpg-system`, `flux-system`) sont hors zones et sans refus par défaut ; seul le côté zone d'un flux qui les touche est une politique.

**Flux externes** : aucun à l'exécution. Au montage seulement : téléchargement des images et des charts (registres publics), sortant, HTTPS. `[à lister à la première levée : registres exacts]`

## 8bis. Glossaire DDD → code *(v0.2, I-4)*

| Terme (glossaire provisoire) | Type Rust | Crate |
|---|---|---|
| Message, commande, événement | `Enveloppe`, `MessageId`, `TypeMessage` | `kongruenz-kernel` |
| Vocabulaire (ADCON/OPCON, commande/événement) | `Vocabulaire` | `kongruenz-kernel` |
| Acteur, nature d'acteur, rôle | `ActeurId`, `NatureActeur`, `Role` | `kongruenz-kernel` |
| Habilitation, plafond | `Habilitation`, `Plafond`, `Niveau` | `kongruenz-kernel` |
| Preuve, entrée d'audit, chaîne | `EntreeAudit`, `FaitAudite`, `Verification`, `RaisonRupture` | `kongruenz-kernel` |
| Proposition de RFC, consentement, objection, motif | `Proposition`, `Consentement`, `Objection`, `MotifObjection` | `associe-domain` |
| Signal de conflit, escalade, décideur | `Conflit`, `EscaladeDecidee` (décideur = acteur de l'enveloppe) | `associe-domain` |
| Référence (doctrine, objet) | `Reference`, `EspaceReference` | `kongruenz-kernel` |

## 9. Contrat API · matérialisé (ADR-013)

`docs/contrat/openapi.yaml`, écrit maintenant, avant le code. Le code rejoint le fichier, jamais l'inverse.

1. **Annotation** : pas de génération de spec depuis le code (ce serait une dépendance de plus et inverserait la source). Les types de charge Rust et les schémas JSON fermés de `docs/contrat/schemas/` sont tenus égaux par un test.
2. **Client généré** : sans objet (pas de frontend interne) ; le cockpit lit un seul point d'entrée.
3. **Désérialisation stricte** : `#[serde(deny_unknown_fields)]` sur toute charge et tout DTO ; les énumérations sont des `enum` Rust.
4. **Tests de contrat en CI** : chaque route du fichier répond sur le binaire lancé ; chaque réponse est validée contre son schéma ; chaque exemple de charge valide est accepté, chaque contre-exemple refusé, par le schéma **et** par serde. Le validateur JSON Schema n'est qu'une dépendance de développement.

Rupture du contrat = point irréversible, validation humaine.

## 10. Stratégie de tests

| Couche | Moyen | Cible |
|---|---|---|
| Domaine | TDD, propriétés (`proptest`, déjà au workspace) | invariants, plafond, chaînage |
| Application | TDD avec adaptateurs en mémoire | idempotence, retards, droits |
| Infrastructure | intégration sur PostgreSQL éphémère `[hypothèse à valider : base de test dans le cluster ou conteneur local]` | concurrence de version, révocation d'`UPDATE` |
| Contrat | binaire lancé + schémas | § 9 |
| IaC | rendu Helm, cluster k3d | DoD 3, 4, 7 |
| Mutants | gate `mutants` du kit (mutants déclarés) | chaque test porte la preuve de sa capacité à échouer |

Classes 4×N : conditionnement stateful (`@edge` = concurrence + base) et API-first (`@security` = abus du contrat : champ inconnu, type d'un autre vocabulaire, jeton d'un autre royaume, jeton d'agent).

## 11. Modèle de menaces

Frontières de confiance : poste ↔ cluster ; OS ↔ OpenBao ; OS ↔ base ; administrateur de base ↔ audit.

| Élément / flux | STRIDE | Certitude | Exigence | Vérifiée par |
|---|---|---|---|---|
| Commande HTTP | S : jeton volé ou rejoué | plausible | SEC-001 jeton court (5 min `[hypothèse à valider]`), session révoquée refusée (port `Revocations`) | `@security` FR-006, story 1.10 |
| Bus d'événements | T/S : fait forgé ou non signé injecté | plausible | SEC-012 vérification de signature à la réception | DoD 2, stories 1.5 et 3.1 |
| `POST /v1/revocations` | S : fausse déconnexion (déni de service) | plausible | SEC-013 `logout_token` vérifié comme un jeton ; flux ouvert depuis Keycloak seul | story 1.10 |
| Commande HTTP | E : agent qui consent | avérée (c'est la règle de la lettre) | SEC-002 nature d'acteur vérifiée au domaine | `@security` FR-011 à 014 |
| Charge | T : texte libre porteur d'instruction | plausible | SEC-003 schémas fermés, `deny_unknown_fields` | `@security` FR-005 |
| Audit en base | T : retouche par un administrateur | avérée par hypothèse de menace | SEC-004 chaîne signée, clé hors base | DoD 1 |
| Audit en base | R : acteur qui nie | plausible | SEC-005 acteur chaîné et signé | FR-003 |
| Signataire | S : clé exfiltrée | plausible | SEC-006 transit non exportable ; rotation | `@edge` FR-003 |
| Réseau | I/E : OS qui joint une brique non prévue | plausible | SEC-007 refus par défaut | DoD 3 |
| Chart de l'OS | E : OS qui s'octroie root ou réseau | plausible | SEC-008 socle non assouplissable | DoD 4 |
| Journaux, métriques | I : fuite de jeton ou de PII | plausible | SEC-009 aucun écho de charge ni jeton | DoD 8 |
| Escalade | E : conflit transformé en RFC sans humain | avérée (règle de la lettre) | SEC-010 décision nommée exigée | DoD 6 |
| Bus | D/T : doublon, rejeu | avérée | SEC-011 idempotence par `message_id` | DoD 5 |

**Scénarios d'abus** (plan du pentesteur) : rejouer une commande capturée après expiration ; signer une entrée avec la clé de dev en cluster ; recalculer toute la chaîne après une retouche ; glisser `"commentaire"` dans une objection ; un pod OS qui ouvre une connexion vers Garage ; un chart d'OS qui surcharge `securityContext` par des `values` imbriqués.

## 12. ADR proposés et propositions d'amendement

| ADR | Objet | Statut | Irréversible ? |
|---|---|---|---|
| ADR-011 | Audit chaîné signé au noyau ; associé en event sourcing | **Accepté par le PO le 2026-12-11** | **oui** (persistance) : arbitrage du PO |
| ADR-012 | Seul l'identifiant de jeton voyage ; habilitations ; plafond le plus strict | **Accepté par le PO le 2026-12-11** | non |
| ADR-013 | Matérialisation du contrat API | **Accepté par le PO le 2026-12-11** | non |
| ADR-014 | Terrain : k3d, Kustomize par famille, socle Helm, Flux depuis un registre OCI local | **Accepté par le PO le 2026-12-11** | **oui** (source de vérité du déploiement) : arbitrage du PO |
| ADR-015 | Mapping branche → environnement pour la tranche | **Accepté par le PO le 2026-12-11** | **oui** : arbitrage du PO |
| ADR-016 | Dépendances nouvelles, une par lot | **Accepté par le PO le 2026-12-11** | demande expresse de la lettre : arbitrage du PO |

**Propositions d'amendement, non adoptées** (R6 du Brief) :

- *CLAUDE.md de Kongruenz et ADR-002* (« Rust uniquement ») face à la RFC (« le langage est un choix d'adaptateur ») : la tranche est entièrement en Rust et ne tranche pas ; proposer d'écrire « Rust pour le noyau et les modules ; un adaptateur peut être écrit dans un autre langage s'il respecte le contrat ».
- *ADR-006* (quatre branches `infra-*`) face à la RFC (`dev`, `staging`) : la tranche n'a qu'un environnement local et n'utilise aucune des deux (ADR-015) ; la décision est reportée au premier environnement partagé.
- *ADR-007* (Loki seul) face à la RFC (Prometheus, Grafana, Loki) : hors tranche.
- *ADR-008* (event sourcing propre à `banko`) : ADR-011 propose de remonter le chaînage au noyau, ce que l'ADR-008 annonçait déjà (« chaînage cryptographique au niveau kernel ») ; pas de contradiction, une extension du hachage.
