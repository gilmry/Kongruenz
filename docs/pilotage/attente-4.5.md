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

## Story 4.5b — l'OS branché sur ses adaptateurs réels (2026-12-12)

E-1 est traité par la branche `story/4.5b-flux-grappe` : le binaire lit sa configuration dans
l'environnement (`apps/kongruenz-monolith/src/config.rs`) et se branche sur os-pg, OpenBao transit et
Keycloak (`branchement.rs`) ; sans configuration, il garde les ports absents ; une configuration
partielle l'arrête en ne citant que des noms. Les points ci-dessous sont nés de ce branchement.

## E-7 — Le schéma proposé (A-9) appliqué à la base de l'OS de dev

Le schéma d'audit (`crates/kongruenz-postgres/migrations/`, 0001 et la nouvelle 0002 : séquence
globale pour relire la vue dans l'ordre) est **proposé** (attente-noyau A-9) ; jusqu'ici il n'était
joué que sur des bases éphémères (gate `services`). L'OS en a besoin pour écrire.

- **Option 1 (appliquée).** Le harnais (`os_base_migrer`, `harness/terrain-lever.sh`) joue chaque
  migration une fois sur os-pg, en propriétaire (`kongruenz`), après que CNPG a créé le rôle géré
  `kongruenz_app` (SELECT et INSERT seulement), dont seule l'adresse est livrée à l'OS. Grappe de
  dev, données fictives : réversible (migrations descendantes, ou `--detruire`). Le secret
  `os-associe-base` (adresse du propriétaire) n'est plus tiré.
- **Option 2.** Attendre l'acceptation de A-9 par le PO et garder l'OS sans base. Rien des flux 1, 2,
  3, 5 ne se prouve dans la grappe.
- Limite `[à confirmer : lecture de la vue sous écritures concurrentes]` portée par 0002 : une
  séquence d'identité tirée à l'insertion peut devenir visible hors d'ordre ; la vue d'un seul pod
  ne le voit pas, une relecture concurrente le pourrait.

## E-8 — Gate `verify`, règle V5 élargie

V5 bornait le binaire au noyau, aux bus, au contrat et aux trois crates de l'associé. Le branchement
lie aussi `associe-postgres` (nouveau : le journal d'audit de l'associé sur PostgreSQL),
`kongruenz-postgres`, `kongruenz-openbao`, `kongruenz-keycloak` et `kongruenz-memoire`
(habilitations et révocations en mémoire, ADR-012).

- **Option 1 (appliquée).** Liste blanche élargie à ces cinq crates ; tout autre module reste refusé
  (le cas rouge de l'autotest, un module intrus, est gardé). Gate assoupli : à relire par le PO.
- **Option 2.** Un crate d'assemblage unique (`kongruenz-adaptateurs`) que seul le binaire lie, V5
  ne l'admettant que lui. Plus étroit, au prix d'un crate de plus.

## E-9 — Royaume de la tranche : `kongruenz-tranche` remplace `kongruenz-essai`

L'OS exige d'un jeton l'audience `kongruenz`, `kz_nature`, `kz_role`, `acr` et les cinq portées du
rôle d'associé. Le royaume `kongruenz-essai` n'avait ni ces portées ni ces claims ; l'opérateur
Keycloak l'a importé une fois (`--override=false`) : changer sa ressource ne change rien dans une
grappe déjà livrée.

- **Option 1 (appliquée).** Même fichier, ressource renommée `royaume-tranche`, royaume
  `kongruenz-tranche` : il s'importe partout par le chemin normal (Flux). L'ancien royaume reste
  dans la base de Keycloak de la grappe livrée, inutilisé.
- **Option 2.** Converger le royaume par l'API d'administration de Keycloak (harnais) : un seul
  nom, mais une configuration hors de Git.

## E-10 — Jeton d'OpenBao de l'OS : 768 heures, renouvelé par la livraison

L'OS signe par transit avec un jeton de politique `os-signature` (signer avec `signature-audit`,
lire sa description), créé par le harnais sous un identifiant tiré dans le secret SOPS
`os-associe-openbao` (la valeur passe par l'entrée standard, jamais en argument ni à l'écran).

- **Option 1 (appliquée).** Jeton orphelin de 768 h, recréé par la livraison suivante quand il est
  échu ; entre-temps l'OS signe. Échu sans relivraison : `/pret` 503, toute commande refusée 503
  (A-9), rien d'écrit.
- **Option 2.** Authentification Kubernetes d'OpenBao (jeton de compte de service projeté) : pas de
  jeton à longue durée, au prix de lever `automountServiceAccountToken: false` pour l'OS (règle du
  socle) ou d'un volume projeté dédié.

## E-11 — Révocations en mémoire du pod : perdues à son redémarrage

Le registre des révocations (A-14, option A) vit dans le processus. Un redémarrage du pod (E-5 :
chaque relivraison) le vide : un jeton révoqué avant le redémarrage est de nouveau accepté jusqu'à
son `exp` (au plus 300 s ; rétention `[à confirmer : durée de vie des jetons du royaume]`).

