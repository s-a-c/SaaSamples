//! Claim 2: `FORCE ROW LEVEL SECURITY` with the non-owner `NOBYPASSRLS` runtime roles enforces
//! tenant isolation, for `role_platform`, `role_tenant`, `role_impersonator`, and
//! `role_auth_bootstrap`.
//!
//! Every connection is raw `SQLx` as one role. The superuser is the control: it bypasses every
//! policy, which is why it is never a runtime role. Two probes run in a superuser transaction
//! that rolls back.

mod common;

use common::{attempt, connect, count, enter, rows, run, scalar, ACTOR, DATABASE};
use laravel::db::sqlx::Row;

fn record(test: &str) {
    app::order::record(test);
}

/// Call one probe function from the session that currently runs as `role_tenant`.
async fn probe(superuser: &mut laravel::db::sqlx::postgres::PgConnection, function: &str, tenant: i64) -> laravel::Result<Option<bool>> {
    scalar(superuser, &format!("SELECT platform.{function}({tenant})")).await
}

/// From a session that runs as `role_impersonator`: does the function allow the grant, and how
/// many Application rows does the Impersonation policy then show?
async fn revoked(superuser: &mut laravel::db::sqlx::postgres::PgConnection, grant: i64, tenant: i64) -> laravel::Result<(Option<bool>, i64)> {
    let allows: Option<bool> = scalar(superuser, &format!("SELECT platform.impersonation_allows({grant}, {tenant}, 'demo')")).await?;
    run(superuser, &format!("SELECT set_config('app.impersonation_grant_id', '{grant}', true)")).await?;
    let albums = count(superuser, "SELECT count(*) FROM demo.albums").await?;

    Ok((allows, albums))
}

#[laravel::test]
async fn a_tenant_sees_only_its_own_rows_and_cannot_reach_another_tenant() -> laravel::Result<()> {
    record("c02::a_tenant_sees_only_its_own_rows_and_cannot_reach_another_tenant");

    let fixture = common::fixture("c02 tenant", 3).await?;
    let mut tenant = connect("role_tenant", DATABASE).await?;

    let error = attempt(&mut tenant, "SELECT count(*) FROM demo.albums").await?.expect("no lease raises");

    assert!(error.contains("app.tenant_id"), "{error}");

    enter(&mut tenant, fixture.open).await?;

    let own = count(&mut tenant, &format!("SELECT count(*) FROM demo.albums WHERE tenant_id = {}", fixture.open)).await?;
    let other = count(&mut tenant, &format!("SELECT count(*) FROM demo.albums WHERE tenant_id = {}", fixture.closed)).await?;
    let tenants = count(&mut tenant, "SELECT count(*) FROM platform.tenants").await?;
    let entitlements = count(&mut tenant, "SELECT count(*) FROM platform.entitlements").await?;

    assert_eq!((own, other, tenants, entitlements), (3, 0, 1, 1));

    // The raise aborts the transaction unless a savepoint holds it.
    run(&mut tenant, "SAVEPOINT refused").await?;

    let error = attempt(
        &mut tenant,
        &format!("INSERT INTO demo.notes (tenant_id, body) VALUES ({}, 'a row for another Tenant')", fixture.closed),
    )
    .await?
    .expect("a write that names another Tenant raises");

    assert!(error.contains("new row violates row-level security policy"), "{error}");

    run(&mut tenant, "ROLLBACK TO SAVEPOINT refused").await?;

    let updated: Option<i64> = scalar(&mut tenant, "WITH changed AS (UPDATE demo.albums SET title = 'x' RETURNING 1) SELECT count(*) FROM changed").await?;

    assert_eq!(updated, Some(3), "the update reaches the open Tenant's three rows and no other");

    let error = attempt(&mut tenant, "SELECT count(*) FROM platform.platform_operators")
        .await?
        .expect("an operator table refuses the tenant role");

    assert!(error.contains("permission denied for table platform_operators"), "{error}");

    run(&mut tenant, "ROLLBACK").await?;

    Ok(())
}

