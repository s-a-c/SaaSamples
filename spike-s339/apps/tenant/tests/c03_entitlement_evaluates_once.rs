//! Claim 3: `platform.entitlement_is_open` inside an RLS policy evaluates once per statement as
//! an InitPlan, not once per row.
//!
//! The measurement counts the calls. A superuser session turns function tracking on and then
//! takes `role_tenant`, so the policy applies. Several policy forms run on the same 200000 rows,
//! and the probe tables are dropped at the end.
//!
//! `pg_stat_user_functions` counts the calls of every session of the database, so the tests of
//! this file run one at a time, and `cargo test` runs one test binary at a time.

mod common;

use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::Instant;

use common::{connect, run, scalar, ACTOR, DATABASE};
use laravel::db::sqlx::postgres::PgConnection;
use laravel::db::sqlx::Row;
use laravel::Result;

fn record(test: &str) {
    app::order::record(test);
}

const ROWS: i64 = 200_000;

static SERIAL: OnceLock<Mutex<()>> = OnceLock::new();

/// Hold this for the whole test, so no other test of this file changes the call counts.
fn one_at_a_time() -> MutexGuard<'static, ()> {
    SERIAL.get_or_init(|| Mutex::new(())).lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

struct Measurement {
    plan: Vec<String>,
    elapsed_ms: f64,
    /// How many times each measured function ran, in the order they were named.
    calls: Vec<i64>,
}

impl Measurement {
    fn plan(&self) -> String {
        self.plan.join("\n")
    }
}

async fn calls(superuser: &mut PgConnection, function: &str) -> Result<Option<i64>> {
    run(superuser, "SELECT pg_stat_force_next_flush()").await?;

    scalar::<i64>(
        superuser,
        &format!("SELECT calls FROM pg_stat_user_functions WHERE schemaname = 'platform' AND funcname = '{function}'"),
    )
    .await
}

/// Run one statement inside a lease, as `role_tenant`, and count the calls of each function.
async fn measure(superuser: &mut PgConnection, tenant: i64, sql: &str, functions: &[&str]) -> Result<Measurement> {
    run(superuser, "RESET ROLE").await?;
    let mut before = Vec::new();

    for function in functions {
        before.push(calls(superuser, function).await?.unwrap_or(0));
    }

    run(superuser, "SET ROLE role_tenant").await?;
    run(superuser, "BEGIN").await?;
    run(superuser, &format!("SELECT platform.enter_tenant_scope({tenant}, 'demo', uuid '{ACTOR}')")).await?;

    let started = Instant::now();
    let plan = common::rows(superuser, sql).await?;
    let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
    let plan: Vec<String> = plan.iter().map(|row| row.get::<String, _>(0)).collect();

    run(superuser, "COMMIT").await?;
    run(superuser, "RESET ROLE").await?;

    let mut counted = Vec::new();

    for (function, before) in functions.iter().zip(before) {
        counted.push(calls(superuser, function).await?.unwrap_or(0) - before);
    }

    Ok(Measurement { plan, elapsed_ms, calls: counted })
}

#[laravel::test]
async fn the_policy_as_written_evaluates_the_entitlement_once_per_row() -> laravel::Result<()> {
    record("c03::the_policy_as_written_evaluates_the_entitlement_once_per_row");

    let _serial = one_at_a_time();
    let fixture = common::fixture("c03 entitlement", ROWS).await?;
    let mut superuser = connect(common::SUPERUSER, DATABASE).await?;

    run(&mut superuser, "SET track_functions = 'all'").await?;

    let design = measure(&mut superuser, fixture.open, "EXPLAIN (ANALYZE, BUFFERS) SELECT count(*) FROM demo.albums", &["entitlement_is_open"]).await?;

    println!("DESIGN POLICY ON demo.albums\n{}\n", design.plan());
    println!("calls of entitlement_is_open: {}, elapsed ms: {:.0}", design.calls[0], design.elapsed_ms);

    assert!(design.plan().contains("Filter: ((tenant_id = platform.current_tenant()) AND platform.entitlement_is_open("), "{}", design.plan());
    assert!(!design.plan().contains("InitPlan"), "{}", design.plan());
    assert_eq!(design.calls[0], ROWS, "once per row, and no InitPlan");

    run(&mut superuser, "RESET track_functions").await?;
    fixture.remove().await?;

    Ok(())
}

