---
type: proposition
destinataire: PO (humain), dépôt Foyer, `pilote/ui/cockpit/`
statut: acceptée par le PO le 2026-12-12 ; à appliquer dans Foyer par l'humain
story: 3.2 (R1 du Brief, FR-020)
date: 2026-12-12
---

# Proposition : le cockpit Foyer lit la vue de Kongruenz

*Le cockpit est un produit Foyer : aucun agent de la tranche n'écrit dans Foyer. Ce document
décrit un changement que le PO peut porter lui-même dans Foyer, ou écarter. Rien n'en dépend
côté Kongruenz : la tranche marche sans lui.*

## 1. Ce que Kongruenz expose déjà (contrat, `docs/contrat/openapi.yaml`)

| Route | Ce qu'elle rend | Forme |
|---|---|---|
| `GET /v1/faits?apres=<séquence>&limite=<1..200>` | une page de faits (`PageFaits`) et l'état de la chaîne | fermée : chaque champ est un entier, une date, un UUID ou une énumération |
| `GET /v1/audit/{flux_type}/{flux_id}/verification` | le rejeu de la chaîne d'un flux (`Verification`) | fermée : `intacte` ou `rompue`, nombre d'entrées, raison de rupture énumérée |
| `GET /sante`, `GET /pret` | vivacité et disponibilité | code HTTP seul |

Un `Fait` ne porte ni nom de personne, ni identifiant de jeton, ni charge brute (FR-020). Les deux
routes `/v1/…` demandent un jeton valide (401 sinon) ; elles n'acceptent aucune méthode d'écriture.

## 2. Le changement proposé côté cockpit

Une **colonne « Chaîne »** au portefeuille, pour un produit qui déclare une URL de vue :

1. Dans `produits.json`, une clé facultative par produit : `"vue": "<URL de base de Kongruenz>"`.
   Sans elle, rien ne change (un produit sans vue n'a pas de colonne remplie).
2. Le collecteur (`app/portefeuille.py`) relève `GET <vue>/v1/faits?limite=1` comme il relève
   déjà les sondes, et ne garde que trois valeurs : `chaine.resultat`, `chaine.derniere_verification`
   et la séquence du dernier fait. Il valide la réponse contre le schéma fermé (`PageFaits`) ;
   une réponse hors forme est ignorée, comme une valeur hors forme de l'en-tête machine.
3. **Alerte** quand `resultat` vaut `rompue`, ou quand la dernière vérification date de plus de
   `COCKPIT_SEUIL_VERIFICATION_HEURES` (24 par défaut, `[hypothèse à valider]`).
4. Un clic sur la cellule montre la dernière page de faits (type, date, flux, version, état),
   sans autre champ.

Ce que la proposition **ne demande pas** :

- aucun droit d'écriture : le cockpit n'appelle ni `POST /v1/commandes` ni `POST /v1/revocations` ;
  son jeton ne porte que la lecture `[à confirmer : nom de la portée de lecture dans Keycloak,
  fixé à la story 1.8]` ;
- aucun accès au bus de commandes, à la base ou à OpenBao ;
- aucun passage obligé : couper le cockpit ne change rien aux échanges de Kongruenz (FR-020) ;
- aucune lecture de texte libre : le cockpit ne lit jamais de charge, donc rien qu'il afficherait
  ne peut porter une instruction.

## 3. Secret du jeton de lecture

Le jeton du cockpit est un secret : il vient d'OpenBao ou d'un fichier SOPS de l'instance du
cockpit, jamais de `produits.json` ni d'un registre. Sur un poste, en développement, une valeur
fictive suffit, puisque la vue de la tranche ne sert que des données fictives.

## 4. Comment le vérifier (côté Foyer, si le PO l'applique)

Dans le gate `tests/e2e-cockpit.sh` du cockpit, un faux Kongruenz qui sert un `PageFaits`
« intacte », puis « rompue », puis une réponse hors forme : colonne verte, alerte, valeur ignorée.

## 5. Côté Kongruenz, ce qui reste vrai sans ce changement

- la vue existe et sert son contrat (stories 3.1 et 2.3) ;
- `@edge` cockpit absent : la boucle commande → fait → audit → vue tourne et se vérifie par
  `GET /v1/faits` et le rejeu, sans cockpit (doc vivante, story 4.5).
