---
type: plan
title: T5 — PG 19 RLS, Lease, and Test Harness Spike
description: Wayfinder prototype ticket S-339. Proves nine RLS, lease, schema-guard, and test-harness claims on PostgreSQL 19 from Postgres.app.
tags: [wayfinder, saasamples, postgresql, rls, laravel-rust]
timestamp: 2026-12-02
provenance: agent
status: draft
related: [docs/0302, docs/030302, docs/030304, docs/0502]
---
# T5 — PG 19 RLS, Lease, and Test Harness Spike

<!-- generated-toc -->
<details>
  <summary style="font-size: 1.25em; font-weight: bold; margin: 0.83em 0; cursor: pointer;">
    Expand for Table of Contents
  </summary>

- [1. ❓ Question](#1--question)
- [2. ✅ Resolution](#2--resolution)

</details>

---
- **Type:** `wayfinder:prototype` (HITL)
- **Status:** Open · Unclaimed
- **Linear:** [S-339](https://linear.app/s-a-c/issue/S-339). Linear is the source of truth. This file is a local copy.
- **Blocked by:** none.
- **In the design:** Stages 2 and 6, and the Technical Plan sections "Leases: the unit of work", "Schema guard at migration time", and "Test harness".
- **History:** retitled and rewritten on 2026-12-02. It was "PG 18 RLS + Livewire Epoch Harness Spike" and targeted Herd PostgreSQL 18 on port 5437.

## 1. ❓ Question

Can the following be proven on PostgreSQL `19.0`, from `Postgres.app`, at `127.0.0.1:5445`, against `laravel-rust 0.1.4`?

1. `set_config(..., true)` leases fail loud when tenant context is missing. No silent empty result. `SET TRANSACTION READ ONLY` is accepted as the first statement of a read lease.
2. `FORCE ROW LEVEL SECURITY` plus the non-owner `NOBYPASSRLS` runtime roles enforce tenant isolation. The roles are `role_platform`, `role_tenant`, `role_impersonator`, and `role_auth_bootstrap`.
3. The Entitlement function inside an RLS policy evaluates once per statement as an InitPlan, not once per row.
4. `platform.assert_application_isolated(schema, reference_tables)` raises one aggregated error naming each unmet condition, and a failed check leaves no table behind. This also answers whether the framework runs one migration inside one transaction.
5. The framework's `refresh_database()` pins every non-default connection into a single-connection outer transaction. This was read in the crate source on 2026-12-02 and not run. If it holds, a read lease fails inside the savepoints, and one role cannot see another role's write. Prove it or disprove it.
6. A custom `test_app()` can build the runtime-role connections as ordinary connections on the leased slot database. The production lease runner and connection selection then run under test, with only the database name substituted.
7. `drop_all()` reaches every schema once the migrator connection sets `search_path` to all of them. `laravel migrate:fresh` leaves no table behind.
8. A lease future cancelled between two statements returns a connection with no open transaction and no `app.tenant_id` setting. Cancel leases on purpose and inspect the pooled connection by `pg_backend_pid()`.
9. `cargo test` runs test files in name order, so a file named `aa_pool_hygiene` runs before the others.

## 2. ✅ Resolution

None yet. The design's test harness and schema guard are written to hold whether or not items 5 and 9 are true. The spike decides which branch of each is built.
