# Attente du noyau — arrêts et écarts consignés (épopée 1)

Tenu par le fabricant du noyau. Chaque entrée : contexte, deux options, recommandation. Rien
ici n'est tranché par un agent : le PO (ou l'architecte) décide, puis l'entrée passe en « décidé »
avec sa date.

## A-1 — `Charge` n'est pas un trait scellé (story 1.2) · écart à l'architecture § 1

**Contexte.** L'architecture (§ 1) veut `Charge` « trait scellé, implémenté seulement par des
types de charge fermés ». En Rust, un trait scellé ne s'implémente que dans son propre crate ;
or les charges du rôle d'associé vivent hors du noyau (`kongruenz-contrat` aujourd'hui,
`associe-domain` ensuite), et le noyau ne porte aucun type métier.

- **Option 1** (faite, réversible) : `Charge` public ; la fermeture est tenue par la forme
  (`deny_unknown_fields`, énumérations, contrôle statique du gate `contrat`) et par les tests de
  contrat, pas par le compilateur.
- **Option 2** : déplacer les charges dans le noyau pour sceller vraiment le trait — le noyau
  connaîtrait alors le métier de l'associé (contraire à la frugalité du noyau, ADR-002).

**Recommandation** : option 1, en étendant le contrôle statique du gate `contrat` à tout crate
qui implémente `Charge` quand `associe-domain` naîtra.

## A-2 — Table des dix types placée dans `kongruenz-contrat` (story 1.2) · hypothèse

**Contexte.** La table type → vocabulaire doit être écrite une seule fois. `associe-domain`
n'existe pas encore (épopée 2). Elle est écrite dans `crates/kongruenz-contrat/src/vocabulaires.rs`
par un `match` exhaustif ; `kongruenz-contrat` dépend désormais du noyau (jamais l'inverse).

- **Option 1** (faite) : la table reste avec les types de transport jusqu'à l'épopée 2, qui la
  déplace dans `associe-domain`.
- **Option 2** : créer dès maintenant un `associe-domain` minimal pour la porter.

**Recommandation** : option 1. Hypothèses marquées dans le code : escalade rangée en ADCON
(I-3) ; la charge d'un événement est celle de sa commande `[à confirmer en épopée 2]` ;
`VersionInconnue` codée `type_inconnu` faute de code dédié au contrat `[à confirmer]`.

## A-3 — Format d'octets de la chaîne d'audit (story 1.3) · à valider avant la première chaîne persistante

**Contexte.** ADR-011 fixe la liste des champs couverts par `hash_entree` et la longueur
préfixée, pas l'encodage exact de chaque champ. Ce format devient irréversible dès qu'une chaîne
est écrite en base (story 1.7) : le changer ensuite, c'est changer d'étiquette, jamais
réinterpréter. Format proposé (`event_store.rs`, `FORMAT_CHAINE = "kongruenz.audit.v1"`) :
SHA-256 de l'étiquette puis des onze champs, chacun précédé de sa longueur en `u64` gros-boutiste ;
identifiants en 16 octets bruts ; version en `u64` gros-boutiste ; date RFC 3339 UTC à six
décimales (`2026-12-12T10:00:00.000000Z`, ce que garde `timestamptz`) ; type de message en
`module.agregat.Nom/version` ; nature d'acteur en `personne|agent|service` ; cause absente =
champ vide. `hash_charge` = SHA-256 de la sérialisation JSON du type fermé (relue depuis une
valeur `jsonb`, elle redonne les mêmes octets : testé). La signature porte sur les 32 octets de
`hash_entree`.

- **Option 1** (faite, encore réversible : aucune chaîne persistée) : ce format, étiqueté v1.
- **Option 2** : une forme canonique normalisée (JCS, RFC 8785) pour la charge et l'enveloppe —
  indépendante de l'ordre des champs Rust, mais une dépendance ou un encodeur à écrire.

**Recommandation** : option 1, validée par le PO ou l'architecte avant la story 1.7. Limite :
la charge est hachée dans l'ordre de déclaration des champs du type ; réordonner un champ d'un
type de charge change le hachage (à traiter par une nouvelle version de type, jamais en place).

## A-4 — Champs de l'enveloppe non couverts par `hash_entree` (story 1.3) · question

**Contexte.** ADR-011 couvre objet, version, date, type, acteur, nature, rôle et cause. Ne sont
**pas** couverts : `message_id`, `jeton_id` (jti), `trace_id`, `vocabulaire`. Le vocabulaire se
déduit du type (table de la story 1.2) ; mais une retouche du `jeton_id` d'une entrée (qui dit
sous quelle délégation le fait a été émis, ADR-012) ne romprait pas la chaîne.

