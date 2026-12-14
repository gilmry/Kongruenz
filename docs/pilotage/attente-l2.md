# Attente de la story L.2 : domaine et cas d'usage du déploiement consenti (ADR-019)

Ce registre est tenu par le fabricant de la story L.2, au même format qu'`attente-l1.md`. Chaque
entrée donne le contexte, deux options et l'option appliquée. Aucun agent ne tranche ici : le PO
décide, puis l'entrée passe en « décidé », avec sa date. L'option appliquée est la plus proche
d'ADR-019 et des ADR qu'il cite ; elle est réversible tant qu'aucune entrée d'audit du flux
`deploiement.demande` n'est écrite hors des tests.

Périmètre de L.2 : les crates `deploiement-domain` (agrégat `Demande`, table des actes
`regles::TABLE_DES_ACTES`) et `deploiement-application` (`ServiceDeploiement`, table des portées
`portees`). Ni adaptateur HTTP ou PostgreSQL, ni lien au binaire de la tranche : la règle V5 du gate
`verify` l'interdit, son élargissement est une décision du PO réservée à L.3. Les options L1-2 à
L1-8 d'`attente-l1.md` sont appliquées telles quelles (L1-5 : option 1).

## L2-1 — Maker-checker sur l'autorisation · [à confirmer] par le PO

**Contexte.** ADR-010 pose le maker-checker par événements : celui qui fait n'est pas celui qui
vérifie. ADR-019 § 2 dit qu'une demande d'agent ne devient `Autorisee` que par la commande d'un
humain nommé, mais ne dit rien d'une demande déposée par une personne. L'amendement 1 (bris de
glace) retient pour l'urgence « un seul humain nommé consent ».

- **Option 1 (appliquée)** : si une personne a déposé la demande, l'autorisation vient d'une
  **autre** personne (refus `MemeDemandeur`) ; une demande d'agent s'autorise par toute personne
  habilitée. Le demandeur et sa nature sont lus dans l'enveloppe du fait `Demandee`, jamais dans la
  charge. Garde `AutreQueLeDemandeur` de la table ; tests `meme_personne_qui_demande_et_autorise_refusee`
  (domaine et cas d'usage) ; mutant `M-ADR-010-1`.
- **Option 2** : pas de maker-checker pour le déploiement ordinaire : une personne peut demander
  puis autoriser elle-même, comme le bris de glace. Plus rapide pour une coopérative de deux
  associés, au prix d'un seul regard sur la cible.

## L2-2 — Demande déposée par une personne · [à confirmer] par le PO

**Contexte.** ADR-019 § 2 décrit Sluis Lite déposant `Demander` avec le jeton de l'agent ; § 5 dit
que la ligne de commande et le cockpit peuvent déposer la même commande. L'ADR ne dit pas si une
personne peut demander. attente-l1 L1-5 laissait la question ouverte.

- **Option 1 (appliquée)** : `Demander` est admis d'un agent et d'une personne, jamais d'un service
  (refus `NatureNonAdmise`) ; avec L2-1, une demande d'une personne exige alors une seconde personne.
  Même portée pour les deux : `deploiement:demander`.
- **Option 2** : `Demander` réservé aux agents ; une personne qui veut déployer passe par Sluis Lite.
  Un seul chemin d'entrée, mais la ligne de commande et le cockpit (§ 5) ne déposent plus rien.

## L2-3 — Seconde autorisation · [à confirmer] par le PO

**Contexte.** La mission demande qu'une seconde autorisation identique soit « sans effet », comme un
second consentement de l'associé (FR-011). Restent les autres secondes autorisations.

- **Option 1 (appliquée)** : depuis `Autorisee`, une autorisation de la même cible par une personne
  autre que le demandeur est sans effet (accusé du premier fait, `doublon`) ; d'une autre cible, elle
  est refusée `CibleDifferente` ; par le demandeur personne, refusée `MemeDemandeur`. Après
  `Appliquee` ou `Echouee`, refusée `ObjetClos`.
- **Option 2** : toute seconde autorisation est refusée `ObjetClos`, identique ou non. Plus strict,
  mais un humain qui rejoue son consentement par un nouveau message reçoit un refus.

## L2-4 — Cible du constat de l'exécutant · [à confirmer] par le PO

**Contexte.** Les charges de `ConstaterApplication` (révision, substrat) et de `ConstaterEchec`
(substrat, motif) nomment ce que l'exécutant a vu. ADR-019, précision 3 : « un déploiement sans fait
`Autorisee` vérifiable est un écart ». Précision 2 : « un exécutant refuse un fait autorisé pour un
autre substrat que le sien », et le motif `substrat_different` existe (attente-l1, L1-4).

- **Option 1 (appliquée)** : `ConstaterApplication` doit nommer la révision et le substrat
  autorisés (refus `CibleDifferente`) : l'audit ne peut pas dire « appliqué » d'autre chose que ce
  qui a été consenti. `ConstaterEchec` n'est pas borné au substrat autorisé, pour que l'exécutant
  d'un autre substrat puisse rendre `substrat_different`.
- **Option 2** : les deux constats bornés à la cible autorisée. Plus fermé, mais `substrat_different`
  ne peut plus être rendu que par l'exécutant du bon substrat, ce qui le vide de son sens.

## L2-5 — Noms des refus du domaine et codes du contrat · [à confirmer] par le PO

**Contexte.** Le contrat 0.3.0 (`CodeRefus`) n'a pas de code pour les refus propres au
déploiement. Changer le contrat est une version nouvelle (ADR-013 § 5), hors de L.2.

- **Option 1 (appliquée)** : refus du domaine `NatureNonAdmise`, `NonAutorisee`, `CibleDifferente`,
  `MemeDemandeur`, `RevisionHorsForme`, à côté de `ObjetInconnu`, `ObjetExistant`, `ObjetClos`
  repris de l'associé. Codes du contrat par `ErreurCommande::code` : `NatureNonAdmise` et
  `MemeDemandeur` → `acteur_non_humain` ; `CibleDifferente` et `RevisionHorsForme` →
  `schema_invalide` ; `NonAutorisee` → `objet_clos`. Le code de `MemeDemandeur` est trompeur (c'est
  une personne), comme celui de `NatureNonAdmise` rendu à une personne qui constate : il faudra des
  codes propres.
- **Option 2** : une version mineure du contrat (0.4.0) à la story L.3, avec des codes propres
  (`nature_non_admise`, `non_autorisee`, `cible_differente`, `meme_demandeur`) et leurs exemples.

## L2-6 — Rôles et niveau des jetons machine · [à confirmer] par le PO

**Contexte.** ADR-019 (conséquences) annonce des jetons machine avec portée dans Keycloak : agent
demandeur, exécutant. ADR-012 § 5 nomme les claims, pas les rôles. La politique de l'associé exige
le niveau 1 (attente-noyau A-6).

- **Option 1 (appliquée)** : même politique que l'associé (niveau 1, plafonds 3) pour tous les
  jetons ; les tests nomment les rôles `agent` et `executant` (données fictives) ; le domaine ne lit
  que la nature d'acteur, jamais le rôle.
- **Option 2** : un niveau propre aux jetons machine et des rôles déclarés au royaume Keycloak dès
  L.3, avec un refus du rôle inattendu.

## L2-7 — Construction de la commande recopiée de l'associé · [à confirmer] par le PO

**Contexte.** `CommandeRecue::depuis_contrat`, `enveloppe_du_fait` et la correspondance des pannes
d'audit existent dans `associe-application`. Les reprendre par dépendance lierait le module de
déploiement à celui de l'associé.

- **Option 1 (appliquée)** : recopiées dans `deploiement-application` (une quarantaine de lignes),
  aucune dépendance entre modules. Le cas d'usage écrit par les ports du noyau (`MagasinAudit`,
  `Signataire`, `Habilitations`, `Revocations`), pas par le `JournalAudit` provisoire de l'associé.
