-- Design 10.8 and Stage 5, `0_platform_0011_create_assert_application_isolated`.
--
-- For each table in the schema it checks five things. `relrowsecurity` and `relforcerowsecurity`
-- are both true. At least one policy exists. Every tenant-owned table has `tenant_id BIGINT NOT
-- NULL`. No column is nullable. `role_tenant` holds the expected grants. On failure it raises
-- one error that lists every unmet condition by table.
--
-- One error for every unmet condition, not one per condition, is what a migration needs: the
-- whole list arrives in the single message that rolls the migration back.
--
-- Found by the spike, claim 4: the lists grow with `array_append`. `problems := problems ||
-- 'text'` does not append. PostgreSQL reads it as text concatenation and then casts the text to
-- `text[]`, and the cast fails with `malformed array literal`.

CREATE OR REPLACE FUNCTION platform.assert_application_isolated(schema text, reference_tables text[])
RETURNS void
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = pg_catalog, pg_temp
AS $$
DECLARE
    table_row    record;
    failures     text[] := ARRAY[]::text[];
    problems     text[];
    nullable     text[];
    is_reference boolean;
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_namespace WHERE nspname = schema) THEN
        RAISE EXCEPTION 'schema "%" does not exist', schema USING ERRCODE = 'undefined_object';
    END IF;

    FOR table_row IN
        SELECT c.oid,
               c.relname,
               c.relrowsecurity,
               c.relforcerowsecurity,
               EXISTS (
                   SELECT 1 FROM pg_policy p WHERE p.polrelid = c.oid
               ) AS has_policy,
               EXISTS (
                   SELECT 1 FROM pg_attribute a
                   WHERE a.attrelid = c.oid AND a.attname = 'tenant_id' AND NOT a.attisdropped
               ) AS has_tenant_id,
               EXISTS (
                   SELECT 1 FROM pg_attribute a
                   WHERE a.attrelid = c.oid AND a.attname = 'tenant_id' AND NOT a.attisdropped
                     AND format_type(a.atttypid, a.atttypmod) = 'bigint'
                     AND a.attnotnull
               ) AS tenant_id_is_bigint_not_null,
               has_table_privilege('role_tenant', c.oid, 'SELECT') AS tenant_can_select,
               has_table_privilege('role_tenant', c.oid, 'INSERT, UPDATE, DELETE') AS tenant_can_write,
               has_table_privilege('role_platform', c.oid, 'INSERT, UPDATE, DELETE') AS platform_can_write
        FROM pg_class c
        JOIN pg_namespace n ON n.oid = c.relnamespace
        WHERE n.nspname = schema AND c.relkind IN ('r', 'p')
        ORDER BY c.relname
    LOOP
        problems := ARRAY[]::text[];
        is_reference := table_row.relname = ANY (reference_tables);

        IF NOT table_row.relrowsecurity THEN
            problems := array_append(problems, 'missing ENABLE ROW LEVEL SECURITY');
        END IF;
        IF NOT table_row.relforcerowsecurity THEN
            problems := array_append(problems, 'missing FORCE ROW LEVEL SECURITY');
        END IF;
        IF NOT table_row.has_policy THEN
            problems := array_append(problems, 'no policy');
        END IF;

        IF is_reference THEN
            -- Design 10.3: a shared reference table is readable by `role_tenant` and writable by
            -- `role_platform`.
            IF NOT table_row.tenant_can_select THEN
                problems := array_append(problems, 'role_tenant lacks SELECT');
            END IF;
            IF NOT table_row.platform_can_write THEN
                problems := array_append(problems, 'role_platform lacks INSERT, UPDATE, DELETE');
            END IF;
        ELSE
            IF NOT table_row.has_tenant_id THEN
                problems := array_append(problems, 'missing tenant_id');
            ELSIF NOT table_row.tenant_id_is_bigint_not_null THEN
                problems := array_append(problems, 'tenant_id is not BIGINT NOT NULL');
            END IF;
            IF NOT table_row.tenant_can_select THEN
                problems := array_append(problems, 'role_tenant lacks SELECT');
            END IF;
            IF NOT table_row.tenant_can_write THEN
                problems := array_append(problems, 'role_tenant lacks INSERT, UPDATE, DELETE');
            END IF;
        END IF;

        SELECT array_agg(a.attname ORDER BY a.attnum)
          INTO nullable
          FROM pg_attribute a
         WHERE a.attrelid = table_row.oid
           AND a.attnum > 0
           AND NOT a.attisdropped
           AND NOT a.attnotnull;

        IF nullable IS NOT NULL THEN
            problems := array_append(problems, 'nullable columns [' || array_to_string(nullable, ', ') || ']');
        END IF;

        IF cardinality(problems) > 0 THEN
            failures := array_append(
                failures,
                schema || '.' || table_row.relname || ': ' || array_to_string(problems, '; ')
            );
        END IF;
    END LOOP;

    IF cardinality(failures) > 0 THEN
        RAISE EXCEPTION 'schema "%" is not isolated: %', schema, array_to_string(failures, ' | ')
            USING ERRCODE = 'check_violation';
    END IF;
END;
$$;

REVOKE ALL ON FUNCTION platform.assert_application_isolated(text, text[]) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION platform.assert_application_isolated(text, text[]) TO role_migrator;
