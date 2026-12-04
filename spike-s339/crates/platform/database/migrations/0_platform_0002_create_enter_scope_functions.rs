use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(include_str!("../sql/0002_create_enter_scope_functions.sql")).unprepared().await?;

    Ok(())
}
