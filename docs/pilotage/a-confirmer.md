# Inventaire des points « à confirmer » (story T.2, DoD 9)

Relevé du 2026-12-12 sur `story/T2-plancher` (partie de `main` à `9d54d9f`). Le contrôle
`bash harness/run-a-confirmer.sh` (gate `a-confirmer`) tient cet inventaire à jour : il rougit si un
marquage du dépôt n'a pas de ligne ici, ou si une ligne cite un fichier ou un repère qui n'existe plus.

**États.**

- **confirmé** : une source lue dans cette session le dit, citée ci-dessous (S1 à S5). Le texte
  marqué n'a pas été modifié : le lever est un geste de son propriétaire (ADR et registre : le PO).
- **toujours marqué** : aucune source lue ne le tranche ; « en partie » quand la ligne mêle des
  points dont certains sont confirmés ou tranchés.
- **tranché par le PO** : une décision du registre (`PROJET.md`, « Arbitrages ») en tient lieu ; on
  cite son identifiant.
- **règle** : le marquage énonce la règle elle-même (lettre, conventions, légende), ce n'est pas une
  affirmation à vérifier.

**Sources lues dans cette session (2026-12-12).** Aucune autre n'est citée.

- **S1** — Garage, « S3 Compatibility status »,
  https://garagehq.deuxfleurs.fr/documentation/reference-manual/s3-compatibility/ : toutes les
  opérations de verrouillage d'objets (`PutObjectLockConfiguration`, `PutObjectRetention`,
  `PutObjectLegalHold` et leurs `Get…`) sont « ❌ Missing ». La page ne donne pas de version de
  Garage ; son historique s'arrête au 2022-05-25 et elle avertit que des entrées peuvent dater.
- **S2** — K3s, « Networking Services », https://docs.k3s.io/networking/networking-services :
  « K3s includes an embedded network policy controller », bâti sur la bibliothèque netpol de
  kube-router ; on le désactive par `--disable-network-policy`. Recoupé par le gate `terrain`
  (114 flux non déclarés refusés, registre du 2026-12-12) et par `run-terrain.sh`, qui compte les
  règles kube-router du nœud.
- **S3** — OpenBao, « operator raft », https://openbao.org/docs/commands/operator/raft/ :
  `bao operator raft snapshot save <fichier>` et `bao operator raft snapshot restore <fichier>`, à
  jouer contre le nœud actif (la commande ne suit pas les redirections). La page ne décrit ni le
  déverrouillage après restauration ni la rotation : la procédure complète n'est pas confirmée.
