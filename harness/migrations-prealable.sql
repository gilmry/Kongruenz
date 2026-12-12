-- Préalable du rejeu des migrations (plancher « migrations réversibles ») : les rôles du cluster,
-- qu'un pg_dump de base ne voit pas. `kongruenz_app` est le rôle applicatif que la migration
-- 0001_audit de kongruenz-postgres suppose créé avant elle (A-9 ; nom encore marqué à
-- l'inventaire, n° 103). Sans connexion : le rejeu ne s'en sert que comme cible des GRANT.
CREATE ROLE kongruenz_app NOLOGIN;
