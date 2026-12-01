---
type: plan
title: T5 — PG 18 RLS + Livewire Epoch Harness Spike
description: Wayfinder prototype ticket S-339. Prove fail-loud SET LOCAL leases, forced RLS under separate runtime roles, composite key locality, stale Livewire snapshot rejection, and rollback-surviving audit writes on Herd PostgreSQL 18.
tags: [wayfinder, saasamples, postgresql, rls, livewire]
timestamp: 2026-12-01
provenance: agent
status: draft
related: [docs/0302, docs/030302, docs/030304, docs/0502]
---
# T5 — PG 18 RLS + Livewire Epoch Harness Spike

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
- **Linear:** [S-339](https://linear.app/s-a-c/issue/S-339). Linear is the source of truth; this file is a local copy.
- **Blocked by:** none. Both former blockers, T1 and T2, are Done.
- **In the design:** Stage 6, `EntitlementCheckEvaluatesOnceTest.php`. Stage 10, `ReplayedSnapshotIsRejectedTest.php`. Stage 2, `MissingContextFailsLoudTest.php`.

## 1. ❓ Question

Can the following be proven on Herd PostgreSQL `18.0` at `127.0.0.1:5437`?

1. `SET LOCAL` leases fail loud when tenant context is missing. No silent empty result.
2. `FORCE ROW LEVEL SECURITY` plus the non-owner `NOBYPASSRLS` runtime roles enforce tenant isolation. The roles are `role_platform`, `role_tenant`, `role_impersonator`, and `role_auth_bootstrap`.
3. Composite `(tenant_id, id)` keys give useful B-tree index locality.
4. A replayed `/livewire/update` request carrying a stale epoch token is rejected before any domain query runs.
5. The Entitlement function inside an RLS policy evaluates once per statement as an InitPlan, not once per row.
6. A Platform Operator's action writes an audit record that survives a rollback of that action's transaction.

## 2. ✅ Resolution

None yet.
