-- Design Stage 1 gives this to `scripts/schemas.sql`, run by hand on the one real database.
-- A slot database of `refresh_database()` is new and empty, and no script runs against it.
-- The spike makes the schemas here, so the real database and every slot get the same ones.
CREATE SCHEMA IF NOT EXISTS platform;
CREATE SCHEMA IF NOT EXISTS demo;

GRANT USAGE ON SCHEMA platform, demo
    TO role_platform, role_tenant, role_impersonator, role_auth_bootstrap;
