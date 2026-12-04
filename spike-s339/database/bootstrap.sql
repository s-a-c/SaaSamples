-- S-339 spike, 2026-12-03. Run once by the superuser against the Postgres.app 19 server:
--
--   psql -h 127.0.0.1 -p 5445 -U s-a-c -d postgres -X -f database/bootstrap.sql
--
-- It makes the cluster-level objects the design gives `scripts/roles.sql`, then one scratch
-- database. No password is set. This server trusts loopback connections (pg_hba_file_rules).
-- `teardown.sql` reverses it on the author's word.

-- Design 10.6 names five roles. `NOBYPASSRLS` is the default and is written out anyway.
DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'role_migrator') THEN
        CREATE ROLE role_migrator LOGIN NOBYPASSRLS;
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'role_platform') THEN
        CREATE ROLE role_platform LOGIN NOBYPASSRLS;
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'role_tenant') THEN
        CREATE ROLE role_tenant LOGIN NOBYPASSRLS;
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'role_impersonator') THEN
        CREATE ROLE role_impersonator LOGIN NOBYPASSRLS;
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'role_auth_bootstrap') THEN
        CREATE ROLE role_auth_bootstrap LOGIN NOBYPASSRLS;
    END IF;
END
$$;

-- Design 10.5 "Hygiene": each runtime role carries three timeouts. The design gives no values.
-- The spike uses two seconds for the first, so a test can watch a wedged lease end inside
-- PostgreSQL without waiting long.
ALTER ROLE role_platform       SET idle_in_transaction_session_timeout = '2s';
ALTER ROLE role_platform       SET lock_timeout = '3s';
ALTER ROLE role_platform       SET statement_timeout = '15s';

ALTER ROLE role_tenant         SET idle_in_transaction_session_timeout = '2s';
ALTER ROLE role_tenant         SET lock_timeout = '3s';
ALTER ROLE role_tenant         SET statement_timeout = '15s';

ALTER ROLE role_impersonator   SET idle_in_transaction_session_timeout = '2s';
ALTER ROLE role_impersonator   SET lock_timeout = '3s';
ALTER ROLE role_impersonator   SET statement_timeout = '15s';

ALTER ROLE role_auth_bootstrap SET idle_in_transaction_session_timeout = '2s';
ALTER ROLE role_auth_bootstrap SET lock_timeout = '3s';
ALTER ROLE role_auth_bootstrap SET statement_timeout = '15s';

-- Found by the spike, claims 5 and 6. `refresh_database()` creates each slot database as the
-- user of the default connection. The design does not grant this to `role_migrator`.
ALTER ROLE role_migrator CREATEDB;

-- The one scratch database. `role_migrator` owns it, as it owns a slot database the framework
-- creates, so `CREATE SCHEMA` works the same way in both.
SELECT 'CREATE DATABASE s339_spike OWNER role_migrator'
WHERE NOT EXISTS (SELECT 1 FROM pg_database WHERE datname = 's339_spike')
\gexec
