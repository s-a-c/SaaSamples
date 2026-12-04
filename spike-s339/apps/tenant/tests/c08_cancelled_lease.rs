//! Claim 8: a lease future cancelled between two statements returns a connection with no open
//! transaction and no `app.tenant_id` setting.
//!
//! Leases are cancelled on purpose. A superuser session, separate from the pool, reads
//! `pg_stat_activity` for the lease's backend at three moments: right after the cancel, after the
//! next checkout, and after that checkout is released. The pool holds one connection, as
//! production pools do, so `pg_backend_pid()` tells whether the same backend came back.
//!
//! The role carries `idle_in_transaction_session_timeout`, two seconds in the spike. One test
//! lets that time pass before the next checkout, to see whether the timeout reaches the
//! connection a cancelled lease left behind.

mod common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use app::connections::Role;
use app::lease::{LeaseRunner, Scope};
use common::{connect, scalar, DATABASE, SUPERUSER};
use laravel::config::database::{ConnectionConfig, Database};
use laravel::db::{sqlx::Postgres, Connection, Transaction};
use laravel::Result;

fn record(test: &str) {
    app::order::record(test);
}

type Shared<T> = Arc<Mutex<Option<T>>>;

fn shared<T>() -> Shared<T> {
    Arc::new(Mutex::new(None))
}

fn take<T>(cell: &Shared<T>) -> T {
    cell.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).take().expect("the lease reported it")
}

/// An ordinary pool of one connection, as production has, with no application.
fn one_connection(role: Role) -> Result<Connection<Postgres>> {
    let manager = laravel::db::DatabaseManager::new(&Database::default(), env!("CARGO_MANIFEST_DIR"));
    let config = ConnectionConfig::new(app::config::database::url(role.login(), DATABASE)).max_connections(1);

    Ok(manager.connect(config)?.typed::<Postgres>()?)
}

/// Open the pool's one connection before a test times anything. The pool is lazy, and its first
/// query took 385 ms alone and 692 ms beside two others on this machine. A cancel window that
/// starts with a cold pool would measure that, and not the lease.
async fn warmed(role: Role) -> Result<Connection<Postgres>> {
    let connection = one_connection(role)?;

    connection.query("SELECT 1 AS warm").select_one().await?;

    Ok(connection)
}

async fn backend_state(watcher: &mut laravel::db::sqlx::postgres::PgConnection, pid: i32) -> Result<Option<String>> {
    scalar(watcher, &format!("SELECT state FROM pg_stat_activity WHERE pid = {pid}")).await
}

/// What a checkout of the pool finds: its backend, the Tenant setting, and the assigned transaction.
async fn checkout(connection: &Connection<Postgres>) -> Result<[String; 3]> {
    let mut found = Vec::new();

    for sql in [
        "SELECT pg_backend_pid()::text AS value",
        "SELECT coalesce(current_setting('app.tenant_id', true), 'never set') AS value",
        "SELECT coalesce(pg_current_xact_id_if_assigned()::text, 'none') AS value",
    ] {
        found.push(connection.query(sql).scalar::<String>().await?.expect("a row"));
    }

    Ok([found[0].clone(), found[1].clone(), found[2].clone()])
}