- **Option 1 (appliquée).** Gardé tel quel pour la tranche (un pod, jetons de 5 minutes) ; la preuve
  de révocation ne fait jamais rouler le pod entre la déconnexion et la commande refusée.
- **Option 2.** Révocations persistées (table dans os-pg, lue au démarrage) : un schéma de plus, à
  proposer au noyau comme A-9.

## E-12 — Pile repoussée sous la même version : Flux garde l'ancienne

Constat du 2026-12-13, relivraison de 4.5b dans `kongruenz-livre` : le pod de l'OS refusait de
démarrer (variables d'OpenBao et de Keycloak absentes) ; il tournait la pile de 4.5. La pile de la
tranche est toujours empaquetée en 0.1.0 ; source-controller (`HelmChart` `os-os`, dépôt OCI) compare
la version distante à la sienne (« artifact up-to-date with remote revision: '0.1.0' ») et ne retire
jamais un contenu nouveau sous une version connue. Le gate `terrain` ne le voit pas : il part d'une
grappe neuve.

- **Option 1 (appliquée).** La livraison retire le `HelmChart` `os-os` après la poussée et réconcilie
  la HelmRelease, qui le recrée et tire la pile ; puis elle force une fois la mise à jour
  (`flux reconcile helmrelease --force`) : helm-controller ne compare que la version de la pile et
  les valeurs, et ne relancerait pas une release de même version. Grappe de dev, réversible. Taginy et Carnet
  (`livrer-applications.sh`, D.1) repoussent aussi leur pile sous une version fixe : même défaut
  probable, non observé `[à confirmer : relivraison de Taginy ou de Carnet sur une grappe déjà
  livrée]`, non corrigé ici.
- **Option 2.** Une version de pile par commit (`0.1.0-<commit>`) et une HelmRelease en plage de
  versions : plus juste, mais touche le rendu et ses gardes-fous.
- Non couvert par un mutant : prouvé seulement par le passage vert de la relivraison.

## E-13 — CNPG retire à PUBLIC le droit de se connecter

Constat du 2026-12-13 : `/pret` restait 503 ; le rôle `kongruenz_app` était refusé par os-pg
(« User does not have CONNECT privilege »). L'ACL de la base créée par CNPG ne donne à PUBLIC que
le droit temporaire (`=T/kongruenz`), alors que le PostgreSQL éphémère du gate `services` garde le
droit de connexion par défaut : le gate ne pouvait pas le voir.

- **Option 1 (appliquée).** `os_base_migrer` accorde `CONNECT` sur la base au seul rôle applicatif,
  sous le propriétaire, à chaque passage (idempotent). Le droit reste hors des migrations : le nom
  de la base dépend de l'instance.
- **Option 2.** Le poser dans `postInitApplicationSQL` du Cluster CNPG : ne joue qu'à la création,
  donc pas sur une grappe déjà livrée.
- Écart de banc à corriger : le gate `services` devrait retirer `CONNECT` à PUBLIC comme CNPG, pour
  que ce défaut y soit rouge. Non fait ici.

## E-14 — Domaine de recherche du poste sans réponse : l'OS ne résout plus aucun nom

Constat du 2026-12-13 : `/pret` restait 503, « OpenBao indisponible » toutes les 10 s (5 s d'attente,
5 s de délai de résolution). Le nœud k3d hérite des domaines de recherche du poste
(`resolv.conf` : le domaine de Tailscale et `home`) ; avec `ndots:5`, chaque nom de service
(`openbao.confiance.svc.cluster.local`, 4 points) passe d'abord par ces suffixes. Celui de Tailscale
reste sans réponse depuis la grappe. Le résolveur musl de l'image statique de l'OS s'arrête sur
cette absence de réponse au lieu de passer au nom absolu ; busybox (glibc) continue, d'où des sondes
vertes. Contre-épreuve : l'image de l'OS avec OpenBao donné par son adresse IP passe OpenBao et
bloque à la base, résolue par le même chemin.

- **Option 1 (appliquée).** Substrat poste-k3d : `dns_poste` (`harness/terrain-lever.sh`, appelé
  par le gate `terrain` et la livraison) fait répondre à CoreDNS « nom inconnu » tout de suite pour
  chaque domaine de recherche du nœud (`coredns-custom`, rejouable). Couvre les trois noms et le
  secret de base déjà tiré ; aucun changement du socle. Limite : l'OS reste fragile face à un
  domaine de recherche muet sur un autre substrat (VPS, M.2) ; à vérifier là-bas.
- **Option 2.** Côté produit : noms absolus (point final) dans les adresses, ou `dnsConfig` du
  socle (`ndots` abaissé). Plus robuste partout, mais touche le socle et sa version (gate `rendu`),
  et l'adresse de base est dans un secret déjà tiré que la livraison ne réécrit pas.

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
