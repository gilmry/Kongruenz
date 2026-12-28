# Feuille de route : de la tranche au déploiement OVH

Décision du PO, 2026-12-12 : « Oui, on va faire cette feuille de route là ». Chaque étape s'ouvre sur
un **événement**, jamais sur une date (RFC exosquelette, « Horizons »). Toutes les étapes passent par
le même circuit : une demande, un consentement nommé, une exécution, et la chaîne d'audit comme preuve
(ADR-019 de Kongruenz, accepté le 2026-12-12, et ADR-047 de Sluis).

| Ordre | Étape | Ouverte par | Contenu | Preuve attendue |
|---|---|---|---|---|
| 1 | Tranche, stories 4.5 à 4.7 et T.2 | en cours | OS dans la grappe, reconstruire et restaurer (DoD 7), journaux réels (DoD 8), points marqués non vérifiés (DoD 9) | gates de la tranche, DoD 1 à 9 |
| 2 | Sluis Lite, stories L.1 à L.5 | signature d'ADR-019 et de Sluis ADR-047 par le PO | types `deploiement.demande.*` et contrat ; domaine et cas d'usage ; adaptateur et règle V5 ; exécutant abonné (côté Sluis) ; bout en bout sur poste-k3d | une application déployée après un consentement nommé, chaîne vérifiée par rejeu |
| 3 | M.2 · marche 2, k3d sur un VPS OVH (**répétition, données fictives**) | clôture de la story 4.6, décision du PO (2026-12-12) | même paquet hors du poste ; couche cluster par OpenTofu et Ansible ; reconstruction depuis Git et restauration | gates `rendu` et `terrain` sur le VPS ; DoD 3 rejoué ; restauration prouvée |
| 4 | M.2b · VPS K3s, un nœud (`vps-k3s`) | un client qui veut son propre serveur | rendu au gate `rendu` dès maintenant ; levé seulement à la demande ; durcissement de l'hôte (S.5) à la charge du PO | idem M.2 |
| 5 | M.3 · Kubernetes managé, zones regroupées (`k8s-manage`) | premier contrat | plan de contrôle managé ; zones en espaces de noms étiquetés, refus réseau par défaut ; CloudNativePG, archivage des WAL dans une autre région ; secrets SOPS et age ; journaux hors du cluster ; témoin extérieur ; `staging` sur le même cluster | gates `rendu` et `terrain` sur `k8s-manage × staging` ; restauration prouvée ; premier déploiement consenti par Sluis Lite (exécutant `k8s-manage`) |
| 5R | M.3R · palier RGPD | première donnée personnelle réelle | sous-traitance (article 28), registre du sous-traitant (article 30), accord de traitement de l'hébergeur, aide à l'analyse d'impact, procédure de violation sous 72 h ; S.7 à S.9 | checklist 3R tenue, exercice S.7 joué |
| 6 | M.4 · éclatement des zones (`zones-eclatees`) | second client ou exigence d'isolement | une zone sort vers un autre cluster en pointant le même répertoire Git, après une restauration déchiffrée | zone sortie, flux entre zones prouvés |
| 7 | M.5 · Keycloak, puis OpenBao, de plateforme | comptes réels partagés entre applications ; chiffrement par personne retenu | mise en commun pour les autres SaaS ; ceux de Kongruenz restent des briques de son application à toutes les étapes | ADR-041 et ADR-017 de Sluis activés |
| 8 | M.6 · haute disponibilité, puis fédération | contrat qui la paie ; plusieurs coopératives | plusieurs zones de disponibilité, PostgreSQL répliqué ou managé ; `federation` | perte d'un nœud tolérée |

**Amendement du 2026-12-14** (ADR-021, proposé ; pendant de Sluis ADR-049) : la production passe du K3s
natif au Kubernetes managé ; le RGPD passe avant l'éclatement des zones ; Keycloak et OpenBao de
plateforme ferment la marche. La version du 2026-12-12 disait : M.3 « K3s natif, un nœud » au premier
revenu, M.4 « grappe K3s » à la croissance. `grappe-k3s` reste rendu, levé seulement à la demande d'un
client.

## Axe transverse : durcissement, détection, preuve en cas d'audit

