# ADHD Divergent Ideation Report: SaaSamples

* **Date:** 2026-12-01
* **Frames Run (5 parallel isolated):** `hardware engineer`, `competitor trying to break it`, `3am on-call`, `regulator`, `biology`
* **Scoring Weights:** Novelty `0.35` + Viability `0.40` + Fit `0.25`

---

## 1. Brief

Designing SaaSamples: a pure-Filament, PHP 8.5 + Laravel multi-tenant SaaS on PostgreSQL 18 (native UUIDv7, RLS, Postgres cache, Reverb, RustFS) where subscribable applications (Chinook digital media store, normalized BFI UK cinema catalog) are enabled or disabled per tenant by subscription, with strict null-impossible Domain/Application layers and an internal PHP 8.5 monad kernel.

---

## 2. Wide Set (30 Ideas Grouped by Underlying Angle)

### Cluster A: Hardware and Storage-Layer Isolation Plays
- Three-ring PostgreSQL role topology binding the 3 Filament panels to separate `NOBYPASSRLS` roles with disjoint RLS policies `[N8 V9 F10]` — **8.90** ★
- Cluster multi-tenant indexes on `(tenant_id, uuidv7)` composite keys to stop cross-tenant false sharing in 8KB Postgres shared-buffer pages `[N8 V9 F9]` — **8.65**
- Control-plane vs. DMA split: Filament mints short-lived epoch-checked RustFS presigned descriptors while browsers stream media out-of-band `[N7 V9 F9]` — **8.30**
- Isolate Postgres `UNLOGGED` cache behind a dedicated role with hard `statement_timeout`, aggressive autovacuum ceilings, and per-tenant quota discipline `[N6 V9 F9]` — **8.05**
- Enforce active application entitlements directly inside PG 18 RLS policies against the ledger and serialize subscription toggles with per-tenant advisory locks `[N6 V8 F9]` — **7.55**
- **TRAP:** Replace external UUIDv7 exposure with tenant-salted opaque handles `[N7 V6 F5]` — *Trap: adds a second ID translation table across every route and query for negligible velocity-leak risk in authenticated tenant portals.*

### Cluster B: Monotonic Entitlement-Epoch and Livewire/Reverb Consistency Plays
- Stamp a monotonic tenant entitlement epoch into every Filament Livewire snapshot checksum, epoch-keyed PG cache entry, and RustFS capability URL `[N9 V9 F10]` — **9.25** ★
- Namespace Reverb channels by `(tenant_id, app_id, entitlement_generation)` with a Postgres `NOTIFY` revocation hook and short-lived Ed25519 connect tokens `[N9 V8 F9]` — **8.60**
- Time-to-deny SLO: continuously measured revocation bound across Postgres cache, Livewire snapshots, and Reverb sockets `[N7 V8 F8]` — **7.65**
- **TRAP:** Use Reverb as a MESI-style TLB shootdown bus to invalidate PG cache across PHP-FPM workers `[N8 V4 F6]` — *Trap: PHP-FPM workers are stateless per request with no shared L1 RAM cache to shoot down. Epoch-keyed Postgres cache entries already invalidate in O(1) without worker broadcast coordination.*

### Cluster C: Type-Level Capability and Null-Impossible Boundary Plays
- Type-level entitlement capability injection (`EntitledLease<ChinookApp>` / `EntitledLease<BfiApp>`): applications cannot construct their dependencies without an active entitlement proof minted inside a `SET LOCAL` transaction lease `[N9 V9 F9]` — **9.00** ★
- Total-decoding `Validation` ingress parser ahead of every Filament form and Eloquent hydration adapter so malformed or null-bearing Livewire payloads never trigger raw `TypeError`s `[N7 V9 F10]` — **8.55**
- Bind every DB IO effect to a `SET LOCAL` transaction lease with fail-loud `current_setting` checks so unset context throws immediately instead of returning silent 0-row empty sets at 3 AM `[N7 V9 F10]` — **8.55**
- Thymic negative-selection `Validation` pipeline on RBAC grant creation rejecting any cross-tenant or platform-scope leak at construction time `[N8 V8 F9]` — **8.25**
- Result-guarded application boot boundary so a broken BFI release unmounts in place without crashing Platform Portal or Chinook `[N8 V8 F8]` — **8.00**
- **TRAP:** Pack all per-tenant app flags and RBAC permissions into a single 64-bit integer register `[N7 V5 F4]` — *Trap: hard 64-bit ceiling breaks as soon as Chinook, BFI, and future applications exceed 64 permissions, and obscures SQL/audit readability.*
- **TRAP:** Microglial sweeper auto-decaying dormant RBAC grants back into `Option::None` `[N9 V3 F3]` — *Trap: silent automated revocation causes surprise admin lockouts and violates predictable enterprise RBAC expectations.*
- **TRAP:** Spliceosome isoform splicing of one shared domain transcript across 3 panels `[N8 V4 F5]` — *Trap: disguises standard view-model DTO projections as a complex shared god-model abstraction.*

