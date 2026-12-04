//! Claim 4. Two tables in a schema of their own, each breaking several rules at once, then the
//! guard. The function takes a transaction, so the framework runs it with its record in one
//! transaction.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(include_str!("9001_create_two_broken_tables.sql")).unprepared().await?;

    Ok(())
}
