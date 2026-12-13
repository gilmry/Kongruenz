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

## A-8 — Bus idempotents et magasin d'audit (story 1.5) · écart avec l'architecture et hypothèses

**Contexte.** La story 1.5 étend les bus d'ADR-004 sans en créer de parallèles :
- `CommandBus::dispatch` reçoit l'`Enveloppe` (acteur, `jti`, `message_id`, cause) et rend
  l'erreur typée de la commande ;
- `EventBus::publish` reçoit un `FaitAudite` ;
- `EventEnvelope` reste réservé au magasin d'événements (`event_store`).

ADR-004 ne figeait pas ces signatures. Quatre points restent à arbitrer ou à noter :

1. **Atomicité dans un seul appel de port.** L'architecture § 2 présente l'ajout d'une entrée
   (`ajouter(entree, version_attendue)`) et la mémoire du message traité (`marquer`) comme deux
   appels pris dans une même transaction. Le noyau n'a pas de notion de transaction, ce serait
   un adaptateur. Le port ne fait donc qu'un appel : `MagasinAudit::ajouter(entree, MessageTraite)`.
   La version attendue est celle de l'entrée. L'adaptateur PostgreSQL (story 1.7) écrira les
   deux dans une seule transaction.
   - **Option 1** (faite) : un seul appel, l'atomicité est garantie par la signature.
   - **Option 2** : deux appels et une unité de travail exposée par le noyau. C'est plus proche du
     texte, mais une transaction fuit dans le domaine.
   **Recommandation** : option 1, en mettant à jour l'architecture § 2.
2. **Refus métier mémorisé ou non `[à confirmer]`.** Un message dont le traitement échoue n'est
   pas mémorisé : un rejeu du même `message_id` est retraité. C'est voulu pour une panne
   technique (magasin indisponible). Pour un refus métier, il faut décider si le rejeu rend le
   même refus.
   - **Option 1** (faite) : rien n'est mémorisé.
   - **Option 2** : le refus métier est mémorisé comme résultat, ce qui demande un état
     « refusé » dans `messages_traites`.
   À trancher avec le schéma (story 1.7).