- **Option 2** : les factoriser au contrat ou au noyau à la story L.3, et faire dépendre les deux
  modules de cette version unique.

## L2-8 — Ce que L.2 ne fait pas

**Constat, sans arrêt.**

- Aucun abonné ne reçoit les faits : l'exécutant abonné, qui vérifie la chaîne de `Autorisee` avant
  d'agir, est la story L.4 ; la publication arrivera avec l'adaptateur (L.3).
- La projection de l'associé ne lit toujours pas les faits de déploiement (attente-l1, L1-6).

## L2-9 — Exigences nommées par les mutants de L.2 · [à confirmer] par le PO

**Contexte.** La mission donne `ADR-019` en exemple de `protege`, et ADR-019 (conséquences)
annonce des mutants sur le refus du jeton d'agent et sur la vérification avant application. Mais
ADR-019 a déjà ses cinq mutants (L.1, contrat) et le gate `mutants` en admet cinq par exigence
(`MAX_PAR_EXIGENCE`).

- **Option 1 (appliquée)** : chaque mutant de L.2 nomme une autre exigence qu'il casse : `SEC-002`
  (nature d'acteur au domaine, `M-SEC-002-2`, et au noyau, `M-SEC-002-3`), `ADR-010`
  (maker-checker, `M-ADR-010-1`), `SEC-010` (pas de constat sans décision nommée, `M-SEC-010-2`),
  `R-L1-3` (cible identique, `M-R-L1-3-1`) et `R-L1-5` (portée par environnement, `M-R-L1-5-1`).
  `SEC-010` est l'étiquette la plus étirée : l'architecture la pose sur l'escalade d'un conflit.
- **Option 2** : décision du gardien ou du PO de relever le plafond pour ADR-019, ou de réétiqueter
  les cinq mutants de L.1 (contrat, plutôt `ADR-013`), pour ranger ceux de L.2 sous `ADR-019`.
