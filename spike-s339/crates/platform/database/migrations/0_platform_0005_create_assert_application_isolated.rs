use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(include_str!("../sql/0005_create_assert_application_isolated.sql")).unprepared().await?;

    Ok(())
}
