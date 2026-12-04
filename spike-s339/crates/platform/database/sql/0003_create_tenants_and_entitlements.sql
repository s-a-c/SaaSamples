-- Design 10.3 and 10.7, cut down: the key columns of the four tables `role_auth_bootstrap` reads,
-- and `platform.entitlements` with its range. No column is nullable.

CREATE TABLE platform.tenants (
    id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    uuid          UUID NOT NULL DEFAULT uuidv7(),
    name          TEXT NOT NULL,
    tenant_epoch  BIGINT NOT NULL DEFAULT 1,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE platform.platform_operators (
    id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    uuid          UUID NOT NULL DEFAULT uuidv7(),
    email         TEXT NOT NULL,
    name          TEXT NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE platform.identities (
    id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    uuid          UUID NOT NULL DEFAULT uuidv7(),
    email         TEXT NOT NULL,
    password_hash TEXT NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE platform.tenant_memberships (
    id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    uuid          UUID NOT NULL DEFAULT uuidv7(),
    tenant_id     BIGINT NOT NULL REFERENCES platform.tenants(id),
    identity_id   BIGINT NOT NULL REFERENCES platform.identities(id),
    role          TEXT NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE platform.entitlements (
    id             BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    tenant_id      BIGINT NOT NULL REFERENCES platform.tenants(id),
    application_id TEXT NOT NULL,
    validity       tstzrange NOT NULL,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE EXTENSION IF NOT EXISTS btree_gist;

-- Design 10.7 writes the exclusion constraint with the predicate `WHERE validity @> now()`.
-- PostgreSQL rejects `now()` in an index predicate, because it is not IMMUTABLE. The spike
-- leaves the predicate out, so no two ranges of one Tenant and Application overlap at all.
ALTER TABLE platform.entitlements
    ADD CONSTRAINT entitlements_no_overlap
    EXCLUDE USING gist (tenant_id WITH =, application_id WITH =, validity WITH &&);

-- Design 10.6: every table `role_migrator` owns has `FORCE ROW LEVEL SECURITY`.
ALTER TABLE platform.tenants              ENABLE ROW LEVEL SECURITY;
ALTER TABLE platform.tenants              FORCE ROW LEVEL SECURITY;
ALTER TABLE platform.platform_operators   ENABLE ROW LEVEL SECURITY;
ALTER TABLE platform.platform_operators   FORCE ROW LEVEL SECURITY;
ALTER TABLE platform.identities           ENABLE ROW LEVEL SECURITY;
ALTER TABLE platform.identities           FORCE ROW LEVEL SECURITY;
ALTER TABLE platform.tenant_memberships   ENABLE ROW LEVEL SECURITY;
ALTER TABLE platform.tenant_memberships   FORCE ROW LEVEL SECURITY;
ALTER TABLE platform.entitlements         ENABLE ROW LEVEL SECURITY;
ALTER TABLE platform.entitlements         FORCE ROW LEVEL SECURITY;

CREATE POLICY tenants_tenant        ON platform.tenants            FOR ALL TO role_tenant   USING (id = platform.current_tenant());
CREATE POLICY tenants_platform      ON platform.tenants            FOR ALL TO role_platform USING (true);
CREATE POLICY operators_platform    ON platform.platform_operators FOR ALL TO role_platform USING (true);
CREATE POLICY identities_platform   ON platform.identities         FOR ALL TO role_platform USING (true);
CREATE POLICY memberships_tenant    ON platform.tenant_memberships FOR ALL TO role_tenant   USING (tenant_id = platform.current_tenant());
CREATE POLICY memberships_platform  ON platform.tenant_memberships FOR ALL TO role_platform USING (true);
CREATE POLICY entitlements_tenant   ON platform.entitlements       FOR ALL TO role_tenant   USING (tenant_id = platform.current_tenant());
CREATE POLICY entitlements_platform ON platform.entitlements       FOR ALL TO role_platform USING (true);

-- Not spelled out in the design. `role_auth_bootstrap` reads the four tables "before a lease
-- exists", so no tenant setting is set and a tenant-scoped policy would raise. Without a policy
-- of its own the role reads zero rows, because the tables are `FORCE ROW LEVEL SECURITY`.
CREATE POLICY tenants_auth           ON platform.tenants            FOR SELECT TO role_auth_bootstrap USING (true);
CREATE POLICY operators_auth         ON platform.platform_operators FOR SELECT TO role_auth_bootstrap USING (true);
CREATE POLICY identities_auth        ON platform.identities         FOR SELECT TO role_auth_bootstrap USING (true);
CREATE POLICY memberships_auth       ON platform.tenant_memberships FOR SELECT TO role_auth_bootstrap USING (true);

GRANT SELECT, INSERT, UPDATE, DELETE ON platform.tenants            TO role_tenant, role_platform;
GRANT SELECT, INSERT, UPDATE, DELETE ON platform.platform_operators TO role_platform;
GRANT SELECT, INSERT, UPDATE, DELETE ON platform.identities         TO role_platform;
GRANT SELECT, INSERT, UPDATE, DELETE ON platform.tenant_memberships TO role_tenant, role_platform;
GRANT SELECT                         ON platform.entitlements       TO role_tenant;
GRANT SELECT, INSERT, UPDATE, DELETE ON platform.entitlements       TO role_platform;

-- "key columns only": column-level grants, so a password hash stays out of the bootstrap role.
GRANT SELECT (id, uuid, name)                                ON platform.tenants            TO role_auth_bootstrap;
GRANT SELECT (id, uuid, email)                               ON platform.platform_operators TO role_auth_bootstrap;
GRANT SELECT (id, uuid, email)                               ON platform.identities         TO role_auth_bootstrap;
GRANT SELECT (id, uuid, tenant_id, identity_id, role)        ON platform.tenant_memberships TO role_auth_bootstrap;

-- Design 10.7: `STABLE`, `SECURITY DEFINER`, `search_path` pinned to `pg_catalog, platform`.
-- It reads `platform.entitlements` directly.
CREATE OR REPLACE FUNCTION platform.entitlement_is_open(tenant bigint, application text)
RETURNS boolean
LANGUAGE sql
STABLE
SECURITY DEFINER
SET search_path = pg_catalog, platform
AS $$
    SELECT EXISTS (
        SELECT 1 FROM platform.entitlements e
        WHERE e.tenant_id = $1 AND e.application_id = $2 AND e.validity @> now()
    );
$$;

REVOKE ALL ON FUNCTION platform.entitlement_is_open(bigint, text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION platform.entitlement_is_open(bigint, text) TO role_tenant;
