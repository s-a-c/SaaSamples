use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(include_str!("../sql/0004_create_impersonation.sql")).unprepared().await?;

    Ok(())
}
