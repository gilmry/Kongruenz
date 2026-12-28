# ADR-018 — Terrain fractal : l'applicatif en hiérarchie Helm, la plomberie en Kustomize, de dev à la production, du poste à la fédération

## Statut

**Accepté** par le PO (Gilles) le 2026-12-12, dans sa version amendée (« familles étiquetées par zone validé, ADR-018 signé »).

**Proposé** par l'architecte le 2026-12-12, **amendé** le même jour après la revue de conformité à la lettre et à la RFC, sur la **directive du PO** du même jour (citée ci-dessous). À signer par le PO : un agent n'adopte pas un ADR. Il **précise** ADR-014 (l'arborescence change, ses décisions 1, 4 et 5 restent) ; il ne l'abroge pas.

> Directive du PO, 2026-12-12 : « l'idée est qu'on fasse tout l'applicatif avec des hiérarchies de helm et la plomberie k3 avec Kustomize en partant d'une pile de dev puis staging puis production sur tous les types d'architecture laptop/VPS K3D, VPS K3S / cluster autogéré K3S / clusters fédérés… il faut reprendre le motif fractal », et « il faut reprendre Sluis ».

## Contexte

- Sluis (lu en lecture seule à `f72635a`, 2026-11-29) fixe la cible : K3s et Flux (ADR-029), trois zones (ADR-014 de Sluis) qui cohabitent au démarrage puis s'éclatent (ADR-043), **un espace de noms, un répertoire Git et une Kustomization Flux par zone**, NetworkPolicy fermées par défaut (ADR-043 § 5), une seule pile sur deux substrats, k3d sur le poste et K3s en production, versions épinglées dans **un seul fichier** (ADR-046).
- Ce que Sluis **ne dit pas** : « Kustomize pour l'infrastructure, Helm pour l'applicatif » n'est écrit dans aucun ADR de Sluis (Helm n'y apparaît que pour le chart officiel de Keycloak, ADR-041). Le point du registre « déjà tracé dans Sluis » est donc **non trouvé** ; c'est la directive du PO ci-dessus qui en tient lieu.
- **Correction du 2026-12-12 (revue de conformité)** : la version précédente disait le « motif fractal » défini nulle part. C'est faux : la **RFC de l'exosquelette** (2026-12-10, phases E et F) le définit : « Le développement est la graine du motif fractal : les autres échelles ajoutent des surcouches Kustomize, avec les mêmes briques à chaque niveau. » Elle ajoute : « Les charts Helm et les surcouches Kustomize sont les mêmes ; seule la couche cluster change, par Ansible ou OpenTofu », et « une branche staging […] porte les mêmes règles et le même paquet que la production, seuls les paramètres changeant ». La lecture « base, composants, instance » ci-dessous en est une mise en forme, **à confirmer par le PO**.
- La RFC compte **sept étapes** d'échelle : (1) poste, k3d, un cluster par associé ; (2) k3d sur un VPS ; (3) K3s natif, un nœud ; (4) un superviseur et des workers ; (5) plusieurs superviseurs en haute disponibilité ; (6) zones éclatées ; (7) un cluster par coopérative, fédérés.

## Décision proposée

**Lecture du motif fractal** `[à confirmer par le PO]` : une même forme se répète à chaque échelle. À chaque niveau on trouve une **base** immuable, des **composants** qu'on ajoute, et une **instance** qui ne fait que choisir des valeurs. Monter d'échelle (poste → VPS → grappe → fédération) ou d'environnement (dev → staging → production) n'ajoute jamais une autre forme, seulement une instance de plus.

0. **Familles en espaces de noms, étiquetées par zone** (amendé le 2026-12-12, validé par le PO le 2026-12-12, A8) : la lettre (phase D) et la RFC (« Cloisonnement ») demandent **un espace de noms par famille** (confiance, données, OS, applicatifs), « étape avant l'éclatement des zones de Sluis ». Chaque espace de noms porte l'étiquette de sa **zone Sluis** (ADR-014 et ADR-043 de Sluis) : `confiance` → zone 2 ; `donnees`, `os`, `applicatifs` → zone 1 ; la zone 3 hors-ligne est représentée dans la tranche par le bucket Garage des preuves, en ajout seul, qui reçoit aussi la copie du dernier hachage de la chaîne (RFC : « copié hors de portée des zones 1 et 2 ») `[à confirmer : verrouillage d'objets de Garage]`. La zone est l'unité des Kustomizations Flux et de l'éclatement futur (étape 6) ; la version précédente, qui découpait par zone dès la tranche, s'écartait de la lettre.
1. **Plomberie K3s en Kustomize** (`deploiement/plomberie/`) : `base/` (zones en espaces de noms, refus par défaut, DNS ouvert, étiquettes et *taints* de zone), `composants/` (Kustomize *Components* : ouvertures nommées par flux, quotas, étiquettes et *taints* de nœud), `substrats/<substrat>/` et `environnements/<env>/`. Une instance = un substrat × un environnement.
2. **Applicatif en hiérarchie Helm** (`deploiement/applicatif/`) : niveau 0 le chart de bibliothèque `socle` (garde-fous non assouplissables) ; niveau 1 un chart par OS (`os-associe`, plus tard les autres OS) qui n'écrit rien sans le socle ; niveau 2 un chart parapluie par **pile** qui assemble les OS ; niveau 3 les valeurs par environnement. Les briques tierces (OpenBao, Keycloak, CNPG, Garage) entrent par leur chart ou manifeste officiel, épinglé.
3. **Substrats nommés, alignés sur les sept étapes de la RFC** : `poste-k3d` (étape 1), `vps-k3d` (étape 2), `vps-k3s` (étape 3), `grappe-k3s` (étapes 4 et 5 : superviseur et workers, puis superviseurs en haute disponibilité, par valeurs), `zones-eclatees` (étape 6), `federation` (étape 7). La couche cluster (machines, réseau, configuration) relève d'OpenTofu et d'Ansible (RFC), hors tranche. **Environnements** : `dev`, `staging`, `production` ; staging porte les mêmes règles et le même paquet que la production. Ce que la branche dev peut assouplir reste à trancher (A10) ; le socle, jamais.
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

## Amendement au § 0 (2026-12-14, story 4.6, ADR-020) — signé par le PO le 2026-12-16 (« tout validé »)

**Proposé** par l'agent superviseur de la tranche, à signer par le PO. Le § 0 place `archives-base`
et `sauvegardes-confiance` dans le Garage de la grappe (zone 1). Proposition : ces deux buckets vivent
dans le **Garage de sauvegarde hors de la grappe** (ADR-020) ; la grappe n'y accède que par une
ouverture déclarée, `os-pg` → cible `sauvegardes`, TCP 3900 (plomberie/flux.yaml). `fichiers` et
`preuves` restent dans la grappe ; la sortie de `preuves` (zone 3) reste ouverte (ADR-020, point 1).

## Précision au § 3 (2026-12-14, ADR-021) — acceptée par le PO le 2026-12-14

Un substrat de plus, **`k8s-manage`** (Kubernetes managé, zones regroupées), placé entre `vps-k3s`
et `zones-eclatees`. `vps-k3s` et `grappe-k3s` restent rendus, levés seulement à la demande d'un
client. Ordre et déclencheurs : ADR-021.