#[laravel::test]
async fn a_lease_cancelled_between_statements_returns_a_clean_connection() -> Result<()> {
    record("c08::a_lease_cancelled_between_statements_returns_a_clean_connection");

    let fixture = common::fixture("c08 between", 1).await?;
    let connection = warmed(Role::Tenant).await?;
    let runner = LeaseRunner::new(connection.clone());
    let scope = Scope::new(fixture.open, "demo");
    let lease_pid = shared::<i32>();
    let reported = lease_pid.clone();
    let mut watcher = connect(SUPERUSER, DATABASE).await?;

    let lease = runner.write(&scope, async move |tx: &mut Transaction<'_, Postgres>| {
        let pid: i32 = tx.query("SELECT pg_backend_pid() AS pid").scalar::<i32>().await?.expect("a pid");

        *reported.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(pid);

        tx.query("INSERT INTO demo.notes (tenant_id, body) VALUES ($1, 'c08 never committed')")
            .bind(fixture.open)
            .statement()
            .await?;

        // Park between two statements, until the test drops this future.
        std::future::pending::<Result<()>>().await
    });

    let cancelled = tokio::time::timeout(Duration::from_millis(800), lease).await;
    let pid = take(&lease_pid);
    let right_after = backend_state(&mut watcher, pid).await?;
    let [backend, setting, xid] = checkout(&connection).await?;
    let after_checkout = backend_state(&mut watcher, pid).await?;

    let committed = runner
        .read(&scope, async |tx: &mut Transaction<'_, Postgres>| {
            tx.query("SELECT count(*) AS notes FROM demo.notes WHERE body = 'c08 never committed'")
                .scalar::<i64>()
                .await
                .map(|count| count.unwrap_or(0))
        })
        .await?;

    println!("THE CANCEL HAPPENED BETWEEN TWO STATEMENTS ON BACKEND {pid}.");
    println!("RIGHT AFTER, THE SERVER SEES THE BACKEND AS: {right_after:?}.");
    println!("THE NEXT CHECKOUT FOUND BACKEND {backend}, app.tenant_id {setting:?}, AND ASSIGNED TRANSACTION {xid:?}.");
    println!("AFTER THAT CHECKOUT WAS RELEASED, THE SERVER SEES IT AS: {after_checkout:?}.");
    println!("ROWS THE CANCELLED LEASE COMMITTED: {committed}.");

    assert!(cancelled.is_err(), "the lease was cancelled while parked");
    assert_eq!(right_after.as_deref(), Some("idle"), "the rollback went out with the drop, before any checkout");
    assert_eq!(backend, pid.to_string(), "the same backend came back");
    assert!(matches!(setting.as_str(), "" | "never set"), "no Tenant is set: {setting}");
    assert_eq!(xid, "none", "no transaction is open");
    assert_eq!(after_checkout.as_deref(), Some("idle"));
    assert_eq!(committed, 0);

    fixture.remove().await?;

    Ok(())
}

#[laravel::test]
async fn a_cancelled_lease_leaves_an_idle_connection_that_the_role_timeout_ignores() -> Result<()> {
    record("c08::a_cancelled_lease_leaves_an_idle_connection_that_the_role_timeout_ignores");

    let fixture = common::fixture("c08 timeout", 1).await?;
    let connection = warmed(Role::Tenant).await?;
    let runner = LeaseRunner::new(connection.clone());
    let scope = Scope::new(fixture.open, "demo");
    let lease_pid = shared::<i32>();
    let reported = lease_pid.clone();
    let mut watcher = connect(SUPERUSER, DATABASE).await?;

    let lease = runner.write(&scope, async move |tx: &mut Transaction<'_, Postgres>| {
        let pid: i32 = tx.query("SELECT pg_backend_pid() AS pid").scalar::<i32>().await?.expect("a pid");

        *reported.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(pid);

        tx.query("INSERT INTO demo.notes (tenant_id, body) VALUES ($1, 'c08 never committed')")
            .bind(fixture.open)
            .statement()
            .await?;

        std::future::pending::<Result<()>>().await
    });

    let cancelled = tokio::time::timeout(Duration::from_millis(800), lease).await;
    let pid = take(&lease_pid);
    let settings = scalar::<String>(&mut watcher, "SELECT rolconfig::text FROM pg_roles WHERE rolname = 'role_tenant'").await?;

    tokio::time::sleep(Duration::from_millis(3_500)).await;

    let later = backend_state(&mut watcher, pid).await?;
    let [backend, setting, xid] = checkout(&connection).await?;

    println!("THE CANCEL HAPPENED ON BACKEND {pid}. THE ROLE'S SETTINGS: {settings:?}.");
    println!("3.5 S LATER, WITH NO CHECKOUT IN BETWEEN, THE SERVER SEES THAT BACKEND AS: {later:?}.");
    println!("THE NEXT CHECKOUT FOUND BACKEND {backend}, app.tenant_id {setting:?}, AND ASSIGNED TRANSACTION {xid:?}.");

    assert!(cancelled.is_err());
    assert_eq!(later.as_deref(), Some("idle"), "the connection rests idle, so the idle-in-transaction timeout does not reach it");
    assert_eq!(backend, pid.to_string(), "the same backend came back");
    assert!(matches!(setting.as_str(), "" | "never set"), "no Tenant is set: {setting}");
    assert_eq!(xid, "none");

    fixture.remove().await?;

    Ok(())
}

