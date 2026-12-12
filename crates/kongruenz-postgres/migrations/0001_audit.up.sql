-- Story 1.7 — magasin d'audit en ajout seul et messages traités (ADR-011 § 3).
-- Schéma PROPOSÉ (A-9) : appliqué seulement à des bases de test éphémères.
-- Propriétaire : le rôle qui joue la migration (administration). Le rôle applicatif
-- `kongruenz_app` [à confirmer] doit exister avant ; il ne reçoit que SELECT et INSERT.

CREATE TABLE audit_entrees (
    flux_type      TEXT   NOT NULL,
    flux_id        UUID   NOT NULL,
    version        BIGINT NOT NULL CHECK (version >= 1),
    message_id     UUID   NOT NULL,
    -- Octets tels quels (jamais JSONB, qui réécrit) : l'enveloppe en JSON, la charge fermée.
    enveloppe      BYTEA  NOT NULL,
    charge         BYTEA  NOT NULL,
    hash_charge    BYTEA  NOT NULL CHECK (octet_length(hash_charge) = 32),
    hash_precedent BYTEA  NOT NULL CHECK (octet_length(hash_precedent) = 32),
    hash_entree    BYTEA  NOT NULL CHECK (octet_length(hash_entree) = 32),
    cle_id         TEXT   NOT NULL,
    signature      BYTEA  NOT NULL,
    CONSTRAINT audit_entrees_flux_version UNIQUE (flux_type, flux_id, version),
    CONSTRAINT audit_entrees_message UNIQUE (message_id)
);

CREATE TABLE messages_traites (
    message_id UUID  NOT NULL,
    resultat   BYTEA NOT NULL,
    CONSTRAINT messages_traites_message PRIMARY KEY (message_id)
);

REVOKE ALL ON audit_entrees, messages_traites FROM PUBLIC;
GRANT SELECT, INSERT ON audit_entrees, messages_traites TO kongruenz_app;
