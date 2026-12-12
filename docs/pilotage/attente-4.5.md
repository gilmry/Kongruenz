# Story 4.5 — points en attente du PO (2026-12-12)

Consignés par l'agent de la story 4.5 (`story/4.5-os-grappe`). Chaque point a deux options ; l'option
appliquée est la plus proche de la vision (« la tranche tourne sur ce poste, de bout en bout, et reste
levée »), sans trancher à la place du PO.

## E-1 — Le binaire de `main` ne branche que des ports absents : flux 1, 2, 3 et 5 non prouvables

- **Constat.** `apps/kongruenz-monolith/src/main.rs` (sur `main` et donc sur cette branche) branche
  `JetonsAbsents`, `SignataireAbsent`, `HabilitationsAbsentes` et `NonPret`
  (`modules/associe/associe-http/src/absents.rs`) : tout jeton est refusé, le journal d'audit est en
  mémoire, `/pret` répond 503. Les adaptateurs réels (`kongruenz-postgres`, `kongruenz-openbao`,
  `kongruenz-keycloak`, stories 1.7 à 1.9) vivent sur `story/1-noyau`, non fusionnée ; le binaire
  n'y est pas non plus câblé, et aucun adaptateur réel d'habilitations n'existe encore.
- **Conséquence dans la grappe.** L'OS tourne, répond `/sante` 200 et refuse toute commande (401),
  mais il ne lit ni sa base (`os-pg`), ni OpenBao, ni les clés de Keycloak : le secret
  `os-associe-base` lui est livré, il ne le lit pas. Le refus du flux 4 vient de l'absence de
  vérificateur, pas d'un jeton jugé : un jeton de personne **valide** est refusé lui aussi. Les flux
  1, 2 (`@happy`), 3 (`@security`) et 5 (`@edge`) ne sont pas prouvés dans la grappe ; A-9 (refus
  d'écrire pendant qu'OpenBao est scellé) n'est pas atteignable : tout est déjà refusé, un test le
  dirait vert pour une mauvaise raison.
- **Option 1 (appliquée).** Livrer maintenant le chemin complet (image, plancher, Flux, exposition,
  smoke, mesures) avec le binaire de `main`, dire tel quel ce qui n'est pas prouvé, et rejouer les
  flux 1 à 5 et A-9 dans le gate `terrain` dès que le noyau est sur `main` et le binaire câblé (le
  gate exige aujourd'hui `/pret` 503 : il rougira au câblage et forcera ce rejeu).
- **Option 2.** Amener `story/1-noyau` dans cette branche (fusion), câbler le binaire sur les trois
  adaptateurs, puis prouver les cinq flux. Hors du mandat de cette story (« ne fusionne rien ») et en
  concurrence avec le sous-agent du noyau ; demande l'acceptation du PO sur `story/1-noyau` (A2).

## E-2 — Exposition au poste d'un OS qui n'est jamais « prêt »

- **Constat.** La sonde de disponibilité du socle lit `/pret`, qui répond 503 (E-1) : le pod n'est
  jamais prêt, aucun Service ordinaire ne l'atteint, et le smoke (santé, refus 401) serait un silence.
- **Option 1 (appliquée).** Le Service d'exposition au poste `os-poste` (NodePort 30081, flux déclaré
  `associe-vers-os`) porte `publishNotReadyAddresses: true` : l'associé reçoit un refus explicite
  (401, 503) plutôt qu'un silence. Le Service interne du socle, lui, attend toujours `/pret`, et la
  HelmRelease n'attend pas la disponibilité (comme OpenBao, scellé au démarrage). À revoir quand
  `/pret` répondra 200 : on pourra retirer l'option.
- **Option 2.** Garder la règle « pas prêt, pas de trafic » partout : l'OS livré ne répond pas au
  poste tant qu'E-1 n'est pas levé ; le smoke se limite à un `port-forward` vers le pod.

## E-3 — Sous-réseau fixé du terrain : pris sur le poste, et partagé par deux grappes

- **Constat (2026-12-12).** La plomberie déclare l'API de la grappe (`172.28.0.4/32`) et l'origine
  « poste » (`172.28.0.1/32`) dans le sous-réseau Docker fixé de poste-k3d (`plomberie/flux.yaml`,
  `poste-k3d/k3d.yaml`). Ce jour-là, un autre projet du poste (réseau `cockpit-foyer_commande`, levé
  hors de cette story) tenait `172.28.0.0/16` : le gate `terrain` ne pouvait plus se lever du tout
  (« Pool overlaps »). Et une grappe livrée qui garderait ce réseau interdirait le gate.
- **Option 1 (appliquée).** Le préfixe /16 devient un paramètre d'instance
  (`harness/terrain-lever.sh`, `instance_deploiement`) : `172.28` s'il est libre, sinon le premier
  libre d'une courte liste ; l'instance est rendue sur une copie de `deploiement/` où seul ce préfixe
  change (mêmes adresses dans le réseau : passerelle `.1`, serveur `.4`), et le gate vérifie toujours
  l'adresse de l'API et celle du poste contre la copie. Le dépôt et le gate `rendu` gardent la
  déclaration de référence. La livraison garde son préfixe dans son état local. Grappe livrée et
  gate peuvent coexister ; seule la mémoire (2,5 Go disponibles exigés) les sépare.
  Constaté au passage : k3d ne garantit pas l'ordre des adresses (serveur en `.3` une fois, `.4`
  l'autre, sur un réseau neuf). Sur une copie rendue, l'adresse observée du serveur, prise dans le
  sous-réseau de l'instance, est posée dans la copie avant toute politique ; sur `172.28` (dépôt), le
  contrôle strict reste.
