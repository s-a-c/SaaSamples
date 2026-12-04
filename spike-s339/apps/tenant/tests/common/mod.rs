//! Helpers shared by the integration tests.
//!
//! A raw `SQLx` connection as one role gives full control of `BEGIN` and `COMMIT`, with no
//! framework pool and no pinned transaction. A fixture makes two Tenants of the spike's own,
//! each test its own, so tests that run at the same time never share rows.

#![allow(dead_code)]

use laravel::db::sqlx::postgres::{PgConnectOptions, PgConnection, PgRow};
use laravel::db::sqlx::{Connection, Postgres};
use laravel::Result;

pub const DATABASE: &str = "s339_spike";
pub const SUPERUSER: &str = "s-a-c";

/// Any Actor. The design's Actor is a v7 UUID.
pub const ACTOR: &str = "018f0000-0000-7000-8000-000000000001";

pub fn options(role: &str, database: &str) -> PgConnectOptions {
    PgConnectOptions::new()
        .host("127.0.0.1")
        .port(5445)
        .username(role)
        .database(database)
}

/// SQLx 0.9 takes SQL text that lives forever or is marked safe. The tests build their SQL, so
/// each helper copies it into a safe string.
fn safe(sql: &str) -> laravel::db::sqlx::AssertSqlSafe<String> {
    laravel::db::sqlx::AssertSqlSafe(sql.to_owned())
}

/// A raw connection as one role.
pub async fn connect(role: &str, database: &str) -> Result<PgConnection> {
    Ok(PgConnection::connect_with(&options(role, database)).await?)
}

/// Run SQL. A database error fails the test.
pub async fn run(connection: &mut PgConnection, sql: &str) -> Result<()> {
    laravel::db::sqlx::raw_sql(safe(sql)).execute(connection).await?;

    Ok(())
}

/// Run SQL and return the server's message, or `None` when the server accepted it.
pub async fn attempt(connection: &mut PgConnection, sql: &str) -> Result<Option<String>> {
    match laravel::db::sqlx::raw_sql(safe(sql)).execute(connection).await {
        Ok(_) => Ok(None),
        Err(error) => Ok(Some(error.to_string())),
    }
}

/// One value of one statement. A SQL `NULL` reads as `None`.
pub async fn scalar<T>(connection: &mut PgConnection, sql: &str) -> Result<Option<T>>
where
    T: for<'r> laravel::db::sqlx::Decode<'r, Postgres> + laravel::db::sqlx::Type<Postgres> + Send + Unpin,
{
    Ok(laravel::db::sqlx::query_scalar(safe(sql)).fetch_optional(connection).await?)
}

/// Every row of one statement.
pub async fn rows(connection: &mut PgConnection, sql: &str) -> Result<Vec<PgRow>> {
    Ok(laravel::db::sqlx::query(safe(sql)).fetch_all(connection).await?)
}

/// `SELECT count(*) ...` as a number.
pub async fn count(connection: &mut PgConnection, sql: &str) -> Result<i64> {
    scalar::<i64>(connection, sql).await.map(|count| count.unwrap_or(0))
}

/// The first statement of a write lease on a raw connection: `BEGIN` and the scope call.
pub async fn enter(connection: &mut PgConnection, tenant: i64) -> Result<()> {
    run(connection, "BEGIN").await?;
    run(
        connection,
        &format!("SELECT platform.enter_tenant_scope({tenant}, 'demo', uuid '{ACTOR}')"),
    )
    .await
}

/// Two Tenants made through the grants and policies of their roles.
pub struct Fixture {
    /// Holds an open Entitlement for `demo`, and `albums` rows.
    pub open: i64,
    /// Got two rows while its Entitlement was open. The Entitlement is closed now.
    pub closed: i64,
    /// An unexpired impersonation grant for `open` on `demo`.
    pub grant: i64,
    /// A grant for `open` on `demo` that expired a minute ago.
    pub expired_grant: i64,
    /// A grant for `open` on `demo` that was revoked.
    pub revoked_grant: i64,
    /// The database the two Tenants live in.
    pub database: String,
}

/// Two Tenants in the scratch database.
pub async fn fixture(label: &str, albums_of_the_open_tenant: i64) -> Result<Fixture> {
    fixture_in(DATABASE, label, albums_of_the_open_tenant).await
}

