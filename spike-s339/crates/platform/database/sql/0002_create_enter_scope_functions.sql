-- Design Stage 2, `0_platform_0001_create_enter_scope_functions`. Both functions are
-- `SECURITY DEFINER` with `search_path` pinned, as the design's row says.

-- The second reads `current_setting('app.tenant_id', true)` and raises, naming the setting,
-- when it is empty. It does not cast to a zero UUID and does not return no rows.
CREATE OR REPLACE FUNCTION platform.current_tenant()
RETURNS bigint
LANGUAGE plpgsql
STABLE
SECURITY DEFINER
SET search_path = pg_catalog, platform
AS $$
BEGIN
    IF current_setting('app.tenant_id', true) = '' THEN
        RAISE EXCEPTION 'app.tenant_id is empty: no lease is open'
            USING ERRCODE = 'raise_exception';
    END IF;

    RETURN current_setting('app.tenant_id')::bigint;
END;
$$;

-- The first writes each setting with `set_config(..., true)`, so it cannot outlive the
-- transaction. `application` is NULL in a TenantScopeLease.
CREATE OR REPLACE FUNCTION platform.enter_tenant_scope(tenant bigint, application text, actor uuid)
RETURNS void
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = pg_catalog, platform
AS $$
BEGIN
    PERFORM set_config('app.tenant_id', tenant::text, true);
    PERFORM set_config('app.application_id', COALESCE(application, ''), true);
    PERFORM set_config('app.actor_id', COALESCE(actor::text, ''), true);
END;
$$;

-- "EXECUTE is granted to `role_tenant` only."
REVOKE ALL ON FUNCTION platform.enter_tenant_scope(bigint, text, uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION platform.enter_tenant_scope(bigint, text, uuid) TO role_tenant;

REVOKE ALL ON FUNCTION platform.current_tenant() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION platform.current_tenant() TO role_tenant;
