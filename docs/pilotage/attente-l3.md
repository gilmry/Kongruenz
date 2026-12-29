# Attente de la story L.3 : adaptateur, branchement au binaire et règle V5 élargie (ADR-019)

Ce registre est tenu par le fabricant de la story L.3, au même format qu'`attente-l2.md`. Chaque
entrée donne le contexte, deux options et l'option appliquée. Aucun agent ne tranche ici : le PO
décide, puis l'entrée passe en « décidé », avec sa date. L'option appliquée est la plus proche
d'ADR-019 et des ADR qu'il cite ; elle est réversible tant qu'aucune entrée d'audit du flux
`deploiement.demande` n'est écrite hors des tests.

Périmètre de L.3 : le crate `deploiement-http` (entrée par la route des commandes), le port
`ModuleCommandes` de l'adaptateur HTTP de la tranche, le branchement de `ServiceDeploiement` au
binaire (`apps/kongruenz-monolith/src/aiguillage.rs`, `branchement.rs`, `main.rs`), la règle V5
élargie par décision du PO du 2026-12-14 (`deploiement-domain`, `deploiement-application`,
`deploiement-http`, rien d'autre ; `harness/autotest-tranche.sh`), et les jetons machine déclarés
aux royaumes de développement. **Le contrat ne change pas** (0.3.0) : les options de L.1 et de L.2
restent appliquées telles quelles.

## L3-1 — Le déploiement par la route existante · [à confirmer] par le PO

**Contexte.** ADR-019, point ouvert : « le transport de Sluis Lite vers Kongruenz :
`POST /v1/commandes` en local ou un bus à broker ». Le contrat 0.3.0 déclare déjà les quatre
commandes du déploiement sur cette route (ADR-013) ; une route propre serait une version nouvelle du
contrat.

- **Option 1 (appliquée)** : la route des commandes sert les deux modules. L'adaptateur HTTP vérifie
  le jeton et la forme, puis aiguille sur le type fermé de la commande par le port
  `ModuleCommandes` (`associe-http`) ; `deploiement-http::prend` range chacun des dix-huit types
  par une correspondance exhaustive, sans cas par défaut. Une commande qu'aucun module ne prend va à
  l'associé, qui refuse `type_inconnu` (refus fermé, test
  `sans_le_module_le_deploiement_est_refuse_sans_ecrire`). `deploiement-http` ne dépend d'aucun
  crate de l'associé ; le binaire les relie par un pont qui recopie l'émetteur champ à champ
  (attente-l2, L2-7, option 1 gardée : aucune factorisation entre modules).
- **Option 2** : une route propre au déploiement (`/v1/deploiement/commandes`) et un adaptateur HTTP
  complet par module. Deux surfaces exposées pour une même vérification de jeton ; version nouvelle
  du contrat, donc arrêt et décision du PO.

## L3-2 — Codes du contrat des refus du déploiement · [à confirmer] par le PO

**Contexte.** attente-l2, L2-5 renvoyait à L.3 le choix d'une version 0.4.0 du contrat avec des
codes propres. La mission de L.3 l'exclut : toute modification du contrat est un arrêt.

- **Option 1 (appliquée, celle de L2-5)** : contrat 0.3.0 inchangé. Par la route, un agent qui
  autorise reçoit `acteur_non_humain` (juste) ; la personne qui autorise sa propre demande reçoit
  aussi `acteur_non_humain` (trompeur) ; une cible différente ou une révision hors forme,
  `schema_invalide` ; un constat avant autorisation, `objet_clos`.
- **Option 2** : version mineure 0.4.0 avec `nature_non_admise`, `non_autorisee`,
  `cible_differente`, `meme_demandeur` et leurs exemples, puis `ErreurCommande::code` et le statut
  HTTP de chaque code. Non faite : elle attend la décision du PO.

## L3-3 — Jetons machine déclarés au royaume · [à confirmer] par le PO

**Contexte.** ADR-019 (conséquences) : « des jetons machine avec portée, dans Keycloak : agent
demandeur, exécutant » ; ADR-012 § 5 nomme les claims ; attente-l2, L2-6 laissait les rôles aux
tests.