- **Option 1** (faite, conforme à ADR-011) : liste d'ADR-011 telle quelle.
- **Option 2** : amender ADR-011 pour couvrir aussi `message_id` et `jeton_id` (format v1 encore
  libre, coût nul avant la story 1.7).

**Recommandation** : option 2, à trancher par l'architecte avant la première chaîne persistante ;
je ne l'ai pas faite seul, car elle contredit la lettre d'ADR-011.

## Dépendance — `ed25519-dalek` 3 et non 2.2 (story 1.3) · information

ADR-016 nomme `ed25519-dalek` sans version. La 2.2.0 tire `curve25519-dalek` 4.1.3, visé par
RUSTSEC-2026-0620 (calcul faux sur le seul backend AVX-512, qui n'est pas actif sur stable) ;
`cargo deny` refuse. La 3.0.0 (MSRV 1.85, BSD-3-Clause) tire `curve25519-dalek` 5.1.0, corrigé :
`cargo deny` vert. Effet de bord : `sha2` 0.11 entre à côté du `sha2` 0.10 du workspace
(doublon signalé en avertissement). Aligner le workspace sur `sha2` 0.11 est un changement à part.

## A-5 — Suppression de la queue d'une chaîne (story 1.4) · limite

**Contexte.** Le rejeu (`verifier_chaine`) voit toute retouche, suppression au milieu ou
insertion. Il ne voit pas la suppression des **dernières** entrées : la chaîne restante est
intacte. FR-004 ne le demande pas ; DoD 1 (« la vérification rejoue la chaîne ») est tenue.

- **Option 1** : ancre extérieure — le dernier `hash_entree` de chaque flux publié périodiquement
  (projection signée, ou journal hors base) et comparé au rejeu.
- **Option 2** : accepter la limite et la dire dans la vue de vérification.

**Recommandation** : option 2 pour la tranche, option 1 à porter au backlog (nouvelle exigence,
pas une story du noyau). Le contrat (`Verification`) n'a pas d'entrée `entrees` pour une chaîne
rompue distincte de l'intacte : la couche HTTP (hors de mon périmètre) dira quoi y mettre
`[à confirmer]`.

## A-6 — Niveaux, plafond du rôle et discordance (story 1.6) · hypothèses

**Contexte.** ADR-012 fixe « plafond effectif = min(rôle, entité) » sur un ordre total, sans
valeurs. Fait : `Niveau(u8)` (plus grand = plus fort), niveau effectif = min(niveau de
l'habilitation, plafond du rôle, plafond de l'entité). Hypothèses `[à confirmer]` : (1) les
valeurs de niveaux et leur lecture dans `acr` (ADR-012 § 5) ; (2) le niveau porté par le jeton
compte en plus des deux plafonds ; (3) une enveloppe dont l'acteur, le rôle ou la nature diffère
de l'habilitation est refusée `jeton_invalide` (variante `Discordante`) ; (4) une panne du registre
n'a pas de code de refus au contrat (`None`, erreur technique). Réversible (code pur).

- **Option 1** (faite) : ces hypothèses, marquées.
- **Option 2** : un code `habilitation_discordante` au contrat (changement de contrat : arbitrage).

**Recommandation** : option 1 jusqu'à la configuration du royaume (story 1.8).

## A-7 — Type parent de chaque type de message (exigence du PO du 2026-12-12) · forme du contrat

**Contexte.** Le PO veut des types au format `module.agrégat.Nom`, avec une version et un type
parent, à la manière de schema.org : un lecteur qui ne connaît pas le type précis comprend au
moins son parent. Fait (complément de la story 1.2) : la table de vocabulaire du noyau donne à
chaque type un parent fermé (`TypeParent`), de sa chaîne et de son genre. Elle refuse un parent
inconnu ou hors chaîne. Les noms des parents sont une hypothèse `[à confirmer]` :
`kongruenz.adcon.Commande`, `kongruenz.adcon.Evenement`, `kongruenz.opcon.Commande` et
`kongruenz.opcon.Evenement`. Le parent **n'est porté ni par l'enveloppe ni par le contrat
openapi** : ce serait un changement de forme du contrat.

- **Option 1** : le parent reste dans la table et sera exposé par `GET /v1/schemas` (story 2.3).
  L'enveloppe ne change pas, et le lecteur interroge le schéma pour connaître le parent.
- **Option 2** : un champ `type_parent` dans l'enveloppe et le contrat. Le lecteur le voit sans
  appel supplémentaire. C'est un changement de forme du contrat, et il faut décider s'il est
  couvert par le hachage d'entrée (A-4) : point irréversible une fois la première chaîne
  persistée.

**Recommandation** : option 1. Le parent se déduit du type par la table, donc le porter dans
chaque message le répète sans rien ajouter au chaînage. À trancher avant la story 2.3.
