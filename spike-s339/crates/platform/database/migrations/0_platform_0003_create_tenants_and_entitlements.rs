use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(include_str!("../sql/0003_create_tenants_and_entitlements.sql")).unprepared().await?;

    Ok(())
}