#[laravel::test]
async fn the_designs_wrapper_runs_once_per_statement_only_as_a_scalar_subquery() -> Result<()> {
    record("c03::the_designs_wrapper_runs_once_per_statement_only_as_a_scalar_subquery");

    let _serial = one_at_a_time();
    let fixture = common::fixture("c03 wrapper", 0).await?;
    let mut superuser = connect(common::SUPERUSER, DATABASE).await?;

    run(&mut superuser, "SET track_functions = 'all'").await?;

    // The function the design names in Stage 5, `platform.application_rows_visible(application)`.
    // It takes the Application alone and ORs the Tenant clause with the Impersonation clause.
    run(
        &mut superuser,
        "CREATE FUNCTION platform.s339_probe_rows_visible(application text) RETURNS boolean LANGUAGE sql STABLE
         SECURITY DEFINER SET search_path = pg_catalog, platform AS $$
             SELECT platform.entitlement_is_open(platform.current_tenant(), $1)
                 OR platform.impersonation_allows(
                     NULLIF(current_setting('app.impersonation_grant_id', true), '')::bigint,
                     platform.current_tenant(), $1) $$",
    )
    .await?;
    run(&mut superuser, "GRANT EXECUTE ON FUNCTION platform.s339_probe_rows_visible(text) TO role_tenant").await?;

    let forms: [(&str, &[&str]); 3] = [
        (
            "w2",
            &["AS PERMISSIVE FOR ALL TO role_tenant USING (tenant_id = platform.current_tenant() AND platform.s339_probe_rows_visible('demo'))"],
        ),
        (
            "w4",
            &[
                "AS PERMISSIVE FOR ALL TO role_tenant USING (tenant_id = platform.current_tenant())",
                "AS RESTRICTIVE FOR ALL TO role_tenant USING (platform.s339_probe_rows_visible('demo'))",
            ],
        ),
        (
            "w5",
            &["AS PERMISSIVE FOR ALL TO role_tenant USING (tenant_id = platform.current_tenant() AND (SELECT platform.s339_probe_rows_visible('demo')))"],
        ),
    ];

    for (table, policies) in forms {
        run(&mut superuser, &format!("CREATE TABLE demo.{table} (LIKE demo.albums INCLUDING ALL)")).await?;
        run(&mut superuser, &format!("INSERT INTO demo.{table} (tenant_id, title) SELECT {}, 'album ' || g FROM generate_series(1, {ROWS}) g", fixture.open)).await?;
        run(&mut superuser, &format!("ALTER TABLE demo.{table} ENABLE ROW LEVEL SECURITY")).await?;
        run(&mut superuser, &format!("ALTER TABLE demo.{table} FORCE ROW LEVEL SECURITY")).await?;

        for (index, policy) in policies.iter().enumerate() {
            run(&mut superuser, &format!("CREATE POLICY {table}_{index} ON demo.{table} {policy}")).await?;
        }

        run(&mut superuser, &format!("GRANT SELECT ON demo.{table} TO role_tenant")).await?;
    }

    let functions = ["s339_probe_rows_visible", "entitlement_is_open"];
    let direct = measure(&mut superuser, fixture.open, "EXPLAIN (ANALYZE, BUFFERS) SELECT count(*) FROM demo.w2", &functions).await?;
    let split = measure(&mut superuser, fixture.open, "EXPLAIN (ANALYZE, BUFFERS) SELECT count(*) FROM demo.w4", &functions).await?;
    let subquery = measure(&mut superuser, fixture.open, "EXPLAIN (ANALYZE, BUFFERS) SELECT count(*) FROM demo.w5", &functions).await?;

    for (name, measurement) in [("W2, the call written in the policy", &direct), ("W4, the call in a second, restrictive policy", &split), ("W5, the call as a scalar subquery", &subquery)] {
        println!("FORM {name}\n{}\n", measurement.plan());
        println!("calls of the wrapper: {}, calls of entitlement_is_open: {}, elapsed ms: {:.0}", measurement.calls[0], measurement.calls[1], measurement.elapsed_ms);
    }

    run(&mut superuser, "DROP TABLE demo.w2, demo.w4, demo.w5").await?;
    run(&mut superuser, "DROP FUNCTION platform.s339_probe_rows_visible(text)").await?;
    run(&mut superuser, "RESET track_functions").await?;
    fixture.remove().await?;

    assert_eq!(direct.calls[0], ROWS, "the design's sentence says once per statement. The call runs once per row");
    assert_eq!(split.calls[0], ROWS, "a second policy does not help: the planner merges it into the row filter");
    assert!(subquery.plan().contains("InitPlan"), "{}", subquery.plan());
    assert_eq!(subquery.calls, [1, 1], "as a scalar subquery the wrapper runs once, and so does the Entitlement function");

    Ok(())
}

