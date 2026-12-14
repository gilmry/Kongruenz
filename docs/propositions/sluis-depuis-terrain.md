# Proposition à l'humain : reprendre dans Sluis les briques répétées par Kongruenz

- **Statut** : proposée le 2026-12-12 par le superviseur de la tranche Kongruenz, à la demande du PO.
  Non appliquée : la lettre de mission interdit aux agents d'écrire dans le dépôt Sluis. Une demande
  de modification devient une proposition adressée à l'humain. C'est ce document.
- **Destinataire** : le superviseur de Sluis (Gilles).
- **Base** : Kongruenz, branche `story/4-terrain` (`7112c3f`), stories 4.1 à 4.4. Sluis lu à
  `f72635a` (ADR-046 fusionnée).
- **Ce que la proposition ne fait pas** : elle ne crée aucun compte, ne touche à aucune clé réelle
  ni à OVHcloud, et ne change aucun ADR de Sluis. Ce qui en découlerait reste une décision du
  superviseur de Sluis.

## 1. Pourquoi maintenant

L'ADR-046 de Sluis demande de répéter la production sur le poste : k3d à la version de la
production, mêmes manifestes et mêmes Kustomizations par zone, vrais adaptateurs, secrets jetables.
Sluis décrit cette plateforme dans ses ADR, mais son dépôt ne porte encore aucun manifeste Kubernetes
(son `socle/` ne contient que des modèles de documents). Le terrain de Kongruenz a levé exactement
cette répétition, avec les gates qui la prouvent.

## 2. Ce qui est prouvé sur poste-k3d (gates `rendu` et `terrain` de Kongruenz)

| Exigence de Sluis | Preuve côté Kongruenz | Fichiers à reprendre |
|---|---|---|
| ADR-029 : K3s et Flux depuis Git | grappe levée, tout appliqué par Flux | `deploiement/plomberie/`, `deploiement/versions.env` |
| ADR-043 § 3 : un répertoire Git et un Kustomization Flux par zone | `base/zone-1/{os,donnees,applicatifs}`, `base/zone-2/confiance`, étiquette `kongruenz.coop/zone` | `deploiement/plomberie/base/` |
| ADR-043 : refus par défaut, ouvertures nommées | 368 paires sondées, seuls les 12 flux déclarés passent ; DNS permis, Internet refusé ; toute politique non déclarée fait rougir le gate, y compris celle que l'opérateur Keycloak pose de lui-même | `deploiement/plomberie/composants/ouvertures*/`, `flux.yaml`, `harness/run-terrain.sh` |
| ADR-017 et ADR-043 : OpenBao en raft, transit, instantané | stockage persistant (pas de mode dev), clé ed25519 non exportable ; redémarré, il revient scellé, un script le déverrouille, une signature faite avant se vérifie encore ; instantané déposé seul dans son bucket | `deploiement/applicatif/briques/zone-2/`, `harness/deverrouiller-openbao.sh` |
| ADR-035 § 5 : jamais au même endroit que ce qu'il protège | l'instantané d'OpenBao part sans aucune part de déverrouillage | idem |
| ADR-041 § 3 : Keycloak par Flux avec l'opérateur | opérateur officiel 26.8.2, manifestes copiés avec leurs empreintes, base CNPG propre, jetons de 300 s | `deploiement/applicatif/briques/keycloak-operateur/` |
| ADR-026 : CloudNativePG, archive des journaux | la base archive ses journaux ; Garage arrêté, l'échec est compté, l'archive reprend à son retour ; identifiants faux refusés puis rétablis par Flux | `deploiement/applicatif/briques/zone-1/` |
| ADR-038 : images par empreinte | chaque image et chaque chart épinglés par empreinte, constatés à la source | `deploiement/versions.env` |
| ADR-046 § 7 : sobriété | grappe créée pour répéter et détruite à la fin ; terrain complet hors OS mesuré à 1 356 Mio | `docs/pilotage/memoire-terrain.md` |

## 3. Écarts à trancher côté Sluis avant toute reprise

Ces écarts viennent de choix différents. Le terrain de Kongruenz suit la lettre de mission et la
RFC exosquelette ; Sluis suit ses propres ADR.

1. **Stockage objet.** Sluis (ADR-027) retient un fork communautaire de MinIO (`pgsty/minio`) et met
   Garage en évaluation. Kongruenz déploie Garage v2.6.0. Un constat utile à cette évaluation : la
   page de compatibilité S3 de Garage donne le verrouillage d'objets comme absent (page sans
   version, historique arrêté en 2022). Le bucket `preuves` de Kongruenz n'est donc pas en ajout
   seul. Point à confirmer pour Garage v2.6.0.
2. **Chiffrement SOPS.** Sluis (ADR-016, ADR-040) chiffre vers la sous-clé GPG du superviseur.
   Kongruenz utilise age, avec une clé de test par zone : la clé de la zone 1 ne déchiffre pas la
   zone 2. Reprendre les manifestes suppose de choisir les destinataires côté Sluis ; la séparation
   par zone, elle, vaut d'être gardée.
3. **Archive CloudNativePG.** Kongruenz passe par l'interface native, dépréciée et retirée en 1.32
   (arrêt A-8, retenu provisoirement). L'alternative est le greffon Barman Cloud, qui demande
   cert-manager. L'ADR-026 de Sluis rend le choix du format d'archive irréversible : à trancher
   avant toute base réelle.
4. **Vulnérabilités des images.** Le scan Trivy du plancher de Kongruenz trouve 59 failles
   critiques ou hautes corrigeables dans Flux, OpenBao, Keycloak, CNPG-PostgreSQL et k3s, aux
   versions épinglées. Leur correction est en cours, et les versions reprises par Sluis devront être
   celles d'après.
5. **Adresse du poste sous k3d.** Le constat A-7 était faux : une sonde `nc -z` passe toujours sur
   un port publié par Docker. Une sonde HTTP est nécessaire, et les Services exposés au poste
   portent `externalTrafficPolicy: Local`. À reprendre tel quel si Sluis sonde ses ouvertures.

## 4. Ce que le poste ne prouve pas (ADR-046 § 5, inchangé)

Restent hors de cette répétition :
- la restauration d'OpenBao et de la base (story 4.6 de Kongruenz, à venir) ;
- l'éclatement en plusieurs clusters k3d (ADR-046 § 4) ;
- le déverrouillage par le KMS d'OVHcloud ;
- l'archivage dans une autre région ;
- la supervision et le témoin externe ;
- les YubiKeys et les vraies clés ;
- H1 et H2 du README de Sluis.

## 5. Proposition

1. **Le superviseur de Sluis tranche d'abord les écarts 1 à 3.** Ce sont des choix irréversibles
   au sens de ses ADR.
2. **Sluis reprend ensuite, par copie et non par dépendance**, `deploiement/plomberie/` (bases par
   zone, ouvertures nommées) et les briques de `deploiement/applicatif/briques/`, avec
   `versions.env` et les gates `rendu` et `terrain`. Sluis peut aussi pointer Kongruenz comme dépôt
   cible de démonstration, selon son ADR-034.
3. **La reprise attend la clôture de la story 4.6**, pour que la restauration soit prouvée avant
   d'être copiée.
4. **Toute différence de version entre les deux dépôts est un écart, écrit au registre** (ADR-046 § 6).

Le superviseur de la tranche Kongruenz n'appliquera rien de ce qui précède dans Sluis.
