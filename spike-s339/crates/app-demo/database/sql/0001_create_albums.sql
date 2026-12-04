-- Design 10.3, Stage 6: one Application schema with a tenant-owned table, written as
-- `tenant_table!` would emit it. Every column is `NOT NULL`.

CREATE TABLE demo.albums (
    id         BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    uuid       UUID NOT NULL DEFAULT uuidv7(),
    tenant_id  BIGINT NOT NULL REFERENCES platform.tenants(id),
    title      TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

ALTER TABLE demo.albums ENABLE ROW LEVEL SECURITY;
ALTER TABLE demo.albums FORCE ROW LEVEL SECURITY;

-- Design 10.7, the Tenant clause, for `role_tenant`: the Tenant matches and has an open
-- Entitlement for this Application.
CREATE POLICY albums_tenant ON demo.albums FOR ALL TO role_tenant
    USING (
        tenant_id = platform.current_tenant()
        AND platform.entitlement_is_open(platform.current_tenant(), 'demo')
    );

-- Design 10.7, the Impersonation clause, for `role_impersonator`: `app.impersonation_grant_id`
-- names an unexpired grant covering this Tenant and Application.
CREATE POLICY albums_impersonation ON demo.albums FOR SELECT TO role_impersonator
    USING (
        platform.impersonation_allows(
            NULLIF(current_setting('app.impersonation_grant_id', true), '')::bigint,
            tenant_id,
            'demo'
        )
    );

-- Design 10.6: `role_tenant` has DML on all Application tables. `role_impersonator` has `SELECT`
-- only. `role_platform` has no grant at all, which is the Platform-versus-Tenant boundary.
GRANT SELECT, INSERT, UPDATE, DELETE ON demo.albums TO role_tenant;
GRANT SELECT ON demo.albums TO role_impersonator;

-- A probe for claim 1, not design text. The same table with only the per-row clause in its
-- policy, to see whether an empty table still fails loud when no lease is open.
CREATE TABLE demo.notes (
    id         BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    uuid       UUID NOT NULL DEFAULT uuidv7(),
    tenant_id  BIGINT NOT NULL REFERENCES platform.tenants(id),
    body       TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

ALTER TABLE demo.notes ENABLE ROW LEVEL SECURITY;
ALTER TABLE demo.notes FORCE ROW LEVEL SECURITY;

CREATE POLICY notes_tenant ON demo.notes FOR ALL TO role_tenant
    USING (tenant_id = platform.current_tenant());

GRANT SELECT, INSERT, UPDATE, DELETE ON demo.notes TO role_tenant;

-- Design 10.3: a shared reference table has no `tenant_id`. It is readable by `role_tenant` and
-- writable by `role_platform`.
CREATE TABLE demo.genres (
    id         BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    uuid       UUID NOT NULL DEFAULT uuidv7(),
    name       TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

ALTER TABLE demo.genres ENABLE ROW LEVEL SECURITY;
ALTER TABLE demo.genres FORCE ROW LEVEL SECURITY;

CREATE POLICY genres_tenant   ON demo.genres FOR SELECT TO role_tenant   USING (true);
CREATE POLICY genres_platform ON demo.genres FOR ALL    TO role_platform USING (true);

GRANT SELECT ON demo.genres TO role_tenant;
GRANT SELECT, INSERT, UPDATE, DELETE ON demo.genres TO role_platform;

-- Design 10.8: every migration that creates or changes a table in an Application schema ends
-- with a call to the guard.
SELECT platform.assert_application_isolated('demo', ARRAY['genres']::text[]);
