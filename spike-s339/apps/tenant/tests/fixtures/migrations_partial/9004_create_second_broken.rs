//! Claim 4. It runs after the first and fails, so the run stops here.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(include_str!("9004_create_second_broken.sql")).unprepared().await?;

    Ok(())
}
