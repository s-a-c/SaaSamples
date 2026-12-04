-- Design Stage 5, `0_platform_0009_create_impersonation`, cut down.

CREATE TABLE platform.impersonation_grants (
    id             BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    operator_id    BIGINT NOT NULL,
    tenant_id      BIGINT NOT NULL REFERENCES platform.tenants(id),
    application_id TEXT NOT NULL,
    reason_code    TEXT NOT NULL,
    expires_at     TIMESTAMPTZ NOT NULL,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- "A revoked grant is a row in `platform.impersonation_revocations`, not a nullable column."
CREATE TABLE platform.impersonation_revocations (
    grant_id    BIGINT PRIMARY KEY REFERENCES platform.impersonation_grants(id),
    reason_code TEXT NOT NULL,
    revoked_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

ALTER TABLE platform.impersonation_grants      ENABLE ROW LEVEL SECURITY;
ALTER TABLE platform.impersonation_grants      FORCE ROW LEVEL SECURITY;
ALTER TABLE platform.impersonation_revocations ENABLE ROW LEVEL SECURITY;
ALTER TABLE platform.impersonation_revocations FORCE ROW LEVEL SECURITY;

CREATE POLICY grants_platform      ON platform.impersonation_grants      FOR ALL    TO role_platform      USING (true);
CREATE POLICY grants_impersonator  ON platform.impersonation_grants      FOR SELECT TO role_impersonator USING (true);
CREATE POLICY revocations_platform ON platform.impersonation_revocations FOR ALL    TO role_platform      USING (true);
CREATE POLICY revocations_impersonator ON platform.impersonation_revocations FOR SELECT TO role_impersonator USING (true);

GRANT SELECT, INSERT, UPDATE, DELETE ON platform.impersonation_grants      TO role_platform;
GRANT SELECT                         ON platform.impersonation_grants      TO role_impersonator;
GRANT SELECT, INSERT, UPDATE, DELETE ON platform.impersonation_revocations TO role_platform;
GRANT SELECT                         ON platform.impersonation_revocations TO role_impersonator;

-- Design Stage 5: "checks expiry against `now()`". `grant_id` is the setting
-- `app.impersonation_grant_id`. The design names the parameter `grant`, which is a reserved word
-- in PostgreSQL, so the signature as written does not parse.
CREATE OR REPLACE FUNCTION platform.impersonation_allows(grant_id bigint, tenant bigint, application text)
RETURNS boolean
LANGUAGE sql
STABLE
SECURITY DEFINER
SET search_path = pg_catalog, platform
AS $$
    SELECT EXISTS (
        SELECT 1
        FROM platform.impersonation_grants g
        WHERE g.id = grant_id
          AND g.tenant_id = tenant
          AND g.application_id = application
          AND g.expires_at > now()
          AND NOT EXISTS (
              SELECT 1 FROM platform.impersonation_revocations r WHERE r.grant_id = g.id
          )
    );
$$;

REVOKE ALL ON FUNCTION platform.impersonation_allows(bigint, bigint, text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION platform.impersonation_allows(bigint, bigint, text) TO role_impersonator;
