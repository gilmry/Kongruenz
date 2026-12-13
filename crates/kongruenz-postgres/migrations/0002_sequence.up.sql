-- Story 4.5b — séquence globale des entrées d'audit : l'ordre dans lequel la vue lit les faits
-- (`GET /v1/faits`, reconstruction de la projection au démarrage). Schéma PROPOSÉ (A-9) ;
-- appliqué aux bases de test éphémères et à la base de l'OS de la grappe de dev (données
-- fictives, attente-4.5 E-7).
-- Colonne d'identité : le rôle applicatif n'a besoin d'aucun droit sur sa séquence (INSERT sur la
-- table suffit), et ne peut pas l'écrire lui-même (GENERATED ALWAYS).
-- Limite : une séquence est tirée à l'insertion, pas au commit ; deux écritures concurrentes
-- peuvent devenir visibles hors de l'ordre de leurs séquences `[à confirmer : lecture de la vue
-- sous écritures concurrentes]`.
ALTER TABLE audit_entrees ADD COLUMN sequence BIGINT GENERATED ALWAYS AS IDENTITY;
ALTER TABLE audit_entrees ADD CONSTRAINT audit_entrees_sequence UNIQUE (sequence);