#[laravel::test]
async fn a_closed_entitlement_reads_zero_rows_at_the_database() -> laravel::Result<()> {
    record("c02::a_closed_entitlement_reads_zero_rows_at_the_database");

    let fixture = common::fixture("c02 closed", 3).await?;
    let mut tenant = connect("role_tenant", DATABASE).await?;

    enter(&mut tenant, fixture.closed).await?;

    let albums = count(&mut tenant, "SELECT count(*) FROM demo.albums").await?;
    let is_open: Option<bool> = scalar(&mut tenant, &format!("SELECT platform.entitlement_is_open({}, 'demo')", fixture.closed)).await?;

    run(&mut tenant, "ROLLBACK").await?;

    assert_eq!((albums, is_open), (0, Some(false)), "the Entitlement says why the rows are zero");

    Ok(())
}

#[laravel::test]
async fn the_platform_role_has_no_grant_on_application_tables() -> laravel::Result<()> {
    record("c02::the_platform_role_has_no_grant_on_application_tables");

    let fixture = common::fixture("c02 platform", 3).await?;
    let mut platform = connect("role_platform", DATABASE).await?;

    for sql in ["SELECT count(*) FROM demo.albums", "SELECT count(*) FROM demo.notes"] {
        let error = attempt(&mut platform, sql).await?.unwrap_or_else(|| panic!("role_platform ran `{sql}`"));

        assert!(error.contains("permission denied for table"), "`{sql}` raised: {error}");
    }

    let tenants = count(&mut platform, "SELECT count(*) FROM platform.tenants").await?;
    let entitlements = count(&mut platform, "SELECT count(*) FROM platform.entitlements").await?;

    assert!(tenants >= 2 && entitlements >= 2, "the operator tables are open to the platform role: {tenants}, {entitlements}");
    assert!(fixture.open > 0);

    Ok(())
}

#[laravel::test]
async fn the_impersonator_reads_only_through_an_unexpired_unrevoked_grant() -> laravel::Result<()> {
    record("c02::the_impersonator_reads_only_through_an_unexpired_unrevoked_grant");

    let fixture = common::fixture("c02 impersonator", 3).await?;
    let mut impersonator = connect("role_impersonator", DATABASE).await?;

    let without_a_grant = count(&mut impersonator, "SELECT count(*) FROM demo.albums").await?;

    assert_eq!(without_a_grant, 0, "no grant set: zero rows, and no error");

    run(&mut impersonator, "BEGIN").await?;
    run(&mut impersonator, &format!("SELECT set_config('app.impersonation_grant_id', '{}', true)", fixture.grant)).await?;

    let granted = count(&mut impersonator, "SELECT count(*) FROM demo.albums").await?;
    let other = count(&mut impersonator, &format!("SELECT count(*) FROM demo.albums WHERE tenant_id = {}", fixture.closed)).await?;
    let error = attempt(&mut impersonator, "UPDATE demo.albums SET title = title")
        .await?
        .expect("the impersonator cannot write");

    assert!(error.contains("permission denied for table albums"), "{error}");

    run(&mut impersonator, "ROLLBACK").await?;

    let mut expired_or_revoked = Vec::new();

    for grant in [fixture.expired_grant, fixture.revoked_grant] {
        run(&mut impersonator, "BEGIN").await?;
        run(&mut impersonator, &format!("SELECT set_config('app.impersonation_grant_id', '{grant}', true)")).await?;
        expired_or_revoked.push(count(&mut impersonator, "SELECT count(*) FROM demo.albums").await?);
        run(&mut impersonator, "ROLLBACK").await?;
    }

    assert_eq!((granted, other), (3, 0));
    assert_eq!(expired_or_revoked, [0, 0]);

    Ok(())
}

#[laravel::test]
async fn the_bootstrap_role_reads_key_columns_only() -> laravel::Result<()> {
    record("c02::the_bootstrap_role_reads_key_columns_only");

    let fixture = common::fixture("c02 bootstrap", 2).await?;
    let mut auth = connect("role_auth_bootstrap", DATABASE).await?;

    let keys = rows(&mut auth, "SELECT id FROM platform.tenants").await?;
    let seen: Vec<i64> = keys.iter().map(|row| row.get(0)).collect();

    assert!(seen.contains(&fixture.open) && seen.contains(&fixture.closed), "the key columns are open");

    for sql in [
        "SELECT * FROM platform.tenants",
        "SELECT password_hash FROM platform.identities",
        "SELECT count(*) FROM platform.entitlements",
        "SELECT count(*) FROM demo.albums",
    ] {
        let error = attempt(&mut auth, sql).await?.unwrap_or_else(|| panic!("role_auth_bootstrap ran `{sql}`"));

        assert!(error.contains("permission denied"), "`{sql}` raised: {error}");
    }

    Ok(())
}

