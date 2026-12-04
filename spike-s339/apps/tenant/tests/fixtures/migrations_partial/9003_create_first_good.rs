//! Claim 4. A compliant table that commits, ahead of a migration that fails.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(include_str!("9003_create_first_good.sql")).unprepared().await?;

    Ok(())
}
