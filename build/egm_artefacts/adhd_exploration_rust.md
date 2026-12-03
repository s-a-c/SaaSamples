# Divergent exploration: the Laravel Rust re-platform

* **Date:** 2026-12-02
* **Method:** five isolated frames, six ideas each, then a scoring pass, clusters, and three deepened branches
* **Feeds:** `design_draft.md`, sections "Schema guard at migration time", "Leases: the unit of work", "Epoch binding", and "Test harness"

## Brief

SaaSamples moved from a PHP stack to Laravel Rust. The re-platform introduced a two-binary Cargo workspace, task-local transactions behind leases, three Inertia portals, a signed epoch header, and a multi-role test harness. The exploration asked what breaks in that design and what it is missing, past the first three obvious answers.

## Wide set

Scores are novelty, viability, and fit, each out of ten. A trap is marked where it is one.

### Cluster A: make the database refuse bad schemas

- **O1.** A `ddl_command_end` event trigger that aborts any migration creating a table without forced RLS, the role grants, and zero nullable columns. [N7 V9 F9]
- **C6.** An adversarial probe after every test. On each pooled connection it asserts the role, an empty Tenant setting, forced RLS, no `BYPASSRLS`, and an invisible cross-tenant canary row. [N6 V8 F8]
- **O6.** A boot-time `EXPLAIN` and an empty-tenant RLS canary against every model query, before the listener binds. [N6 V7 F7]
- **L6.** A `BEFORE INSERT` trigger that stamps `tenant_id` from the lease setting. [N6 V8 F5]

### Cluster B: capability follows the lease

- **O2.** A typestate token that makes storage, broadcasting, and outbound clients uncallable inside a read lease. [N6 V7 F8]
- **C1.** A read-only capability propagated from `SET TRANSACTION READ ONLY` into every adapter that writes outside the database. [N6 V7 F8]
- **C3.** Per-tenant lease quotas, with a static rule against holding a transaction across network I/O. [N5 V6 F7]
- **H6.** A drop guard that closes any connection whose lease ends without commit or rollback, plus a watchdog budget. [N6 V6 F8]

### Cluster C: signal without storms

- **O4.** The current epochs on every response, which reset each client's poll timer. Push outages then cost latency, not a modal storm. [N4 V9 F8]
- **C5.** A jittered reconnect and a scrub of client memory on a privilege downgrade. [N5 V7 F8]
- **L4.** One leader tab per portal, elected with Web Locks and `BroadcastChannel`, holding the socket and the timer for every tab. [N5 V8 F7]
- **H2.** A shared-memory epoch register between the two binaries, with a two-phase clock-domain crossing. [N9 V2 F3]

### Cluster D: the test yard

- **H1.** A wire-level proxy that rewrites each test connection's startup packet to the slot database. [N8 V4 F6]
- **L3.** A background worker that clones a pre-migrated template into numbered slot databases while spent ones drain. [N6 V6 F7]

### Cluster E: moving 6NF rows

- **H3.** Fact tables fetched as structure-of-arrays into a bump-allocated arena. [N6 V3 F4]
- **H5.** Column descriptors and theme tokens compiled into read-only chunks, with columnar row payloads. [N6 V3 F4]
- **L2.** One `jsonb_build_object` query per screen, holding only the facts that screen needs. [N5 V7 F6]
- **L5.** One JSONB manifest per multi-table write, translated to internal keys inside the database. [N6 V4 F5]

### Cluster F: draft logistics

- **L1.** A quarantine step on Reconnect that diffs the preserved draft against fresh permissions and restocks only the permitted fields. [N7 V5 F6]

### Cluster G: defence at the door

- **O3.** A key identifier prefixed to each signature, degrading to a database lookup on an unknown key. [N5 V8 F6]
- **O5.** Per-role `statement_timeout`, `lock_timeout`, and `idle_in_transaction_session_timeout`. [N3 V9 F8]
- **C2.** Splitting `role_tenant` into an administrator role and an application role, with path-scoped cookies. [N4 V6 F5]
- **C4.** Permuting external identifiers with a per-tenant secret, to hide creation times. [N7 V6 F7]
- **H4.** A Unix socket for the platform binary and hard per-role connection and memory quotas. [N4 V7 F6]

### Cluster H: dissolve the assumption

- **R1.** One embedded database file per Tenant in object storage, mounted on demand. [N9 V2 F2]
- **R2.** An in-browser replica synced over WebSockets, where revocation rotates a decryption key. [N9 V2 F2]
- **R3.** Per-request WebAssembly sandboxes in place of long-lived binaries. [N8 V1 F2]
- **R4.** Typed UI diffs streamed over one socket to a minimal DOM patcher, with no client runtime. [N8 V2 F3]
- **R5.** An append-only log with every session and test run as a projection pinned to a snapshot. [N7 V3 F4]
- **R6.** Portals synthesised from a capability-typed protocol graph instead of written. [N8 V3 F4]

## Converge

Four ideas went into the design. The two marked with a star are not the obvious ones.

1. ★ **The schema guard runs inside the migration, not after it.** From O1. The design uses the end-of-migration function and keeps the event trigger as the next step.
2. ★ **A lease's type decides what its holder can reach.** From O2 and C1. A port that writes outside the database takes a write lease and refuses a read lease at compile time.
3. **A canary on every pooled connection after each test run.** From C6, with H6's finding that SQLx already queues a rollback on drop.
4. **Every response states the current epochs, and the poll timer is jittered.** From O4.

O5's per-role timeouts went in as a rider on the second item. They cost three lines of SQL and bound a wedged lease.

### Traps