#[laravel::test]
async fn the_owner_is_subject_to_the_policies_and_no_policy_names_it() -> laravel::Result<()> {
    record("c02::the_owner_is_subject_to_the_policies_and_no_policy_names_it");

    let fixture = common::fixture("c02 owner", 3).await?;

    let mut owner = connect("role_migrator", DATABASE).await?;
    let mut superuser = connect(common::SUPERUSER, DATABASE).await?;

    // PostgreSQL always lets the owner of a function run it. The owner makes the scope function,
    // so a revoke on it cannot keep the owner out.
    run(&mut owner, "BEGIN").await?;
    let scope = attempt(&mut owner, &format!("SELECT platform.enter_tenant_scope({}, 'demo', uuid '{ACTOR}')", fixture.open)).await?;

    let owner_under_a_lease = count(&mut owner, "SELECT count(*) FROM demo.albums").await?;

    run(&mut owner, "ROLLBACK").await?;

    let insert = attempt(&mut owner, "INSERT INTO demo.notes (tenant_id, body) VALUES (1, 'a seed by the owner')")
        .await?
        .expect("the owner cannot write either");
    let superuser_sees = count(
        &mut superuser,
        &format!("SELECT count(*) FROM demo.albums WHERE tenant_id IN ({}, {})", fixture.open, fixture.closed),
    )
    .await?;

    assert_eq!(scope, None, "the owner runs its own scope function");
    assert_eq!(owner_under_a_lease, 0, "no policy names the owner, so even a lease reads zero rows and no error");
    assert_eq!(superuser_sees, 5, "the superuser sees every row of the two Tenants");
    assert!(insert.contains("new row violates row-level security policy"), "{insert}");

    Ok(())
}

#[laravel::test]
async fn the_designs_two_functions_read_nothing_and_say_closed() -> laravel::Result<()> {
    record("c02::the_designs_two_functions_read_nothing_and_say_closed");

    let fixture = common::fixture("c02 design as written", 3).await?;
    let mut superuser = connect(common::SUPERUSER, DATABASE).await?;

    // Take the three policies of migration 0006 away, which leaves the design as written. The
    // transaction rolls back, so the policies stay.
    run(&mut superuser, "BEGIN").await?;
    for (policy, table) in [
        ("entitlements_definer_read", "platform.entitlements"),
        ("grants_definer_read", "platform.impersonation_grants"),
        ("revocations_definer_read", "platform.impersonation_revocations"),
    ] {
        run(&mut superuser, &format!("DROP POLICY {policy} ON {table}")).await?;
    }

    run(&mut superuser, "SET ROLE role_tenant").await?;

    let entitlement: Option<bool> = scalar(&mut superuser, &format!("SELECT platform.entitlement_is_open({}, 'demo')", fixture.open)).await?;
    run(&mut superuser, &format!("SELECT platform.enter_tenant_scope({}, 'demo', uuid '{ACTOR}')", fixture.open)).await?;
    let albums = count(&mut superuser, "SELECT count(*) FROM demo.albums").await?;

    run(&mut superuser, "RESET ROLE").await?;
    run(&mut superuser, "SET ROLE role_impersonator").await?;

    let grant: Option<bool> = scalar(&mut superuser, &format!("SELECT platform.impersonation_allows({}, {}, 'demo')", fixture.grant, fixture.open)).await?;

    run(&mut superuser, "RESET ROLE").await?;
    run(&mut superuser, "ROLLBACK").await?;

    assert_eq!(entitlement, Some(false), "the Entitlement is open, and the function says it is not");
    assert_eq!(albums, 0, "a Tenant in a lease reads no Application row, and no error says why");
    assert_eq!(grant, Some(false), "the grant is valid, and the function says it is not");

    Ok(())
}

