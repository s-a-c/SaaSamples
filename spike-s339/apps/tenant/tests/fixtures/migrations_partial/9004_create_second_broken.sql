CREATE SCHEMA spike_c04_second;

CREATE TABLE spike_c04_second.carts (
    id          BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    tenant_code TEXT
);

SELECT platform.assert_application_isolated('spike_c04_second', ARRAY[]::text[]);