- **Embedded database per Tenant (R1).** Trap: it removes the RLS, roles, and lease runner the author locked, and Laravel Rust has no adapter for it.
- **In-browser replica (R2).** Trap: revocation by key rotation assumes every client is honest, and the sample domains have no offline requirement.
- **Per-request WebAssembly (R3).** Trap: SQLx pools, `inventory` registration, and the app-server model all assume a long-lived process.
- **Streamed UI diffs (R4).** Trap: the author chose Inertia and React on 2026-12-02, and a custom streaming protocol is a second product.
- **Shared-memory epoch register (H2).** Trap: one machine and two processes gain nothing over `NOTIFY`, a push, and a poll.
- **Wire-level database proxy (H1).** Trap: the test boot already builds each connection string, so it can name the slot database itself. A proxy is infrastructure to operate for a string substitution.
- **Identifier permutation (C4).** Trap: the version check on `uuid` would reject a permuted value, and a per-tenant key is a new secret to lose.
- **Split tenant roles (C2).** Trap: it re-opens Alternative D, and the framework allows one session guard per binary, so it would need a third binary.
- **Arena and columnar layouts (H3, H5).** Trap: premature until a profile names the join. The viable core of H5, a typed column descriptor as a sort allow-list, is in the portal kit.
- **Synthesised portals (R6).** Trap: over-abstraction for three portals. The viable core, a typed manifest that drives navigation and policy checks, is the `PortalContribution`.
- **Draft quarantine (L1).** Trap: field-level permission reconciliation is over-engineered for a sample platform. It is a future improvement.

## Focus

### The schema guard

**Sketch.** The check cannot run on `CREATE TABLE`, because that statement precedes its own `ALTER TABLE ... FORCE ROW LEVEL SECURITY`. It must run when the migration is complete and still inside its transaction. The design calls `platform.assert_application_isolated(schema, reference_tables)` as the last statement of every Application migration. The function reads `pg_class`, `pg_attribute`, `pg_policy`, and `has_table_privilege`. On failure it raises one error naming every unmet condition by table. A `tenant_table!` macro writes a compliant table, so raw SQL is the exception the guard catches. `rls:verify` runs the same function at boot.

**Load-bearing risk.** The guard is atomic only if the framework runs one migration inside one transaction. If it does not, a failed check leaves the tables behind. The event trigger form has a second risk. In autocommit it fires on the `CREATE TABLE` and rejects every legitimate migration, and it needs a superuser at bootstrap.

**First step.** Write the function and the macro, then run two throwaway migrations against PostgreSQL 19. One passes. One omits the policy and carries a nullable column, and must fail with both conditions named.

**Child ideas.** A second invariant profile for `platform` schema tables, with no Tenant column and no RLS. A `RAISE ... USING DETAIL` payload that the migration runner prints as a remediation snippet. The deferred `ddl_command_end` trigger, once the transaction question is answered.

### Lease hygiene and the post-test canary

**Sketch.** The source of `laravel-rust-database 0.1.4` shows two things. SQLx queues a rollback when a transaction is dropped, and the framework closes a connection dropped mid-statement. The remaining gap is a future cancelled or panicking between statements, where the connection is recycled after the rollback. Transaction-local settings vanish with the rollback, so the leak to look for is a setting written with the session scope by mistake. The design therefore adds no drop guard. It adds a test file that runs first and checks every pooled connection, and a spike item that cancels leases on purpose.

**Load-bearing risk.** `refresh_database()` pins every non-default connection into a single-connection outer transaction, as read in the source and not yet run. If it holds, a read lease fails inside the savepoints, and one role cannot see another role's write. The test harness must build the runtime-role connections as ordinary connections on the slot database, and that is what the design specifies.

**First step.** Re-point one runtime-role connection at a slot database and run a read lease. If `SET TRANSACTION READ ONLY` fails with SQLSTATE `25001`, the pinning is real and the custom boot is required.

**Child ideas.** An `after_release` hook that closes any connection returning with a Tenant setting. A fault-injection test that cancels leases at random between two roles. A migrator-run catalog gate that fails before any test runs.

### Epoch signalling without a storm

**Sketch.** The first visit is a full document load, and script cannot read that response's headers. The token therefore arrives in an always-shared prop. Every later Inertia request carries it, and every successful response states the current epochs in a header and in the same prop. The client compares after each visit. On agreement it resets its timer to sixty seconds plus a random zero to fifteen, so tabs do not poll together. On a difference it opens the modal without waiting for a poll. A missed push costs at most one poll interval of stale read-only data. The middleware still judges the next submit before any lease opens.

**Load-bearing risk.** The `409` must carry no `X-Inertia-Location` and must not change `X-Inertia-Version`. Either one makes Inertia reload the page and destroy the form state. Inertia's high-level hooks may not expose raw response headers, so the design reads the epochs from the page prop and not from a header interceptor.

**First step.** Build the header and `409` contract first, with no timer work. Prove in a browser that a `409` JSON body opens the modal and leaves a half-filled form intact, and that a reconnect keeps it.

**Child ideas.** A leader tab that owns the socket and the timer for its siblings. A visibility-aware pause of the poll. A reconnect that also replays the interrupted save. A soft-upgrade split that re-signs silently when access only grew, which is Alternative S and stays rejected.

## Provocation

What if `EntitledLease` were the only way to reach the database at all, and no free `db::` function were reachable from an Application crate? Rust cannot hide a free function from a crate that depends on the framework. It can make calling one a denied lint. That question produced the per-crate `clippy.toml` with `disallowed-methods`, which is the compile-time replacement for the PHP design's arch test against raw transactions.
