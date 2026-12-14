# ADR-020 — Les sauvegardes vivent dans un Garage hors de la grappe

## Statut

**Accepté** par le PO (Gilles) le 2026-12-14 : « Signe l'ADR-020 tel quel, vas-y ». La signature
est celle du PO, consignée par l'agent ; version acceptée : celle du commit `12011b3`, sans
changement.

**Proposé** le 2026-12-14 par l'agent superviseur de la tranche, story 4.6.

Seule la **destination** est tranchée par le PO, le 2026-12-14 (registre, arbitrage
« 4.6 · ce qui survit hors du poste ») : « Garage de sauvegarde à part », c'est-à-dire que les
sauvegardes vivent dans un Garage hors de la grappe, où CNPG archive directement et que la
reconstruction relit. L'option écartée était une copie chiffrée hors de la grappe par un client S3
en conteneur. Le reste de cet ADR, proposé par l'agent, est signé tel quel par le PO le même jour.

## Contexte

- La story 4.6 (FR-033, DoD 7) demande : « depuis un poste vierge muni de Git, une commande lève le
  cluster, Flux réconcilie, CNPG restaure la base depuis Garage, la chaîne restaurée est vérifiée
  intacte ».
- Jusqu'ici (story 4.4), l'archive de os-pg (`archives-base`) et l'instantané d'OpenBao
  (`sauvegardes-confiance`) vivent dans le Garage **de la grappe**. Leurs clés sont tirées à chaque
  levée ; les parts d'OpenBao et les clés age sont des fichiers locaux, ignorés par git. Détruire la
  grappe détruit donc les sauvegardes : une reconstruction « depuis Git seul » ne restaure rien.
- Documentation relue à la version installée (registre, tableau du critère 9 de la lettre, 2026-12-14) :
  - **CNPG 1.31.0** restaure par `bootstrap.recovery.source` vers `externalClusters[].barmanObjectStore`
    (annexe B). Un cluster restauré **refuse d'archiver dans un chemin non vide** (« Expected empty
    archive »). L'interface native est dépréciée depuis 1.26 et **retirée en 1.32.0**.
  - **OpenBao** restaure par `bao operator raft snapshot restore` ; sur un nœud neuf,
    `sys/storage/raft/snapshot-force` contourne la vérification des clés Shamir. L'OpenBao restauré
    se déverrouille donc par les parts **de l'instantané** (déduction, prouvée par cette story).
- Le registre des clés publiques de l'OS est en mémoire (`kongruenz-memoire`) ; l'OS relit le
  trousseau dans OpenBao. Sans l'ancienne clé de transit, la chaîne restaurée lirait « rompue ».

## Décision

1. **Garage de sauvegarde.** Un conteneur Docker sur le poste (`kz-sauvegardes-<instance>`), image
   `GARAGE_IMAGE` déjà épinglée (`deploiement/versions.env`), un nœud. Ses données vivent hors du
   dépôt et hors de la grappe : `~/.local/state/kongruenz-sauvegardes/<instance>/`. Il survit à
   `--detruire` ; il ne se supprime que par un geste explicite. Sur un autre substrat (marche M.2),
   c'est une autre machine ; l'adresse change, pas la forme.
2. **Ce qui y va.** `archives-base` (archive continue de os-pg) et `sauvegardes-confiance`
   (instantané d'OpenBao). `fichiers` reste dans la grappe. `preuves` (zone 3) reste aussi dans la
   grappe : la déplacer est une autre question (point ouvert 1).
3. **Un seul flux sortant, étroit.** Le conteneur rejoint le réseau Docker de l'instance à une
   adresse fixe (`.250` du sous-réseau de l'instance, E-3). `flux.yaml` la déclare en `cibles`
   (/32) avec un seul flux : `os-pg` → `sauvegardes`, TCP 3900. Le gate `rendu` le juge comme les
   autres ; un mutant qui l'élargit doit rougir ; « Internet refusé » reste prouvé.
4. **Clés tirées une fois.** Les clés des deux buckets naissent à la création du Garage de
   sauvegarde. Elles sont gardées chiffrées par age dans le **kit de reprise**
   (`~/.local/state/kongruenz-sauvegardes/<instance>/kit/`), jamais dans Git. Le harnais les rejoue
   dans la grappe à chaque levée. L'administration passe par le CLI de Garage (`docker exec`) et
   l'accès S3 par `curl --aws-sigv4`, déjà utilisé : aucun outil nouveau.
5. **Une génération par base.** Chaque base levée (neuve ou restaurée) archive sous un
   `serverName` propre (`os-pg-g<N>`). Le kit garde le pointeur de la génération courante. Une
   restauration lit la génération courante et archive dans la suivante.
6. **Le mode est choisi, jamais déduit.** Une levée neuve (`initdb`) ou une reconstruction
   (`recovery`) est un choix explicite de l'opérateur (`harness/reconstruire.sh` pour la seconde).
   Une archive absente fait échouer la reconstruction en rouge ; jamais de repli silencieux sur une
   base vide. Un mutant le prouve.
7. **OpenBao avant la base.** La reconstruction initialise un nœud neuf, applique l'instantané par
   `snapshot-force`, puis le déverrouille par les **anciennes** parts du kit. Les parts de
   l'initialisation jetable ne sont pas gardées. Le kit tient les parts de chaque génération
   d'OpenBao ; `terrain-lever.sh` n'efface plus celles d'une reprise.
8. **La preuve passe par le produit.** Avant la destruction : une proposition écrite, puis un
   changement de segment WAL forcé et une sauvegarde de base. Le kit consigne l'identifiant de la
   proposition et le nombre d'entrées. Après : `/pret` 200, `flux-os.py verifier <id> intacte`
   (la vérification de l'OS, pas une seconde implémentation) et le même nombre d'entrées.
   Restauration à un instant donné (`recoveryTarget.targetTime`) entre deux entrées : une entrée de
   moins.
9. **Gate `reconstruction`**, lourd, facultatif dans `ci.sh` comme `terrain`
   (`KONGRUENZ_RECONSTRUCTION=1`) : il prend **son propre** Garage de sauvegarde jetable, jamais
   celui de la livraison. Un cas « sait rougir » dans `autotest.sh`.
10. **Grappe livrée.** `kongruenz-livre` n'est pas détruite pour migrer (elle porte Taginy et
    Carnet) : son archive bascule vers le Garage de sauvegarde, une sauvegarde de base est prise
    aussitôt, nouvelle génération.

## Conséquences

- La story 4.4 est rouverte : destination de l'archive, et ses cas (Garage arrêté, identifiants
  faux) rejoués contre le Garage de sauvegarde.
- Amendements proposés : ADR-018 § 0 (les sauvegardes sortent de la zone 1 de la grappe) ;
  ADR-014 (la reconstruction part d'un commit **et** du kit de reprise).
- **Dette datée.** L'archivage et la restauration natifs de CNPG disparaissent en 1.32.0 : la
  migration vers le plugin Barman Cloud (nouveau composant, donc arbitrage) précède toute montée de
  CNPG au-delà de 1.31.
- Ce que la tranche ne prouve pas : la perte du poste lui-même (le Garage de sauvegarde vit sur le
  même poste jusqu'à M.2), ni la tenue sur 16 et 32 Go (DoD 7, preuve des associés).

## Points ouverts

1. `preuves` (zone 3, copie du dernier hachage) : hors de la grappe aussi ?
2. Détenteurs du kit de reprise : clés age et parts aux associés, sur clés de test
   dans la tranche.
3. Verrouillage d'objets de Garage pour les sauvegardes (point déjà inventorié pour ADR-018).
