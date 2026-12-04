//! Claim 6: a custom `test_app()` can build the runtime-role connections as ordinary connections
//! on the leased slot database. The production lease runner and connection selection then run
//! under test, with only the database name substituted.
//!
//! `app::testing::test_app` is the factory the claim names. The tests use `#[laravel::test(app =
//! app::testing::test_app)]`, so the file exercises the attribute path the design describes.

mod common;

use app::connections::Role;
use app::lease::{LeaseRunner, Scope};
use app::testing;
use laravel::config::database::{ConnectionConfig, Source};
use laravel::db::{self, sqlx::Postgres, Transaction};
use laravel::Application;
use laravel::Result;

fn record(test: &str) {
    app::order::record(test);
}

#[laravel::test(app = app::testing::test_app)]
async fn the_default_connections_configuration_keeps_the_configured_database() -> Result<()> {
    record("c06::the_default_connections_configuration_keeps_the_configured_database");

    let slot = testing::slot_database().await;
    // The URL holds a role name and no password. This server trusts loopback connections.
    let configured = match db::connection_for::<Postgres>("pgsql_migrator")?.configuration().source.clone() {
        Source::Url(url) => url,
        _ => "typed options".to_owned(),
    };

    println!("THE SLOT: {slot}. THE DEFAULT CONNECTION'S CONFIGURATION NAMES: {configured}");

    assert!(!configured.contains(&slot), "the slot's name is not in any configuration a factory can read");

    Ok(())
}

#[laravel::test(app = app::testing::test_app)]
async fn a_role_connection_on_the_slot_is_an_ordinary_connection() -> Result<()> {
    record("c06::a_role_connection_on_the_slot_is_an_ordinary_connection");

    let slot = testing::slot_database().await;
    let mut states = Vec::new();

    for role in [Role::Platform, Role::Tenant, Role::Impersonator, Role::AuthBootstrap] {
        let connection = testing::role_connection(role).await?;
        let database = testing::text(&connection, "SELECT current_database()::text").await?;
        let user = testing::text(&connection, "SELECT current_user").await?;
        let first = testing::text(&connection, "SELECT pg_current_xact_id()::text").await?;
        let second = testing::text(&connection, "SELECT pg_current_xact_id()::text").await?;

        println!("{} on {database:?} as {user:?}: transaction ids {first:?} then {second:?}", connection.name());
        states.push((database, user, first == second));
    }

    assert!(states.iter().all(|(database, _, _)| database.as_deref() == Some(slot.as_str())), "{states:?}");
    assert_eq!(
        states.iter().map(|(_, user, _)| user.clone()).collect::<Vec<_>>(),
        [Some("role_platform".to_owned()), Some("role_tenant".to_owned()), Some("role_impersonator".to_owned()), Some("role_auth_bootstrap".to_owned())]
    );
    assert!(states.iter().all(|(_, _, one)| !one), "each statement is its own transaction");

    Ok(())
}

#[laravel::test(app = app::testing::test_app)]
async fn the_slot_holds_the_migrated_schema_for_every_role() -> Result<()> {
    record("c06::the_slot_holds_the_migrated_schema_for_every_role");

    let tenant = testing::role_connection(Role::Tenant).await?;
    let schemas = testing::text(&tenant, "SELECT count(*)::text FROM pg_namespace WHERE nspname IN ('platform', 'demo')").await?;
    let tables = testing::text(&tenant, "SELECT count(*)::text FROM pg_tables WHERE schemaname IN ('platform', 'demo')").await?;
    let tenant_on_migrations = testing::text(&tenant, "SELECT count(*)::text FROM public.migrations").await;

    let migrator = app::connections::ordinary(Role::Migrator, &testing::slot_database().await)?;
    let migrations = testing::text(&migrator, "SELECT count(*)::text FROM public.migrations").await?;

    println!("SCHEMAS IN THE SLOT: {schemas:?}. TABLES: {tables:?}. RECORDED MIGRATIONS: {migrations:?}.");
    println!("THE TENANT ROLE ON public.migrations: {}", tenant_on_migrations.as_ref().err().map(|error| format!("{error:#}")).unwrap_or_default());

    assert_eq!(schemas.as_deref(), Some("2"), "an ordinary connection sees the committed migrations of the slot");
    assert_eq!(migrations.as_deref(), Some("7"));

    Ok(())
}

