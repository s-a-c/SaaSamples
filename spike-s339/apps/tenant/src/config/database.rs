//! Design 10.6, "Database roles and connections": one named connection per role.

use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

pub const HOST: &str = "127.0.0.1";
pub const PORT: u16 = 5445;

/// The scratch database. `refresh_database()` names its slots after it: `s339_spike_1`, and so on.
pub const DATABASE: &str = "s339_spike";

/// Design 10.6, "One migrator": the migrator connection puts every schema on its `search_path`.
pub const SEARCH_PATH: &str = "SET search_path TO public, platform, demo";

/// No password. The Postgres.app server trusts loopback connections.
pub fn url(role: &str, database: &str) -> String {
    format!("postgres://{role}@{HOST}:{PORT}/{database}")
}

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);
    let scratch = env.get::<String>("S339_DATABASE").unwrap_or_else(|| DATABASE.to_owned());

    database.add_connection(
        "pgsql_migrator",
        ConnectionConfig::new(url("role_migrator", &scratch)).initialize(SEARCH_PATH),
    );
    database.add_connection("pgsql_platform", ConnectionConfig::new(url("role_platform", &scratch)));
    database.add_connection("pgsql_tenant", ConnectionConfig::new(url("role_tenant", &scratch)));
    database.add_connection("pgsql_impersonator", ConnectionConfig::new(url("role_impersonator", &scratch)));
    database.add_connection("pgsql_auth", ConnectionConfig::new(url("role_auth_bootstrap", &scratch)));

    // Design 10.21: the migrator connection is the one that goes through `refresh_database()`,
    // and that is always the default connection.
    database.default = "pgsql_migrator".to_owned();

    database
}