### Cluster D: Immutable Ledger, Compliance, and Audit-Grade Lifecycle Plays
- Append-only entitlement ledger with replay proof, freeze-on-BillingGateway-outage semantics, and an async FIFO ring buffer for external webhooks `[N7 V9 F9]` — **8.30**
- Writer-monad effect ledger appending an immutable audit entry inside domain mutations so actions are provable by replay `[N8 V8 F9]` — **8.25**
- Refusal traceability: emit traceable refusal records for denied policies, cross-tenant probes, and entitlement rejections `[N7 V8 F8]` — **7.65**
- Epigenetic GUC marks silencing unsubscribed app tables via `SET LOCAL` RLS flags without dropping tenant data `[N7 V8 F8]` — **7.65**
- Deterministic teardown cascade and offboarding destruction certificates across Postgres rows, cache, RustFS objects, and Reverb presence with legal-hold guards `[N8 V7 F8]` — **7.60**
- UUIDv7 vs. transaction-clock reconciliation for temporal integrity audits `[N8 V7 F6]` — **7.10**

---

## 3. Converge

### Shortlist (Top 3)
1. **★ Monotonic Entitlement-Epoch Binding (`9.25`)** — Solves `/livewire/update` tenancy/revocation replay, O(1) Postgres cache invalidation without `Cache::tags()`, Reverb stale sockets, and RustFS link drift with one monotonic counter.
2. **★ Type-Level Entitlement Capability Injection (`9.00`)** — Makes unsubscribed application execution structurally unrepresentable in PHP 8.5 + PHPStan max rather than relying on scattered `if ($tenant->hasApp(...))` checks.
3. **Three-Ring PostgreSQL Role Topology + `(tenant_id, uuidv7)` Clustered Keys (`8.90`)** — Enforces panel isolation at the database role boundary (not just a mutable GUC) while eliminating cross-tenant composite FK bugs and B-tree leaf false sharing.

### Traps Rejected
- **Tenant-salted opaque handles:** Doubles ID mapping overhead across every Filament route for minimal gain in authenticated portals.
- **Reverb MESI cache shootdown:** PHP-FPM has no shared L1 RAM cache. Epoch-prefixed Postgres cache keys solve invalidation cleanly.
- **64-bit RBAC permission register:** Breaks past 64 permissions and hurts auditability.
- **Auto-decaying dormant RBAC grants:** Causes silent enterprise lockouts.
- **Single-transcript spliceosome across 3 panels:** Encourages a shared god-model instead of clean panel read projections.

---

## 4. Focus (3 Deepened Branches)

### Branch 1: Monotonic Entitlement-Epoch Binding
- **Sketch:** Each tenant holds a `BIGINT NOT NULL DEFAULT 1` `entitlement_epoch` in a narrow 1:1 `tenant_epochs` table incremented atomically in the same transaction as any subscription or entitlement change, emitting `pg_notify('tenant_epoch', ...)`. A Livewire dehydrate/hydrate hook embeds an HMAC-signed `(tenant_id, panel_id, user_id, entitlement_epoch)` token into every Filament snapshot, verified before any `/livewire/update` model binding or domain IO executes. Tenant-scoped `UNLOGGED` Postgres cache entries prefix keys with `t:{tenant_id}:e:{entitlement_epoch}:...`, turning invalidation into an O(1) counter bump. Reverb subscribes clients to epoch-stamped private channels (`private-tenant.{tenant_id}.e.{epoch}`), and a Postgres `LISTEN` bridge closes superseded channels immediately. RustFS media actions return `Result<PresignedDescriptor, EpochStale>` bound to the verified epoch.
- **Load-bearing risk:** Coarse-grained tenant-wide epoch thrash. Bumping one tenant counter on every per-user role edit serializes concurrent writes on one hot row, cold-starts the whole tenant's cache, and invalidates unrelated users' open Filament forms.
- **First concrete step:** Create the `tenant_epochs` migration with atomic increment triggers + `pg_notify`, wire an `EpochGuard` step into Livewire persistent middleware, and prove with a Pest feature test that a replayed `/livewire/update` snapshot fails with `409` before any domain query runs.
- **Child ideas:**
  1. **Dual-axis `(tenant_epoch, principal_epoch)` vector** so per-seat RBAC edits only invalidate that single user's snapshots and sockets without cold-starting the tenant cache.
  2. **Delta-aware Filament draft salvage:** inspect ledger transitions between snapshot epoch and current epoch so `AdditiveOnly` changes transparently re-sign while `Revocation` halts mutation and preserves unsaved form fields in a conflict modal.
  3. **Temporal epoch time-travel audits** using `int8range [valid_from_epoch, valid_to_epoch)` exclusion constraints.
  4. **Instant-revoke RustFS capability proxy** checking `(tenant_id, object_key, min_epoch)` against the epoch table.
  5. **Epoch-fenced queued jobs** short-circuiting stale background work for downgraded tenants.

