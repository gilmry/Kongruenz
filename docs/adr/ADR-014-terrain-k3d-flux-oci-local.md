# ADR-014 — Terrain : k3d, Kustomize par famille, socle Helm, Flux depuis un registre OCI local

## Statut

Accepté par le PO (Gilles) le 2026-12-11, sur proposition de l'architecte du 2026-12-10. Réponse du PO : Registre OCI local k3d (option recommandée).

## Date

2026-12-10.

## Contexte

La lettre demande un cluster k3d, un terrain Kustomize cloisonné, les briques, un OS déployé par un chart qui hérite d'un socle, Flux, et une reconstruction depuis Git. Pousser vers GitHub n'est pas autorisé aux agents ; la sobriété interdit un service non exigé.

## Décision proposée

1. k3d : un serveur, registre local, sans traefik ; contrôleur de politiques réseau de k3s.
2. Kustomize : un espace de noms par famille (confiance, données, OS, applicatifs), refus par défaut, une politique nommée par flux déclaré.
3. Helm : chart de bibliothèque `socle` versionné ; chart `os-associe` qui ne produit ses ressources que par les gabarits du socle ; test anti-affaiblissement sur le rendu.
4. **Flux lit un `OCIRepository` dans le registre local de k3d**, poussé depuis la copie Git par `flux push artifact` (révision = commit). La reconstruction part donc toujours d'un commit.
5. Secrets d'amorçage : SOPS avec une clé age **de test** ; ensuite OpenBao.

## Alternatives écartées

- **Flux sur `GitRepository` GitHub** : exige de pousser (non autorisé sans l'humain) et dépend du réseau.
- **Serveur Git dans le cluster** : un service que la lettre n'exige pas.
- **Calico ou Cilium** : un composant de plus ; à reprendre seulement si le contrôleur de k3s ne prouve pas DoD 3.

## Conséquences

Le cluster ne suit pas un dépôt distant de lui-même : c'est l'associé qui pousse l'artefact. Pour un environnement partagé, la source devra être reconsidérée (ADR-015). **Irréversible pour la tranche** : c'est la source de vérité du déploiement.

## Amendement (2026-12-14, story 4.6, ADR-020) — signé par le PO le 2026-12-16 (« tout validé »)

**Proposé** par l'agent superviseur de la tranche, à signer par le PO. Le point 4 dit : « La
reconstruction part donc toujours d'un commit. » Proposition : « La reconstruction part d'un commit
**et du kit de reprise** (identifiants du Garage de sauvegarde, parts d'OpenBao, clé age tenue par les
associés), avec le Garage de sauvegarde hors de la grappe (ADR-020). Le commit seul relève une grappe
vide ; il ne restaure rien. »
