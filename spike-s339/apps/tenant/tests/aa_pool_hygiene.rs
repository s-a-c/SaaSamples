//! Claim 9 names this file. The design's `aa_pool_hygiene` "runs first" and checks every pooled
//! connection of every role.
//!
//! The spike's file makes the same checks on the slot database, and it records when it ran.
//! `app::order::record` writes the process, the thread, and the time to the file named by
//! `S339_ORDER_LOG`, when that variable is set.

mod common;

use app::connections::Role;
use app::lease::{LeaseRunner, Scope};
use app::testing;
use laravel::Result;

fn record(test: &str) {
    app::order::record(test);
}

#[laravel::test(app = app::testing::test_app)]
async fn every_role_connection_is_clean() -> Result<()> {
    record("aa::every_role_connection_is_clean");

    let slot = testing::slot_database().await;
    let fixture = common::fixture_in(&slot, "aa canary", 2).await?;
    let mut seen = Vec::new();

    for role in Role::ALL {
        let connection = testing::role_connection(role).await?;
        let user = testing::text(&connection, "SELECT current_user").await?;
        let setting = testing::text(&connection, "SELECT coalesce(current_setting('app.tenant_id', true), 'never set')").await?;
        let transaction = testing::text(&connection, "SELECT coalesce(pg_current_xact_id_if_assigned()::text, 'none')").await?;

        println!("{} on {slot}: current_user {user:?}, app.tenant_id {setting:?}, assigned transaction {transaction:?}", role.connection_name());
        seen.push((role, user, setting, transaction));
    }

    // The canary rows belong to one Tenant. A lease for another Tenant reads none of them.
    let tenant = LeaseRunner::new(testing::role_connection(Role::Tenant).await?);
    let other_rows = tenant
        .read(&Scope::new(fixture.closed, "demo"), async |tx| {
            tx.query("SELECT count(*) AS albums FROM demo.albums WHERE tenant_id = $1")
                .bind(fixture.open)
                .scalar::<i64>()
                .await
                .map(|count| count.unwrap_or(0))
        })
        .await?;

    println!("A LEASE FOR ANOTHER TENANT READS {other_rows} OF THE CANARY'S ROWS.");

    for (role, user, setting, transaction) in &seen {
        assert_eq!(user.as_deref(), Some(role.login()), "{}", role.connection_name());
        assert!(matches!(setting.as_deref(), Some("" | "never set")), "{}: {setting:?}", role.connection_name());
        assert_eq!(transaction.as_deref(), Some("none"), "{}", role.connection_name());
    }
    assert_eq!(other_rows, 0);

    fixture.remove().await?;

    Ok(())
}