#[laravel::test]
async fn a_policy_on_one_of_two_tables_lets_a_revoked_grant_pass() -> laravel::Result<()> {
    record("c02::a_policy_on_one_of_two_tables_lets_a_revoked_grant_pass");

    let fixture = common::fixture("c02 partial remedy", 3).await?;
    let mut superuser = connect(common::SUPERUSER, DATABASE).await?;

    run(&mut superuser, "BEGIN").await?;
    run(&mut superuser, "DROP POLICY revocations_definer_read ON platform.impersonation_revocations").await?;
    run(&mut superuser, "SET ROLE role_impersonator").await?;

    let without_the_policy = revoked(&mut superuser, fixture.revoked_grant, fixture.open).await?;

    run(&mut superuser, "RESET ROLE").await?;
    run(&mut superuser, "CREATE POLICY revocations_definer_read ON platform.impersonation_revocations FOR SELECT TO role_migrator USING (true)").await?;
    run(&mut superuser, "SET ROLE role_impersonator").await?;

    let with_the_policy = revoked(&mut superuser, fixture.revoked_grant, fixture.open).await?;

    run(&mut superuser, "RESET ROLE").await?;
    run(&mut superuser, "ROLLBACK").await?;

    assert_eq!(without_the_policy, (Some(true), 3), "the revocation is there, and the function does not see it");
    assert_eq!(with_the_policy, (Some(false), 0), "the policy on the second table closes it");

    Ok(())
}

#[laravel::test]
async fn a_definer_function_owned_by_the_migrator_reads_no_row_of_a_force_rls_table() -> laravel::Result<()> {
    record("c02::a_definer_function_owned_by_the_migrator_reads_no_row_of_a_force_rls_table");

    let fixture = common::fixture("c02 definer", 2).await?;
    let mut superuser = connect(common::SUPERUSER, DATABASE).await?;

    run(&mut superuser, "BEGIN").await?;

    // The third function keeps its creator as owner. That is the superuser, which stands in for
    // an owner with `BYPASSRLS`. Both skip the policies the same way.
    for name in ["probe_tenant_exists_migrator", "probe_tenant_exists_platform", "probe_tenant_exists_bypass"] {
        run(
            &mut superuser,
            &format!(
                "CREATE FUNCTION platform.{name}(tenant bigint) RETURNS boolean LANGUAGE sql STABLE SECURITY DEFINER
                 SET search_path = pg_catalog, platform
                 AS $$ SELECT EXISTS (SELECT 1 FROM platform.tenants t WHERE t.id = $1) $$"
            ),
        )
        .await?;
        run(&mut superuser, &format!("REVOKE ALL ON FUNCTION platform.{name}(bigint) FROM PUBLIC")).await?;
        run(&mut superuser, &format!("GRANT EXECUTE ON FUNCTION platform.{name}(bigint) TO role_tenant")).await?;
    }

    run(&mut superuser, "ALTER FUNCTION platform.probe_tenant_exists_migrator(bigint) OWNER TO role_migrator").await?;
    run(&mut superuser, "ALTER FUNCTION platform.probe_tenant_exists_platform(bigint) OWNER TO role_platform").await?;
    run(&mut superuser, "SET ROLE role_tenant").await?;

    let as_migrator = probe(&mut superuser, "probe_tenant_exists_migrator", fixture.open).await?;
    let as_platform = probe(&mut superuser, "probe_tenant_exists_platform", fixture.open).await?;
    let as_bypass = probe(&mut superuser, "probe_tenant_exists_bypass", fixture.open).await?;
    let entitlement = scalar::<bool>(&mut superuser, &format!("SELECT platform.entitlement_is_open({}, 'demo')", fixture.open)).await?;

    run(&mut superuser, "RESET ROLE").await?;
    run(&mut superuser, "CREATE POLICY tenants_probe_read ON platform.tenants FOR SELECT TO role_migrator USING (true)").await?;
    run(&mut superuser, "SET ROLE role_tenant").await?;

    let with_a_policy_for_the_owner = probe(&mut superuser, "probe_tenant_exists_migrator", fixture.open).await?;

    run(&mut superuser, "RESET ROLE").await?;
    run(&mut superuser, "ROLLBACK").await?;

    assert_eq!(as_migrator, Some(false), "the Tenant exists, and the table's own owner reads no row");
    assert_eq!(as_platform, Some(true), "owned by role_platform, the function reads through that role's policy");
    assert_eq!(as_bypass, Some(true), "owned by a role that bypasses RLS, the function reads with no policy at all");
    assert_eq!(with_a_policy_for_the_owner, Some(true));
    assert_eq!(entitlement, Some(true), "the spike's own function reads, because migration 0006 admits role_migrator");

    Ok(())
}

