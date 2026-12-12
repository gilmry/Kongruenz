# Feuille de route : de la tranche au déploiement OVH

Décision du PO, 2026-12-12 : « Oui, on va faire cette feuille de route là ». Chaque étape s'ouvre sur
un **événement**, jamais sur une date (RFC exosquelette, « Horizons »). Toutes les étapes passent par
le même circuit : une demande, un consentement nommé, une exécution, et la chaîne d'audit comme preuve
(ADR-019 de Kongruenz et ADR-047 de Sluis, proposés, à signer).

| Ordre | Étape | Ouverte par | Contenu | Preuve attendue |
|---|---|---|---|---|
| 1 | Tranche, stories 4.5 à 4.7 et T.2 | en cours | OS dans la grappe, reconstruire et restaurer (DoD 7), journaux réels (DoD 8), points marqués non vérifiés (DoD 9) | gates de la tranche, DoD 1 à 9 |
| 2 | Sluis Lite, stories L.1 à L.5 | signature d'ADR-019 et de Sluis ADR-047 par le PO | types `deploiement.demande.*` et contrat ; domaine et cas d'usage ; adaptateur et règle V5 ; exécutant abonné (côté Sluis) ; bout en bout sur poste-k3d | une application déployée après un consentement nommé, chaîne vérifiée par rejeu |
| 3 | M.2 · marche 2, k3d sur un VPS OVH (**répétition, données fictives**) | clôture de la story 4.6, décision du PO (2026-12-12) | même paquet hors du poste ; couche cluster par OpenTofu et Ansible ; reconstruction depuis Git et restauration | gates `rendu` et `terrain` sur le VPS ; DoD 3 rejoué ; restauration prouvée |
| 4 | M.3 · marche 3, K3s natif, un nœud | premier revenu ou premiers comptes réels (RFC) | K3s à la version épinglée, plus sobre, visé pour la production ; clés de production (détenteurs : PO) | idem M.2, plus le premier déploiement protégé |
| 5 | M.4 · marches 4 et 5, grappe K3s | croissance (RFC) | superviseur et workers, puis haute disponibilité ; WireGuard entre nœuds | idem, plus la perte d'un nœud tolérée |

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
