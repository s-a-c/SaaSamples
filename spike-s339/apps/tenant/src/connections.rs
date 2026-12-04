//! How a lease runner gets its connection. Design 10.6 names one connection per role.

use laravel::config::database::ConnectionConfig;
use laravel::db::{self, sqlx::Postgres, Connection};

use crate::config::database::{url, SEARCH_PATH};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Migrator,
    Platform,
    Tenant,
    Impersonator,
    AuthBootstrap,
}

impl Role {
    pub const ALL: [Role; 5] = [
        Role::Migrator,
        Role::Platform,
        Role::Tenant,
        Role::Impersonator,
        Role::AuthBootstrap,
    ];

    pub const fn login(self) -> &'static str {
        match self {
            Self::Migrator => "role_migrator",
            Self::Platform => "role_platform",
            Self::Tenant => "role_tenant",
            Self::Impersonator => "role_impersonator",
            Self::AuthBootstrap => "role_auth_bootstrap",
        }
    }

    pub const fn connection_name(self) -> &'static str {
        match self {
            Self::Migrator => "pgsql_migrator",
            Self::Platform => "pgsql_platform",
            Self::Tenant => "pgsql_tenant",
            Self::Impersonator => "pgsql_impersonator",
            Self::AuthBootstrap => "pgsql_auth",
        }
    }
}

/// Production: the named connection of design 10.6, looked up by name. Under
/// `refresh_database()` the framework pins every registered connection, whatever its name.
pub fn named(role: Role) -> laravel::Result<Connection<Postgres>> {
    db::connection_for::<Postgres>(role.connection_name())
}

/// Design 10.21: an ordinary connection with only the database name substituted.
///
/// `DatabaseManager::connect` is the one public way to get an ordinary connection inside an
/// application that calls `refresh_database()`. It is unregistered, so its name is `on-demand`.
pub fn ordinary(role: Role, database: &str) -> laravel::Result<Connection<Postgres>> {
    let mut config = ConnectionConfig::new(url(role.login(), database));

    if role == Role::Migrator {
        config = config.initialize(SEARCH_PATH);
    }

    db::manager().connect(config)?.typed::<Postgres>()
}