#[laravel::test(app = app::testing::test_app)]
async fn the_production_lease_runner_runs_on_the_slot() -> Result<()> {
    record("c06::the_production_lease_runner_runs_on_the_slot");

    let slot = testing::slot_database().await;
    let fixture = common::fixture_in(&slot, "c06 lease", 3).await?;
    let connection = testing::role_connection(Role::Tenant).await?;
    let runner = LeaseRunner::new(connection.clone());
    let scope = Scope::new(fixture.open, "demo");
    let open = fixture.open;

    let albums = runner
        .read(&scope, async |tx: &mut Transaction<'_, Postgres>| {
            tx.query("SELECT count(*) AS albums FROM demo.albums").scalar::<i64>().await.map(|count| count.unwrap_or(0))
        })
        .await?;
    let mode_inside = runner
        .read(&scope, async |tx: &mut Transaction<'_, Postgres>| tx.query("SHOW transaction_read_only").scalar::<String>().await)
        .await?;
    let refused = runner
        .read(&scope, async |tx: &mut Transaction<'_, Postgres>| {
            tx.query("INSERT INTO demo.notes (tenant_id, body) VALUES ($1, 'a write inside a read lease')")
                .bind(open)
                .statement()
                .await
                .map(|_| ())
        })
        .await;
    runner
        .write(&scope, async |tx: &mut Transaction<'_, Postgres>| {
            tx.query("INSERT INTO demo.notes (tenant_id, body) VALUES ($1, 'a write lease on the slot')")
                .bind(open)
                .statement()
                .await
                .map(|_| ())
        })
        .await?;

    // `current_setting(name, true)` is `NULL` on a backend that never ran a lease, and an empty
    // string on one that did. Both say that no Tenant is set.
    let setting_after = testing::text(&connection, "SELECT coalesce(current_setting('app.tenant_id', true), 'never set')").await?;
    let xid_after = testing::text(&connection, "SELECT coalesce(pg_current_xact_id_if_assigned()::text, 'none')").await?;
    // A read of a tenant-owned table needs a lease on this connection too. Without one the
    // policy raises, as claim 1 measured.
    let other = LeaseRunner::new(testing::role_connection(Role::Tenant).await?);
    let seen_by_other = other
        .read(&scope, async |tx: &mut Transaction<'_, Postgres>| {
            tx.query("SELECT count(*) AS notes FROM demo.notes WHERE tenant_id = $1")
                .bind(open)
                .scalar::<i64>()
                .await
                .map(|count| count.unwrap_or(0))
        })
        .await?;

    let refused = refused.as_ref().err().map(|error| format!("{error:#}")).unwrap_or_default();

    println!("A READ LEASE READ {albums:?} ROWS, WITH transaction_read_only {mode_inside:?} INSIDE.");
    println!("A WRITE INSIDE THE READ LEASE\n{refused}");
    println!("AFTER THE LEASES: app.tenant_id IS {setting_after:?}, AND THE ASSIGNED TRANSACTION ID IS {xid_after:?}.");
    println!("ANOTHER ORDINARY CONNECTION SEES THE WRITE LEASE'S ROW: {seen_by_other:?}.");

    assert_eq!(albums, 3, "the lease reads the slot's rows through the Tenant policy");
    assert_eq!(mode_inside.as_deref(), Some("on"));
    assert!(refused.contains("read-only transaction"), "{refused}");
    assert!(
        matches!(setting_after.as_deref(), Some("" | "never set")),
        "no Tenant stays on the connection after a lease: {setting_after:?}"
    );
    assert_eq!(xid_after.as_deref(), Some("none"), "no transaction stays open on the connection");
    assert_eq!(seen_by_other, 1, "the write lease committed");

    fixture.remove().await?;

    Ok(())
}

#[laravel::test(app = app::testing::test_app)]
async fn a_write_through_an_ordinary_connection_commits_to_the_slot() -> Result<()> {
    record("c06::a_write_through_an_ordinary_connection_commits_to_the_slot");

    let slot = testing::slot_database().await;
    let count = "SELECT count(*)::text FROM platform.tenants WHERE name = 'c06 committed'";

    let writer = testing::role_connection(Role::Platform).await?;

    writer.query("INSERT INTO platform.tenants (name) VALUES ('c06 committed')").statement().await?;

    let reader = testing::role_connection(Role::Platform).await?;
    let seen_by_reader = testing::text(&reader, count).await?;
    let seen_by_writer = testing::text(&writer, count).await?;
    let named = db::connection_for::<Postgres>(Role::Platform.connection_name())?;
    let seen_by_named = testing::text(&named, count).await?;
    let named_database = testing::text(&named, "SELECT current_database()::text").await?;

    println!("A SECOND ORDINARY CONNECTION SEES: {seen_by_reader:?}. THE NAMED CONNECTION ON {named_database:?} SEES: {seen_by_named:?}.");

    assert_eq!(seen_by_writer.as_deref(), Some("1"));
    assert_eq!(seen_by_reader.as_deref(), Some("1"), "the write committed into the slot {slot}");
    assert_eq!(seen_by_named.as_deref(), Some("0"), "the named connection is on another database");

    reader.query("DELETE FROM platform.tenants WHERE name = 'c06 committed'").statement().await?;

    Ok(())
}

#[laravel::test(app = app::testing::test_app)]
async fn a_connection_added_under_a_registered_name_is_pinned_again() -> Result<()> {
    record("c06::a_connection_added_under_a_registered_name_is_pinned_again");

    let slot = testing::slot_database().await;

    db::manager().add_connection("pgsql_tenant", ConnectionConfig::new(testing::configured_url_on(Role::Tenant, &slot)));

    let connection = db::connection_for::<Postgres>("pgsql_tenant")?;
    let database = testing::text(&connection, "SELECT current_database()::text").await?;
    let first = testing::text(&connection, "SELECT pg_current_xact_id()::text").await?;
    let second = testing::text(&connection, "SELECT pg_current_xact_id()::text").await?;

    println!("A CONNECTION ADDED UNDER `pgsql_tenant` WITH THE SLOT'S URL RUNS ON {database:?}, WITH TRANSACTION IDS {first:?} THEN {second:?}");

    assert_eq!(database.as_deref(), Some(slot.as_str()));
    assert_eq!(first, second, "the framework pins every connection it has by name, whatever its URL says");

    Ok(())
}

/// A factory that tries to learn the slot's name the only way there is: a query on the default
/// connection, which needs a runtime to wait on.
fn app_that_awaits_in_its_factory() -> Application {
    let app = app::testing::create();
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("a runtime of its own");

    runtime.block_on(async {
        let _ = testing::slot_database().await;
    });

    app
}

#[laravel::test(app = app_that_awaits_in_its_factory)]
#[should_panic(expected = "Cannot start a runtime from within a runtime")]
fn a_factory_cannot_await_the_slot_name() {
    record("c06::a_factory_cannot_await_the_slot_name");
}
