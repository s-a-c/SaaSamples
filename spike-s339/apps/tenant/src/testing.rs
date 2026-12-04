//! Design 10.21, "Test harness", as far as the framework allows it.

use std::sync::{Arc, Mutex};

use laravel::db::{self, sqlx::Postgres, Connection};
use laravel::foundation::ApplicationBuilder;
use laravel::Application;

use crate::config::database::{url, DATABASE};
use crate::connections::{ordinary, Role};

/// The default test application. The migrator connection is the default one and goes through
/// the framework's `refresh_database()`.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .refresh_database()
}

/// The factory the claim names. The framework calls it before the test body runs and without an
/// await, so it cannot learn which slot it leased. The role connections are built in the test
/// body, by `role_connection`.
pub fn test_app() -> Application {
    create()
}

/// Claim 4: an application with one fixture set of migrations added, on the scratch database and
/// without `refresh_database()`. The test runs the `migrate` command in its own process, which is
/// the command the real binary runs.
fn command_app(migrations: laravel::db::Migrations) -> ApplicationBuilder {
    crate::configure()
        .with_migrations(migrations)
        .with_env("APP_ENV", "testing")
        .with_env("DATABASE_URL", url("role_migrator", DATABASE))
}

pub fn app_failing() -> Application {
    command_app(laravel::db::migrations!("tests/fixtures/migrations_failing")).create()
}

pub fn app_unpinned() -> Application {
    command_app(laravel::db::migrations!("tests/fixtures/migrations_failing_unpinned")).create()
}

pub fn app_control() -> Application {
    command_app(laravel::db::migrations!("tests/fixtures/migrations_control")).create()
}

pub fn app_partial() -> Application {
    command_app(laravel::db::migrations!("tests/fixtures/migrations_partial")).create()
}

/// The database this test's default connection leased, such as `s339_spike_1`.
pub async fn slot_database() -> String {
    db::query!("SELECT current_database()")
        .scalar()
        .await
        .expect("the default connection answers")
        .expect("current_database() returns a row")
}

/// Design 10.21, line "The runtime-role connections": an ordinary connection of one role on the
/// leased slot database, with only the database name substituted.
pub async fn role_connection(role: Role) -> laravel::Result<Connection<Postgres>> {
    ordinary(role, &slot_database().await)
}

/// The URL a role's named connection is configured with, for `add_connection` under the same name.
pub fn configured_url(role: Role) -> String {
    url(role.login(), DATABASE)
}

/// The same URL with another database in its place.
pub fn configured_url_on(role: Role, database: &str) -> String {
    url(role.login(), database)
}

/// One `SELECT` on a connection, with the first column as text. It goes through the framework's
/// query builder, so the application's query log sees it.
pub async fn text(connection: &Connection<Postgres>, sql: &'static str) -> laravel::Result<Option<String>> {
    connection.query(sql).scalar::<String>().await
}

/// One row of the query log: the connection, the SQL, and whether the query joined a transaction.
pub type Logged = (String, String, bool);

/// Listen to every query until the application drops, and return where the log grows.
pub fn logged() -> Arc<Mutex<Vec<Logged>>> {
    let log = Arc::new(Mutex::new(Vec::new()));
    let sink = log.clone();

    db::listen(move |info| {
        sink.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).push((info.connection.clone(), info.sql.clone(), info.joined_transaction));
    });

    log
}

/// A copy of the log so far.
pub fn log_so_far(log: &Arc<Mutex<Vec<Logged>>>) -> Vec<Logged> {
    log.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).clone()
}
