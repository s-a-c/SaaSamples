//! Claim 1: `set_config(..., true)` leases fail loud when tenant context is missing, with no
//! silent empty result, and `SET TRANSACTION READ ONLY` is accepted first in a read lease.
//!
//! Every connection here is raw `SQLx` as `role_tenant`, so each `BEGIN` is a real one.

mod common;

use common::{attempt, connect, count, enter, run, scalar, ACTOR, DATABASE};

fn record(test: &str) {
    app::order::record(test);
}

#[laravel::test]
async fn a_setting_set_for_the_transaction_ends_with_the_transaction() -> laravel::Result<()> {
    record("c01::a_setting_set_for_the_transaction_ends_with_the_transaction");

    let mut tenant = connect("role_tenant", DATABASE).await?;

    run(&mut tenant, "BEGIN").await?;
    run(&mut tenant, &format!("SELECT platform.enter_tenant_scope(1, 'demo', uuid '{ACTOR}')")).await?;

    let settings: String = scalar(
        &mut tenant,
        "SELECT current_setting('app.tenant_id', true) || '|' || current_setting('app.application_id', true)
            || '|' || current_setting('app.actor_id', true)",
    )
    .await?
    .expect("three settings");

    assert_eq!(settings, format!("1|demo|{ACTOR}"));

    let pid_inside: i32 = scalar(&mut tenant, "SELECT pg_backend_pid()").await?.expect("a pid");
    run(&mut tenant, "COMMIT").await?;

    let after_commit: Option<String> = scalar(&mut tenant, "SELECT current_setting('app.tenant_id', true)").await?;
    let pid_after: i32 = scalar(&mut tenant, "SELECT pg_backend_pid()").await?.expect("a pid");

    assert_eq!(after_commit.as_deref(), Some(""), "the setting cannot outlive the transaction");
    assert_eq!(pid_inside, pid_after, "the same backend is asked");

    run(&mut tenant, "BEGIN").await?;
    run(&mut tenant, &format!("SELECT platform.enter_tenant_scope(1, 'demo', uuid '{ACTOR}')")).await?;
    run(&mut tenant, "ROLLBACK").await?;

    let after_rollback: Option<String> = scalar(&mut tenant, "SELECT current_setting('app.tenant_id', true)").await?;

    assert_eq!(after_rollback.as_deref(), Some(""));

    Ok(())
}

#[laravel::test]
async fn the_scope_call_outside_a_transaction_raises_nothing_and_keeps_nothing() -> laravel::Result<()> {
    record("c01::the_scope_call_outside_a_transaction_raises_nothing_and_keeps_nothing");

    let mut tenant = connect("role_tenant", DATABASE).await?;

    let error = attempt(&mut tenant, &format!("SELECT platform.enter_tenant_scope(1, 'demo', uuid '{ACTOR}')")).await?;

    assert_eq!(error, None, "the scope call itself does not raise");

    let setting: Option<String> = scalar(&mut tenant, "SELECT current_setting('app.tenant_id', true)").await?;

    assert!(
        setting.is_none() || setting.as_deref() == Some(""),
        "the setting lasted only for that statement: {setting:?}"
    );

    let error = attempt(&mut tenant, "SELECT count(*) FROM demo.notes").await?.expect("the next statement raises");

    assert!(error.contains("app.tenant_id"), "{error}");

    Ok(())
}

#[laravel::test]
async fn a_read_lease_accepts_read_only_first_and_refuses_a_write() -> laravel::Result<()> {
    record("c01::a_read_lease_accepts_read_only_first_and_refuses_a_write");

    let fixture = common::fixture("c01 read lease", 3).await?;
    let mut tenant = connect("role_tenant", DATABASE).await?;

    run(&mut tenant, "BEGIN").await?;
    run(&mut tenant, "SET TRANSACTION READ ONLY").await?;
    run(&mut tenant, &format!("SELECT platform.enter_tenant_scope({}, 'demo', uuid '{ACTOR}')", fixture.open)).await?;

    let albums = count(&mut tenant, "SELECT count(*) FROM demo.albums").await?;

    assert_eq!(albums, 3);

    let error = attempt(&mut tenant, "INSERT INTO demo.notes (tenant_id, body) VALUES (1, 'a write in a read lease')")
        .await?
        .expect("a write in a read lease raises");

    assert!(error.contains("cannot execute INSERT in a read-only transaction"), "{error}");

    run(&mut tenant, "ROLLBACK").await?;

    Ok(())
}

#[laravel::test]
async fn read_only_is_also_accepted_after_the_scope_call() -> laravel::Result<()> {
    record("c01::read_only_is_also_accepted_after_the_scope_call");

    let mut tenant = connect("role_tenant", DATABASE).await?;

    run(&mut tenant, "BEGIN").await?;
    run(&mut tenant, &format!("SELECT platform.enter_tenant_scope(1, 'demo', uuid '{ACTOR}')")).await?;

    let error = attempt(&mut tenant, "SET TRANSACTION READ ONLY").await?;

    assert_eq!(error, None, "PostgreSQL does not enforce the order the design lists");

    run(&mut tenant, "ROLLBACK").await?;

    Ok(())
}