#[laravel::test]
async fn an_update_pays_twice_per_row() -> laravel::Result<()> {
    record("c03::an_update_pays_twice_per_row");

    let _serial = one_at_a_time();
    let fixture = common::fixture("c03 update", 1_000).await?;
    let mut superuser = connect(common::SUPERUSER, DATABASE).await?;

    run(&mut superuser, "SET track_functions = 'all'").await?;

    let update = measure(
        &mut superuser,
        fixture.open,
        "EXPLAIN (ANALYZE, BUFFERS) UPDATE demo.albums SET title = title",
        &["entitlement_is_open"],
    )
    .await?;

    println!("UPDATE OF 1000 ROWS\n{}\n", update.plan());
    println!("calls of entitlement_is_open: {}, elapsed ms: {:.0}", update.calls[0], update.elapsed_ms);

    assert_eq!(update.calls[0], 2 * 1_000, "once in USING and once in WITH CHECK, for every row");

    run(&mut superuser, "RESET track_functions").await?;
    fixture.remove().await?;

    Ok(())
}

#[laravel::test]
async fn three_alternative_forms_on_the_same_rows() -> laravel::Result<()> {
    record("c03::three_alternative_forms_on_the_same_rows");

    let _serial = one_at_a_time();
    let fixture = common::fixture("c03 forms", ROWS).await?;
    let mut superuser = connect(common::SUPERUSER, DATABASE).await?;

    run(&mut superuser, "SET track_functions = 'all'").await?;
    run(&mut superuser, "BEGIN").await?;
    run(&mut superuser, "DROP TABLE IF EXISTS demo.p_b, demo.p_d, demo.p_e, platform.entitlement_open CASCADE").await?;
    run(&mut superuser, "DROP TRIGGER IF EXISTS entitlements_projection ON platform.entitlements").await?;
    run(&mut superuser, "DROP FUNCTION IF EXISTS platform.refresh_entitlement_open(), platform.entitlement_is_open_projection(bigint, text)").await?;

    run(&mut superuser, "CREATE TABLE platform.entitlement_open (tenant_id BIGINT NOT NULL, application_id TEXT NOT NULL, PRIMARY KEY (tenant_id, application_id))").await?;
    run(
        &mut superuser,
        "CREATE FUNCTION platform.refresh_entitlement_open() RETURNS trigger LANGUAGE plpgsql SECURITY DEFINER AS $$
         BEGIN
             DELETE FROM platform.entitlement_open WHERE tenant_id = OLD.tenant_id AND application_id = OLD.application_id;
             IF TG_OP <> 'DELETE' THEN
                 DELETE FROM platform.entitlement_open WHERE tenant_id = NEW.tenant_id AND application_id = NEW.application_id;
                 IF NEW.validity @> now() THEN
                     INSERT INTO platform.entitlement_open (tenant_id, application_id) VALUES (NEW.tenant_id, NEW.application_id);
                 END IF;
             END IF;
             RETURN NULL;
         END $$",
    )
    .await?;
    run(&mut superuser, "CREATE TRIGGER entitlements_projection AFTER INSERT OR UPDATE OR DELETE ON platform.entitlements FOR EACH ROW EXECUTE FUNCTION platform.refresh_entitlement_open()").await?;
    run(&mut superuser, "INSERT INTO platform.entitlement_open SELECT tenant_id, application_id FROM platform.entitlements WHERE validity @> now()").await?;
    run(
        &mut superuser,
        "CREATE FUNCTION platform.entitlement_is_open_projection(tenant bigint, application text) RETURNS boolean LANGUAGE sql STABLE
         SECURITY DEFINER SET search_path = pg_catalog, platform AS $$
             SELECT EXISTS (SELECT 1 FROM platform.entitlement_open o WHERE o.tenant_id = $1 AND o.application_id = $2) $$",
    )
    .await?;
    run(&mut superuser, "GRANT EXECUTE ON FUNCTION platform.entitlement_is_open_projection(bigint, text) TO role_tenant").await?;
    run(&mut superuser, "COMMIT").await?;

    let policies = [
        (
            "p_b",
            "USING (tenant_id = platform.current_tenant() AND (SELECT platform.entitlement_is_open(platform.current_tenant(), 'demo')))",
        ),
        (
            "p_d",
            "USING (tenant_id = platform.current_tenant() AND EXISTS (SELECT 1 FROM platform.entitlements e
                     WHERE e.tenant_id = platform.current_tenant() AND e.application_id = 'demo' AND e.validity @> now()))",
        ),
        (
            "p_e",
            "USING (tenant_id = platform.current_tenant() AND platform.entitlement_is_open_projection(platform.current_tenant(), 'demo'))",
        ),
    ];

    for (table, policy) in policies {
        run(&mut superuser, &format!("DROP TABLE IF EXISTS demo.{table} CASCADE")).await?;
        run(&mut superuser, &format!("CREATE TABLE demo.{table} (LIKE demo.albums INCLUDING ALL)")).await?;
        run(&mut superuser, &format!("INSERT INTO demo.{table} OVERRIDING SYSTEM VALUE SELECT * FROM demo.albums")).await?;
        run(&mut superuser, &format!("ALTER TABLE demo.{table} ENABLE ROW LEVEL SECURITY")).await?;
        run(&mut superuser, &format!("ALTER TABLE demo.{table} FORCE ROW LEVEL SECURITY")).await?;
        run(&mut superuser, &format!("CREATE POLICY {table} ON demo.{table} FOR ALL TO role_tenant {policy}")).await?;
        run(&mut superuser, &format!("GRANT SELECT ON demo.{table} TO role_tenant")).await?;
    }

    let subquery = measure(&mut superuser, fixture.open, "EXPLAIN (ANALYZE, BUFFERS) SELECT count(*) FROM demo.p_b", &["entitlement_is_open"]).await?;
    let exists = measure(&mut superuser, fixture.open, "EXPLAIN (ANALYZE, BUFFERS) SELECT count(*) FROM demo.p_d", &["entitlement_is_open"]).await?;
    let projection = measure(&mut superuser, fixture.open, "EXPLAIN (ANALYZE, BUFFERS) SELECT count(*) FROM demo.p_e", &["entitlement_is_open_projection"]).await?;

    for (name, measurement) in [("B, the call in a scalar subquery", &subquery), ("D, an uncorrelated EXISTS", &exists), ("E, the projection the design names", &projection)] {
        println!("FORM {name}\n{}\n", measurement.plan());
        println!("calls: {}, elapsed ms: {:.0}", measurement.calls[0], measurement.elapsed_ms);
    }

    run(&mut superuser, "BEGIN").await?;
    run(&mut superuser, "DROP TABLE demo.p_b, demo.p_d, demo.p_e").await?;
    run(&mut superuser, "DROP TRIGGER entitlements_projection ON platform.entitlements").await?;
    run(&mut superuser, "DROP TABLE platform.entitlement_open").await?;
    run(&mut superuser, "DROP FUNCTION platform.refresh_entitlement_open(), platform.entitlement_is_open_projection(bigint, text)").await?;
    run(&mut superuser, "COMMIT").await?;
    run(&mut superuser, "RESET track_functions").await?;
    fixture.remove().await?;

    assert!(subquery.plan().contains("InitPlan"), "{}", subquery.plan());
    assert_eq!(subquery.calls[0], 1, "the subquery form runs the function once");
    assert!(exists.plan().contains("InitPlan"), "{}", exists.plan());
    assert_eq!(exists.calls[0], 0, "the EXISTS form needs no function");
    assert!(!projection.plan().contains("InitPlan"), "{}", projection.plan());
    assert_eq!(projection.calls[0], ROWS, "the projection with the policies unchanged still runs once per row");

    // No assertion on the printed milliseconds: every run adds its rows to `demo.albums`, so the
    // scan alone grows from run to run. The timings that compare forms on equal rows are in the
    // ticket, measured in `psql`.

    Ok(())
}
