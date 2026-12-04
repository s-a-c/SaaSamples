//! Claim 5: `refresh_database()` pins every non-default connection into one outer transaction.
//! The claim expects a read lease to fail inside the savepoints, and one role not to see another
//! role's write.
//!
//! Every test here builds the default test application, `app::testing::create`, which calls
//! `refresh_database()` with the five named connections registered.
//!
//! On a pinned connection the framework runs an application transaction as a savepoint. It opens
//! `SAVEPOINT laravel_checkout` at every checkout and releases it at release. PostgreSQL ends
//! `SET TRANSACTION READ ONLY` with the savepoint it ran in, and keeps a setting that
//! `set_config(..., true)` set.

mod common;

use std::time::Duration;

use app::connections::Role;
use app::lease::{LeaseRunner, Scope};
use app::testing;
use laravel::db::{self, sqlx::Postgres, Connection, Transaction};
use laravel::Result;

fn record(test: &str) {
    app::order::record(test);
}

async fn named(role: Role) -> Result<Connection<Postgres>> {
    db::connection_for::<Postgres>(role.connection_name())
}

async fn note(tx: &mut Transaction<'_, Postgres>, tenant: i64, body: &'static str) -> Result<()> {
    tx.query("INSERT INTO demo.notes (tenant_id, body) VALUES ($1, $2)")
        .bind(tenant)
        .bind(body)
        .statement()
        .await
        .map(|_| ())
}

#[laravel::test(app = app::testing::create)]
async fn the_default_connection_runs_on_a_slot_database() -> Result<()> {
    record("c05::the_default_connection_runs_on_a_slot_database");

    let slot = testing::slot_database().await;

    println!("the default connection runs on {slot}");

    assert!(slot.starts_with("s339_spike_"), "a numbered slot: {slot}");

    Ok(())
}

#[laravel::test(app = app::testing::create)]
async fn a_named_role_connection_stays_on_the_configured_database() -> Result<()> {
    record("c05::a_named_role_connection_stays_on_the_configured_database");

    let slot = testing::slot_database().await;
    let mut databases = Vec::new();

    for role in Role::ALL {
        let connection = named(role).await?;
        let database = testing::text(&connection, "SELECT current_database()::text").await?.expect("a row");

        println!("{} runs on {database}", role.connection_name());
        databases.push(database);
    }

    assert_eq!(databases[0], slot, "the default connection moved to the slot");
    assert!(databases[1..].iter().all(|database| database == "s339_spike"), "{databases:?}");

    Ok(())
}

#[laravel::test(app = app::testing::create)]
async fn a_named_connection_is_one_open_transaction() -> Result<()> {
    record("c05::a_named_connection_is_one_open_transaction");

    let log = testing::logged();
    let tenant = named(Role::Tenant).await?;

    let first = testing::text(&tenant, "SELECT pg_current_xact_id()::text").await?;
    let second = testing::text(&tenant, "SELECT pg_current_xact_id()::text").await?;

    let ordinary = testing::role_connection(Role::Tenant).await?;

    let alone = testing::text(&ordinary, "SELECT pg_current_xact_id()::text").await?;
    let alone_again = testing::text(&ordinary, "SELECT pg_current_xact_id()::text").await?;

    let log = testing::log_so_far(&log);

    println!("QUERY LOG");
    for (connection, sql, joined) in &log {
        println!("  {connection}: {sql}  [the framework says it joined a transaction: {joined}]");
    }
    println!("named connection: {first:?} then {second:?}. ordinary connection: {alone:?} then {alone_again:?}");

    assert_eq!(first, second, "two separate statements on the named connection share one transaction");
    assert_ne!(alone, alone_again, "on an ordinary connection each statement is its own transaction");

    // The log does not show the pin. The framework's own flag says these queries joined no
    // transaction, and no `BEGIN` or `SAVEPOINT` line is logged.
    assert!(log.iter().filter(|(connection, _, _)| connection == "pgsql_tenant").all(|(_, _, joined)| !*joined));

    Ok(())
}