#[laravel::test]
async fn without_a_lease_every_read_and_write_raises() -> laravel::Result<()> {
    record("c01::without_a_lease_every_read_and_write_raises");

    common::fixture("c01 no lease", 3).await?;

    let mut fresh = connect("role_tenant", DATABASE).await?;

    for sql in [
        "SELECT count(*) FROM demo.albums",
        "SELECT count(*) FROM demo.notes",
        "SELECT * FROM demo.notes",
        "UPDATE demo.albums SET title = title",
        "DELETE FROM demo.albums",
        "INSERT INTO demo.notes (tenant_id, body) VALUES (1, 'no lease')",
    ] {
        let error = attempt(&mut fresh, sql).await?.unwrap_or_else(|| panic!("no lease, yet `{sql}` was accepted"));

        assert!(error.contains("app.tenant_id"), "`{sql}` raised: {error}");
    }

    Ok(())
}

#[laravel::test]
async fn the_error_names_the_setting_only_after_a_lease_ran_on_the_connection() -> laravel::Result<()> {
    record("c01::the_error_names_the_setting_only_after_a_lease_ran_on_the_connection");

    let mut tenant = connect("role_tenant", DATABASE).await?;

    let on_a_fresh_connection = attempt(&mut tenant, "SELECT count(*) FROM demo.notes").await?.expect("it raises");

    assert!(
        on_a_fresh_connection.contains("unrecognized configuration parameter \"app.tenant_id\""),
        "{on_a_fresh_connection}"
    );

    enter(&mut tenant, 1).await?;
    run(&mut tenant, "COMMIT").await?;

    let after_a_lease = attempt(&mut tenant, "SELECT count(*) FROM demo.notes").await?.expect("it raises");

    assert!(after_a_lease.contains("app.tenant_id is empty: no lease is open"), "{after_a_lease}");

    Ok(())
}

#[laravel::test]
async fn a_guard_that_treats_null_as_empty_names_the_setting_on_a_fresh_connection() -> laravel::Result<()> {
    record("c01::a_guard_that_treats_null_as_empty_names_the_setting_on_a_fresh_connection");

    let mut superuser = connect(common::SUPERUSER, DATABASE).await?;

    run(&mut superuser, "BEGIN").await?;
    run(
        &mut superuser,
        "CREATE FUNCTION platform.probe_current_tenant() RETURNS bigint LANGUAGE plpgsql STABLE AS $$
         BEGIN
             IF NULLIF(current_setting('app.tenant_id', true), '') IS NULL THEN
                 RAISE EXCEPTION 'app.tenant_id is empty: no lease is open';
             END IF;
             RETURN current_setting('app.tenant_id')::bigint;
         END $$",
    )
    .await?;
    run(&mut superuser, "GRANT EXECUTE ON FUNCTION platform.probe_current_tenant() TO role_tenant").await?;
    run(&mut superuser, "SET ROLE role_tenant").await?;

    let error = attempt(&mut superuser, "SELECT platform.probe_current_tenant()").await?.expect("it raises");

    // The raise aborted the transaction, so `ROLLBACK` is the only statement left. It undoes the
    // function, the grant, and the role change together.
    run(&mut superuser, "ROLLBACK").await?;

    assert!(error.contains("app.tenant_id is empty: no lease is open"), "{error}");

    Ok(())
}

#[laravel::test]
async fn a_cached_generic_plan_without_a_lease_returns_zero_rows_and_no_error() -> laravel::Result<()> {
    record("c01::a_cached_generic_plan_without_a_lease_returns_zero_rows_and_no_error");

    let mut tenant = connect("role_tenant", DATABASE).await?;

    run(&mut tenant, "SET plan_cache_mode = force_generic_plan").await?;
    run(&mut tenant, "BEGIN").await?;
    run(&mut tenant, &format!("SELECT platform.enter_tenant_scope(1, 'demo', uuid '{ACTOR}')")).await?;
    run(&mut tenant, "PREPARE e(bigint) AS SELECT count(*) FROM demo.notes WHERE id > $1").await?;
    run(&mut tenant, "PREPARE a(bigint) AS SELECT count(*) FROM demo.albums WHERE id > $1").await?;
    run(&mut tenant, "EXECUTE e(0)").await?;
    run(&mut tenant, "EXECUTE a(999999999)").await?;
    run(&mut tenant, "COMMIT").await?;

    let notes: i64 = scalar(&mut tenant, "EXECUTE e(0)").await?.expect("a count");
    let albums: i64 = scalar(&mut tenant, "EXECUTE a(999999999)").await?.expect("a count");

    assert_eq!((notes, albums), (0, 0), "no lease, no row, and no error");

    Ok(())
}

#[laravel::test]
async fn planning_every_statement_afresh_closes_that_corner() -> laravel::Result<()> {
    record("c01::planning_every_statement_afresh_closes_that_corner");

    let mut tenant = connect("role_tenant", DATABASE).await?;

    run(&mut tenant, "SET plan_cache_mode = force_custom_plan").await?;
    run(&mut tenant, "BEGIN").await?;
    run(&mut tenant, &format!("SELECT platform.enter_tenant_scope(1, 'demo', uuid '{ACTOR}')")).await?;
    run(&mut tenant, "PREPARE e(bigint) AS SELECT count(*) FROM demo.notes WHERE id > $1").await?;
    run(&mut tenant, "PREPARE a(bigint) AS SELECT count(*) FROM demo.albums WHERE id > $1").await?;
    run(&mut tenant, "EXECUTE e(0)").await?;
    run(&mut tenant, "EXECUTE a(999999999)").await?;
    run(&mut tenant, "COMMIT").await?;

    for statement in ["EXECUTE e(0)", "EXECUTE a(999999999)"] {
        let error = attempt(&mut tenant, statement).await?.unwrap_or_else(|| panic!("no lease, yet `{statement}` was accepted"));

        assert!(error.contains("app.tenant_id is empty: no lease is open"), "`{statement}` raised: {error}");
    }

    Ok(())
}