- **Option 2.** Garder un sous-réseau unique et exiger qu'il soit réservé au terrain sur le poste
  (le projet qui le tient le libère) ; un seul terrain à la fois.

## E-4 — Empreinte de l'image de l'OS posée au déploiement, pas commitée

- **Constat.** Une construction Rust n'est pas reproductible au bit près sans effort dédié (chemins,
  horodatages des couches) : une empreinte commitée dans le chart ne désignerait jamais l'image
  reconstruite.
- **Option 1 (appliquée).** L'image est construite depuis les fichiers suivis du commit
  (`harness/image-os.sh`), poussée, et son empreinte écrite dans l'artefact poussé
  (`applicatif/os/poste-k3d-dev/image.yaml`) ; le dépôt porte une valeur volontairement invalide
  (aucun repli sur une étiquette). Le gate vérifie que le pod tourne l'empreinte poussée ; le gate
  `rendu` refuse une image sans empreinte. Le plancher construit et analyse la même image.
- **Option 2.** Construction reproductible (`SOURCE_DATE_EPOCH`, réécriture des horodatages par
  BuildKit, chemins fixés) et empreinte commitée dans `versions.env` comme les images tierces.

## E-5 — Mise à jour progressive d'un OS jamais prêt : l'ancien pod n'est jamais retiré

Constaté au rejeu de la livraison (2026-12-12) : le contenu de l'image ne change pas (une seule
image sur le nœud, `8eaeaaf5…`), mais chaque construction et poussée produit une autre empreinte de
**manifeste** ; Flux pose donc un nouveau ReplicaSet, et aucun pod de l'OS n'est jamais prêt (E-1). Avec une réplique, `maxUnavailable` arrondi à 0 : le Deployment
garde l'ancien pod, et le Service (`publishNotReadyAddresses`, E-2) sert les deux versions.

- **Option 1 (appliquée).** Le harnais attend un pod démarré à l'empreinte poussée, puis retire les
  ReplicaSets d'une autre empreinte (`os_attendre`, `harness/terrain-lever.sh`) ; le chart ne change
  pas, la règle disparaît d'elle-même quand l'OS sera prêt. Conséquence : chaque rejeu de
  `livrer-local.sh` fait rouler le pod de l'OS et vide son journal d'audit en mémoire ; le résultat
  converge, mais le rejeu n'est pas neutre. Une empreinte stable (construction reproductible, ou
  réutilisation de l'empreinte déjà poussée quand le contenu est le même) l'éviterait.
- **Option 2.** Stratégie `Recreate` dans le chart `pile-tranche` (une réplique, un journal d'audit à
  écrivain unique) : changement du chart et de son contrat, à décider par le PO.

## E-6 — Gitleaks ne lit plus l'état local du terrain et de la livraison

Le gate `plancher` (Gitleaks sur l'arbre de travail) a relevé la clé age de TEST de
`deploiement/poste-k3d/local/` ; ce dossier est ignoré par git (`git check-ignore -v` : règle
`.gitignore:46`), jamais versionné, et tient les clés de test et les parts chiffrées d'OpenBao.

- **Option 1 (appliquée).** Chemin ajouté à l'allowlist de `harness/gitleaks.toml`, comme `target/`
  et les rapports ; le passage sur l'historique git le garde. Restriction d'un gate de sécurité :
  à relire par le PO.
- **Option 2.** L'état local quitte l'arbre du dépôt (par exemple `~/.local/state/kongruenz/`) ;
  Gitleaks reste entier, au prix d'un chemin hors dépôt dans le harnais.

## Non prouvé, dit tel quel

- Flux 1, 2, 3, 5 dans la grappe ; A-9 ; écriture du dernier hachage d'audit dans `preuves` (le noyau
  ne sait pas encore y écrire, story 4.4) : tous attendent E-1.
- `musl-dev` et `gcc` de l'étape de construction sont épinglés par version du dépôt d'Alpine 3.25 :
  le dépôt ne garde que la dernière révision ; à sa prochaine mise à jour, la construction échouera
  jusqu'à ce que la version soit relevée (échec visible, jamais un paquet non choisi).
- Aucun mutant déclaré ne couvre la logique ajoutée à `os_attendre` (comparaison d'image sur le
  nœud, retrait des anciens ReplicaSets, E-5) ni la garde mémoire de `livrer-local.sh` ; elles ne
  sont prouvées que par leurs passages verts (gate `terrain`, deux livraisons).
- Le contrôle d'image compare l'empreinte posée par Flux à l'empreinte poussée, puis l'identité de
  l'image sur le nœud ; il ne compare plus `imageID` directement (une image poussée deux fois a
  deux empreintes de manifeste, E-5).