#[laravel::test(app = app::testing::create)]
async fn a_read_lease_is_read_only_inside_itself_and_writable_after() -> Result<()> {
    record("c05::a_read_lease_is_read_only_inside_itself_and_writable_after");

    let fixture = common::fixture("c05 read lease", 1).await?;
    let runner = LeaseRunner::new(named(Role::Tenant).await?);
    let scope = Scope::new(fixture.open, "demo");

    let mode_inside = runner
        .read(&scope, async |tx: &mut Transaction<'_, Postgres>| {
            tx.query("SHOW transaction_read_only").scalar::<String>().await
        })
        .await?;
    let write_inside = runner
        .read(&scope, async |tx: &mut Transaction<'_, Postgres>| note(tx, fixture.open, "a write inside a read lease").await)
        .await;
    let mode_after = testing::text(&runner.connection(), "SHOW transaction_read_only").await?;
    let write_after = runner
        .write(&scope, async |tx: &mut Transaction<'_, Postgres>| note(tx, fixture.open, "a write after a read lease").await)
        .await;

    let refused = write_inside.as_ref().err().map(|error| format!("{error:#}")).unwrap_or_default();

    println!("READ-ONLY INSIDE THE READ LEASE: {mode_inside:?}. AFTER IT: {mode_after:?}");
    println!("A WRITE INSIDE THE READ LEASE\n{refused}");
    println!("A WRITE AFTER THE READ LEASE: {}", if write_after.is_ok() { "it ran" } else { "it failed" });

    assert_eq!(mode_inside.as_deref(), Some("on"), "the read lease is read-only");
    assert!(write_inside.is_err(), "a write inside the read lease is refused");
    assert!(refused.contains("read-only transaction"), "{refused}");
    assert_eq!(mode_after.as_deref(), Some("off"), "the read-only mode ended with the lease's savepoint");
    assert!(write_after.is_ok(), "the pinned connection is writable again");

    fixture.remove().await?;

    Ok(())
}

#[laravel::test(app = app::testing::create)]
async fn a_write_leases_tenant_stays_on_the_connection() -> Result<()> {
    record("c05::a_write_leases_tenant_stays_on_the_connection");

    let fixture = common::fixture("c05 write lease", 1).await?;
    let tenant = named(Role::Tenant).await?;
    let runner = LeaseRunner::new(tenant.clone());
    let scope = Scope::new(fixture.open, "demo");
    let open = fixture.open.to_string();

    let inside = runner
        .write(&scope, async |tx: &mut Transaction<'_, Postgres>| {
            tx.query("SELECT current_setting('app.tenant_id', true) AS setting").scalar::<String>().await
        })
        .await?;
    let after = testing::text(&tenant, "SELECT current_setting('app.tenant_id', true)").await?;

    println!("TENANT INSIDE THE LEASE: {inside:?}. AFTER THE LEASE: {after:?}");

    assert_eq!(inside.as_deref(), Some(open.as_str()));
    assert_eq!(after.as_deref(), Some(open.as_str()), "the Tenant stays after the lease ended");

    fixture.remove().await?;

    Ok(())
}

#[laravel::test(app = app::testing::create)]
async fn one_connection_cannot_see_what_the_pinned_connection_wrote() -> Result<()> {
    record("c05::one_connection_cannot_see_what_the_pinned_connection_wrote");

    let pinned = named(Role::Platform).await?;

    pinned
        .query("INSERT INTO platform.tenants (name) VALUES ('c05 pinned write')")
        .statement()
        .await?;

    let other = app::connections::ordinary(Role::Platform, app::config::database::DATABASE)?;

    let seen_by_other = testing::text(&other, "SELECT count(*)::text FROM platform.tenants WHERE name = 'c05 pinned write'").await?;
    let seen_by_writer = testing::text(&pinned, "SELECT count(*)::text FROM platform.tenants WHERE name = 'c05 pinned write'").await?;

    println!("ANOTHER CONNECTION OF THE SAME ROLE SEES: {seen_by_other:?}. THE PINNED CONNECTION SEES: {seen_by_writer:?}");

    assert_eq!(seen_by_other.as_deref(), Some("0"), "the write is open in the pin's transaction, so no other connection sees it");
    assert_eq!(seen_by_writer.as_deref(), Some("1"));

    Ok(())
}

#[laravel::test(app = app::testing::create)]
async fn the_role_timeout_replaces_the_pinned_connection_and_loses_its_writes() -> Result<()> {
    record("c05::the_role_timeout_replaces_the_pinned_connection_and_loses_its_writes");

    let platform = named(Role::Platform).await?;
    let count = "SELECT count(*)::text FROM platform.tenants WHERE name = 'c05 written before the timeout'";

    let timeout = testing::text(&platform, "SELECT current_setting('idle_in_transaction_session_timeout')").await?;
    let before = testing::text(&platform, "SELECT pg_backend_pid()::text").await?;

    platform
        .query("INSERT INTO platform.tenants (name) VALUES ('c05 written before the timeout')")
        .statement()
        .await?;
    let seen_before = testing::text(&platform, count).await?;

    tokio::time::sleep(Duration::from_millis(3_500)).await;

    let after = testing::text(&platform, "SELECT pg_backend_pid()::text").await;
    let seen_after = testing::text(&platform, count).await?;
    let first = testing::text(&platform, "SELECT pg_current_xact_id()::text").await?;
    let second = testing::text(&platform, "SELECT pg_current_xact_id()::text").await?;

    platform
        .query("INSERT INTO platform.tenants (name) VALUES ('c05 written after the timeout')")
        .statement()
        .await?;
    let other = app::connections::ordinary(Role::Platform, app::config::database::DATABASE)?;
    let seen_by_other = testing::text(&other, "SELECT count(*)::text FROM platform.tenants WHERE name = 'c05 written after the timeout'").await?;

    println!("TIMEOUT SETTING: {timeout:?}. PID BEFORE: {before:?}.");
    println!("ROWS SEEN BEFORE THE TIMEOUT: {seen_before:?}. PID AFTER 3.5 S: {after:?}. ERROR: {}", after.as_ref().err().map(|error| format!("{error:#}")).unwrap_or_default());
    println!("ROWS SEEN AFTER THE TIMEOUT: {seen_after:?}. TRANSACTION IDS AFTER: {first:?} THEN {second:?}.");
    println!("A WRITE AFTER THE TIMEOUT, SEEN BY ANOTHER CONNECTION: {seen_by_other:?}.");

    assert_eq!(timeout.as_deref(), Some("2s"));
    assert_eq!(seen_before.as_deref(), Some("1"));
    assert_ne!(after?, before, "a new backend answers");
    assert_eq!(seen_after.as_deref(), Some("0"), "the write from before the timeout is gone, and no error said so");
    assert_eq!(first, second, "the new backend is pinned again");
    assert_eq!(seen_by_other.as_deref(), Some("0"), "a write after the timeout is still open in the pin's transaction");

    Ok(())
}
