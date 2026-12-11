# ADR-018 — Terrain fractal : l'applicatif en hiérarchie Helm, la plomberie en Kustomize, de dev à la production, du poste à la fédération

## Statut

**Proposé** par l'architecte le 2026-12-12, sur la **directive du PO** du même jour (citée ci-dessous). À signer par le PO : un agent n'adopte pas un ADR. Il **précise** ADR-014 (l'arborescence change, ses décisions 1, 4 et 5 restent) ; il ne l'abroge pas.

> Directive du PO, 2026-12-12 : « l'idée est qu'on fasse tout l'applicatif avec des hiérarchies de helm et la plomberie k3 avec Kustomize en partant d'une pile de dev puis staging puis production sur tous les types d'architecture laptop/VPS K3D, VPS K3S / cluster autogéré K3S / clusters fédérés… il faut reprendre le motif fractal », et « il faut reprendre Sluis ».

## Contexte

- Sluis (lu en lecture seule à `f72635a`, 2026-11-29) fixe la cible : K3s et Flux (ADR-029), trois zones (ADR-014 de Sluis) qui cohabitent au démarrage puis s'éclatent (ADR-043), **un espace de noms, un répertoire Git et une Kustomization Flux par zone**, NetworkPolicy fermées par défaut (ADR-043 § 5), une seule pile sur deux substrats, k3d sur le poste et K3s en production, versions épinglées dans **un seul fichier** (ADR-046).
- Ce que Sluis **ne dit pas** : « Kustomize pour l'infrastructure, Helm pour l'applicatif » n'est écrit dans aucun ADR de Sluis (Helm n'y apparaît que pour le chart officiel de Keycloak, ADR-041). Le point du registre « déjà tracé dans Sluis » est donc **non trouvé** ; c'est la directive du PO ci-dessus qui en tient lieu.
- « Motif fractal » n'est défini dans aucun des dépôts lus (Kongruenz, Sluis, Foyer). La lecture ci-dessous est celle de l'architecte, **à confirmer par le PO**.

## Décision proposée

**Lecture du motif fractal** `[à confirmer par le PO]` : une même forme se répète à chaque échelle. À chaque niveau on trouve une **base** immuable, des **composants** qu'on ajoute, et une **instance** qui ne fait que choisir des valeurs. Monter d'échelle (poste → VPS → grappe → fédération) ou d'environnement (dev → staging → production) n'ajoute jamais une autre forme, seulement une instance de plus.

0. **L'unité de découpage est la zone de Sluis** (ADR-014 et ADR-043 de Sluis), pas la famille : **zone 1 production** (l'OS associé, sa base CNPG, le stockage applicatif Garage, plus tard le Keycloak des SaaS), **zone 2 confiance** (OpenBao, le Keycloak de plateforme qui émet les jetons de la tranche, la supervision), **zone 3 hors-ligne** (archive des preuves d'audit et sauvegardes, en ajout seul ; dans la tranche, un bucket Garage distinct qui la *représente*, `[à confirmer : verrouillage d'objets de Garage]`). Sur `poste-k3d`, les zones cohabitent comme le prévoit la dérogation d'ADR-043, avec un espace de noms (ou plusieurs, `z1-os`, `z1-donnees`, `z2-confiance`, `z3-archive`) par zone. Les flux entre zones passent par des noms DNS stables, futurs points d'entrée WireGuard.
1. **Plomberie K3s en Kustomize** (`deploiement/plomberie/`) : `base/` (zones en espaces de noms, refus par défaut, DNS ouvert, étiquettes et *taints* de zone), `composants/` (Kustomize *Components* : ouvertures nommées par flux, quotas, étiquettes et *taints* de nœud), `substrats/<substrat>/` et `environnements/<env>/`. Une instance = un substrat × un environnement.
2. **Applicatif en hiérarchie Helm** (`deploiement/applicatif/`) : niveau 0 le chart de bibliothèque `socle` (garde-fous non assouplissables) ; niveau 1 un chart par OS (`os-associe`, plus tard les autres OS) qui n'écrit rien sans le socle ; niveau 2 un chart parapluie par **pile** qui assemble les OS ; niveau 3 les valeurs par environnement. Les briques tierces (OpenBao, Keycloak, CNPG, Garage) entrent par leur chart ou manifeste officiel, épinglé.
3. **Substrats nommés** : `poste-k3d` (portable ou VPS en k3d), `vps-k3s` (un nœud), `grappe-k3s` (cluster autogéré, trois nœuds), `federation` (plusieurs grappes, une zone par grappe). **Environnements** : `dev`, `staging`, `production`.
4. **Une Kustomization Flux par zone et par environnement** (Sluis ADR-043 § 5.3) : éclater une zone vers une autre grappe, c'est pointer la grappe sur le même répertoire.
5. **Versions épinglées dans un seul fichier** (`deploiement/versions.env`), lu par tous les substrats (Sluis ADR-046 § 1).
6. **Ce que la tranche prouve** : seule l'instance `poste-k3d × dev` est **levée et testée** (DoD 3, 4, 7). Toutes les autres instances sont **rendues** (`kustomize build`, `helm template`) par un gate qui vérifie qu'elles se construisent et que les invariants tiennent partout : refus par défaut dans chaque espace de noms, socle non affaibli dans chaque environnement. K3s natif, grappe et fédération restent **non prouvés** : la lettre les met hors tranche.
7. **Mémoire** : décision du PO du 2026-12-12 (« débrouille-toi avec les 7 Go, pas de test de montée en charge ») : l'instance `poste-k3d × dev` tient sur le poste de 7 Go, briques en une réplique et limites serrées.

## Alternatives écartées

- **Une arborescence plate par famille** (ADR-014 tel qu'écrit) : un seul environnement et un seul substrat, l'éclatement se réécrit au lieu de s'instancier.
- **Tout en Helm, plomberie comprise** : la plomberie se lit mieux en manifestes et Sluis l'exprime en Kustomizations Flux par zone.
- **Lever toutes les instances** : coûteux et hors tranche (K3s natif exclu, poste de 7 Go).

## Conséquences

- Gate `rendu` : rend toutes les instances et vérifie les invariants ; il ne lève rien.
- Les stories 4.1 à 4.6 suivent cette arborescence ; l'architecture § 5 est amendée en ce sens.
- `staging` et `production` existent dès maintenant comme valeurs, sans aucun secret ni domaine réel.
- Réversible : déplacer des répertoires ne touche à aucune donnée.