- **S4** — CloudNativePG, `docs/src/recovery.md`, dépôt `cloudnative-pg/cloudnative-pg`, branche
  `main` à `8c5bcf5df7` (lu par l'API GitHub ; le site officiel ne rend pas sans JavaScript) : la
  restauration depuis un stockage objet par Barman Cloud natif est « deprecated as of version
  1.26 », 1.31 est la dernière version mineure qui la porte, retirée à partir de 1.32.0 ; la voie
  retenue est le greffon Barman Cloud (`externalClusters` → `plugin`).
- **S5** — CloudNativePG, `docs/src/certificates.md`, même dépôt et même commit : « By default, the
  operator automatically generates a single Certificate Authority (CA) to issue both client and
  server certificates » ; le certificat serveur TLS est signé par cette CA.

Non lus, faute d'accès dans cette session : la documentation de Keycloak sur la déconnexion
back-channel (page de 690 000 caractères, la section n'a pas été atteinte), Légifrance, les
fédérations. Les points qui en dépendent restent marqués.

## Inventaire

| n | Fichier | Repère | Affirmation | État | Source ou décision | Qui peut lever |
|---|---|---|---|---|---|---|
| 1 | `AGENTS.md` | `affirmation « à confirmer » :` | règle d'arrêt devant une affirmation non vérifiée | règle | lettre de mission, phase préliminaire | — |
| 2 | `PROJET.md` | `inférieure à la machine de 16 Go visée` | la tranche tient sur 16 Go | tranché par le PO | A6 (preuve sur 7 Go, sans test de charge) ; 16 et 32 Go non mesurés | PO, associés sur leurs machines |
| 3 | `PROJET.md` | `(lecture à confirmer)` | lecture de R1 « cockpit produit Foyer » | tranché par le PO | R1 et A9 | — |
| 4 | `PROJET.md` | `## Points « à confirmer »` | titre de la section du registre | règle | lettre, critère 9 | — |
| 5 | `PROJET.md` | `Verrouillage d'objets du stockage de preuves (Garage)` | Garage verrouille-t-il les objets ? | confirmé : **non**, sur une page datée de 2022, sans version | S1 (à relire contre la version épinglée en 4.4) ; proposition P-6 (`attente-plancher.md`) | PO (mise à jour du registre) |
| 6 | `PROJET.md` | `Procédure de restauration d'OpenBao` | procédure de restauration d'OpenBao | toujours marqué | S3 en partie (commandes d'instantané seules) ; procédure non jouée | terrain, story 4.6 |
| 7 | `PROJET.md` | `Procédure d'archivage et de restauration de CloudNativePG` | procédure d'archive et de restauration de CNPG | toujours marqué | S4 en partie (voie : greffon Barman Cloud ; natif retiré en 1.32) ; non jouée | terrain, stories 4.4 et 4.6 |
| 8 | `PROJET.md` | `Glossaire du domaine (SARL, régime SCOP, CAE)` | glossaire du domaine | toujours marqué | A12 (glossaire partiel retenu) ne le valide pas | juriste ou fédération |
| 9 | `SECURITY.md` | `Accusé de réception visé : 5 jours ouvrés` | délai d'accusé de réception | toujours marqué | écart avec le plan 03b § 6 (7 jours) ; proposition P-7 | PO |
| 10 | `crates/kongruenz-contrat/src/vocabulaires.rs` | `le rattachement de l'escalade reste à confirmer` | l'escalade est en ADCON (I-3) | toujours marqué | A5 définit ADCON et OPCON, pas ce rattachement | PO, story 2.2 |
| 11 | `crates/kongruenz-contrat/src/vocabulaires.rs` | `[à confirmer en épopée 2]` | la charge d'un événement est celle de sa commande | toujours marqué | — | PO, épopée 2 |
| 12 | `crates/kongruenz-contrat/src/vocabulaires.rs` | `Nom du type parent (A-7,` | noms des types parents | toujours marqué | « Type parent » du registre rend le parent obligatoire, pas ses noms | PO |
| 13 | `crates/kongruenz-contrat/src/vocabulaires.rs` | `code dédié au contrat ?` | version inconnue codée `type_inconnu` | toujours marqué | — | PO (contrat, ADR-013) |
| 14 | `crates/kongruenz-kernel/src/vocabulaire.rs` | `hypothèse` | noms des types parents (noyau) | toujours marqué | comme n° 12 | PO |
| 15 | `deploiement/applicatif/environnements/production.yaml` | `image par empreinte exigée en production` | image par empreinte en production | toujours marqué | le gate `rendu` exige une étiquette fixe ou une empreinte, pas l'empreinte | PO, story 4.5 |
| 16 | `deploiement/applicatif/substrats/federation.yaml` | `l'OS tient à plusieurs répliques` | l'OS tient à plusieurs répliques | toujours marqué | table `messages_traites` de la story 1.7 lue sur `story/1-noyau`, pas sur cette branche ; plusieurs répliques non prouvées | noyau, story 1.7 ; terrain |
| 17 | `deploiement/applicatif/substrats/grappe-k3s.yaml` | `l'OS tient à plusieurs répliques` | idem | toujours marqué | idem | idem |
| 18 | `deploiement/applicatif/substrats/zones-eclatees.yaml` | `l'OS tient à plusieurs répliques` | idem | toujours marqué | idem | idem |
| 19 | `deploiement/plomberie/flux.yaml` | `Celles de l'OS restent [à confirmer] à la story 4.5` | étiquettes des pods de l'OS (briques tierces constatées en 4.3 et 4.4) | confirmé : `app.kubernetes.io/name: os-associe` sur le pod déployé par Flux ; les ouvertures déclarées l'atteignent et, retirées, ne l'atteignent plus | gate `terrain` du 2026-12-12 (story 4.5, constat sur la grappe) | terrain (le texte marqué reste au propriétaire) |
| 20 | `deploiement/poste-k3d/sondes.py` | `INTERNET = "1.1.1.1"` | toute adresse publique convient au témoin | toujours marqué | — | terrain |
| 21 | `deploiement/tests/os-conformes/os-durci/values.yaml` | `nom du registre k3d` | nom du registre (copie de gabarit) | toujours marqué | copie de gabarit ; le nom est constaté pour l'OS (`registries.yaml` du nœud, 2026-12-12, story 4.5), la copie garde son marquage | terrain, story 4.5 |
| 22 | `deploiement/tests/os-fautifs/limite-retiree/values.yaml` | `nom du registre k3d` | idem | toujours marqué | copie de gabarit ; le nom est constaté pour l'OS (`registries.yaml` du nœud, 2026-12-12, story 4.5), la copie garde son marquage | idem |
| 23 | `deploiement/tests/os-fautifs/racine/values.yaml` | `nom du registre k3d` | idem | toujours marqué | copie de gabarit ; le nom est constaté pour l'OS (`registries.yaml` du nœud, 2026-12-12, story 4.5), la copie garde son marquage | idem |
| 24 | `deploiement/tests/os-fautifs/ressource-a-la-main/values.yaml` | `nom du registre k3d` | idem | toujours marqué | copie de gabarit ; le nom est constaté pour l'OS (`registries.yaml` du nœud, 2026-12-12, story 4.5), la copie garde son marquage | idem |
| 25 | `deploiement/tests/os-fautifs/secret-en-valeur/values.yaml` | `nom du registre k3d` | idem | toujours marqué | copie de gabarit ; le nom est constaté pour l'OS (`registries.yaml` du nœud, 2026-12-12, story 4.5), la copie garde son marquage | idem |
| 26 | `deploiement/tests/os-fautifs/socle-en-plage/values.yaml` | `nom du registre k3d` | idem | toujours marqué | copie de gabarit ; le nom est constaté pour l'OS (`registries.yaml` du nœud, 2026-12-12, story 4.5), la copie garde son marquage | idem |
| 27 | `deploiement/tests/os-fautifs/socle-sans-version/values.yaml` | `nom du registre k3d` | idem | toujours marqué | copie de gabarit ; le nom est constaté pour l'OS (`registries.yaml` du nœud, 2026-12-12, story 4.5), la copie garde son marquage | idem |
| 28 | `deploiement/tests/os-fautifs/sortie-ouverte/values.yaml` | `nom du registre k3d` | idem | toujours marqué | copie de gabarit ; le nom est constaté pour l'OS (`registries.yaml` du nœud, 2026-12-12, story 4.5), la copie garde son marquage | idem |
| 29 | `deploiement/tests/os-fautifs/surcharge-imbriquee/values.yaml` | `nom du registre k3d` | idem | toujours marqué | copie de gabarit ; le nom est constaté pour l'OS (`registries.yaml` du nœud, 2026-12-12, story 4.5), la copie garde son marquage | idem |
| 30 | `docs/adr/ADR-012-droits-par-identifiant-de-jeton.md` | `Mécanisme Keycloak` | déconnexion back-channel de Keycloak | toujours marqué (en partie) | mécanisme observé sur Keycloak 26.8.2 (sonde du 2026-12-12, gate services de la story 1.10) ; écarts consignés en A-14 (`aud`, URL par client de connexion) | noyau, story 1.10 (arrêt prévu s'il diffère) |
| 31 | `docs/adr/ADR-018-terrain-fractal-helm-kustomize.md` | `en est une mise en forme, **à confirmer par le PO**` | lecture « base, composants, instance » | tranché par le PO | ADR-018 signé (registre, ligne ADR-018) | — |
| 32 | `docs/adr/ADR-018-terrain-fractal-helm-kustomize.md` | `**Lecture du motif fractal**` | idem | tranché par le PO | ADR-018 signé | — |
| 33 | `docs/adr/ADR-018-terrain-fractal-helm-kustomize.md` | `verrouillage d'objets de Garage` | le bucket des preuves est en ajout seul | confirmé : Garage **ne** verrouille **pas** (page datée de 2022, sans version) | S1 (à relire contre la version épinglée en 4.4) ; l'ajout seul ne peut venir du verrouillage d'objets ; proposition P-6 | PO (amendement d'ADR) |
| 34 | `docs/conception/01-product-brief.md` | `Les affirmations non vérifiées sont marquées « à confirmer »` | convention du brief | règle | — | — |
| 35 | `docs/conception/01-product-brief.md` | `Les termes juridiques (associé, SCOP, CAE, assemblée, conseil)` | termes juridiques du glossaire | toujours marqué | A12 ne les valide pas | juriste ou fédération |
| 36 | `docs/conception/01-product-brief.md` | `sens juridique à confirmer` | sens juridique du rôle d'associé | toujours marqué | — | juriste ou fédération |
| 37 | `docs/conception/01-product-brief.md` | `sens de gouvernance à confirmer` | sens de « consentement » | toujours marqué | — | PO (RFC de gouvernance) |
| 38 | `docs/conception/01-product-brief.md` | `n'y est peut-être pas jouable` | reconstruction sur 7 Go | tranché par le PO | A6 | — |
| 39 | `docs/conception/01-product-brief.md` | `Restauration d'OpenBao et de CNPG mal connue` | restauration d'OpenBao et de CNPG | toujours marqué | S3 et S4 en partie | terrain, story 4.6 |
| 40 | `docs/conception/01-product-brief.md` | `Garage ne verrouille pas les objets (object lock)` | Garage ne verrouille pas les objets | confirmé (page datée de 2022, sans version) | S1 (à relire contre la version épinglée en 4.4) | PO |
| 41 | `docs/conception/01-product-brief.md` | `confirmés ou toujours marqués (revue du registre)` | critère 9 | règle | — | — |
| 42 | `docs/conception/02-prd.md` | `ses termes juridiques restent à confirmer en phase B` | termes juridiques | toujours marqué | A12 | juriste ou fédération |
| 43 | `docs/conception/02-prd.md` | `mécanisme Keycloak` | déconnexion back-channel | toujours marqué (en partie) | comme n° 31 | noyau, story 1.10 |
| 44 | `docs/conception/02-prd.md` | `k3s embarque un contrôleur de politiques réseau` | k3s applique les politiques réseau sous k3d (deux marquages sur la ligne) | confirmé | S2 et gate `terrain` | PO (mise à jour du PRD) |
| 45 | `docs/conception/02-prd.md` | `la procédure de restauration d'OpenBao (instantané) et de CloudNativePG` | procédures de restauration | toujours marqué | S3 et S4 en partie | terrain, story 4.6 |
| 46 | `docs/conception/02-prd.md` | `Les rattachements ADCON/OPCON` | rattachements ADCON/OPCON, consentement, objection, termes juridiques | toujours marqué (en partie) | A5 tranche le sens d'ADCON et d'OPCON ; le reste ouvert | PO ; juriste |
| 47 | `docs/conception/02-prd.md` | `Points « à confirmer » ouverts (registre)` | liste des points ouverts | toujours marqué (en partie) | Kustomize/Helm tranché (ADR-018) ; Garage confirmé (S1) ; CNI confirmé (S2) ; 16 Go tranché (A6) ; restaurations marquées | PO |
| 48 | `docs/conception/03-architecture.md` | `back-channel logout et contenu du logout_token` | déconnexion back-channel | toujours marqué (en partie) | comme n° 31 | noyau, story 1.10 |
| 49 | `docs/conception/03-architecture.md` | `type de clé ed25519 et méthode d'authentification kubernetes` | transit ed25519 et authentification Kubernetes d'OpenBao | toujours marqué | documentation non lue dans cette session | noyau, story 1.9 |
| 50 | `docs/conception/03-architecture.md` | `k3s embarque un contrôleur de politiques réseau actif par défaut` | idem n° 45 | confirmé | S2 et gate `terrain` | PO |
| 51 | `docs/conception/03-architecture.md` | `TLS (CNPG le fournit par défaut` | CNPG fournit le TLS par défaut | confirmé | S5 | PO |
| 52 | `docs/conception/03-architecture.md` | `Keycloak → PostgreSQL` | TLS entre Keycloak et PostgreSQL | toujours marqué | S5 dit le serveur TLS ; l'usage par Keycloak dépend de sa configuration, non lue | terrain, story 4.3 |
| 53 | `docs/conception/03b-plan-vulnerabilites.md` | `un second associé` | suppléant du responsable des vulnérabilités | toujours marqué | — | PO |
| 54 | `docs/conception/03b-plan-vulnerabilites.md` | `[à confirmer par un juriste]` | CRA non applicable à la tranche | toujours marqué | — | juriste |
| 55 | `docs/conception/04-epics-stories.md` | `aucun point « à confirmer » supposé vrai` | DoD commune | règle | — | — |
| 56 | `docs/conception/04-epics-stories.md` | `type de clé ed25519 et authentification Kubernetes` | comme n° 50 | toujours marqué | — | noyau, story 1.9 |
| 57 | `docs/conception/04-epics-stories.md` | `back-channel logout de Keycloak et contenu du` | comme n° 31 | toujours marqué (en partie) | comme n° 31 | noyau, story 1.10 |
| 58 | `docs/conception/04-epics-stories.md` | `contrôleur de politiques réseau de k3s actif sous k3d` | comme n° 45 | confirmé | S2 et gate `terrain` | PO |
| 59 | `docs/conception/04-epics-stories.md` | `verrouillage d'objets de Garage (R4), procédure d'archive de CNPG vers S3` | Garage et archive CNPG | toujours marqué (en partie) | Garage confirmé sans verrouillage (S1) ; archive CNPG : S4 en partie | terrain, story 4.4 |
| 60 | `docs/conception/04-epics-stories.md` | `restauration d'OpenBao (instantané) et de CNPG` | restaurations | toujours marqué | S3 et S4 en partie | terrain, story 4.6 |
| 61 | `docs/conception/04-epics-stories.md` | `### T.2 — Revue des points` | titre de la story T.2 | règle | — | — |
| 62 | `docs/conception/04-epics-stories.md` | `le point redevient « à confirmer »` | classe `@edge` de T.2 | règle | — | — |
| 63 | `docs/conception/05-validation.md` | `mécanisme` | comme n° 31 | toujours marqué (en partie) | comme n° 31 | noyau, story 1.10 |
| 64 | `docs/conception/inventaire-modules-retires.md` | `reste « à confirmer » tant qu'aucun juriste` | source juridique des idées reprises | règle | — | juriste |
| 65 | `docs/contrat/openapi.yaml` | `mécanisme à confirmer` | comme n° 31 | toujours marqué (en partie) | comme n° 31 | noyau, story 1.10 |
| 66 | `docs/domaine/glossaire-propose.md` | `cpe-cae-societariat` | sociétariat des personnes accueillies en CAE | toujours marqué | A12 | juriste ou fédération |
| 67 | `docs/domaine/glossaire-propose.md` | `cpe-cae-loi-ess-2014` | reconnaissance légale des CAE en 2014 | toujours marqué | texte de loi non ouvert | juriste ou fédération |
| 68 | `docs/domaine/glossaire-propose.md` | `Toutes à confirmer.` | règles d'une SCIC | toujours marqué | — | juriste ou fédération |
| 69 | `docs/lettre-de-mission.md` | `Toute affirmation non vérifiée est marquée` | règle | règle | — | — |
| 70 | `docs/lettre-de-mission.md` | `Les points à confirmer sont soit confirmés` | DoD 9 | règle | — | — |
| 71 | `docs/lettre-de-mission.md` | `Ce qui est incertain, contradictoire ou ambigu` | règle de la recherche | règle | — | — |
| 72 | `docs/lettre-de-mission.md` | `indiqué comme déjà tracé dans Sluis` | Kustomize/Helm tracé dans Sluis | tranché par le PO | non trouvé dans les ADR de Sluis ; directive du PO (ADR-018) | — |
| 73 | `docs/lettre-de-mission.md` | `Le verrouillage d'objets du stockage de preuves` | verrouillage Garage, restaurations OpenBao et CNPG | toujours marqué (en partie) | Garage confirmé sans verrouillage (S1) ; S3, S4 en partie | PO ; terrain |
| 74 | `docs/lettre-de-mission.md` | `Les points à confirmer sont à traiter par le pilote` | règle | règle | — | — |
| 75 | `docs/lettre-de-mission.md` | `la liste des points restés « à confirmer »` | gate review | règle | — | — |
| 76 | `docs/lettre-de-mission.md` | `une affirmation à confirmer que le travail suppose vraie` | règle d'arrêt | règle | — | — |
| 77 | `docs/pilotage/attente-noyau.md` | `la charge d'un événement est celle de sa commande` | comme n° 11 | toujours marqué | — | PO, épopée 2 |
| 78 | `docs/pilotage/attente-noyau.md` | `faute de code dédié au contrat` | comme n° 13 | toujours marqué | — | PO |
| 79 | `docs/pilotage/attente-noyau.md` | `la couche HTTP (hors de mon périmètre) dira quoi y mettre` | réponse HTTP d'une chaîne rompue | toujours marqué | — | associé (couche HTTP) |
| 80 | `docs/pilotage/attente-noyau.md` | `l'habilitation, plafond du rôle, plafond de l'entité). Hypothèses` | valeurs des niveaux et lecture dans `acr` | toujours marqué | — | PO, configuration du royaume (4.3) |
| 81 | `docs/pilotage/attente-noyau.md` | `Les noms des parents sont une hypothèse` | comme n° 12 | toujours marqué | — | PO |
| 82 | `docs/pilotage/attente-terrain.md` | `un ADR ou une hypothèse « à confirmer » dont le travail dépendrait` | convention du fichier | règle | — | — |
| 83 | `docs/pilotage/attente-terrain.md` | `exacts des opérateurs à l'installation` | ports des opérateurs | toujours marqué | — | terrain, stories 4.3 et 4.4 |
| 84 | `docs/pilotage/attente-terrain.md` | `Le projet Keycloak ne publie pas, à ma connaissance, de chart Helm` | pas de chart Helm officiel de Keycloak | toujours marqué | non lu ; sans effet : A-6 retient l'opérateur | terrain |
| 85 | `deploiement/plomberie/flux.yaml` | `Autres substrats : [à confirmer] (entrée réelle : répartiteur, ingress)` | adresse de l'origine « poste » hors poste-k3d (A-7 levé sur poste-k3d) | toujours marqué | — | terrain (au premier VPS) |
| 86 | `docs/pilotage/attente-terrain.md` | `Délai d'inscription d'un pod neuf` | délai d'inscription d'un pod neuf | toujours marqué | — | terrain |
| 87 | `docs/pilotage/attente-terrain.md` | `de l'OS restent` | comme n° 20 | toujours marqué | — | terrain, story 4.5 |
| 88 | `docs/pilotage/memoire-terrain.md` | `du cgroup, d'où la différence` | écart de mémoire dû au cache de pages | toujours marqué | — | terrain |
| 89 | `docs/pilotage/memoire-terrain.md` | `leur coût reste à mesurer` | coût mémoire des briques | toujours marqué | — | terrain, stories 4.3 et 4.4 |
| 90 | `docs/pilotage/plan.md` | `escalade ADCON à confirmer, I-3` | comme n° 10 | toujours marqué | — | PO, story 2.2 |
| 91 | `docs/pilotage/plan.md` | `Points d'arrêt prévus (lettre de mission)` | arrêts prévus | règle | — | — |
| 92 | `docs/sources/2026-12-10-rfc-exosquelette.md` | `Le partage Kustomize pour l'infrastructure et Helm pour l'applicatif est indiqué` | comme n° 73 | tranché par le PO | ADR-018 | — |
| 93 | `docs/sources/2026-12-10-rfc-exosquelette.md` | `La procédure exacte d'OpenBao est` | restauration d'OpenBao | toujours marqué | S3 en partie | terrain, story 4.6 |
| 94 | `docs/sources/2026-12-10-rfc-exosquelette.md` | `### À confirmer par recherche` | liste de recherche de la RFC | toujours marqué (en partie) | Kustomize/Helm tranché ; Garage confirmé sans verrouillage (S1) ; le reste (OVH, YubiKey, OpenTelemetry, cybernétique, modèles coopératifs) non lu | PO ; recherche |
| 95 | `docs/sources/2026-12-12-synthese-conversation.md` | `**[à confirmer]** non vérifié` | légende de la synthèse | règle | — | — |
| 96 | `docs/sources/2026-12-12-synthese-conversation.md` | `à confirmer dans la RFC` | audit chaîné réservé aux décisions, droits, points irréversibles | toujours marqué | — | PO |
| 97 | `docs/sources/2026-12-12-synthese-conversation.md` | `verrouillage d'objets par l'API chez OVH` | verrouillage chez OVH ; capacités de Garage | toujours marqué (en partie) | Garage confirmé sans verrouillage (S1) ; OVH non lu | PO |
| 98 | `docs/sources/2026-12-12-synthese-conversation.md` | `non retrouvé dans les ADR lus` | comme n° 73 | tranché par le PO | ADR-018 | — |
| 99 | `docs/sources/2026-12-12-synthese-conversation.md` | `procédure exacte **[à confirmer]**` | restauration d'OpenBao | toujours marqué | S3 en partie | terrain, story 4.6 |
| 100 | `docs/sources/2026-12-12-synthese-conversation.md` | `Greffon YubiKey pour age` | greffon YubiKey pour age, YubiKey sous WSL | toujours marqué | — | PO (clés, hors tranche) |
| 101 | `docs/sources/2026-12-12-synthese-conversation.md` | `OpenTelemetry **[à confirmer]**` | OpenTelemetry en flux séparé | toujours marqué | — | PO |
| 102 | `apps/kongruenz-monolith/src/main.rs` | `(défaut` | adresse d'écoute par défaut du binaire | toujours marqué | associe B-9 | terrain, story 4.5 |
| 103 | `docs/pilotage/attente-associe.md` | `à confirmer]` | options par défaut de l'associé (arrêts B-3 à B-5) | toujours marqué | attente-associe | PO |
| 104 | `docs/pilotage/attente-associe.md` | `options par défaut)` | correspondance codes de refus et statuts HTTP appliquée à la 2.3 (B-6) | toujours marqué | attente-associe B-6 | PO |
| 105 | `docs/pilotage/attente-associe.md` | `sans portée` | la lecture n'exige qu'un jeton vérifié, sans portée (B-7) | toujours marqué | attente-associe B-7 | PO |
| 106 | `docs/pilotage/attente-associe.md` | `cas n'est pas prouvé.` | publication hors d'ordre sous plusieurs ouvriers (B-8) | toujours marqué | attente-associe B-8 | noyau, story 1.5 |
| 107 | `modules/associe/associe-application/src/commande.rs` | `à confirmer, attente-associe B-5` | version d'un objet fixée par le fait qui en résulte | toujours marqué | attente-associe B-5 | PO |
| 108 | `modules/associe/associe-application/src/lecture.rs` | `à confirmer, A-5` | `entrees` d'une chaîne rompue compte les entrées lues | toujours marqué | attente-associe A-5 | PO |
| 109 | `modules/associe/associe-application/src/lecture.rs` | `l'est` | page de faits rompue dès qu'un flux l'est | toujours marqué | attente-associe B-6 | PO |
| 110 | `modules/associe/associe-application/src/lecture.rs` | `à confirmer, attente-associe B-7` | flux sans entrée = chaîne vide intacte | toujours marqué | attente-associe B-7 | PO |
| 111 | `modules/associe/associe-application/src/repli.rs` | `à confirmer, attente-noyau A-2` | la charge d'un fait est celle de sa commande | toujours marqué | attente-noyau A-2 | PO |
| 112 | `modules/associe/associe-application/src/service.rs` | `à confirmer, attente-associe B-6]` | règle de refus du service (B-6) | toujours marqué | attente-associe B-6 | PO |
| 113 | `modules/associe/associe-http/src/lib.rs` | `16 Kio` | borne du corps d'une commande à 16 Kio | toujours marqué | attente-associe B-6 | PO |
| 114 | `modules/associe/associe-http/src/lib.rs` | `Le statut HTTP d'un code de refus` | statut HTTP d'un code de refus | toujours marqué | attente-associe B-6 | PO |
| 115 | `modules/associe/associe-http/tests/http.rs` | `B-6,` | statuts attendus par les tests HTTP (B-6) | toujours marqué | attente-associe B-6 | PO |
| 116 | `docs/propositions/sluis-depuis-terrain.md` | `Point à confirmer pour Garage v2.6.0` | verrouillage d'objets absent de Garage v2.6.0 | toujours marqué | S1 en partie (page sans version) | terrain, story 4.6 |
| 117 | `docs/adr/ADR-019-sluis-lite-deploiement-consenti.md` | `au premier déploiement consenti,` | le passage en ADM raccourcit le délai de livraison | toujours marqué | — | PO, à la première livraison mesurée |
| 118 | `docs/adr/ADR-019-sluis-lite-deploiement-consenti.md` | `Le moteur OpenBao qui délivre ces identifiants` | OpenBao sait délivrer des identifiants éphémères par type (OVH, SSH signé, kubeconfig borné) | toujours marqué | documentation OpenBao, à lire avant la story L.6 | superviseur |
| 119 | `modules/associe/associe-http/src/lib.rs` | `dont le contrat ne déclare que 400` | un refus de `POST /v1/revocations` répond 400 avec le code du refus de jeton | toujours marqué | attente-associe B-10 | PO |
| 120 | `modules/associe/associe-http/src/lib.rs` | `pour les cinq événements` | schéma servi : `Commande.1.json` pour une commande, `Fait.1.json` pour un événement | toujours marqué | attente-associe B-10 | PO |
| 121 | `crates/kongruenz-postgres/migrations/0001_audit.up.sql` | `doit exister avant ; il ne reçoit que SELECT et INSERT` | nom du rôle applicatif `kongruenz_app` (story 1.7) | toujours marqué | — | Architecte, à la recette de A-9 |
| 122 | `docs/pilotage/attente-noyau.md` | `Refus métier mémorisé ou non` | refus métier mémorisé ou non par le bus (A-8, story 1.5) | toujours marqué | — | Architecte |
| 123 | `docs/pilotage/attente-noyau.md` | `Nom du rôle applicatif` | nom du rôle applicatif (A-9, story 1.7) | toujours marqué | — | Architecte |
| 124 | `docs/pilotage/attente-noyau.md` | `postgresql:19.0` | version de PostgreSQL visée en cluster (A-9) | toujours marqué | — | terrain |
| 125 | `docs/pilotage/attente-noyau.md` | `TLS vers OpenBao` | TLS vers OpenBao en cluster (A-10, story 1.9) | toujours marqué | — | terrain |
| 126 | `docs/pilotage/attente-noyau.md` | `une ancre écrasée ne prouve plus l'état antérieur` | recommandation sur l'ancre de zone 3 (A-11) | toujours marqué | — | PO |
| 127 | `docs/pilotage/attente-noyau.md` | `sérialiser les ajouts, ou adopter l'option 2` | séquence globale de l'audit (A-12, point 2) | toujours marqué | — | Architecte |
| 128 | `crates/kongruenz-keycloak/src/lib.rs` | `Décalage d'horloge toléré sur` | décalage d'horloge toléré par le vérificateur Keycloak (A-13, story 1.8) | toujours marqué | — | exploitation |
| 129 | `crates/kongruenz-keycloak/src/lib.rs` | `Tolérance de 30 s et un rafraîchissement au plus toutes les 10 s` | valeurs par défaut : 30 s de tolérance, 10 s entre deux rafraîchissements JWKS (A-13) | toujours marqué | — | exploitation |
| 130 | `docs/pilotage/attente-noyau.md` | `suivi par cargo deny` | suivi des avis de sécurité de jsonwebtoken 9 (A-13) | toujours marqué | — | Architecte |
| 131 | `docs/pilotage/attente-noyau.md` | `deux valeurs sont` | tolérance et intervalle de rafraîchissement (A-13) | toujours marqué | — | exploitation |
| 132 | `harness/run-services.sh` | `celui du poste` | uid de l'image Keycloak égal à celui du poste ailleurs que sur ce poste (story 1.8) | toujours marqué | — | terrain |
| 133 | `docs/pilotage/attente-noyau.md` | `durée de vie des jetons du royaume` | rétention des déconnexions en mémoire égale à la durée de vie des jetons plus la tolérance (A-14, story 1.10) | toujours marqué | — | exploitation |
| 134 | `deploiement/applicatif/briques/zone-1/garage.yaml` | `Verrouillage d'objets (ajout seul) : non trouvé dans la documentation de la v2.6.0 [à confirmer].` | Garage sans verrouillage d'objets : bucket `preuves` pas en ajout seul | confirmé | S1 | terrain, R4 (PO) |
| 136 | `deploiement/plomberie/flux.yaml` | `Autres substrats : [à confirmer] à leur levée (adresse des serveurs, souvent plusieurs).` | adresse de l'API hors poste-k3d | toujours marqué | — | terrain (au premier VPS) |
| 137 | `docs/conception/04-epics-stories.md` | `restauration (4.6).` | verrouillage d'objets de Garage (R4) | confirmé | S1 | terrain, R4 (PO) |
| 138 | `docs/pilotage/attente-terrain.md` | `(constaté ; mécanisme exact` | pourquoi kube-router n'ouvre pas un ipBlock pris dans le réseau des pods | toujours marqué | — | terrain |
| 139 | `docs/pilotage/attente-terrain.md` | `CNPG non lu dans sa documentation` | rechargement à chaud des identifiants d'archive de CNPG | toujours marqué | — | terrain, story 4.6 |
| 140 | `docs/pilotage/attente-terrain.md` | `la documentation de la v2.6.0` | comme la ligne de `garage.yaml` | confirmé | S1 | terrain, R4 (PO) |
| 141 | `docs/pilotage/attente-terrain.md` | `sa preuve est la story 4.6` | restauration d'un instantané OpenBao | toujours marqué (en partie) | S3 (commande documentée, procédure complète non) | terrain, story 4.6 |
| 142 | `docs/pilotage/attente-terrain.md` | `back-channel vers l'OS est rendue, non jouée` | nom du Service de l'OS pour la déconnexion back-channel | toujours marqué | — | terrain, story 4.5 |
| 143 | `docs/pilotage/memoire-terrain.md` | `CNPG de l'OS et Garage (mesurés en 4.4, ci-dessous)` | mémoire de l'OS sur le poste | confirmé : 1 Mio de working set (binaire aux ports absents) | gate `terrain` du 2026-12-12, section « story 4.5 » de ce fichier | terrain (texte daté gardé) |
| 144 | `docs/pilotage/memoire-terrain.md` | `reste à mesurer` | mémoire de l'OS sur le poste | confirmé : comme n° 144 ; à remesurer quand les adaptateurs seront branchés (attente-4.5, E-1) | idem | terrain (texte daté gardé) |
| 145 | `docs/pilotage/attente-l1.md` | `## L1-1 — Liste fermée des applications` | applications déployables : `kongruenz-tranche`, `taginy`, `carnet` (contrat v0.3.0) | tranché par le PO | décision du PO du 2026-12-12 : « on va tester 2 déploiements, un pour Taginy et un pour Carnet » | — |
| 146 | `docs/pilotage/attente-l1.md` | `## L1-2 — Noms des commandes de compte rendu` | `ConstaterApplication` et `ConstaterEchec` pour rendre `Appliquee` et `Echouee` | toujours marqué | attente-l1 L1-2 | PO |
| 147 | `docs/pilotage/attente-l1.md` | `## L1-3 — Le consentement répète la cible` | `Autoriser` porte la cible et `autorisation: autoriser` | toujours marqué | attente-l1 L1-3 ; ADR-019, précision 2 | PO |
| 148 | `docs/pilotage/attente-l1.md` | `## L1-4 — Motifs d'échec` | six motifs d'échec fermés, dont `chaine_rompue` et `depot_non_conforme` | toujours marqué | attente-l1 L1-4 | PO |
| 149 | `docs/pilotage/attente-l1.md` | `## L1-5 — Portées du registre d'habilitations` | noms et exigences des portées du déploiement, posés en L.2 | toujours marqué | attente-l1 L1-5 | PO, story L.2 |
| 150 | `docs/pilotage/attente-l1.md` | `## L1-6 — Flux au contrat, projection reportée` | `FluxType` étendu à `deploiement.demande` ; `Fait.etat` et `Fait.role` inchangés | toujours marqué | attente-l1 L1-6 | PO, stories L.2 et L.3 |
| 151 | `docs/pilotage/attente-l1.md` | `## L1-8 — Nom du champ d'identifiant de la demande` | l'identifiant s'appelle `demande_id` | toujours marqué | attente-l1 L1-8 | PO |
| 152 | `apps/kongruenz-monolith/src/config.rs` | `durée de vie des jetons du royaume` | rétention des déconnexions du binaire (330 s par défaut : jeton de 300 s et 30 s de tolérance) | toujours marqué | attente-4.5 E-11 ; même point que n° 133 | exploitation |
| 153 | `crates/kongruenz-postgres/migrations/0002_sequence.up.sql` | `lecture de la vue` | une séquence d'identité tirée à l'insertion peut devenir visible hors d'ordre sous écritures concurrentes | toujours marqué | attente-4.5 E-7 | noyau, A-9 (PO) |
| 154 | `docs/pilotage/attente-4.5.md` | `lecture de la vue sous écritures concurrentes` | même point que n° 153, dit dans E-7 | toujours marqué | attente-4.5 E-7 | noyau, A-9 (PO) |
| 155 | `docs/pilotage/attente-4.5.md` | `durée de vie des jetons du royaume` | même point que n° 133 et 152, dit dans E-11 | toujours marqué | attente-4.5 E-11 | exploitation |
| 156 | `docs/pilotage/attente-4.5.md` | `relivraison de Taginy ou de Carnet` | les piles de Taginy et de Carnet, repoussées sous la même version sur une grappe déjà livrée, gardent-elles l'ancienne (comme l'OS, E-12) ? | toujours marqué | attente-4.5 E-12 | D.1 |
| 157 | `docs/pilotage/attente-l2.md` | `## L2-1 — Maker-checker sur l'autorisation` | si une personne a demandé, une autre personne autorise ; une demande d'agent s'autorise par toute personne habilitée | toujours marqué | attente-l2 L2-1 ; ADR-010 | PO |
| 158 | `docs/pilotage/attente-l2.md` | `## L2-2 — Demande déposée par une personne` | `Demander` admis d'un agent et d'une personne, jamais d'un service | toujours marqué | attente-l2 L2-2 ; ADR-019 § 2 et § 5 | PO |
| 159 | `docs/pilotage/attente-l2.md` | `## L2-3 — Seconde autorisation` | seconde autorisation identique sans effet, d'une autre cible refusée | toujours marqué | attente-l2 L2-3 | PO |
| 160 | `docs/pilotage/attente-l2.md` | `## L2-4 — Cible du constat de l'exécutant` | le constat d'application nomme la révision et le substrat autorisés ; le constat d'échec n'est pas borné au substrat | toujours marqué | attente-l2 L2-4 ; ADR-019, précisions 2 et 3 | PO |
| 161 | `docs/pilotage/attente-l2.md` | `## L2-5 — Noms des refus du domaine et codes du contrat` | noms des refus du domaine et leur code du contrat 0.3.0 | tranché par le PO | attente-l2 L2-5 ; décision du PO du 2026-12-14 (journal de `PROJET.md`) : option 2, contrat 0.4.0, story L.3b | PO, story L.3 |
| 162 | `docs/pilotage/attente-l2.md` | `## L2-6 — Rôles et niveau des jetons machine` | jetons machine au niveau 1 de l'associé ; rôles `agent` et `executant` dans les tests | toujours marqué | attente-l2 L2-6 ; ADR-012 § 5 | PO, story L.3 |
| 163 | `docs/pilotage/attente-l2.md` | `## L2-7 — Construction de la commande recopiée de l'associé` | construction de la commande recopiée de l'associé plutôt que partagée | toujours marqué | attente-l2 L2-7 | PO, story L.3 |
| 164 | `docs/pilotage/attente-l2.md` | `## L2-9 — Exigences nommées par les mutants de L.2` | les mutants de L.2 nomment SEC-002, ADR-010, SEC-010, R-L1-3 et R-L1-5, ADR-019 ayant atteint le plafond de cinq | toujours marqué | attente-l2 L2-9 | PO, gardien des mutants |
| 165 | `docs/pilotage/attente-l3.md` | `## L3-1 — Le déploiement par la route existante` | les commandes du déploiement passent par `POST /v1/commandes`, aiguillées sur leur type fermé ; aucun module ne dépend de l'autre | toujours marqué | attente-l3 L3-1 ; ADR-019, point ouvert ; ADR-013 | PO |
| 166 | `docs/pilotage/attente-l3.md` | `## L3-2 — Codes du contrat des refus du déploiement` | contrat 0.3.0 inchangé, codes des refus du déploiement de L2-5 gardés, pas de 0.4.0 | tranché par le PO | attente-l3 L3-2 ; attente-l2 L2-5 ; décision du PO du 2026-12-14 (journal de `PROJET.md`) : option 2, contrat 0.4.0, story L.3b | PO |
| 167 | `docs/pilotage/attente-l3.md` | `## L3-3 — Jetons machine déclarés au royaume` | agent demandeur et exécutant en clients confidentiels à compte de service, une portée chacun, niveau de l'associé | toujours marqué | attente-l3 L3-3 ; ADR-019, conséquences ; ADR-012 § 5 ; attente-l2 L2-6 | PO |
| 168 | `docs/pilotage/attente-l3.md` | `## L3-4 — Un même` | un `message_id` déjà traité rend son premier accusé, quel que soit le module qui le reçoit ; remplacé : `conflit_de_version` pour une autre personne ou un autre acte | toujours marqué | attente-l3 L3-4 ; FR-002 ; lecture par l'équipe du choix du PO du 2026-12-29 (TE-E09, `PROJET.md`), PO informé | PO |
| 169 | `docs/pilotage/attente-l3.md` | `## L3-5 — Portée d'autorisation et royaume déjà importé` | portée d'autorisation `dev` optionnelle pour la personne ; même royaume, non convergé sur la grappe livrée | toujours marqué | attente-l3 L3-5 ; attente-4.5 E-9 | PO |
| 170 | `docs/pilotage/attente-l3.md` | `## L3-6 — Exigences nommées par les mutants de L.3` | les mutants de L.3 nomment R-L3-1 et R-L3-2, ADR-019 ayant atteint le plafond de cinq | toujours marqué | attente-l3 L3-6 | PO, gardien des mutants |
| 171 | `docs/pilotage/attente-l3.md` | `## L3-7 — Les faits du déploiement ne sont publiés à personne` | aucune publication des faits du déploiement ; l'exécutant vérifie la chaîne d'une demande connue | tranché par le PO | attente-l3 L3-7 ; attente-l2 L2-8 ; décision du PO du 2026-12-14 (journal de `PROJET.md`) : option 2, contrat 0.4.0, story L.3b | PO, story L.4 |
| 172 | `docs/pilotage/attente-l3.md` | `## L3-8 — La vue de l'associé et les faits du déploiement` | la vue de l'associé refuse et compte les faits du déploiement relus au démarrage | toujours marqué | attente-l3 L3-8 ; attente-l1 L1-6 ; depuis la story L.3b, le code suit attente-l3b L3b-2 (la vue de l'associé ignore sans les compter les faits du déploiement), elle-même à confirmer | PO |
| 173 | `docs/pilotage/attente-l3b.md` | `## L3b-1 — Forme de la lecture des demandes` | lecture d'une demande par une ressource dédiée, `GET /v1/deploiements/{demande_id}` (état, cible demandée, cible, version et hachage du fait `Autorisee`, état de sa chaîne), plutôt que des états et rôles ajoutés à `Fait` | toujours marqué | attente-l3b L3b-1 ; attente-l3 L3-7, option 2 décidée par le PO le 2026-12-14 ; ADR-019 § 3 | PO, story L.4 |
| 174 | `docs/pilotage/attente-l3b.md` | `## L3b-2 — La vue de l'associé et les faits du déploiement` | la vue de l'associé ignore sans les compter les faits du déploiement ; l'état des chaînes de `GET /v1/faits` ne rejoue que les flux de l'associé ; la chaîne d'une demande se lit sur sa vue | toujours marqué | attente-l3b L3b-2 ; attente-l3 L3-8 | PO |
| 175 | `modules/associe/associe-application/src/lecture.rs` | `attente-l3b L3b-2` | l'état des chaînes joint à une page de faits ne rejoue que les flux de l'associé | toujours marqué | attente-l3b L3b-2 | PO |
| 176 | `docs/pilotage/attente-l3b.md` | `## L3b-3 — Codes de refus du déploiement et leur statut HTTP` | `nature_non_admise` et `meme_demandeur` en 403, `non_autorisee` et `cible_differente` en 422 ; contrat 0.4.0 additif | tranché par le PO | attente-l3b L3b-3 ; attente-l2 L2-5, option 2 décidée par le PO le 2026-12-14 ; attente-associe B-6 ; décision du PO du 2026-12-22 (règle 403/422) | PO |
| 177 | `docs/pilotage/attente-l3b.md` | `## L3b-4 — La vue montre ce qui est signé` | la vue des demandes sert la cible signée du fait `Autorisee` sans rejouer les règles du domaine, après en avoir vérifié signature et chaînage | toujours marqué | attente-l3b L3b-4 ; ADR-019 § 3 | PO |
| 178 | `docs/pilotage/attente-l3b.md` | `## L3b-5 — Exigences nommées par les mutants de L.3b` | les mutants de L.3b nomment R-L3b-1 à R-L3b-4, ADR-019 ayant atteint le plafond de cinq | toujours marqué | attente-l3b L3b-5 | PO, gardien des mutants |
| 179 | `docs/pilotage/attente-l5.md` | `## L5-1 — Relever la grappe livrée pour les clients machine de L.3 (fiche n° 1)` | grappe livrée relevée par le chemin de 4.6 (preuve, destruction, reconstruction), applications relivrées, secrets d'applications indéchiffrables mis de côté | toujours marqué | attente-l5 L5-1 ; fiche du 2026-12-15 n° 1, L3-5 | PO |
| 180 | `docs/pilotage/attente-l5.md` | `## L5-2 — Une version de pile par commit, exacte et non une plage (fiche n° 2, E-12)` | pile d'application versionnée par commit et épinglée exactement par la HelmRelease de l'artefact, plutôt qu'une plage | toujours marqué | attente-l5 L5-2 ; attente-4.5 E-12 | PO |
| 181 | `docs/pilotage/attente-l5.md` | `## L5-3 — kubectl absent du PATH fixe de l'exécutant sur ce poste` | kubectl posé à /usr/local/bin dans un espace de noms de montage privé pour le seul exécutant | toujours marqué | attente-l5 L5-3 ; Sluis L4-12 | PO |
| 182 | `docs/pilotage/attente-l5.md` | `## L5-4 — Publier sans déployer (--publier)` | publication de l'étiquette du commit seule, « dev » inchangé | toujours marqué | attente-l5 L5-4 ; Sluis ADR-047 § 4 | PO |
| 184 | `docs/pilotage/attente-l5.md` | `## L5-6 — Le jeton de l'exécutant échoit pendant la réconciliation` | jeton machine gardé jusqu'à son échéance puis renouvelé (correctif Sluis sur branche locale) | toujours marqué | attente-l5 L5-6 | PO |
| 185 | `docs/conception/os-entite/01-product-brief.md` | `officielle citée par la note), « à confirmer », « non trouvé »` | légende des statuts du brief | règle | brief OS d'entité, légende | — |
| 186 | `docs/conception/os-entite/01-product-brief.md` | `relèverait est à confirmer.` | termes relevant du livre 9 du CSA, non lu | toujours marqué | note cadrage-structure-juridique.md ; brief OS d'entité v0.1 | juriste |
| 187 | `docs/conception/os-entite/01-product-brief.md` | `association sans but lucratif ; personne morale ; au moins` | ASBL : vérifié pour l'art. 1:2 ; livre 9 à confirmer | toujours marqué | note cadrage-structure-juridique.md ; brief OS d'entité v0.1 | juriste |
| 188 | `docs/conception/os-entite/01-product-brief.md` | `organe qui réunit les membres ; la note l'appelle «` | Assemblée générale : nom légal et compétences à confirmer (livre 9 non lu) | toujours marqué | note cadrage-structure-juridique.md ; brief OS d'entité v0.1 | juriste |
| 189 | `docs/conception/os-entite/01-product-brief.md` | `organe qui administre l'ASBL ; deux administrateurs` | Organe d'administration : à confirmer (source secondaire) | toujours marqué | note cadrage-structure-juridique.md ; brief OS d'entité v0.1 | juriste |
| 190 | `docs/conception/os-entite/01-product-brief.md` | `fonction d'administrateur ; gratuit en droit et en fait,` | Mandat : à confirmer pour la présomption ; durée et révocation : non trouvé | toujours marqué | note cadrage-structure-juridique.md ; brief OS d'entité v0.1 | juriste |
| 191 | `docs/conception/os-entite/01-product-brief.md` | `Banque-Carrefour des Entreprises ; inscription par le même` | BCE : gratuité à confirmer | toujours marqué | note cadrage-structure-juridique.md ; brief OS d'entité v0.1 | juriste |
| 192 | `docs/conception/os-entite/01-product-brief.md` | `déposés au greffe, sans frais au barème 2024 ; à la BNB, de` | Comptes annuels (petite ASBL) : 2026 à confirmer pour le greffe | toujours marqué | note cadrage-structure-juridique.md ; brief OS d'entité v0.1 | juriste |
| 193 | `docs/conception/os-entite/01-product-brief.md` | `règles de délibération des organes d'une` | Quorum, majorité, convocation, vote électronique : non trouvé : aucun contenu belge dans la note ; à confirmer (livre 9 non lu) | toujours marqué | note cadrage-structure-juridique.md ; brief OS d'entité v0.1 | juriste |
| 194 | `docs/conception/os-entite/01-product-brief.md` | `instance de l'entité qui décide (ici : assemblée générale,` | Organe : composition légale à confirmer | toujours marqué | note cadrage-structure-juridique.md ; brief OS d'entité v0.1 | juriste |
| 195 | `docs/conception/os-entite/01-product-brief.md` | `le rôle de l'OS livré dans la tranche ; correspondance avec` | Associé : sens juridique à confirmer | toujours marqué | note cadrage-structure-juridique.md ; brief OS d'entité v0.1 | PO |
| 196 | `docs/conception/os-entite/01-product-brief.md` | `décision de l'organe compétent, constatée` | Ouvrir un mandat : idem ; organe compétent à confirmer (livre 9) | toujours marqué | note cadrage-structure-juridique.md ; brief OS d'entité v0.1 | juriste |
| 197 | `docs/conception/os-entite/01-product-brief.md` | `asbl-deux-membres` | asbl-deux-membres : vérifié par la note ; non codé, juriste à confirmer | toujours marqué | note cadrage-structure-juridique.md ; brief OS d'entité v0.1 | juriste |
| 198 | `docs/conception/os-entite/01-product-brief.md` | `asbl-deux-administrateurs` | asbl-deux-administrateurs : à confirmer (source secondaire) | toujours marqué | note cadrage-structure-juridique.md ; brief OS d'entité v0.1 | juriste |
| 199 | `docs/conception/os-entite/01-product-brief.md` | `asbl-sans-avantage-patrimonial` | asbl-sans-avantage-patrimonial : vérifié par la note ; non codé, juriste à confirmer | toujours marqué | note cadrage-structure-juridique.md ; brief OS d'entité v0.1 | juriste |
| 200 | `docs/conception/os-entite/01-product-brief.md` | `asbl-mandat-gratuit` | asbl-mandat-gratuit : à confirmer (AR n° 38 non lu) | toujours marqué | note cadrage-structure-juridique.md ; brief OS d'entité v0.1 | juriste |
| 201 | `docs/conception/os-entite/01-product-brief.md` | `asbl-quorum` | asbl-quorum : non trouvé ; à confirmer (livre 9 non lu) | toujours marqué | note cadrage-structure-juridique.md ; brief OS d'entité v0.1 | juriste |
| 202 | `docs/conception/os-entite/01-product-brief.md` | `asbl-majorites` | asbl-majorites : non trouvé ; à confirmer (livre 9 non lu) | toujours marqué | note cadrage-structure-juridique.md ; brief OS d'entité v0.1 | juriste |
| 203 | `docs/conception/os-entite/01-product-brief.md` | `asbl-convocation` | asbl-convocation : non trouvé ; à confirmer (livre 9 non lu) | toujours marqué | note cadrage-structure-juridique.md ; brief OS d'entité v0.1 | juriste |
| 204 | `docs/conception/os-entite/01-product-brief.md` | `asbl-vote-electronique` | asbl-vote-electronique : non trouvé pour la Belgique ; à confirmer | toujours marqué | RFC exosquelette, « À valider avec un juriste » ; brief OS d'entité v0.1 | juriste |
| 205 | `docs/conception/os-entite/01-product-brief.md` | `asbl-publication-moniteur` | asbl-publication-moniteur : tarifs vérifiés ; obligations à confirmer (livre 9 non lu) | toujours marqué | note cadrage-structure-juridique.md ; brief OS d'entité v0.1 | juriste |
| 206 | `docs/conception/os-entite/01-product-brief.md` | `asbl-comptes-annuels` | asbl-comptes-annuels : barème 2026 du greffe à confirmer | toujours marqué | note cadrage-structure-juridique.md ; brief OS d'entité v0.1 | juriste |
| 207 | `docs/conception/os-entite/01-product-brief.md` | `asbl-impot-saas` | asbl-impot-saas : test vérifié ; art. 182 CIR 92 à confirmer | toujours marqué | note cadrage-structure-juridique.md ; brief OS d'entité v0.1 | juriste |
| 208 | `docs/conception/os-entite/01-product-brief.md` | `asbl-transformation-sc` | asbl-transformation-sc : majorité en AG et nombre d'actionnaires : non trouvé ; à confirmer | toujours marqué | note cadrage-structure-juridique.md ; brief OS d'entité v0.1 | juriste |
| 209 | `docs/conception/os-entite/01-product-brief.md` | `traces-et-effacement` | traces-et-effacement : à confirmer | toujours marqué | RFC exosquelette, « À valider avec un juriste » ; brief OS d'entité v0.1 | juriste |
| 210 | `docs/conception/os-entite/01-product-brief.md` | `asbl-responsabilite-administrateurs` | asbl-responsabilite-administrateurs : vérifié par la note ; non codé, juriste à confirmer | toujours marqué | note cadrage-structure-juridique.md ; brief OS d'entité v0.1 | juriste |
| 211 | `docs/conception/os-entite/01-product-brief.md` | `asbl-ubo` | asbl-ubo : vérifié par la note ; non codé, juriste à confirmer | toujours marqué | note cadrage-structure-juridique.md ; brief OS d'entité v0.1 | juriste |
| 212 | `docs/domaine/cadrage-structure-juridique.md` | `= lu sur une source secondaire, seulement dans un extrait de` | légende des statuts de la note (vérifié, à confirmer, non trouvé) | règle | note de veille, légende | — |
| 213 | `docs/domaine/cadrage-structure-juridique.md` | `Statuts très libres sur le mode de décision, le quorum et la majorité [1]` | SAS : dépôt des comptes gratuit hors frais de greffe et Bodacc ; « une personne une voix » et réserves impartageables inscriptibles aux statuts (déduction) | toujours marqué | note [1] [16] ; France hors périmètre depuis la décision Q10 du PO (brief OS d'entité v0.2) | juriste |
| 214 | `docs/domaine/cadrage-structure-juridique.md` | `montant 2026 non trouvé sur source officielle` | SARL : cotisations minimales 2026 du gérant majoritaire TNS (deux sites privés divergents) | toujours marqué | note [18] ; France hors périmètre (Q10) | juriste |
| 215 | `docs/domaine/cadrage-structure-juridique.md` | `cotisation au mouvement 0,3 % du CA ou 0,7 % de la valeur ajoutée selon une brochure régionale [19]` | SCOP : cotisation au mouvement et son caractère obligatoire ; coût des dirigeants à rémunération nulle | toujours marqué | note [5] [19] ; France hors périmètre (Q10) | juriste |
| 216 | `docs/domaine/cadrage-structure-juridique.md` | `Personnalité morale après publication au JOAFE (source secondaire, à confirmer)` | association loi 1901 : personnalité morale à la publication ; distribution de bénéfices exclue | toujours marqué | note, sources secondaires ; France hors périmètre (Q10) | juriste |
| 217 | `docs/domaine/cadrage-structure-juridique.md` | `Petite ASBL : comptes au greffe` | ASBL : dépôt des comptes au greffe sans frais en 2026 ; présomption d'activité indépendante d'un mandat rémunéré (AR n° 38) ; deux administrateurs sous trois membres (art. 9:5) | toujours marqué | note [23] [34] [38] ; brief OS d'entité v0.2 § 10ter (asbl-comptes-annuels, asbl-mandat-gratuit, asbl-deux-administrateurs) | juriste |
| 218 | `docs/domaine/cadrage-structure-juridique.md` | `le dépôt des comptes : gratuit au greffe pour une petite ASBL selon le barème 2024-2025 [23]` | ASBL : dépôt des comptes gratuit au greffe pour 2026 | toujours marqué | note [23] ; brief § 10ter asbl-comptes-annuels | juriste |
| 219 | `docs/domaine/cadrage-structure-juridique.md` | `franchise des petites entreprises` | franchise de TVA des petites entreprises et son seuil | toujours marqué | note [39] | juriste |
| 220 | `docs/domaine/cadrage-structure-juridique.md` | `pas été lu (à confirmer)` | ASBL : contenu du livre 9 du CSA, non lu | toujours marqué | note [21] ; brief OS d'entité v0.2 § 20, point 1 | juriste |
| 221 | `docs/domaine/cadrage-structure-juridique.md` | `transformation est à confirmer.` | application de l'exigence de trois fondateurs (art. 6:3) à une transformation | toujours marqué | note [40] ; brief § 10ter asbl-transformation-sc | juriste |
| 222 | `docs/domaine/cadrage-structure-juridique.md` | `point 5) ; transformation ultérieure en SCOP` | porte coopérative française : « une personne une voix » aux statuts dès le départ | toujours marqué | note [1] ; France hors périmètre (Q10) | juriste |
| 223 | `docs/domaine/cadrage-structure-juridique.md` | `une cotisation au mouvement, à confirmer [19]` | SCOP : cotisation au mouvement | toujours marqué | note [19] ; France hors périmètre (Q10) | juriste |
| 224 | `docs/domaine/cadrage-structure-juridique.md` | `coût à rémunération nulle à confirmer` | SCOP : coût de deux associés salariés à rémunération nulle | toujours marqué | note [5] ; France hors périmètre (Q10) | juriste |
| 225 | `docs/domaine/cadrage-structure-juridique.md` | `ou le registre UBO, à confirmer chaque année [29]` | confirmation annuelle des bénéficiaires effectifs au registre UBO | toujours marqué | note [3] [29] ; brief § 10ter asbl-ubo | juriste |
| 226 | `docs/domaine/cadrage-structure-juridique.md` | `## 5. Points à confirmer par un juriste ou une fédération` | titre de la liste des questions au juriste | règle | note de veille, § 5 | — |
| 227 | `docs/domaine/cadrage-structure-juridique.md` | `par correspondance. À confirmer (extraits de recherche)` | source [16] : dépôt des comptes en France, lu en extraits | toujours marqué | note [16] ; France hors périmètre (Q10) | juriste |
| 228 | `docs/domaine/cadrage-structure-juridique.md` | `sur urssaf.fr. Non trouvé sur source officielle` | source [18] : cotisations minimales du gérant TNS, sources privées divergentes | toujours marqué | note [18] ; France hors périmètre (Q10) | juriste |
| 229 | `docs/domaine/cadrage-structure-juridique.md` | `en extraits). À confirmer.` | source [19] : cotisation au mouvement des Scop, cogérance majoritaire en collège | toujours marqué | note [19] ; France hors périmètre (Q10) | juriste |
| 230 | `docs/domaine/cadrage-structure-juridique.md` | `art. L651-2 C. com. À confirmer (lu en extrait)` | source [20] : responsabilité pour insuffisance d'actif | toujours marqué | note [20] ; France hors périmètre (Q10) | juriste |
| 231 | `docs/domaine/cadrage-structure-juridique.md` | `Vérifié pour 2024-2025, à confirmer pour 2026.` | source [23] : mode d'emploi ASBL, barème 2026 | toujours marqué | note [23] ; brief § 10ter asbl-comptes-annuels | juriste |
| 232 | `docs/domaine/cadrage-structure-juridique.md` | `gratuité pour les entités non commerciales. À confirmer.` | source [25] : gratuité de l'inscription BCE pour les entités non commerciales | toujours marqué | note [25] | juriste |
| 233 | `docs/domaine/cadrage-structure-juridique.md` | `pour la tranche basse 2026. À confirmer (source secondaire)` | source [37] : cotisation annuelle des sociétés 2026, contradictoire avec [36] | toujours marqué | note [36] [37] | juriste |
| 234 | `docs/domaine/cadrage-structure-juridique.md` | `art. 9:5 CSA. À confirmer.` | source [38] : art. 9:5 CSA, source secondaire | toujours marqué | note [38] ; brief § 10ter asbl-deux-administrateurs | juriste |
| 235 | `docs/domaine/cadrage-structure-juridique.md` | `À confirmer (page non lue en entier)` | source [39] : seuil de la franchise de TVA | toujours marqué | note [39] | juriste |
| 236 | `docs/contrat/reference/openapi-0.4.0.yaml` | `mécanisme à confirmer` | comme n° 31 (copie figée de 0.4.0, story E0.2, jamais modifiée) | toujours marqué (en partie) | comme n° 65 | noyau, story 1.10 |
| 237 | `PROJET.md` | `TE-E04 Statut HTTP des codes de refus` | statuts des six codes de l'entité, par la règle de L3b-3 (`sans_titre` 403, les cinq autres 422) | tranché par le PO | comme n° 176 ; décision du PO du 2026-12-22 (règle 403/422) | PO |

## Décompte

Ajout du 2026-12-20 (brief de l'OS d'entité v0.1) : lignes n° 185 à 211, 27 lignes pour 27 marquages du brief, dont 1 « règle » (n° 185) et 26 « toujours marqué » ; le décompte ci-dessous date d'avant cet ajout. Ajout du 2026-12-20 (note `docs/domaine/cadrage-structure-juridique.md`, commit `9e32575`) : lignes n° 212 à 235, 24 lignes pour ses 29 marquages, dont 2 « règle » (n° 212, 226) et 22 « toujours marqué » ; les points français restent marqués, la France étant sortie du périmètre par la décision Q10 du PO (brief de l'OS d'entité v0.2), sans que rien n'en soit confirmé. Ajout du 2026-12-22 (story E0.2) : ligne n° 236, « toujours marqué » en partie, double de la n° 65 dans la copie figée du contrat 0.4.0. Puis ligne n° 237, « toujours marqué », qui suit la n° 176.

184 marquages, 165 lignes (une ligne peut couvrir plusieurs marquages voisins) :

- **confirmé** : 13 lignes (n° 5, 19, 33, 40, 44, 50, 51, 58, 134, 137, 140, 143, 144), sur trois sources (S1, S2, S5) ;
- **toujours marqué** : 126 lignes, dont 13 « en partie » (n° 30, 43, 46, 47, 48, 57, 59, 63, 65, 73, 94, 97, 141) ; S3 et S4
  ne lèvent les restaurations qu'en partie, partout où elles sont citées ;
- **tranché par le PO** : 9 lignes (n° 2, 3, 31, 32, 38, 72, 92, 98, 145 : A6, A9, R1, ADR-018,
  décision du 2026-12-12 sur les applications déployables) ;
- **règle** : 17 lignes.

Les propositions qui en découlent (registre, PRD, ADR-018, `SECURITY.md`) sont dans
`docs/pilotage/attente-plancher.md` : un agent ne modifie ni les ADR ni le registre.
