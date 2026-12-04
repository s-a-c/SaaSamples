CREATE SCHEMA spike_c04_first;

CREATE TABLE spike_c04_first.invoices (
    id        BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    tenant_id BIGINT NOT NULL,
    total     NUMERIC(10, 2) NOT NULL
);

ALTER TABLE spike_c04_first.invoices ENABLE ROW LEVEL SECURITY;
ALTER TABLE spike_c04_first.invoices FORCE ROW LEVEL SECURITY;

CREATE POLICY invoices_tenant ON spike_c04_first.invoices FOR ALL TO role_tenant
    USING (tenant_id = platform.current_tenant());

GRANT SELECT, INSERT, UPDATE, DELETE ON spike_c04_first.invoices TO role_tenant;

SELECT platform.assert_application_isolated('spike_c04_first', ARRAY[]::text[]);