- **Option 1 (appliquée)** : deux clients confidentiels à compte de service, sur le modèle du client
  `os-agent`, mêmes claims (`aud` = `kongruenz`, `kz_nature`, `kz_role`, `acr`) :
  - agent demandeur : nature `agent`, rôle `agent`, seule portée `deploiement:demander` ;
  - exécutant : nature `service`, rôle `executant`, seule portée `deploiement:rendre-compte`.

  Royaume des tests (`harness/keycloak/royaume.json.modele`, gate `services`) : clients
  `kz-agent-deploiement` et `kz-executant-deploiement`, secrets tirés par `run-services.sh` à
  chaque levée. L'agent y a en plus la portée **optionnelle** `deploiement:autoriser:dev`, demandée
  explicitement par le seul test qui prouve qu'un agent muni de cette portée est refusé
  `acteur_non_humain` (`deploiement_branche_sur_les_services`). Royaume du terrain
  (`royaume-essai.yaml`) : clients `deploiement-agent` et `deploiement-executant`, sans cette
  portée ; secrets dans un Secret neuf `royaume-deploiement`, tiré par `secrets-dev.py` et chiffré
  par SOPS comme les autres. Même politique que l'associé (niveau 1, plafonds 3) ; le domaine ne
  lit que la nature, jamais le rôle (L2-6, option 1 gardée).
- **Option 2** : un niveau propre aux jetons machine et un refus du rôle inattendu au cas d'usage
  (L2-6, option 2), ou des clients publics à jeton de courte durée échangé. Plus fermé ; change le
  cas d'usage.

Aucun secret de production : les valeurs sont tirées à la levée de chaque environnement de test.

## L3-4 — Un même `message_id` d'un module à l'autre · [à confirmer] par le PO

**Contexte.** Les deux modules gardent leurs messages traités dans la même table du magasin d'audit
(`messages_traites`), et l'accusé gardé a la même forme des deux côtés.

- **Option 1 (appliquée)** : l'idempotence est celle du message (FR-002), quel que soit son type : un
  `message_id` déjà traité par le déploiement, rejoué comme commande de l'associé, rend l'accusé du
  premier traitement (`doublon`), sans rien écrire, après la vérification du jeton et de la portée
  de la commande rejouée. Prouvé contre PostgreSQL par `deploiement_branche_sur_les_services`.
- **Option 2** : refuser un `message_id` rejoué sous un autre type. Il faudrait garder le type avec
  l'accusé et un code de refus nouveau, donc changer le contrat.

**Remplacé le 2026-12-29 (TE-E09) : lecture de l'équipe, PO informé.** Le PO a choisi ce jour-là, pour
TE-E09, de refuser un message repris ; l'équipe l'applique aussi au message d'un agent repris par une
personne. Un `message_id` déjà employé par une autre personne ou pour un
autre acte est refusé `conflit_de_version`, code existant, contrat inchangé, dans les trois OS. L'origine
est gardée avec l'accusé. L'option 1, retenue par la fiche des arrêts du 2026-12-15 (n° 19), ne vaut plus.

## L3-5 — Portée d'autorisation et royaume déjà importé · [à confirmer] par le PO

**Contexte.** Une personne consent avec la portée de l'environnement visé (ADR-019 § 2 ;
attente-l1, L1-5). Le royaume de la grappe livrée est importé une fois (`--override=false`,
attente-4.5, E-9).

- **Option 1 (appliquée)** : même royaume `kongruenz-tranche` ; la personne reçoit
  `deploiement:autoriser:dev` en portée **optionnelle**, demandée explicitement quand elle consent,
  et ses jetons d'associé ne changent pas. Le royaume de développement ne déclare ni `staging` ni
  `production`. Une grappe neuve (gate `terrain`, reconstruction) importe les deux clients ; la
  grappe livrée `kongruenz-livre` ne les voit pas tant qu'elle n'est pas relevée.