#[laravel::test]
async fn the_bootstrap_role_reads_zero_rows_without_a_policy_of_its_own() -> laravel::Result<()> {
    record("c02::the_bootstrap_role_reads_zero_rows_without_a_policy_of_its_own");

    let mut superuser = connect(common::SUPERUSER, DATABASE).await?;

    run(&mut superuser, "BEGIN").await?;
    run(&mut superuser, "CREATE TABLE platform.probe_keys (id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY, secret text NOT NULL)").await?;
    run(&mut superuser, "ALTER TABLE platform.probe_keys ENABLE ROW LEVEL SECURITY").await?;
    run(&mut superuser, "ALTER TABLE platform.probe_keys FORCE ROW LEVEL SECURITY").await?;
    run(&mut superuser, "GRANT SELECT (id) ON platform.probe_keys TO role_auth_bootstrap").await?;
    run(&mut superuser, "INSERT INTO platform.probe_keys (secret) VALUES ('a password hash')").await?;
    run(&mut superuser, "SET ROLE role_auth_bootstrap").await?;

    let without_a_policy = count(&mut superuser, "SELECT count(*) FROM platform.probe_keys").await?;

    run(&mut superuser, "RESET ROLE").await?;
    run(&mut superuser, "CREATE POLICY probe_keys_auth ON platform.probe_keys FOR SELECT TO role_auth_bootstrap USING (true)").await?;
    run(&mut superuser, "SET ROLE role_auth_bootstrap").await?;

    let with_a_policy = count(&mut superuser, "SELECT count(*) FROM platform.probe_keys").await?;
    let denied = attempt(&mut superuser, "SELECT secret FROM platform.probe_keys").await?.expect("the grant stays on key columns");

    // The refusal aborted the transaction, so `ROLLBACK` is the only statement left.
    run(&mut superuser, "ROLLBACK").await?;

    assert_eq!((without_a_policy, with_a_policy), (0, 1), "a grant is not enough on a FORCE RLS table");
    assert!(denied.contains("permission denied for table probe_keys"), "{denied}");

    Ok(())
}

#[laravel::test]
async fn a_cached_plan_carries_no_tenant_into_the_next_lease() -> laravel::Result<()> {
    record("c02::a_cached_plan_carries_no_tenant_into_the_next_lease");

    let fixture = common::fixture("c02 cached plan", 3).await?;
    let mut tenant = connect("role_tenant", DATABASE).await?;

    run(&mut tenant, "SET plan_cache_mode = force_generic_plan").await?;

    enter(&mut tenant, fixture.open).await?;
    run(&mut tenant, "PREPARE p(bigint) AS SELECT count(*) FROM demo.albums WHERE id > $1").await?;
    run(&mut tenant, "EXECUTE p(0)").await?;
    run(&mut tenant, "COMMIT").await?;

    laravel::db::sqlx::query("UPDATE platform.entitlements SET validity = tstzrange(lower(validity), NULL, '[)') WHERE tenant_id = $1")
        .bind(fixture.closed)
        .execute(&mut connect("role_platform", DATABASE).await?)
        .await?;

    enter(&mut tenant, fixture.closed).await?;
    let second_tenant: i64 = scalar(&mut tenant, "EXECUTE p(0)").await?.expect("a count");
    run(&mut tenant, "COMMIT").await?;

    laravel::db::sqlx::query("UPDATE platform.entitlements SET validity = tstzrange(lower(validity), now(), '[)') WHERE tenant_id = $1")
        .bind(fixture.closed)
        .execute(&mut connect("role_platform", DATABASE).await?)
        .await?;

    assert_eq!(second_tenant, 2, "Tenant 2 sees its own two rows through the plan cached for Tenant 1");

    Ok(())
}