/// Two Tenants in one database, such as the slot a test leased.
pub async fn fixture_in(database: &str, label: &str, albums_of_the_open_tenant: i64) -> Result<Fixture> {
    let mut platform = connect("role_platform", database).await?;

    let open = insert_tenant(&mut platform, &format!("{label} open")).await?;
    let closed = insert_tenant(&mut platform, &format!("{label} closed")).await?;

    for tenant in [open, closed] {
        laravel::db::sqlx::query(
            "INSERT INTO platform.entitlements (tenant_id, application_id, validity)
             VALUES ($1, 'demo', tstzrange(now(), NULL, '[)'))",
        )
        .bind(tenant)
        .execute(&mut platform)
        .await?;
    }

    let operator: i64 = laravel::db::sqlx::query_scalar(
        "INSERT INTO platform.platform_operators (email, name) VALUES ($1, 'Operator') RETURNING id",
    )
    .bind(format!("operator-{label}@example.test"))
    .fetch_one(&mut platform)
    .await?;

    let grant = insert_grant(&mut platform, operator, open, "1 hour").await?;
    let expired_grant = insert_grant(&mut platform, operator, open, "-1 minute").await?;
    let revoked_grant = insert_grant(&mut platform, operator, open, "1 hour").await?;

    laravel::db::sqlx::query("INSERT INTO platform.impersonation_revocations (grant_id, reason_code) VALUES ($1, 'done')")
        .bind(revoked_grant)
        .execute(&mut platform)
        .await?;

    let mut tenant = connect("role_tenant", database).await?;

    for (tenant_id, rows) in [(open, albums_of_the_open_tenant), (closed, 2)] {
        run(&mut tenant, "BEGIN").await?;
        run(&mut tenant, &format!("SELECT platform.enter_tenant_scope({tenant_id}, 'demo', uuid '{ACTOR}')")).await?;
        laravel::db::sqlx::query(
            "INSERT INTO demo.albums (tenant_id, title) SELECT $1, 'album ' || g FROM generate_series(1, $2) g",
        )
        .bind(tenant_id)
        .bind(rows)
        .execute(&mut tenant)
        .await?;
        run(&mut tenant, "COMMIT").await?;
    }

    laravel::db::sqlx::query(
        "UPDATE platform.entitlements SET validity = tstzrange(lower(validity), now(), '[)') WHERE tenant_id = $1",
    )
    .bind(closed)
    .execute(&mut platform)
    .await?;

    Ok(Fixture { open, closed, grant, expired_grant, revoked_grant, database: database.to_owned() })
}

impl Fixture {
    /// Delete the rows of the two Tenants, as the superuser. A test that asks for many rows calls
    /// this at its end, so the table stays small for the tests that run after it.
    pub async fn remove(&self) -> Result<()> {
        let mut superuser = connect(SUPERUSER, &self.database).await?;

        for sql in [
            format!("DELETE FROM demo.notes WHERE tenant_id IN ({}, {})", self.open, self.closed),
            format!("DELETE FROM demo.albums WHERE tenant_id IN ({}, {})", self.open, self.closed),
            format!("DELETE FROM platform.impersonation_revocations WHERE grant_id IN ({}, {}, {})", self.grant, self.expired_grant, self.revoked_grant),
            format!("DELETE FROM platform.impersonation_grants WHERE id IN ({}, {}, {})", self.grant, self.expired_grant, self.revoked_grant),
            format!("DELETE FROM platform.entitlements WHERE tenant_id IN ({}, {})", self.open, self.closed),
            format!("DELETE FROM platform.tenants WHERE id IN ({}, {})", self.open, self.closed),
        ] {
            run(&mut superuser, &sql).await?;
        }

        Ok(())
    }
}

async fn insert_tenant(platform: &mut PgConnection, name: &str) -> Result<i64> {
    Ok(laravel::db::sqlx::query_scalar("INSERT INTO platform.tenants (name) VALUES ($1) RETURNING id")
        .bind(name)
        .fetch_one(platform)
        .await?)
}

async fn insert_grant(platform: &mut PgConnection, operator: i64, tenant: i64, lifetime: &str) -> Result<i64> {
    Ok(laravel::db::sqlx::query_scalar(
        "INSERT INTO platform.impersonation_grants (operator_id, tenant_id, application_id, reason_code, expires_at)
         VALUES ($1, $2, 'demo', 'support', now() + $3::interval) RETURNING id",
    )
    .bind(operator)
    .bind(tenant)
    .bind(lifetime)
    .fetch_one(platform)
    .await?)
}
