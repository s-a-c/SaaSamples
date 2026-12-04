//! Claim 4: `platform.assert_application_isolated(schema, reference_tables)` raises one error that
//! names every unmet condition, and a failed migration leaves no table behind.
//!
//! The fixtures are four small migration sets under `tests/fixtures/`. Each test builds an
//! application with one set added and runs the `migrate` command, the command the real binary
//! runs. The migrations run as `role_migrator`, in a schema that no other test reads. A superuser
//! connection looks at the catalog afterwards and removes what stays.

mod common;

use common::{connect, count, run, DATABASE};
use laravel::Application;
use laravel::db::sqlx::postgres::PgConnection;
use laravel::testing::MakesConsoleRequests;
use laravel::Result;

fn record(test: &str) {
    app::order::record(test);
}

const SCHEMAS: [&str; 5] = ["spike_c04", "spike_c04_unpinned", "spike_c04_control", "spike_c04_first", "spike_c04_second"];

/// Remove every schema the fixtures make and every row they record. It runs before and after a
/// test, so a run that was interrupted leaves nothing for the next one.
async fn clean() -> Result<()> {
    let mut superuser = connect(common::SUPERUSER, DATABASE).await?;

    for schema in SCHEMAS {
        run(&mut superuser, &format!("DROP SCHEMA IF EXISTS {schema} CASCADE")).await?;
    }

    run(&mut superuser, "DELETE FROM public.migrations WHERE migration LIKE '9%'").await?;

    Ok(())
}

/// The number of tables in a schema, or `None` when the schema is gone.
async fn tables(superuser: &mut PgConnection, name: &str) -> Result<Option<i64>> {
    common::scalar(
        superuser,
        &format!(
            "SELECT count(*) FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
             WHERE n.nspname = '{name}' AND c.relkind = 'r'
             HAVING count(*) > 0"
        ),
    )
    .await
}

async fn recorded(superuser: &mut PgConnection, name: &str) -> Result<bool> {
    Ok(count(superuser, &format!("SELECT count(*) FROM public.migrations WHERE migration = '{name}'")).await? > 0)
}

#[laravel::test(app = app::testing::app_failing)]
async fn the_guard_raises_one_error_that_names_every_unmet_condition(app: Application) -> laravel::Result<()> {
    record("c04::the_guard_raises_one_error_that_names_every_unmet_condition");

    clean().await?;

    let result = app.command("migrate").await;
    let output = format!("{}{}", result.output(), result.error_output());
    // The command prints the database's message after `failed: `, then its context, which holds
    // the SQL text. Only the message is asserted on.
    let message = output.split("failed: ").nth(1).and_then(|rest| rest.split(" (Connection:").next()).unwrap_or_default().to_owned();

    println!("THE MIGRATE COMMAND'S OUTPUT\n{}\n--- the database's message ---\n{message}\n", output);

    let mut superuser = connect(common::SUPERUSER, DATABASE).await?;
    let tables_left = tables(&mut superuser, "spike_c04").await?;
    let row_left = recorded(&mut superuser, "9001_create_two_broken_tables").await?;

    clean().await?;

    result.assert_failed();
    assert_eq!((tables_left, row_left), (None, false), "the schema and the record are both gone");

    assert!(output.contains("9001_create_two_broken_tables"), "the command names the migration:\n{output}");

    for expected in [
        "schema \"spike_c04\" is not isolated: spike_c04.carts: ",
        " | spike_c04.orders: ",
        "missing ENABLE ROW LEVEL SECURITY",
        "missing FORCE ROW LEVEL SECURITY",
        "no policy",
        "missing tenant_id",
        "tenant_id is not BIGINT NOT NULL",
        "role_tenant lacks SELECT",
        "role_tenant lacks INSERT, UPDATE, DELETE",
        "nullable columns [tenant_code, total]",
        "nullable columns [tenant_id, note]",
    ] {
        assert!(message.contains(expected), "the output lacks `{expected}`:\n{message}");
    }

    assert_eq!(message.matches("spike_c04.carts: ").count(), 1, "one line for the first table");
    assert_eq!(message.matches("spike_c04.orders: ").count(), 1, "one line for the second table");
    assert_eq!(message.matches("missing ENABLE ROW LEVEL SECURITY").count(), 1);
    assert_eq!(message.matches("missing FORCE ROW LEVEL SECURITY").count(), 2);
    assert_eq!(message.matches("no policy").count(), 1);
    assert_eq!(message.matches("role_tenant lacks INSERT, UPDATE, DELETE").count(), 2);

    Ok(())
}

#[laravel::test(app = app::testing::app_control)]
async fn a_compliant_migration_passes_and_is_recorded(app: Application) -> laravel::Result<()> {
    record("c04::a_compliant_migration_passes_and_is_recorded");

    clean().await?;

    let result = app.command("migrate").await;

    println!("THE CONTROL'S OUTPUT\n{}\n", result.output());

    let mut superuser = connect(common::SUPERUSER, DATABASE).await?;
    let made = tables(&mut superuser, "spike_c04_control").await?;
    let row = recorded(&mut superuser, "9101_create_control_invoices").await?;

    clean().await?;

    result.assert_successful();
    assert_eq!((made, row), (Some(1), true));

    Ok(())
}

#[laravel::test(app = app::testing::app_unpinned)]
async fn a_migration_that_takes_a_connection_leaves_its_table_behind(app: Application) -> laravel::Result<()> {
    record("c04::a_migration_that_takes_a_connection_leaves_its_table_behind");

    clean().await?;

    let result = app.command("migrate").await;
    let message = format!("{}{}", result.output(), result.error_output());

    println!("THE UNPINNED MIGRATION'S OUTPUT\n{}\n", message);

    let mut superuser = connect(common::SUPERUSER, DATABASE).await?;
    let tables_left = tables(&mut superuser, "spike_c04_unpinned").await?;
    let row_left = recorded(&mut superuser, "9002_create_unpinned_broken").await?;

    clean().await?;

    result.assert_failed();
    assert!(message.contains("schema \"spike_c04_unpinned\" is not isolated"), "{message}");
    assert_eq!((tables_left, row_left), (Some(1), false), "the table stays, and nothing records it");

    Ok(())
}

#[laravel::test(app = app::testing::app_partial)]
async fn a_failed_migration_leaves_the_earlier_one_committed(app: Application) -> laravel::Result<()> {
    record("c04::a_failed_migration_leaves_the_earlier_one_committed");

    clean().await?;

    let result = app.command("migrate").await;

    println!("THE PARTIAL RUN'S OUTPUT\n{}\n", result.output());

    let mut superuser = connect(common::SUPERUSER, DATABASE).await?;
    let first = tables(&mut superuser, "spike_c04_first").await?;
    let first_row = recorded(&mut superuser, "9003_create_first_good").await?;
    let second = tables(&mut superuser, "spike_c04_second").await?;
    let second_row = recorded(&mut superuser, "9004_create_second_broken").await?;

    clean().await?;

    result.assert_failed();
    assert_eq!((first, first_row), (Some(1), true), "the first migration stays committed");
    assert_eq!((second, second_row), (None, false), "the second left nothing behind");

    Ok(())
}
