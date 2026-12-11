# ADR-012 — Seul l'identifiant de jeton voyage ; habilitations ; plafond le plus strict

## Statut

Accepté par le PO (Gilles) le 2026-12-11, sur proposition de l'architecte du 2026-12-10.

## Date

2026-12-10.

## Contexte

Lot 4 : jetons Keycloak courts ; seul l'identifiant voyage ; le récepteur vérifie signature, portée et niveau ; le plafond le plus strict l'emporte. Règle de la lettre : un agent ne consent, n'accepte ni ne signe jamais seul.

## Décision proposée

1. L'adaptateur HTTP vérifie le jeton (RS256, JWKS du royaume, `iss`, `aud`, `exp`, `nbf`) et dépose une `Habilitation` (sujet, nature d'acteur, rôle, portées, niveau, `exp`) sous le `jti` dans le port `Habilitations`.
2. L'enveloppe ne porte que `jeton_id` (= `jti`). Le gestionnaire relit l'habilitation par `jti` et la revérifie au moment du traitement (expiration, portée, niveau). Une habilitation absente vaut refus.
3. Plafond effectif = `min(plafond du rôle, plafond de l'entité)`.
4. La nature d'acteur (`Personne`, `Agent`, `Service`) vient d'un attribut du client Keycloak ; les commandes Proposer, Consentir, Objecter, Signaler et DeciderEscalade exigent `Personne`, vérifié dans le domaine.
5. Les noms exacts des claims (`acr`, portées, nature) se fixent dans la configuration du royaume versionnée `[hypothèse à valider]`.

## Alternatives écartées

- **Transporter les droits dans l'enveloppe** : le récepteur ferait confiance à l'émetteur ; contraire au lot 4.
- **Introspection Keycloak à chaque commande** : un appel réseau de plus et Keycloak devient un passage obligé.

## Conséquences

Le registre d'habilitations est en mémoire du processus pour la tranche : un passage à plusieurs processus (bus à broker) exigera de le revoir ; c'est hors tranche et tracé ici.

## Amendement du 2026-12-11 (décision du PO sur I-2 du validateur)

Le PO a choisi un **port de révocation** plutôt que de s'en remettre à la seule durée courte. Port `Revocations` du noyau, alimenté par la déconnexion back-channel de Keycloak reçue sur `POST /v1/revocations` ; le gestionnaire refuse (`jeton_revoque`) une habilitation dont le sujet ou la session est révoqué. Mécanisme Keycloak `[à confirmer]` avant la story 1.10. Durée de vie des jetons d'accès : 5 minutes `[hypothèse à valider]`.
