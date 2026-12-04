-- Claim 4. One tenant-owned table that meets every rule.
CREATE SCHEMA spike_c04_control;

CREATE TABLE spike_c04_control.invoices (
    id        BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    tenant_id BIGINT NOT NULL,
    total     NUMERIC(10, 2) NOT NULL
);

ALTER TABLE spike_c04_control.invoices ENABLE ROW LEVEL SECURITY;
ALTER TABLE spike_c04_control.invoices FORCE ROW LEVEL SECURITY;

CREATE POLICY invoices_tenant ON spike_c04_control.invoices FOR ALL TO role_tenant
    USING (tenant_id = platform.current_tenant());

GRANT SELECT, INSERT, UPDATE, DELETE ON spike_c04_control.invoices TO role_tenant;

SELECT platform.assert_application_isolated('spike_c04_control', ARRAY[]::text[]);
