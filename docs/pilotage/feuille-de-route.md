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
| 4 | M.3 · marche 3, K3s natif, un nœud | premier revenu ou premiers comptes réels (RFC) | K3s à la version épinglée, plus sobre, visé pour la production ; clés de production (détenteurs : PO) | idem M.2, plus le premier déploiement protégé |
| 5 | M.4 · marches 4 et 5, grappe K3s | croissance (RFC) | superviseur et workers, puis haute disponibilité ; WireGuard entre nœuds | idem, plus la perte d'un nœud tolérée |

## Axe transverse : durcissement, détection, preuve en cas d'audit

Demande du PO, 2026-12-14 : « il faut mettre dans la roadmap tout ce qui est durcissement, sécurité
et tout, parce que c'est ça qui nous permet de nous en sortir en cas d'audit ou en cas de déclaration
à l'autorité de contrôle ». Le RGPD demande des mesures de sécurité adaptées (article 32) et la
notification d'une violation à l'autorité de contrôle dans les 72 heures après en avoir pris
connaissance (article 33). On ne notifie que ce qu'on détecte, et on ne répond devant un auditeur
qu'avec des traces qu'un attaquant n'a pas pu effacer. Chaque ligne se cale sur une marche de la
table ci-dessus ; une nouvelle dépendance (Falco, CrowdSec, Loki) passe par l'arbitrage d'ADR-016.

| Ordre | Étape | Ouverte par | Contenu | Preuve attendue |
|---|---|---|---|---|
| S.1 | Durcissement de la grappe | avant M.2 | guide CIS de k3s appliqué et mesuré ; admission Pod Security `restricted` sur les espaces de zone ; secrets chiffrés au repos dans etcd ; versions épinglées et images analysées (déjà : gate `plancher`) | un gate rejoue le guide CIS (kube-bench ou équivalent) et rougit sur un écart ; un pod privilégié refusé |
| S.2 | Journaux d'audit activés | avant M.2 | journal d'audit de l'API k3s (politique écrite au dépôt) ; journal d'audit d'OpenBao ; événements de Keycloak ; chaîne signée de Kongruenz (déjà) | un `kubectl exec`, une lecture de secret, un échec de connexion apparaissent chacun dans leur journal |
| S.3 | Journaux hors de portée | avec M.2 (deuxième machine) | tous les journaux expédiés en continu hors de la grappe, en ajout seul (Loki ailleurs, ADR-007, ou le Garage de sauvegarde sur une autre machine, ADR-020) ; rétention écrite | effacer un journal dans la grappe ne l'efface pas dehors |
| S.4 | Détection à l'exécution | M.2 | Falco (eBPF) : shell dans un conteneur sans shell, binaire écrit puis exécuté, lecture d'un jeton de compte de service, connexion sortante inattendue ; refus réseau journalisés | chaque geste fautif, joué sur l'éphémère, lève son alerte |
| S.5 | Durcissement de l'hôte | M.2 (le VPS) | SSH par clé seule, pare-feu, mises à jour automatiques de sécurité, contrôle d'intégrité des fichiers, CrowdSec ou fail2ban | rejoué par Ansible ; un écart d'intégrité alerte |
| S.6 | Alertes routées vers un runbook | M.2 | cinq ou six règles (exec, rôle élargi, pod privilégié, secret lu par un compte inhabituel, archive en échec, certificat proche de l'échéance) ; chaque alerte est un signal Foyer qui ouvre son runbook | une alerte jouée sur l'éphémère ouvre le bon runbook |
| S.7 | Runbook « suspicion d'intrusion » et registre des violations | avant M.3 (premières données réelles) | isoler, préserver les preuves (journaux hors grappe, instantanés), relever propre depuis Git et les sauvegardes (gate `reconstruction`), décider de la notification dans les 72 heures, consigner au registre des violations ; qui décide et qui notifie | exercice joué de bout en bout sur l'éphémère, chronométré, par la personne formée sans l'expert |
| S.8 | Exercices réguliers | M.3 | restauration complète et exercice d'intrusion chaque trimestre ; gate `reconstruction` lancé à date fixe | trace datée de chaque exercice, gardée pour l'auditeur |
| S.9 | Dossier d'audit | M.3 | mesures de sécurité (article 32) décrites et reliées à leurs preuves : ADR, gates, journaux, exercices ; analyse d'impact si le traitement l'exige | le dossier se régénère depuis le dépôt et les journaux, sans rédaction à la main |

## Ce qui relève du PO, à chaque étape

- L'événement qui ouvre l'étape.
- Le compte OVH, le coût et la région, le DNS. Rien de cela n'entre dans un registre : `.foyer/cible.env`
  est local et ignoré par git.
- Les clés réelles :
  - clés de test pour M.2, en données fictives ;
  - clés de production à M.3 seulement.
- Les points irréversibles : l'agent s'arrête et demande.

## Ce qui ne change pas d'une étape à l'autre

- Les charts Helm, les surcouches Kustomize et les versions épinglées par empreinte.
- Seule la couche cluster change.
- Passer d'une étape à l'autre est une reconstruction depuis Git, suivie de la restauration d'OpenBao et
  de PostgreSQL.