- **Option 2** : portée d'autorisation par défaut, et un royaume renommé (comme E-9) pour converger
  sur la grappe livrée par le chemin normal, au prix d'un nouvel émetteur pour l'OS.

**Non prouvé en grappe** : le gate `terrain` n'est pas joué par cette story ; l'import des deux
clients et du Secret neuf n'est prouvé que par le rendu, et les jetons machine par le gate
`services` (Keycloak en mode dev).

## L3-6 — Exigences nommées par les mutants de L.3 · [à confirmer] par le PO

**Contexte.** `ADR-019` a atteint le plafond de cinq mutants (`MAX_PAR_EXIGENCE`, attente-l2, L2-9).

- **Option 1 (appliquée)** : deux règles nommées par cette story. `R-L3-1`, l'aiguillage sur le type
  fermé : `M-R-L3-1-1` (aucune commande aiguillée : le déploiement passerait par l'associé) et
  `M-R-L3-1-2` (une commande de l'associé prise par le déploiement), chacun tué par un test de la
  route qui monte les deux modules. `R-L3-2`, la règle V5 élargie aux seuls crates nommés :
  `M-R-L3-2-1` (un préfixe `deploiement-` admis), tué par `harness/autotest-tranche.sh`. Le mutant
  `M-ADR-003-1` (associé retiré de l'annonce des modules) suit la nouvelle liste.
- **Option 2** : relever le plafond pour ADR-019, ou réétiqueter ses mutants de L.1, pour ranger
  ceux de L.3 sous `ADR-019`.

## L3-7 — Les faits du déploiement ne sont publiés à personne · [à confirmer] par le PO

**Contexte.** attente-l2, L2-8 : « la publication arrivera avec l'adaptateur (L.3) ».
`ServiceDeploiement` n'a pas d'abonnés, le bus en mémoire du binaire n'est pas branché, et
`GET /v1/faits` ne sert que la vue de l'associé, qui refuse les faits de déploiement (L1-6).
L'exécutant (L.4) ne peut donc aujourd'hui que faire vérifier la chaîne d'une demande dont il
connaît l'identifiant.

- **Option 1 (appliquée)** : rien de plus en L.3. L'exécutant reçoit l'identifiant de la demande
  hors de Kongruenz (par Sluis Lite) et vérifie sa chaîne par
  `GET /v1/audit/deploiement.demande/{id}/verification` avant d'agir.
- **Option 2** : une vue des demandes dans `GET /v1/faits` (états `demandee`, `autorisee`,
  `appliquee`, `echouee` ; rôles `agent` et `executant`), ce qui étend `Fait.etat` et `Fait.role`,
  donc le contrat ; ou un abonné sur un bus (ADR-004, bus à broker non choisi). Décision à prendre
  avant L.4.

## L3-8 — La vue de l'associé et les faits du déploiement · [à confirmer] par le PO

**Contexte.** La vue se reconstruit depuis tout le magasin d'audit au démarrage du binaire. Depuis
L.3, ce magasin porte aussi les faits du déploiement.

- **Option 1 (appliquée, celle de L1-6)** : la vue de l'associé refuse chaque fait de déploiement
  (`Illisible`) et le compte dans son compteur de refus, qui n'est exporté nulle part aujourd'hui.
  L'état des chaînes joint à `GET /v1/faits` rejoue tous les flux, ceux du déploiement compris : une
  chaîne de déploiement rompue y rend `rompue`. Non prouvé par un test de la route.
- **Option 2** : la vue ignore sans les compter les flux d'un autre module, pour que le compteur ne
  dise que les faits altérés (SEC-012). Change le sens d'un signal de sécurité de l'associé.

## L3-9 — Ce que L.3 ne fait pas

**Constat, sans arrêt.**

- Le pont du binaire (`aiguillage.rs`) n'est joué que par le gate `services` ; les tests de la route
  en mémoire montent un pont identique (`deploiement-http/tests/commun`).
- Non prouvés : la révocation d'un jeton machine par déconnexion (un jeton de compte de service
  peut ne porter aucune session, `sid`), des autorisations concurrentes, le gate `terrain` (L3-5).
