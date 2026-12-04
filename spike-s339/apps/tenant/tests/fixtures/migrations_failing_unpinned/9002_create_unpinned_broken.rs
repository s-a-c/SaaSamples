//! Claim 4, the other parameter. The function takes a connection, so the framework runs it
//! without a transaction and records nothing after the guard raises.
//!
//! The statements go one at a time. One string with several statements is one simple query, and
//! PostgreSQL runs that as one implicit transaction, which rolls the whole string back.

use laravel::db::AnyConnection;

const STATEMENTS: [&str; 3] = [
    "CREATE SCHEMA spike_c04_unpinned",
    "CREATE TABLE spike_c04_unpinned.carts (
        id          BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
        tenant_code TEXT,
        total       NUMERIC(10, 2)
    )",
    "SELECT platform.assert_application_isolated('spike_c04_unpinned', ARRAY[]::text[])",
];

pub async fn migrate(connection: &AnyConnection) -> laravel::Result<()> {
    for statement in STATEMENTS {
        connection.query(statement).unprepared().await?;
    }

    Ok(())
}
