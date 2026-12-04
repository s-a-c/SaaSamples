-- S-339 spike. It reverses `bootstrap.sql` and the test runs, on the author's word only:
--
--   psql -h 127.0.0.1 -p 5445 -U s-a-c -d postgres -X -f database/teardown.sql
--
-- It drops the scratch database, every slot database the framework named after it, and the five
-- roles, which carry the design's own names. Stop the spike's test runs first. A database that a
-- session still uses is left in place and never forced. Its owner's role then stays too.
--
-- `DROP DATABASE` cannot run inside a transaction block, and a `DO` block is one transaction. So
-- the loop is `\gexec`: psql runs each generated statement on its own and continues past one that
-- fails. Run on 2026-12-04, on the author's word.

SELECT format('DROP DATABASE IF EXISTS %I', datname)
FROM pg_database
WHERE datname ~ '^s339_spike(_unit_[0-9]+|_noschema(_unit)?_[0-9]+|_[0-9]+)?$'
ORDER BY datname
\gexec

DROP ROLE IF EXISTS role_migrator;
DROP ROLE IF EXISTS role_platform;
DROP ROLE IF EXISTS role_tenant;
DROP ROLE IF EXISTS role_impersonator;
DROP ROLE IF EXISTS role_auth_bootstrap;
