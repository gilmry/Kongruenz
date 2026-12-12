---
type: proposition
destinataire: PO (humain), dépôt Foyer, `pilote/ui/cockpit/`
statut: acceptée par le PO le 2026-12-12 ; forme « registre de faits en fichier » tranchée le même jour (A9) ; côté cockpit à appliquer dans Foyer par l'humain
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

## 2. Le changement proposé côté cockpit (forme tranchée par le PO le 2026-12-12 : registre de faits en fichier)

Le cockpit lit déjà des registres de fichiers, montés en lecture seule. Kongruenz lui en fournit un
de plus : **le registre de faits**.

1. **Côté Kongruenz** (dans la tranche, story 3.1) : une commande `harness/registre-faits.sh` lit
   `GET /v1/faits` avec un jeton de lecture et écrit le fichier `registre-faits.json` dans un
   répertoire donné, par écriture atomique (fichier temporaire puis renommage). Son contenu est
   **exactement un `PageFaits`** du contrat (`docs/contrat/schemas/PageFaits.1.json`) : aucune forme
   nouvelle, aucun texte libre, aucun nom, aucun identifiant de jeton. Elle se relance à la demande
   ou à intervalle ; un échec laisse l'ancien fichier intact.
2. **Côté cockpit** (dans Foyer, par l'humain) : dans `produits.json`, une clé facultative par
   produit : `"registre_faits": "<chemin du fichier, monté en lecture seule>"`. Le collecteur
   (`app/portefeuille.py`) le lit comme il lit l'en-tête machine, le valide contre le schéma
   `PageFaits`, et ne garde que `chaine.resultat`, `chaine.derniere_verification` et la séquence du
   dernier fait. Un fichier hors forme est ignoré.
3. **Alerte** quand `resultat` vaut `rompue`, quand la dernière vérification date de plus de
   `COCKPIT_SEUIL_VERIFICATION_HEURES` (24 par défaut, `[hypothèse à valider]`), ou quand un fait est
   à l'état `conflit_en_attente_de_decision` : c'est ainsi que l'escalade **apparaît dans le
   cockpit** (lettre, phase B) ; la décision reste une commande d'un humain nommé, jamais un geste
   du cockpit.
4. Un clic sur la cellule montre les faits du fichier (type, date, flux, version, état), sans
   autre champ.

Ce que la proposition **ne demande pas** :

- aucun droit d'écriture ni aucun jeton côté cockpit : il ne lit qu'un fichier ; le jeton de lecture
  reste du côté de Kongruenz, chez la commande qui écrit le registre ;
- aucun accès réseau du cockpit vers Kongruenz, aucun accès au bus, à la base ou à OpenBao ;
- aucun passage obligé : couper le cockpit, ou ne plus écrire le fichier, ne change rien aux
  échanges de Kongruenz (FR-020) ;
- aucune lecture de texte libre : le fichier n'a que des valeurs de forme fermée.

## 3. Secret du jeton de lecture

Le jeton de lecture n'est porté que par la commande qui écrit le registre, côté Kongruenz : il vient
d'OpenBao ou d'un fichier SOPS, jamais d'un registre ni de `produits.json`. Le cockpit n'en a aucun.
Sur un poste, en développement, une valeur fictive suffit.

## 4. Comment le vérifier (côté Foyer, si le PO l'applique)

Dans le gate `tests/e2e-cockpit.sh` du cockpit, trois registres de faits jetables : « intacte »,
« rompue », puis un fichier hors forme : colonne verte, alerte, valeur ignorée ; un quatrième avec un
conflit en attente : alerte d'escalade.

## 5. Côté Kongruenz, ce qui reste vrai sans ce changement

- la vue existe et sert son contrat (stories 3.1 et 2.3) ;
- `@edge` cockpit absent : la boucle commande → fait → audit → vue tourne et se vérifie par
  `GET /v1/faits` et le rejeu, sans cockpit (doc vivante, story 4.5).
