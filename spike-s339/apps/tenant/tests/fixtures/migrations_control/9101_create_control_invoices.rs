//! Claim 4, the control. A compliant table, and the guard passes.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(include_str!("9101_create_control_invoices.sql")).unprepared().await?;

    Ok(())
}