3. **Un fait sans entrée d'audit est irreprésentable.** `FaitAudite` n'a qu'un constructeur
   `pub(crate)`, sans `Deserialize`. Seuls `auditer` (après l'ajout au magasin) et le rejeu d'une
   chaîne vérifiée en fabriquent. Un futur bus par broker (mode micro) devra reconstruire un
   fait reçu par le réseau : il faudra un constructeur public **qui vérifie** l'entrée
   (`verifier_entree`) avant de rendre le fait. Ce point n'est pas fait ; il est à décider avec
   le broker.
4. **Concurrence prouvée sur le runtime `current_thread`.** La garde du `message_id` est une
   `tokio::sync::OnceCell` par message, tenue pendant tout le traitement. Le test lance 100
   envois concurrents avec des points de suspension dans le gestionnaire, sur le runtime
   `current_thread` des tests (la feature `rt-multi-thread` n'est pas au workspace, et je ne
   l'ai pas ajoutée). La garde concurrente du bus en mémoire vaut au sein d'un processus.
   Entre processus, c'est la contrainte d'unicité de `messages_traites` (story 1.7) qui tranche :
   l'ajout refusé (`DejaTraite`) ne publie rien.
   - Limite : la table `en_cours` du bus en mémoire n'est jamais purgée. Elle croît d'une entrée
     par message dans la vie du processus. Elle est acceptable en développement ; la purge est à
     prévoir dans l'adaptateur de production.

## A-9 — Schéma PostgreSQL de l'audit (story 1.7) · point irréversible proposé, non tranché

**Contexte.** ADR-011 § 3 fixe l'essentiel : table `audit_entrees` en ajout seul, rôle applicatif
sans `UPDATE`, `DELETE` ni `TRUNCATE`, `UNIQUE(flux_type, flux_id, version)` et
`UNIQUE(message_id)`. Le reste est une proposition : `crates/kongruenz-postgres/migrations/0001_audit.*.sql`
n'est appliquée qu'à des bases de test éphémères (conteneurs `kz-test-pg-*`), jamais à une base
persistante. Un schéma appliqué en production devient irréversible : à valider avant.

1. **Encodage des colonnes.** L'enveloppe est gardée en octets JSON (`BYTEA`), la charge en
   octets fermés (`BYTEA`), les hachages en `BYTEA` de 32 octets (contrainte `CHECK`). Les
   colonnes d'index (`flux_type`, `flux_id`, `version`, `message_id`) redisent l'enveloppe ; une
   ligne qui les contredit est refusée à la relecture (`ErreurMagasin::Illisible`).
   - **Option 1** (faite) : `BYTEA` partout. La relecture rend des octets égaux, la date garde la
     nanoseconde, l'ordre des clés de la charge est intact (testé).
   - **Option 2** : `JSONB` pour l'enveloppe et la charge, interrogeable en SQL, mais `JSONB`
     réécrit les octets (ordre des clés, espaces) : il faudrait re-sérialiser de façon
     canonique avant de vérifier.
   **Recommandation** : option 1 ; une vue de lecture en `JSONB` peut s'ajouter sans toucher à la
   table.
2. **Forme de `messages_traites` et refus métier (suite de A-8.2).** La table n'a que
   `message_id` (clé primaire) et `resultat`. Un refus métier n'y est pas écrit.
   - **Option 1** (faite) : pas d'état « refusé » ; un rejeu d'un message refusé est retraité.
   - **Option 2** : une colonne `issue` (`accepte` / `refuse`) et le refus mémorisé.
   **Recommandation** : option 1 tant que le PO n'a pas tranché A-8.2 ; l'option 2 ajoute une
   colonne, migration simple.
3. **Nom du rôle applicatif `[à confirmer]`.** `kongruenz_app`, créé par le harness de test
   (`LOGIN`, mot de passe tiré au lancement). En production, la création du rôle et ses
   identifiants relèvent de l'IaC (CNPG, secrets dans OpenBao), hors de cette story.
4. **`auditer` recharge tout le flux.** Pour sceller une entrée, le noyau relit le flux entier
   (`LectureAudit::charger`) afin d'en prendre le dernier hachage. Correct, mais linéaire en la
   longueur du flux.
   - **Option 1** (faite) : tout relire.
   - **Option 2** : un port `derniere(flux)` (une ligne, `ORDER BY version DESC LIMIT 1`).
   **Recommandation** : option 2 à la première mesure de lenteur ; elle ne change pas le schéma.
5. **Image de test.** Les tests jouent sur `postgres:18-alpine` ; le cluster vise l'image CNPG
   `postgresql:19.0` `[à confirmer]`. Le schéma n'emploie rien de propre à une version ;
   `KZ_PG_IMAGE` permet de rejouer sur l'image du cluster.
6. **Trou de version.** En plus de la contrainte d'unicité, `ajouter` lit `max(version)` dans la
   transaction et refuse une version qui ne suit pas (`ConflitDeVersion`). Sous concurrence,
   deux transactions peuvent lire le même maximum : c'est alors la contrainte d'unicité qui
   tranche (testé : une seule gagne, l'autre reçoit `ConflitDeVersion`).

## A-10 — Signataire OpenBao transit (story 1.9) · hypothèses et limites

Prouvé contre un OpenBao 2.7.3 de dev en conteneur : signature `ed25519` par `transit/sign`,
vérification par la routine commune, rotation (`v1` puis `v2`, chaîne mêlée intacte), clé non
exportable (export refusé même au jeton racine), refus des clés exportables et non `ed25519`,
politique `kz-signer` (signer ailleurs : 403), jeton absent des journaux.

1. **Authentification Kubernetes non prouvée.** Le connecteur prend un jeton OpenBao. La
   connexion par compte de service (`POST /v1/auth/kubernetes/login {jwt, role}`, documentée)
   n'est pas jouée en local : elle suppose le cluster. À faire au terrain, derrière le même
   `JetonAcces`.
2. **TLS vers OpenBao `[à confirmer]`.** Les tests parlent en HTTP au serveur de dev. En cluster,
   l'adresse et la confiance (CA du cluster) restent à fixer avec Sluis.
3. **Dépendance : `reqwest` 0.12 (`rustls-tls-native-roots`, sur `ring`) et non 0.13.** La 0.13
   passe par défaut à `aws-lc-rs` (code C à compiler). La 0.12 reste dans le lot 2 d'ADR-016
   (reqwest rustls) sans OpenSSL. Racines de confiance **du système** et non `webpki-roots` :
   celles-ci sont sous licence `CDLA-Permissive-2.0`, refusée par `deny.toml` (gate plancher) ;
   la CA du cluster s'installe dans le magasin du système de l'image, sans changer la politique
   de licences. (`openssl-probe` ne fait que chercher les chemins des certificats, sans OpenSSL.)
   - **Option 1** (faite) : 0.12 + `ring`.
   - **Option 2** : 0.13 avec `aws-lc-rs`.
   **Recommandation** : option 1 jusqu'à la fin de maintenance de la 0.12.
4. **Nom des clés dans la chaîne : `<prefixe>-v<N>`** (`bao-v1`). Fait partie de chaque entrée
   signée, donc du format de chaîne (A-3) : à valider avec lui.

## A-11 — Registre des clés publiques et ancre de zone 3 (consigne du PO du 2026-12-12) · point irréversible proposé, non tranché

Contexte : OpenBao scellé ou perdu (perte du VPS), la chaîne d'audit doit rester vérifiable.
Fait dans le noyau, sans toucher au schéma : port `RegistreCles` (ajout seul ; la même clé se
rejoue, une autre sous le même identifiant est refusée `Conflit`), `verifier_flux` (magasin et
registre seuls, jamais le signataire), port `DepotAncre` et `ancrer` (dernier hachage, version
et clés publiques, jamais d'une chaîne rompue). Adaptateurs en mémoire. Le signataire OpenBao,
avec un registre, consigne les clés à la connexion **et avant de rendre la première signature
d'une nouvelle version** : aucune entrée n'est signée par une clé absente du registre ; un
OpenBao recréé dont la `v1` diffère de celle consignée est refusé (prouvé contre OpenBao).

1. **Persistance du registre (schéma de base).** Non faite : c'est une table nouvelle.
   - **Option 1** : table `audit_cles (cle_id TEXT PRIMARY KEY, publique BYTEA CHECK
     (octet_length(publique) = 32), consignee_le TIMESTAMPTZ)`, mêmes droits qu'`audit_entrees`
     (INSERT et SELECT seulement), migration `0002`, dans la même base que l'audit.
   - **Option 2** : la clé publique recopiée dans chaque entrée d'audit (colonne de plus).
     Pas de table, mais une donnée redondante par ligne, et une clé lue dans la ligne même
     qu'elle doit vérifier (un faussaire réécrit les deux).
   **Recommandation** : option 1.
2. **Forme de l'ancre déposée en zone 3.** Le port porte une structure (flux, version, dernier
   hachage, clés). Sa forme sérialisée dans Garage, sa fréquence (à chaque entrée, périodique)
   et sa signature éventuelle relèvent du terrain.
   - **Option 1** : un objet JSON par flux, réécrit à chaque ancrage, versionné par Garage.
   - **Option 2** : un journal d'ancres en ajout seul (un objet par ancrage).
   **Recommandation** : option 2 (une ancre écrasée ne prouve plus l'état antérieur) `[à confirmer]`
   avec la politique de rétention de la zone 3.
3. **Rotation et perte entre deux ancrages.** Une clé consignée au registre seulement (avant
   l'ancrage suivant) est perdue si la base l'est aussi ; l'ancre suivante la recopie.
4. **Ajout au noyau sans ADR.** Le module `cles` est un ajout au noyau partagé, dont la règle
   veut un ADR par ajout. ADR-011 est à amender (registre des clés publiques, vérification
   sans signataire, ancre de zone 3) ; l'amendement relève de l'Architecte, pas de cette story.

## A-12 — Ports offerts à l'associé et ordre de publication (arrêts B-2 et B-8 de l'associé) · formes proposées, une décision irréversible en attente

**Contexte.** L'associé a dû déclarer ses propres ports (`JournalAudit`, `AbonneFaits`, sa
`Projection`), parce qu'il ne trouvait pas ceux du noyau (B-2). Il a aussi relevé que la
publication aux abonnés n'était pas sérialisée avec l'ajout (B-8). Correspondance de ses ports
avec ceux du noyau :

| Besoin de l'associé | Dans le noyau |
|---|---|
| `JournalAudit::charger` | `faits::LectureAudit::charger` |
| `JournalAudit::deja_traite` (rend un `Accuse`) | `faits::MessagesTraites::deja_traite` (rend les octets du résultat : l'`Accuse` sérialisé s'y range) |
| `JournalAudit::ajouter` (entrée et commande ensemble) | `faits::MagasinAudit::ajouter`, ou `faits::auditer` qui scelle aussi |
| `JournalAudit::marquer` (acte sans effet) | `faits::MessagesTraites::marquer` (**ajouté**, mémoire et PostgreSQL, sans changer le schéma) |
| `JournalAudit::lire(apres, limite)` (séquence globale) | **absent** : voir le point 2 |
| `AbonneFaits` + bus de la tranche | `event_bus::EventBus` / `EventSubscriber` sur `faits::FaitAudite` |
| `Projection` (appliquer, reconstruire) | `faits::Lecteur` + `faits::AbonneLecteur` (vérifie, ordonne, rejoue un flux : `rejouer` est désormais public) |
| `VerificateurJeton` | `habilitation::VerificateurJeton` (**ajouté**), `verifier_et_deposer`, `VerificateurFictif` en mémoire |
| ajout puis publication | `publication::PublicationOrdonnee::auditer_et_publier` (**ajouté**) |

1. **Ordre de publication (B-8).** Corrigé dans le noyau, dans un processus.
   `PublicationOrdonnee` prend un verrou par flux avant de lire le flux, et ne le rend qu'après la
   publication. Les faits d'un flux partent donc dans l'ordre des versions.
   - Preuve : deux tests concurrents dans `kongruenz-memoire::publication`, répétés. Rouge montré
     sans le verrou : `[2, 1]` et `[2, 4, 1, 3]`. Mutant `M-ADR-004-1`.
   - Entre plusieurs instances, ce verrou ne suffit pas. C'est `AbonneLecteur` qui garantit
     l'ordre : il refuse un fait en avance (compté `HorsOrdre`) puis rejoue le flux depuis
     l'audit, dans l'ordre des versions. Il ne perd rien, mais compte un refus.
   - Pour l'associé : brancher sa vue vivante sur `AbonneLecteur`, ou reprendre ce rejeu à
     l'identique, plutôt que de refuser sans rejouer.
2. **Tirage par séquence globale (option 2 de B-8, `lire(apres, limite)`).** Point
   irréversible, non tranché : il faut une colonne de séquence au schéma (A-9).
   - Option 1 : colonne `sequence BIGINT GENERATED ALWAYS AS IDENTITY` et lecture
     `WHERE sequence > $1 ORDER BY sequence`.
     - Une séquence PostgreSQL n'est pas attribuée dans l'ordre des validations : un lecteur
       peut sauter une ligne encore non validée. Il faut donc relire avec une marge, ou
       sérialiser les ajouts, ou adopter l'option 2 `[à confirmer]`.
   - Option 2 : pas de séquence globale. Une projection se reconstruit flux par flux
     (`LectureAudit::charger` + `AbonneLecteur::rejouer`), et la liste des flux s'obtient par
     un port de lecture à part.
   - Recommandation : option 2 pour la tranche, puisque l'ordre n'est exigé que par flux.
     L'option 1 est à reprendre si une vue doit suivre l'ordre global.
3. **Formes ajoutées, à valider par l'Architecte.**
   - `VerificateurJeton::verifier` rend `JetonVerifie { jti, habilitation }` et non
     `Habilitation` seule : le `jti` sert au dépôt.
   - `ErreurJeton` a quatre variantes : `Invalide`, `Expire`, `Revoque`, `Indisponible`.
     Codes au contrat : `jeton_invalide`, `jeton_expire`, `jeton_revoque`, aucun code.
   - `MessagesTraites::marquer` garde le premier résultat.
   - Le noyau gagne la dépendance `tokio` (feature `sync`, déjà au workspace) pour le verrou
     asynchrone par flux. Chaque ajout au noyau appelle un ADR : ADR-004 est à amender.
4. **Course perdue au contrat.** Deux écritures concurrentes sur la même version perdent soit
   au scellement (`VersionInattendue`), soit au magasin (`ConflitDeVersion`).
   `CodeRefus::depuis_auditer` les rend toutes deux en `conflit_de_version`. Test PostgreSQL
   `concurrence_par_auditer`, joué trois fois de suite, vert.

## A-13 — Vérificateur de jetons Keycloak (story 1.8) · hypothèses, une dépendance au choix

Crate `crates/kongruenz-keycloak`. Il implémente le port `VerificateurJeton` du noyau.

1. **Dépendance `jsonwebtoken` 9.3, sans les fonctions par défaut.** ADR-016 la prévoit au
   lot 4, sans fixer la version. Option retenue : la 9.x.
   - La 9.x ne tire que `ring`, déjà au lock par rustls, plus `base64`, `serde` et
     `serde_json`.
   - La 10.x impose de choisir un moteur : `aws_lc_rs`, ou `rust_crypto` avec la crate `rsa`.
     L'un ou l'autre ajoute une dépendance qu'ADR-016 ne liste pas.
   - Recommandation : garder la 9.x tant qu'aucune alerte ne la vise. Revoir au premier avis
     de sécurité `[à confirmer : suivi par cargo deny]`.
2. **Noms des claims (hypothèse d'ADR-012 § 5).** Ils sont configurables (`NomsDeClaims`) :
   - portées : `scope` ;
   - niveau : `acr` (entier, ou entier en texte) ;
   - nature d'acteur : `kz_nature` (`personne`, `agent`, `service`), claim fixe du client ;
   - rôle : `kz_role`.

   Le modèle de royaume du gate (`harness/keycloak/royaume.json.modele`) les produit par des
   mappers. C'est un royaume **d'essai**, pas la configuration du royaume versionnée.
   - Une portée hors forme fait refuser tout le jeton. Les portées OIDC standard (`openid`)
     sont gardées : elles n'ouvrent aucune commande.
3. **Tolérance d'horloge de 30 s, et au plus une relecture du JWKS toutes les 10 s.** Les
   deux valeurs sont `[à confirmer]` par l'exploitation.
   - À la borne exacte `exp + tolérance`, le jeton est expiré.
   - Un `nbf` dans le futur au-delà de la tolérance rend `Expire` : ErreurJeton n'a qu'une
     variante pour la fenêtre de validité.
4. **Algorithme.** RS256 est épinglé avant la recherche de la clé. Seules les clés `RSA`
   d'usage `sig` (ou sans usage) et d'algorithme `RS256` (ou sans algorithme) sont retenues.
   Une clé de chiffrement du JWKS (Keycloak publie `RSA-OAEP`) est ignorée.
5. **Limites.**
   - Le journal du refus revient à l'adaptateur HTTP. Il n'est pas écrit, l'endpoint étant
     hors du périmètre du noyau. `ErreurJeton` ne porte aucune donnée du jeton, et un test
     vérifie que ni la signature, ni le `jti`, ni la clé ne paraissent dans les traces.
   - Un `kid` inconnu pendant l'intervalle est refusé sans relecture. Une rotation de clé de
     Keycloak peut donc faire refuser, pendant au plus 10 s, des jetons signés par la
     nouvelle clé. Le client réessaie.

## A-14 — Déconnexion back-channel de Keycloak (story 1.10) · écarts avec l'architecture, une forme à trancher

Port `Revocations` et `VerificateurDeconnexion` du noyau (`crates/kongruenz-kernel/src/revocation.rs`),
adaptateur en mémoire (`RevocationsMemoire`), vérification du `logout_token` dans
`crates/kongruenz-keycloak`. Le mécanisme a été observé sur un vrai Keycloak 26.8.2 (sonde du
2026-12-12, rejouée par le gate `services`).

1. **Ce que Keycloak envoie.** Un `POST` de formulaire à un seul champ, `logout_token`. Le jeton
   est signé RS256 par la clé des jetons d'accès, d'en-tête `typ` `logout+jwt`. Il porte `iss`,
   `sub`, `sid` (le même que celui du jeton d'accès), `iat`, `exp` (`iat` + 120 s), `jti` et
   `events` avec la clé `http://schemas.openid.net/event/backchannel-logout`. Il part sur la
   déconnexion par `refresh_token` (réponse 204) comme sur la déconnexion d'un utilisateur par
   l'administration.
2. **Écart 1 : `aud` est le client de connexion, pas l'audience des jetons d'accès.** Le
   `logout_token` porte `aud = kz-essai` (le client qui a ouvert la session), pas `kongruenz`.
   Le vérificateur prend donc une liste à part, `audiences_deconnexion`, vide par défaut : sans
   configuration, aucune déconnexion n'est acceptée. Le gate prouve qu'attendre `kongruenz` fait
   refuser la vraie déconnexion.
3. **Écart 2 : l'URL vit sur chaque client de connexion.** Une URL posée sur un client qui n'a
   ouvert aucune session (`kz-os` dans la sonde) n'a rien reçu. Keycloak n'accepte qu'une URL
   par client. Chaque client de connexion du royaume doit donc porter
   `POST /v1/revocations`, et figurer dans `audiences_deconnexion`. C'est une forme de la
   configuration du royaume versionnée, que le noyau ne tranche pas.
   - Option A : un seul client de connexion pour toutes les interfaces humaines. Une URL, une
     audience. Le cas des jetons de client (agents, services) n'est pas couvert ici.
   - Option B : un client par interface, chacun avec la même URL. La liste
     `audiences_deconnexion` suit la liste des clients ; un client oublié laisse ses sessions
     sans révocation.
   - Recommandation : A tant qu'une seule interface existe ; B ensuite, avec un contrôle de la
     configuration du royaume qui compare les deux listes.
4. **Écart 3 : le port n'est pas celui du tableau de l'architecture.** Le tableau ne fixe que
   le refus `jeton_revoque`. Le port porte deux opérations : `revoquer(Deconnexion)` et
   `est_revoque(&Habilitation)`. La relecture (`relire_et_verifier`) interroge le port après la
   revérification ; une panne du port rend `Indisponible`, jamais un accord.
5. **Règle de révocation.** Avec `sid` : est révoquée l'habilitation de cette session (et de ce
   sujet si `sub` est présent). Avec `sub` seul : toute habilitation de ce sujet émise au plus
   tard à l'`iat` de la déconnexion, à la seconde. Un jeton d'une session ouverte ensuite passe.
   Le jeton d'accès doit donc porter `iat` ; `sid` reste facultatif.
6. **Limites.**
   - Le rejeu d'un `jti` n'est pas suivi : la révocation est idempotente, rejouer une vraie
     déconnexion ne révoque rien de plus.
   - Les entrées sont gardées le temps de vie d'un jeton d'accès plus la tolérance, puis purgées
     (`purger`). La valeur de cette rétention `[à confirmer : durée de vie des jetons du royaume]`.
   - Hors du noyau : l'endpoint actix `POST /v1/revocations` (adaptateur HTTP) et la règle réseau
     qui n'ouvre ce chemin qu'à Keycloak (@security, SEC-013). L'adaptateur en mémoire ne tient
     pas entre deux redémarrages ni entre deux répliques : un port persistant reste à écrire.
   - Branche « `sub` seul » : prouvée en mémoire seulement ; Keycloak 26.8.2 envoie toujours
     `sid` pour une session.
7. **Ce que la fusion de `main` (associé 2.1 à 3.1) a laissé en l'état.** Le service de
   l'associé appelle `relire_et_verifier` à cinq arguments. Cette forme est gardée telle
   quelle, sans révocation ; la vérification avec révocations est
   `relire_et_verifier_revocations`, qui prend en plus le port `Revocations`. Brancher le
   service de l'associé dessus (un port de plus à lui fournir, refus `jeton_revoque`) relève
   de l'associé : tant que ce n'est pas fait, une session fermée n'est pas refusée sur ses
   commandes.
   - Option A : l'associé passe à `relire_et_verifier_revocations` et reçoit le port ; la
     forme à cinq arguments est ensuite retirée.
   - Option B : le noyau retire la forme à cinq arguments et adapte lui-même l'appel.
   - Recommandation : A, par l'associé, à sa prochaine story ; le noyau n'a touché aux
     fichiers de l'associé que pour la fusion (trois littéraux `Habilitation` de ses tests,
     complétés par `emis_le` et `session: None`).
   - **Tranché par le PO le 2026-12-12 : option A. Appliquée** (story 4.5b,
     `story/4.5b-flux-grappe`) : `ServiceAssocie::new` reçoit le port `Revocations` (troisième
     argument) et appelle `relire_et_verifier_revocations` ; la forme à cinq arguments est
     retirée du noyau. Le binaire partage un seul registre entre `POST /v1/revocations` et le
     service. Tests : `modules/associe/associe-application/tests/revocation.rs` ; mutant
     `M-SEC-001-3`.
