-- Claim 4. The schema is its own, so the tables of other tests cannot trip the guard.
CREATE SCHEMA spike_c04;

-- No row security at all, no policy, no tenant_id, two nullable columns, and no grant.
CREATE TABLE spike_c04.carts (
    id          BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    tenant_code TEXT,
    total       NUMERIC(10, 2)
);

-- Row security enabled but not forced, a policy, a nullable tenant_id of the wrong type, and no
-- grant.
CREATE TABLE spike_c04.orders (
    id       BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    tenant_id INT,
    note     TEXT
);

ALTER TABLE spike_c04.orders ENABLE ROW LEVEL SECURITY;

CREATE POLICY orders_tenant ON spike_c04.orders FOR ALL TO role_tenant
    USING (tenant_id = platform.current_tenant());

SELECT platform.assert_application_isolated('spike_c04', ARRAY[]::text[]);