#[laravel::test]
async fn a_lease_cancelled_during_a_statement_loses_its_connection() -> Result<()> {
    record("c08::a_lease_cancelled_during_a_statement_loses_its_connection");

    let fixture = common::fixture("c08 during", 1).await?;
    let connection = warmed(Role::Tenant).await?;
    let runner = LeaseRunner::new(connection.clone());
    let scope = Scope::new(fixture.open, "demo");
    let lease_pid = shared::<i32>();
    let reported = lease_pid.clone();
    let mut watcher = connect(SUPERUSER, DATABASE).await?;

    let lease = runner.write(&scope, async move |tx: &mut Transaction<'_, Postgres>| {
        let pid: i32 = tx.query("SELECT pg_backend_pid() AS pid").scalar::<i32>().await?.expect("a pid");

        *reported.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(pid);

        // A statement that is still running when the test drops this future.
        tx.query("SELECT pg_sleep(4)").statement().await.map(|_| ())
    });

    let cancelled = tokio::time::timeout(Duration::from_millis(600), lease).await;
    let pid = take(&lease_pid);
    let right_after = backend_state(&mut watcher, pid).await?;
    let [backend, setting, xid] = checkout(&connection).await?;
    let still_running = scalar::<String>(
        &mut watcher,
        &format!("SELECT coalesce(query, 'none') FROM pg_stat_activity WHERE pid = {pid}"),
    )
    .await?;

    tokio::time::sleep(Duration::from_millis(4_500)).await;

    let old_backend_later = backend_state(&mut watcher, pid).await?;

    println!("THE CANCEL HAPPENED DURING A STATEMENT ON BACKEND {pid}.");
    println!("RIGHT AFTER, THE SERVER SEES THAT BACKEND AS: {right_after:?}, RUNNING: {still_running:?}.");
    println!("THE NEXT CHECKOUT FOUND BACKEND {backend}, app.tenant_id {setting:?}, AND ASSIGNED TRANSACTION {xid:?}.");
    println!("4.5 S LATER, THE OLD BACKEND IS SEEN AS: {old_backend_later:?}.");

    assert!(cancelled.is_err());
    assert_ne!(backend, pid.to_string(), "a statement held the connection, so the pool replaced it");
    assert!(matches!(setting.as_str(), "" | "never set"), "no Tenant is set: {setting}");
    assert_eq!(xid, "none");

    fixture.remove().await?;

    Ok(())
}

#[laravel::test(app = app::testing::create)]
async fn a_lease_cancelled_on_a_pinned_connection_leaves_no_tenant_behind() -> Result<()> {
    record("c08::a_lease_cancelled_on_a_pinned_connection_leaves_no_tenant_behind");

    let fixture = common::fixture("c08 pinned", 1).await?;
    let connection = laravel::db::connection_for::<Postgres>(Role::Tenant.connection_name())?;
    let runner = LeaseRunner::new(connection.clone());
    let scope = Scope::new(fixture.open, "demo");

    let lease = runner.write(&scope, async |tx: &mut Transaction<'_, Postgres>| {
        tx.query("INSERT INTO demo.notes (tenant_id, body) VALUES ($1, 'c08 pinned, never committed')")
            .bind(fixture.open)
            .statement()
            .await?;

        std::future::pending::<Result<()>>().await
    });

    let cancelled = tokio::time::timeout(Duration::from_millis(800), lease).await;
    let [backend, setting, xid] = checkout(&connection).await?;
    let then = runner
        .write(&scope, async |tx: &mut Transaction<'_, Postgres>| {
            tx.query("INSERT INTO demo.notes (tenant_id, body) VALUES ($1, 'c08 pinned, after the cancel')")
                .bind(fixture.open)
                .statement()
                .await
                .map(|_| ())
        })
        .await;
    let [backend_after, _, _] = checkout(&connection).await?;

    println!("AFTER THE CANCEL ON THE PINNED CONNECTION: backend {backend}, app.tenant_id {setting:?}, assigned transaction {xid:?}.");
    println!("A WRITE LEASE AFTER IT: {}. THE BACKEND AFTER THAT: {backend_after}.", if then.is_ok() { "it ran" } else { "it failed" });

    assert!(cancelled.is_err());
    assert!(matches!(setting.as_str(), "" | "never set"), "no Tenant is set: {setting}");
    assert!(then.is_ok(), "the pinned connection still takes a lease");
    assert_eq!(backend, backend_after, "the pinned connection kept its backend");

    fixture.remove().await?;

    Ok(())
}
