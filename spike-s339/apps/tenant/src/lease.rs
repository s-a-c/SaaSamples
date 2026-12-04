//! Design 10.5, "Leases: the unit of work", cut to the first statements of the table there.
//!
//! The runner opens a transaction on one connection, runs the first statements, calls the
//! closure, and commits. It takes its connection as an argument, so production hands it a named
//! connection and the test harness hands it an ordinary one on the slot database.

use laravel::db::{sqlx::Postgres, Connection, Transaction};
use laravel::str::Uuid;
use laravel::Result;

/// What a lease binds. Design Stage 2 calls this `Scope`.
#[derive(Clone, Copy, Debug)]
pub struct Scope<'a> {
    pub tenant: i64,
    pub application: Option<&'a str>,
    pub actor: Uuid,
}

impl Scope<'static> {
    /// A lease for one Tenant and one Application, with any Actor.
    pub const fn new(tenant: i64, application: &'static str) -> Self {
        Self { tenant, application: Some(application), actor: Uuid::nil() }
    }
}

pub struct LeaseRunner {
    connection: Connection<Postgres>,
}

impl LeaseRunner {
    pub fn new(connection: Connection<Postgres>) -> Self {
        Self { connection }
    }

    pub fn connection(&self) -> &Connection<Postgres> {
        &self.connection
    }

    /// A `ReadLease`: `BEGIN`, `SET TRANSACTION READ ONLY`, `SELECT platform.enter_tenant_scope(...)`.
    pub async fn read<T>(
        &self,
        scope: &Scope<'_>,
        body: impl AsyncFnOnce(&mut Transaction<'_, Postgres>) -> Result<T>,
    ) -> Result<T> {
        self.connection
            .transaction(async |tx| {
                Self::enter(tx, scope, true).await?;

                body(tx).await
            })
            .await
    }

    /// A `WriteLease`: `BEGIN`, `SELECT platform.enter_tenant_scope(...)`.
    pub async fn write<T>(
        &self,
        scope: &Scope<'_>,
        body: impl AsyncFnOnce(&mut Transaction<'_, Postgres>) -> Result<T>,
    ) -> Result<T> {
        self.connection
            .transaction(async |tx| {
                Self::enter(tx, scope, false).await?;

                body(tx).await
            })
            .await
    }

    /// The lease's statements run on the lease's own transaction. A query through `db::query!`
    /// would run on the default connection instead, and the scope would land on another session.
    async fn enter(tx: &mut Transaction<'_, Postgres>, scope: &Scope<'_>, read_only: bool) -> Result<()> {
        if read_only {
            tx.query("SET TRANSACTION READ ONLY").statement().await?;
        }

        tx.query("SELECT platform.enter_tenant_scope($1, $2, $3)")
            .bind(scope.tenant)
            .bind(scope.application.map(str::to_owned))
            .bind(scope.actor)
            .select_one()
            .await?;

        Ok(())
    }
}

