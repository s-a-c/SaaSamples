use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(include_str!("../sql/0006_admit_definer_owner.sql")).unprepared().await?;

    Ok(())
}
