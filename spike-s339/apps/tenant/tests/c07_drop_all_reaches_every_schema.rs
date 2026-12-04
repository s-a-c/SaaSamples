//! Claim 7: `drop_all()` reaches every schema once the migrator connection sets `search_path` to
//! all of them, so `laravel migrate:fresh` leaves no table behind.
//!
//! The migrator connection initializes with `SET search_path TO public, platform, demo`. The test
//! runs the `migrate:fresh` command itself, which is `drop_all` followed by `migrate`.
//!
//! The command runs on the pinned default connection, so it runs inside this test's transaction.
//! The leftover objects are made in the same transaction, and the catalog is read there too.

use laravel::db::{sqlx::Postgres, Connection};
use laravel::testing::MakesConsoleRequests;
use laravel::{Application, Result};

fn record(test: &str) {
    app::order::record(test);
}

const CLASS: &str = "SELECT coalesce(string_agg(n.nspname || '.' || c.relname || ' (' || c.relkind::text || ')', ', ' ORDER BY n.nspname, c.relname), 'none')
    FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace WHERE c.relname LIKE 'leftover%'";
const TYPE: &str = "SELECT coalesce(string_agg(n.nspname || '.' || t.typname || ' (' || t.typtype::text || ')', ', ' ORDER BY n.nspname, t.typname), 'none')
    FROM pg_type t JOIN pg_namespace n ON n.oid = t.typnamespace WHERE t.typname LIKE 'leftover%'";
const ROUTINE: &str = "SELECT coalesce(string_agg(n.nspname || '.' || p.proname, ', '), 'none')
    FROM pg_proc p JOIN pg_namespace n ON n.oid = p.pronamespace WHERE p.proname LIKE 'leftover%'";

async fn state(connection: &Connection<Postgres>) -> Result<[String; 5]> {
    Ok([
        testing_text(connection, CLASS).await?,
        testing_text(connection, TYPE).await?,
        testing_text(connection, ROUTINE).await?,
        testing_text(connection, "SELECT coalesce(string_agg(nspname, ', ' ORDER BY nspname), 'none') FROM pg_namespace WHERE nspname IN ('public', 'platform', 'demo', 'outside')").await?,
        testing_text(connection, "SELECT count(*)::text FROM pg_tables WHERE schemaname IN ('public', 'platform', 'demo')").await?,
    ])
}

async fn testing_text(connection: &Connection<Postgres>, sql: &'static str) -> Result<String> {
    Ok(app::testing::text(connection, sql).await?.unwrap_or_default())
}

async fn make_leftovers(connection: &Connection<Postgres>) -> Result<()> {
    for sql in [
        "CREATE TABLE public.leftover_public (id int)",
        "CREATE TABLE platform.leftover_platform (id int)",
        "CREATE TABLE demo.leftover_demo (id int)",
        "CREATE VIEW demo.leftover_view AS SELECT id FROM demo.leftover_demo",
        "CREATE FUNCTION demo.leftover_function() RETURNS int LANGUAGE sql AS 'SELECT 1'",
        "CREATE TYPE demo.leftover_type AS ENUM ('a')",
        "CREATE DOMAIN demo.leftover_domain AS int",
        "CREATE SEQUENCE demo.leftover_sequence",
        "CREATE SCHEMA outside",
        "CREATE TABLE outside.leftover_outside (id int)",
    ] {
        connection.query(sql).statement().await?;
    }

    Ok(())
}

#[laravel::test(app = app::testing::create)]
async fn migrate_fresh_drops_every_object_in_every_schema_on_the_search_path(app: Application) -> Result<()> {
    record("c07::migrate_fresh_drops_every_object_in_every_schema_on_the_search_path");

    let connection = laravel::db::connection_for::<Postgres>("pgsql_migrator")?;
    let slot = app::testing::slot_database().await;
    let path = testing_text(&connection, "SHOW search_path").await?;

    make_leftovers(&connection).await?;
    let before = state(&connection).await?;

    let result = app.command("migrate:fresh").await;
    let after = state(&connection).await?;
    let extension = testing_text(&connection, "SELECT count(*)::text FROM pg_extension WHERE extname = 'btree_gist'").await?;

    println!("THE COMMAND RAN ON {slot} WITH search_path {path}.");
    println!("BEFORE: classes {} | types {} | routines {} | schemas {} | tables {}", before[0], before[1], before[2], before[3], before[4]);
    println!("AFTER:  classes {} | types {} | routines {} | schemas {} | tables {}", after[0], after[1], after[2], after[3], after[4]);
    println!("THE EXTENSION btree_gist: {extension}. THE COMMAND'S OUTPUT:\n{}", result.output());

    result.assert_successful();
    assert_eq!(path, "public, platform, demo");
    assert_eq!(before[4], "15", "ten tables of the design, `migrations`, `refreshed_database`, and three leftover tables");
    assert!(before[0].contains("outside.leftover_outside (r)"), "{}", before[0]);

    // Nothing is left in the three schemas of the path.
    assert_eq!(after[0], "outside.leftover_outside (r)", "{}", after[0]);
    // The composite type of the remaining `outside` table is the one type left.
    assert_eq!(after[1], "outside.leftover_outside (c)", "{}", after[1]);
    assert_eq!(after[2], "none", "{}", after[2]);

    // The schemas stay, the design's tables are back, and the extension stays. The slot's own
    // `refreshed_database` table went with `public`, so the next lease on this slot rebuilds it.
    assert_eq!(after[3], "demo, outside, platform, public");
    assert_eq!(after[4], "11", "ten tables of the design and the migrations table, and no other");

    Ok(())
}

#[laravel::test(app = app::testing::create)]
async fn a_schema_outside_the_search_path_keeps_its_tables(app: Application) -> Result<()> {
    record("c07::a_schema_outside_the_search_path_keeps_its_tables");

    let connection = laravel::db::connection_for::<Postgres>("pgsql_migrator")?;

    make_leftovers(&connection).await?;
    let before = testing_text(&connection, "SELECT count(*)::text FROM pg_tables WHERE schemaname = 'outside'").await?;

    let result = app.command("migrate:fresh").await;
    let after = testing_text(&connection, "SELECT count(*)::text FROM pg_tables WHERE schemaname = 'outside'").await?;

    println!("TABLES IN `outside`, NOT ON THE search_path: BEFORE {before}, AFTER {after}.");

    result.assert_successful();
    assert_eq!((before.as_str(), after.as_str()), ("1", "1"), "what `drop_all` reaches is the search_path");

    Ok(())
}
