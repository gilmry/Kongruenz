# ADR-021 — Paliers de substrat : du poste au Kubernetes managé, RGPD avant l'éclatement des zones

## Statut

**Accepté par le PO le 2026-12-14** (« tout est accepté »), proposé le même jour. Pendant de Sluis ADR-049 (PR gilmry/sluis#117) :
une révision de l'un se propose dans l'autre, comme ADR-019 et Sluis ADR-047.

> Décision du PO, 2026-12-14 : « aligner Kongruenz, Sluis Lite et Sluis sur la nouvelle roadmap
> avec palier K3 fractal (dev, staging, prod), machine dev, VPS k3d et VPS k3s, K8s managé toutes
> zones confondues, puis éclatement des zones, avec un palier RGPD, puis Keycloak et puis OpenBao » ;
> l'ordre proposé (RGPD avant l'éclatement, Keycloak et OpenBao de Kongruenz gardés comme briques
> de l'application) est validé le même jour : « tout validé ».

**Précise** ADR-018 (terrain fractal) : un substrat de plus, `k8s-manage`, et l'ordre des substrats.
**Amende** la feuille de route du 2026-12-12 (`docs/pilotage/feuille-de-route.md`) : M.3 et M.4
changent de contenu. **Ne change pas** ADR-019 (Sluis Lite) ni ADR-020 (sauvegardes hors de la
grappe).

## Contexte

- La feuille de route du 2026-12-12 menait la production vers K3s natif (M.3), puis une grappe K3s
  autogérée (M.4). Le PO retient un **Kubernetes managé** pour la production : le plan de contrôle,
  etcd et l'OS des nœuds sont tenus par l'hébergeur ; il ne reste que Helm et Kustomize pour
  l'applicatif et la plomberie.
- Les premières données réelles d'un client arrivent avec le RGPD (articles 28, 30, 32, 33), avant
  tout besoin d'éclater les zones.
- Keycloak (jetons nommés) et OpenBao (transit, faits signés) sont **le cœur** de Kongruenz : sans
  eux, pas de consentement nommé ni de chaîne d'audit. Ils ne peuvent pas attendre un palier.

## Décision

1. **Le motif fractal ne change pas** : dev, staging et production sont trois instances des mêmes
   charts et des mêmes surcouches, à chaque substrat (ADR-018 § 1 à 3).
2. **Ordre des substrats**, chacun ouvert par un événement (Sluis ADR-049, point 2) :

   | Palier | Substrat d'ADR-018 | Ouvert par | Données |
   |---|---|---|---|
   | 0 | `poste-k3d` | en cours | fictives |
   | 1 | `vps-k3d` (M.2) | L.5 vert | fictives |
   | 2 | `vps-k3s` | un client qui veut son propre serveur ; rendu au gate `rendu`, levé seulement à la demande | selon le client |
   | 3 | **`k8s-manage`** (nouveau), zones regroupées en espaces de noms étiquetés | premier contrat | fictives jusqu'à 3R |
   | 3R | palier RGPD, sur `k8s-manage` | première donnée réelle | réelles |
   | 4 | `zones-eclatees` | second client ou exigence d'isolement | réelles |
   | 5 | Keycloak de plateforme partagé | comptes réels partagés entre applications | réelles |
   | 6 | OpenBao de plateforme partagé | chiffrement par personne retenu | réelles |
   | 7 | haute disponibilité, puis `federation` | contrat qui la paie, puis plusieurs coopératives | réelles |

   `grappe-k3s` reste rendu ; il n'est levé que si un client exige un cluster autogéré.
3. **Keycloak et OpenBao sont des briques de l'application Kongruenz**, à tous les paliers, dans
   ses espaces de noms (`confiance`, zone 2). Les paliers 5 et 6 ne parlent que de leur **mise en
   commun** avec d'autres SaaS ; aucun autre SaaS ne s'appuie sur ceux de Kongruenz avant.
4. **Substrat `k8s-manage`** : surcouche Kustomize sous `deploiement/plomberie/substrats/k8s-manage/`
   (contrôleur d'entrée, classe de stockage, Load Balancer, restriction de l'API par adresse). Les
   charts Helm ne changent pas. **Écart de distribution nommé** : `poste-k3d` fait tourner K3s,
   `k8s-manage` non ; l'instance `staging` tourne sur le cluster managé et rien ne part en
   `production` sans y avoir convergé. La version de Kubernetes s'aligne dans `versions.env`.
5. **Axe sécurité recalé** : S.1 et S.5 changent de sens sur `k8s-manage` (plus d'hôte à durcir ;
   chiffrement d'etcd et accès de l'hébergeur à demander par écrit) ; S.7 à S.9 deviennent la
   preuve du palier 3R.

## Alternatives écartées

- **Garder M.3 en K3s natif** : tout le plan de contrôle à la charge du PO seul. Reste disponible
  en `vps-k3s` (palier 2).
- **Repousser Keycloak et OpenBao de Kongruenz** : sans eux, Kongruenz n'a ni consentement nommé
  ni chaîne signée.
- **Éclater les zones avant le palier RGPD** : des machines sans déclencheur, et des garanties
  légales retardées.

## Conséquences

- Feuille de route réécrite en ce sens (même commit).
- Stories à ouvrir, après L.5 : surcouche `k8s-manage` rendue au gate `rendu` (invariants vérifiés,
  rien levé) ; exécutant `k8s-manage` côté Sluis ; checklist 3R.
- Rien de levé ne change : la grappe `kongruenz-livre` reste `poste-k3d × dev`.
