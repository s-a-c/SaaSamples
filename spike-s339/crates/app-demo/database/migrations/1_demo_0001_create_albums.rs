use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(include_str!("../sql/0001_create_albums.sql")).unprepared().await?;

    Ok(())
}