### Branch 2: Type-Level Entitlement Capability Injection
- **Sketch:** Define sealed zero-state `ApplicationMarker` types (`ChinookApplication`, `BfiApplication`) and a `final readonly class EntitledLease` parameterized via `@template-covariant TApp of ApplicationMarker`. Only a central `EntitlementGate::withinLease(TenantId, MemberId, TApp, callable): Result` can construct it, after opening a Postgres 18 transaction, verifying an active ledger entitlement, and setting transaction-local `SET LOCAL` GUCs. Every Chinook and BFI domain/application action requires `EntitledLease<ChinookApplication>` or `EntitledLease<BfiApplication>` in its signature. A total-decoding `Validation` parser at the Filament/Eloquent boundary converts nullable inputs into non-nullable DTOs before the pipeline executes. RLS policies fail loud on missing `current_setting('app.tenant_id', false)::uuid`.
- **Load-bearing risk:** Lease lifetime escape and Livewire transaction impedance mismatch. Because PHP lacks linear types, a lease could escape `withinLease()` via deferred listeners or lazy Eloquent relations, while wrapping an entire Filament page render in one write transaction causes lock contention.
- **First concrete step:** Implement `ApplicationMarker`, `EntitledLease<TApp>`, and `EntitlementGate::withinLease()` with a PHPStan rule banning external instantiation, backed by a Postgres 18 integration test verifying type-gated Chinook execution, unentitled `Err(EntitlementDenied)` short-circuiting, and loud failure outside a lease.
- **Child ideas:**
  1. **Permission-narrowed sub-leases (`AuthorizedLease<TApp, TPermission>`)** combining entitlement and RBAC in the type signature.
  2. **Lease-derived Reverb channel auth and RustFS key minting** so storage and realtime cannot bypass entitlement proofs.
  3. **Split `ReadLease<TApp>` (`BEGIN TRANSACTION READ ONLY`) vs. `WriteLease<TApp>`** to keep Filament table reads lock-free while preserving `SET LOCAL` RLS.
  4. **Auditable `OperatorLease`** for Platform Operators with mandatory reason code and autonomous UUIDv7 audit record.

### Branch 3: Three-Ring PostgreSQL Role Topology and `(tenant_id, uuidv7)` Clustered Storage
- **Sketch:** Bind the three Filament panels to three dedicated Laravel connections (`pgsql_platform`, `pgsql_tenant_admin`, `pgsql_workspace`) authenticating as three distinct `NOBYPASSRLS` Postgres roles (`role_platform`, `role_tenant_admin`, `role_workspace`), while `role_migrator` owns schemas and enables `FORCE ROW LEVEL SECURITY` on every scoped table. Disjoint SQL `GRANT`s and per-role policies enforce the three Access Scopes at the DB engine level. Every tenant-owned table uses a composite primary key `(tenant_id, id)` and composite foreign keys `(tenant_id, parent_id)` where `id` is UUIDv7, making cross-tenant FKs structurally impossible and clustering each tenant's chronological rows inside contiguous B-tree leaf pages.
- **Load-bearing risk:** Transaction-scoped `SET LOCAL` leases collide with Filament/Livewire's multi-query render cycle (holding one transaction across slow PHP/RustFS/Reverb work causes `idle in transaction` stalls and `25P02` abort cascades), while three login roles multiply connection pool slots and risk default-connection drift in queued jobs.
- **First concrete step:** Write a single PG 18 bootstrap migration creating `role_migrator`, `role_platform`, `role_tenant_admin`, `role_workspace`, and `role_auth_bootstrap` with two probe tables using `PRIMARY KEY (tenant_id, id)` + `FORCE ROW LEVEL SECURITY`, plus a live Pest test verifying fail-loud unset GUC errors, cross-ring `permission denied`, and `EXPLAIN (ANALYZE, BUFFERS)` B-tree leaf locality.
- **Child ideas:**
  1. **Capability-typed ring leases (`PlatformLease`, `TenantAdminLease`, `WorkspaceLease`)** enforced by PHPStan across panels.
  2. **Hybrid `tenant_id` partitioned heaps** (hash buckets for standard tenants, detachable list partitions for whale tenants) for heap-level isolation and instant offboarding.
  3. **Zero-trust audited impersonation role (`role_platform_impersonator`)** requiring a time-bounded `impersonation_grant_id` ledger row.

---

## 5. Provocation

What if the **Application Contract** treats PostgreSQL schemas (`platform`, `chinook`, `bfi`) and Filament panels as pure deploy-time projections from one declarative Application Manifest — so registering Application #3 generates its Postgres RLS policy template, its `EntitledLease<TApp>` marker, its permission catalog rows, and its Pest cross-tenant isolation matrix automatically from one source file?