**Amendement du 2026-12-16** (demande du PO) : la chaîne de réponse devient automatique de bout en bout,
de la détection au dossier. Tetragon isole le réseau, l'API Checkpoint du kubelet fige les preuves pour
l'investigation (autorités de contrôle, assureurs, clients), le signalement se prépare seul, runbooks et
dossier de diligence maximale sont générés par la CI. S.4, S.6, S.7 et S.9 sont étendus, S.10 et S.11
ajoutés. Décisions du PO du même jour (foyer#99, « tout validé ») : le signalement est préparé seul
mais un humain le qualifie et l'envoie en un clic ; SPIFFE/SPIRE reste écarté (Sluis ADR-042), réexaminé
quand Keycloak le sort de preview ; la diligence maximale se mesure sur CyFun 2025, ISO 27001 A.5.24 à
A.5.28, NIS2 art. 21 et 23, RGPD art. 32 à 34 et les clauses de l'assureur.

Demande du PO, 2026-12-14 : « il faut mettre dans la roadmap tout ce qui est durcissement, sécurité
et tout, parce que c'est ça qui nous permet de nous en sortir en cas d'audit ou en cas de déclaration
à l'autorité de contrôle ». Le RGPD demande des mesures de sécurité adaptées (article 32) et la
notification d'une violation à l'autorité de contrôle dans les 72 heures après en avoir pris
connaissance (article 33). On ne notifie que ce qu'on détecte, et on ne répond devant un auditeur
qu'avec des traces qu'un attaquant n'a pas pu effacer. Chaque ligne se cale sur une marche de la
table ci-dessus ; une nouvelle dépendance (Falco, CrowdSec, Loki) passe par l'arbitrage d'ADR-016.

| Ordre | Étape | Ouverte par | Contenu | Preuve attendue |
|---|---|---|---|---|
| S.1 | Durcissement de la grappe (sur `k8s-manage` : RBAC, Pod Security, API restreinte par adresse ; chiffrement d'etcd et accès de l'hébergeur demandés par écrit) | avant M.2 | guide CIS de k3s appliqué et mesuré ; admission Pod Security `restricted` sur les espaces de zone ; secrets chiffrés au repos dans etcd ; versions épinglées et images analysées (déjà : gate `plancher`) | un gate rejoue le guide CIS (kube-bench ou équivalent) et rougit sur un écart ; un pod privilégié refusé |
| S.2 | Journaux d'audit activés | avant M.2 | journal d'audit de l'API k3s (politique écrite au dépôt) ; journal d'audit d'OpenBao ; événements de Keycloak ; chaîne signée de Kongruenz (déjà) | un `kubectl exec`, une lecture de secret, un échec de connexion apparaissent chacun dans leur journal |
| S.3 | Journaux hors de portée | avec M.2 (deuxième machine) | tous les journaux expédiés en continu hors de la grappe, en ajout seul (Loki ailleurs, ADR-007, ou le Garage de sauvegarde sur une autre machine, ADR-020) ; rétention écrite | effacer un journal dans la grappe ne l'efface pas dehors |
| S.4 | Détection et isolation à l'exécution | M.2 | Falco et Tetragon (eBPF) : shell dans un conteneur sans shell, binaire écrit puis exécuté, connexion sortante inattendue, reverse shell, lecture d'un jeton de compte de service ; refus réseau journalisés. Sur une signature sans ambiguïté (rien de tout cela n'a lieu d'être dans une image distroless), **isolation réseau automatique par Tetragon** : le pod reçoit le label de quarantaine, une politique Tetragon préchargée refuse ses `connect` et tue le processus fautif, ce qui coupe aussi une session déjà ouverte | chaque geste fautif, joué sur l'éphémère, lève son alerte ; un reverse shell joué dans un conteneur distroless est coupé et le pod ne joint plus rien, en un temps mesuré |
| S.5 | Durcissement de l'hôte (sans objet sur `k8s-manage`, nœuds tenus par l'hébergeur) | M.2 (le VPS), M.2b | SSH par clé seule, pare-feu, mises à jour automatiques de sécurité, contrôle d'intégrité des fichiers, CrowdSec ou fail2ban | rejoué par Ansible ; un écart d'intégrité alerte |
| S.6 | Alertes routées vers un runbook **généré** | M.2 | cinq ou six règles (exec, rôle élargi, pod privilégié, secret lu par un compte inhabituel, archive en échec, certificat proche de l'échéance) ; chaque alerte est un signal Foyer qui ouvre son runbook ; les runbooks sont générés par la CI depuis les règles de détection et de réponse (symptôme, gestes automatiques déjà faits, gestes humains, preuves à garder, qui décide, échéances) | une alerte jouée sur l'éphémère ouvre le bon runbook ; un gate rougit si une règle n'a pas son runbook ou si un runbook décrit un geste que la chaîne ne fait plus |
| S.7 | Gel forensique automatique, runbook « suspicion d'intrusion » et registre des violations | M.2 pour le gel, M.3R pour le registre | à l'isolation, un répondeur au compte de service minimal fige les preuves **par l'API Kubernetes**, sans jamais entrer dans le conteneur : point de contrôle du conteneur par l'**API Checkpoint du kubelet** (`ContainerCheckpoint`, droit `nodes/checkpoint` seul, mémoire comprise), pod détaché de son contrôleur (un remplaçant sain repart, le Service ne route plus vers lui), instantané des volumes (`VolumeSnapshot`), journaux, événements, manifeste et empreinte d'image, extrait du journal d'audit de l'API ; le tout horodaté, haché, signé, chiffré (la mémoire contient secrets et données personnelles) et expédié en ajout seul hors de la grappe (S.3). Puis relever propre depuis Git et les sauvegardes (gate `reconstruction`), décider de la notification, consigner au registre des violations | exercice joué de bout en bout sur l'éphémère, chronométré, par la personne formée sans l'expert ; l'archive de gel se vérifie (empreintes, signature) et se rejoue hors ligne |
| S.8 | Exercices réguliers | M.3R | restauration complète et exercice d'intrusion chaque trimestre ; gate `reconstruction` lancé à date fixe | trace datée de chaque exercice, gardée pour l'auditeur |
| S.9 | Dossier de diligence maximale | M.3R | mesures de sécurité décrites et reliées à leurs preuves (ADR, gates, journaux, exercices, gels) pour chaque référentiel retenu (décision du PO du 2026-12-16 : CyFun 2025, ISO 27001 A.5.24 à A.5.28, NIS2 art. 21 et 23, RGPD art. 32 à 34, clauses de l'assureur) ; analyse d'impact si le traitement l'exige ; pour chaque incident, un dossier post-mortem généré depuis l'archive de gel, lisible par une autorité de contrôle, un assureur ou un client | le dossier se régénère à chaque version depuis le dépôt et les journaux, sans rédaction à la main ; un gate rougit sur une mesure sans preuve |
| S.10 | Signalement préparé aux autorités et aux assureurs | M.3R | à la qualification d'un incident, les échéances démarrent (NIS2 : alerte précoce 24 h, notification 72 h, rapport final 1 mois ; RGPD art. 33 : 72 h ; assureur : délai du contrat), les formulaires (CCB, APD, assureur) sont préremplis depuis l'archive de gel et le registre, une relance sonne avant chaque échéance ; un humain qualifie l'incident et envoie en un clic (décision du PO du 2026-12-16, foyer#99) | un incident joué sur l'éphémère produit les brouillons complets et le compte à rebours, sans rien envoyer |
| S.11 | Faisabilité sur le Kubernetes managé | avant M.2 | Falco, Tetragon et l'API Checkpoint demandent l'eBPF, un DaemonSet privilégié, containerd 2.x ou CRI-O avec CRIU sur les nœuds, et l'accès au kubelet : rien de cela n'est garanti sur des nœuds tenus par l'hébergeur (Sluis ADR-049, point ouvert). Repli écrit si un élément manque (gel sans mémoire : instantanés, journaux, image) | les trois briques prouvées sur l'éphémère managé, ou le repli décrit et accepté |

## Ce qui relève du PO, à chaque étape

- L'événement qui ouvre l'étape.
- Le compte OVH, le coût et la région, le DNS. Rien de cela n'entre dans un registre : `.foyer/cible.env`
  est local et ignoré par git.
- Les clés réelles :
  - clés de test pour M.2, en données fictives ;
  - clés de production à M.3 seulement, données réelles à M.3R seulement.
- Les points irréversibles : l'agent s'arrête et demande.

## Ce qui ne change pas d'une étape à l'autre

- Les charts Helm, les surcouches Kustomize et les versions épinglées par empreinte.
- Seule la couche cluster change.
- Passer d'une étape à l'autre est une reconstruction depuis Git, suivie de la restauration d'OpenBao et
  de PostgreSQL.
