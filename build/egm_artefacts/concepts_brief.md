# SaaSamples: Multi-Tenant Subscribable Application SaaS

* **Author:** s-a-c
* **Date:** 2026-12-01
* **Status:** Superseded in part by the design document on 2026-12-01. The published design is [docs/05-designs/0502-saasamples.md](../../docs/05-designs/0502-saasamples.md). The approved pre-formatting draft is [design_draft.md](design_draft.md) alongside this file.

> [!IMPORTANT]
> This brief is the brainstorm record. The design document is the authority. Where the two disagree, the design document wins. The known divergences, each with the author's ruling, are listed in the design document under "Reconciliation Against the Brief". In short: the runtime roles are `role_platform`, `role_tenant`, `role_impersonator`, and `role_auth_bootstrap`, not one role per panel. Entitlement and permission decisions are never cached. Every epoch mismatch shows the modal, with no automatic re-signing.

## Overview

SaaSamples is a multi-tenant **Laravel 13** and pure-**Filament 5** SaaS platform running on Laravel Herd (**PHP 8.5**, **PostgreSQL 18**, **Reverb**, **RustFS**, **Expose**). Tenants subscribe to a Plan and optional Add-ons that enable or disable independent domain Applications per tenant. The first two Applications are **Chinook** (an internal digital media catalog, customer, and invoicing workspace modeled on `lerocha/chinook-database`, delivered in Phase 1) and **BFI** (a normalized British Film Institute-modeled UK cinema catalog covering films, people, credits, certifications, releases, and box office insights, delivered in Phase 2 to prove Application #2 plugs in with zero Platform Core changes).

Three Filament 5 panels govern the platform using path-based tenancy behind a `TenantResolver` contract and a unified `/` login hub with one-click cross-panel switching: **Platform Portal** (`/platform`), **Tenant Admin Portal** (`/tenant/{tenant}`), and **Application Portal** (`/app/{tenant}`). Domain and Application layers enforce strict null-impossibility using an isolated PHP 8.5 pipe-native (`|>`) functional kernel (`kernel/`), while thin adapters translate nullable Eloquent and Filament/Livewire state at the boundary. Every entity uses a **Dual-Key** strategy (`BIGINT` internal persistence primary/foreign key paired with `UUIDv7` as the canonical Domain, route, API, Reverb, and RustFS identity). PostgreSQL 18 Row-Level Security (RLS) isolates tenant and application data across separate `NOBYPASSRLS` roles, and disabling an application preserves tenant data while blocking access across Filament UI, Laravel Policies, typed `EntitledLease<TApp>` capabilities, and PostgreSQL RLS.

Domain vocabulary lives in [CONTEXT.md](../../CONTEXT.md) at the repository root. The 5-frame divergent exploration and deepened picks live in [adhd_exploration.md](adhd_exploration.md). The published design is [docs/05-designs/0502-saasamples.md](../../docs/05-designs/0502-saasamples.md). The delivery wayfinding map lives in [0302-saasamples-map.md](../../docs/03-wayfinder/0302-saasamples-map.md), and its master on Linear is [S-334](https://linear.app/s-a-c/issue/S-334).

## Analysis

Six independent Goldfish review lenses (`design`, `zoom-out`, `codebase-details`, `implementation-readiness`, `comprehension`, `structural`) and five isolated divergent frames surfaced seven critical architectural constraints, all resolved into concrete invariants below.

### 1. Tenancy Routing, Livewire `/livewire/update`, and Dual-Axis Epochs
Path parameters (`/tenant/{tenant}`, `/app/{tenant}`) exist only on initial `GET` requests. Every Filament table sort, filter, modal, and form submit posts to `/livewire/update` without `{tenant}` in the URL.
- **Invariant:** Register persistent Livewire middleware (`Livewire::addPersistentMiddleware`) and bind a signed `(tenant_uuid, panel_id, actor_uuid, tenant_epoch, principal_epoch)` token into every Livewire snapshot.
- **Dual-axis epochs:** `tenant_epoch` bumps atomically on subscription or entitlement ledger changes, while `principal_epoch` bumps on per-member RBAC or membership edits. Per-seat edits never cold-start the whole tenant cache or interrupt unrelated members.
- **Delta-aware UX:** `AdditiveOnly` epoch drift transparently re-signs. `Revocation` drift halts mutation and presents a non-destructive conflict banner preserving unsaved form state rather than silently wiping drafts.

### 2. Three-Ring PostgreSQL 18 Role Topology and `SET LOCAL` Transaction Leases
PostgreSQL `SET LOCAL` lasts only inside an explicit `BEGIN ... COMMIT` block. Table owners bypass RLS unless `FORCE ROW LEVEL SECURITY` is enabled and runtime queries execute as non-owner `NOBYPASSRLS` roles. Toggling a mutable `actor_scope` GUC on a shared tenant role risks privilege escalation.
- **Invariant:** Separate PostgreSQL roles: `role_migrator` (table owner, DDL only), `role_platform` (Platform Portal), `role_tenant_admin` (Tenant Admin Portal), `role_workspace` (Application Portal), and a narrow `role_auth_bootstrap` role (login and tenant lookup only). Apply `FORCE ROW LEVEL SECURITY` on every tenant-owned and application-owned table.
- **Read vs. write leases:** Wrap reads in `BEGIN TRANSACTION READ ONLY` (`ReadLease`) and writes in short `WriteLease` units of work via one Platform-owned runner. Never hold one write transaction across full HTTP renders or external I/O.
- **Fail-loud SQL and autonomous auditing:** RLS predicates fail loud on unset context instead of returning silent zero-row ghost sets. Platform Operator cross-tenant reads and writes record audit entries on an autonomous/separate connection so rolled-back transactions cannot erase audit trails.

### 3. Dual-Key Identity (`BIGINT` Internal PK/FK + `UUIDv7` External/Domain Identity)
Pure `UUIDv7` primary keys double index size across 6NF fact tables and force migration rewrites for third-party Composer packages (`notifications`, Filament `exports`/`imports`, Sanctum, Cashier, Spatie Activitylog/MediaLibrary) that assume `BIGINT` primary keys and `morphs()`. Pure DB-generated IDs break null-impossible Domain construction before `INSERT`.
- **Invariant:** Retain Eloquent default `BIGINT GENERATED ALWAYS AS IDENTITY` as the private persistence primary key and composite `(tenant_id, id)` foreign key on all owned tables (cutting FK/index size in half and keeping Composer packages drop-in compatible).
- **Canonical UUIDv7:** Every owned entity (`platform.*`, `chinook.*`, `bfi.*`) carries `uuid UUID NOT NULL DEFAULT uuidv7()` with `UNIQUE (tenant_id, uuid)` (or `UNIQUE (uuid)` on platform tables) and `CHECK (uuid_extract_version(uuid) = 7)`. Laravel 13's `HasUuids` (which defaults to RFC 9562 UUIDv7) populates `uuid` pre-insert via `uniqueIds() => ['uuid']` so Domain entities are always constructed with a non-null `Uuid7`.
- **Strict encapsulation:** `BIGINT id` never enters Domain or Application namespaces. All Domain references, Filament route keys (`getRouteKeyName() => 'uuid'`), APIs, Reverb channel names, and RustFS object prefixes use `uuid`. Authenticated Livewire snapshot `id` visibility is accepted as non-security internal state (or selectively overridden via `getTableRecordKey()` where opaque UI keys are needed).

### 4. Application Contract, Schema-Per-Application, and Package Layout
Without a formal boundary, Application #3..#20 pile into central PanelProviders and a flat `public` schema.
- **Invariant:** One PostgreSQL schema per bounded context (`platform`, `chinook`, `bfi`), reserving `public` strictly for Laravel framework and third-party Composer package tables.
- **Composer path packages:**
  - `kernel/` — Zero-Laravel PHP 8.5 functional core (`Option`, `Result`, `Validation`, `NonEmptyList`, `Reader`, `IO`, `State`, `Writer`).
  - `platform/` — Platform Core (`Contracts/`, Domain, Application, Infrastructure, Filament panels, `platform` schema migrations, contract test kit).
  - `applications/Chinook/` (Phase 1) and `applications/Bfi/` (Phase 2) — Each declares one immutable Application Manifest (hard-coded UUIDv7, slug matching schema/storage/permission prefix, migration path, permission catalog, portal contribution value object, and `EnableTenant`/`PurgeTenant` hooks).
- **Dependency rule:** `applications/*` depend only on `platform/Contracts` and `kernel/`, never on each other. Foreign keys point only from application schemas to `platform` (verified by automated `pg_constraint` tests). Adding Application #21 requires one new package plus one registry line and zero Platform Core diffs.

### 5. Null-Impossible Boundary, 6NF Absent-Fact Modeling, and Monad Kernel Scope
PHP lacks Higher-Kinded Types, and Filament/Eloquent signatures require `?Model` and nullable Livewire form arrays. Real Chinook and BFI data also contain genuinely absent attributes (living people without death dates, tracks without composers, year-only release dates, open-ended subscriptions).
- **Invariant:** Scope PHPStan `level: max` + custom null-ban rules strictly to `Domain/` and `Application/` namespaces across `platform/` and `applications/*/` (never `vendor/`, `Infrastructure/Eloquent/`, or `Filament/`). Place total-decoding `Validation` parsers at the Eloquent/Filament edges.
- **Monad contract split:** Ship all 8 monads in `kernel/` (`Option`, `Result`, `Validation`, `NonEmptyList`, `Reader`, `IO`, `State`, `Writer`). Keep `platform/Contracts` and Filament boundaries on `Option`, `Result`, `Validation`, `NonEmptyList`, and `EntitledLease<TApp>` so `Reader`/`IO`/`State`/`Writer` remain opt-in inside pure Domain pipelines without forcing boilerplate across every panel adapter.
- **Null-impossible Postgres modeling:** Ban magic sentinel strings (`""`, `9999-12-31`). Model absent Chinook/BFI attributes via normalized child/fact tables (`employee_reporting_lines`, `track_credits`, `film_release_dates` with precision enum, `film_runtimes`, `film_certifications`). Model open-ended Subscriptions and non-overlapping active Entitlements via PostgreSQL `tstzrange` (`[effective_from, infinity)`) and `btree_gist` exclusion constraints.

### 6. PostgreSQL `UNLOGGED` Read Cache vs. `LOGGED` Locks and Herd Services
Unclean PostgreSQL restarts truncate `UNLOGGED` tables, breaking distributed locks if `cache_locks` is unlogged. Sharing the request's RLS transaction connection hides uncommitted locks from concurrent workers.
- **Invariant:** Place `cache` in an `UNLOGGED` table (`fillfactor = 70`, tuned autovacuum) on a dedicated non-RLS autocommit `pgsql_cache` connection using epoch-prefixed keys (`t:{tenant_uuid}:te:{tenant_epoch}:pe:{principal_epoch}:...`). Keep `cache_locks`, `sessions`, `jobs`, `failed_jobs`, and webhook idempotency tables **`LOGGED`**.
- **Herd Reverb and RustFS phasing:** Define the Platform `AssetStore` port and `ShouldBroadcastAfterCommit` revocation events in Phase 1a backed by local disk + synchronous Policy/RLS/epoch enforcement. Activate Herd RustFS (`use_path_style_endpoint => true`, public SigV4 host alignment, private buckets prefixed `tenants/{tenant_uuid}/{app_slug}/{uuid}`, short-lived epoch-checked presigned URLs, `livewire-tmp/` lifecycle expiry) and Reverb (`wss://` TLS proxy, epoch-stamped channels) in Phase 1b once core RLS gates pass.

### 7. Identity Separation, Postgres-Native RBAC, and Honest Pest Testing
Sharing one `users` table with a boolean admin flag creates a single-column cross-tenant escalation hazard. Laravel's `RefreshDatabase` suppresses `afterCommit()` hooks and masks RLS bugs if tests run as the table owner.
- **Invariant:** Separate `platform.platform_operators` (own guard/session) from `platform.identities` + `platform.tenant_memberships`. Model RBAC as three strict `NOT NULL` assignment tables (`platform_role_assignments`, `tenant_role_assignments`, `tenant_application_role_assignments`) with zero nullable `team_id` or sentinel UUIDs.
- **Testing invariant:** Run Pest migrations via `role_migrator` and execute all domain/feature/RLS tests via the `NOBYPASSRLS` runtime connections. Use `DatabaseTruncation` for `afterCommit()`, queue job envelope, and cross-tenant isolation matrices, plus an automated `pg_class`/`pg_policies` CI check verifying every tenant table has `FORCE ROW LEVEL SECURITY` bound to its own application ID.

## Goals vs. Non-Goals

* **In-Scope Goals:**
  - Multi-tenant Laravel 13 + pure-Filament 5 SaaS on Laravel Herd (PHP 8.5, PostgreSQL 18, Reverb, RustFS, Expose).
  - Three Filament 5 panels (`/platform`, `/tenant/{tenant}`, `/app/{tenant}`) with path-based tenancy, unified `/` login hub, and one-click cross-panel switching.
  - Internal null-impossible Subscription and Entitlement Ledger behind a `BillingGateway` port with 4-layer disablement blocking (Filament UI/Search/Widgets, Laravel Policies, `EntitledLease<TApp>`, PG 18 RLS) while preserving tenant data.
  - Phase 1a: `kernel/` (8 monads), Platform Core, RBAC, Postgres `UNLOGGED` read cache + `LOGGED` locks, and **Chinook** (`chinook` schema).
  - Phase 1b: Herd **RustFS** (`AssetStore`) and **Reverb** (`ShouldBroadcastAfterCommit` epoch channels + conflict banner).
  - Phase 2: **BFI** normalized UK cinema catalog (`bfi` schema) proving Application #2 plugs in with zero Platform Core changes.
  - Dual-Key identity (`BIGINT` internal PK/FK + `UUIDv7` external/Domain identity) across every owned entity.
  - Strict null-impossible `Domain/` and `Application/` enforced by PHPStan `max`, custom null-ban rules, and Pest architecture tests.
* **Out-of-Scope Non-Goals:**
  - Public unauthenticated buyer storefront or SEO marketing pages.
  - Live Stripe/Paddle webhook and tax compliance implementation in v1 (deferred behind `BillingGateway`).
  - Subdomain/custom-domain TLS provisioning in v1 (path-based tenancy ships first behind `TenantResolver`).
  - Cross-application foreign keys, shared queries, or direct inter-application event listeners.
  - Runtime tenant-defined DDL or dynamic custom schemas.

## Alternatives Weighed

- **Single `UUIDv7` primary key without internal `BIGINT` (`Option 1` / `Option 2`):** Rejected by author in favor of **Dual-Key** (`BIGINT` internal PK/FK + `UUIDv7` route/API/Domain identity). Single UUID primary keys force migration rewrites for every third-party Composer package assuming `BIGINT` (`exports`/`imports`, Sanctum, Cashier, Spatie) and double index RAM across 6NF fact tables. Pure DB-generated UUIDs also break null-impossible pre-insert Domain entity construction.
- **Single shared `public` schema with table prefixes (`chinook_*`, `bfi_*`):** Rejected in favor of schema-per-application (`platform`, `chinook`, `bfi`). Prefixed tables crowd one namespace at scale, prevent per-schema migrator privileges, and weaken automated FK-direction checks.
- **Collapsing Tenant Admin and Application Portal into 2 Filament panels:** Rejected by author to preserve clear separation across the three stated portals (`/platform`, `/tenant/{tenant}`, `/app/{tenant}`), mitigated by a single `/` login hub and one-click cross-panel switcher.
- **Pruning `Reader`, `IO`, `State`, and `Writer` from `kernel/`:** Rejected by author in favor of keeping the full 8-monad set inside `kernel/` while restricting `platform/Contracts` and Filament boundary adapters to `Option`, `Result`, `Validation`, `NonEmptyList`, and `EntitledLease<TApp>`.
- **Shipping Chinook and BFI simultaneously in Phase 1:** Rejected by author in favor of Phase 1 Chinook -> Phase 2 BFI so Application #2 validates the Application Contract with zero Platform Core edits.
- **Single `NOBYPASSRLS` runtime role toggling `SET LOCAL app.actor_scope = 'platform'`:** Rejected in favor of separate `NOBYPASSRLS` roles (`role_platform`, `role_tenant_admin`, `role_workspace`) plus `role_migrator` (`FORCE ROW LEVEL SECURITY`) to prevent GUC privilege escalation.
- **`spatie/laravel-permission` + Filament Shield:** Rejected in favor of three strict `NOT NULL` Postgres-native RBAC assignment tables avoiding nullable `team_id` and single global cache keys.
- **Putting `cache_locks` in `UNLOGGED` tables or using `Cache::tags()`:** Rejected due to crash truncation of active locks and `DatabaseStore` incompatibility with cache tags.
- **Tenant-salted opaque handles, 64-bit RBAC bitmasks, Reverb MESI worker cache shootdown, and auto-decaying RBAC grants:** Rejected as traps during ADHD exploration.

## Key Decisions & Staging for Next Steps

### Locked Decisions for `/egm-draft`
1. **Stack baseline (verified via T2):** Herd PHP `8.5.13` (`^8.5`), `laravel/framework ^13.44`, `filament/filament ^5.12`, `livewire/livewire ^4.4.9`, `laravel/reverb ^1.14`, `league/flysystem-aws-s3-v3 ^3.35`, `phpstan/phpstan ^2.3.5`, `larastan/larastan ^3.15`, `pestphp/pest ^5.3` (remove default `phpunit/phpunit` before requiring Pest 5 due to `>13.4.7` upper conflict). Local Herd endpoints: PostgreSQL `18.0` on `127.0.0.1:5437` (port `5432` is Homebrew PG `18.7`), Reverb on `127.0.0.1:8383` (`https://reverb.herd.test`), RustFS on `127.0.0.1:9000` (`https://rustfs.herd.test`).
2. **Dataset grounding (verified via T3):** Chinook v1.4.5 (MIT, 11 tables, 15,607 rows, exact NULL counts mapped to 6NF fact tables). BFI Industry Data ships `.ods`/`.xlsx` box office and Statistical Yearbook tables under non-commercial site terms (parser skips "Hello to Jason Isaacs" Easter egg rows), while BFI Filmography was retired in 2022 so Phase 2 cast/director credits use CC0 Wikidata or clearly labeled synthetic UK cinema fixtures.
3. **Identity:** Dual-Key (`BIGINT GENERATED ALWAYS AS IDENTITY` internal PK/FK + `uuid UUID NOT NULL DEFAULT uuidv7()` with `CHECK (uuid_extract_version(uuid) = 7)` and Laravel 13 `HasUuids` `uniqueIds() => ['uuid']`).
4. **Database & Security:** Schema-per-context (`platform`, `chinook`, `bfi`, keeping `public` for framework/vendor), 4-role `NOBYPASSRLS` + `role_migrator` + `FORCE ROW LEVEL SECURITY`, composite `(tenant_id, id)` FKs, `ReadLease`/`WriteLease` `SET LOCAL` runner, autonomous Platform Operator audit connection, `tstzrange` + `btree_gist` entitlements.
5. **Consistency & Cache:** Dual-axis `(tenant_epoch, principal_epoch)` bound into Livewire snapshots, `UNLOGGED` read cache (`pgsql_cache`), Reverb channels, RustFS capabilities, and queued job envelopes; `LOGGED` locks/sessions/jobs.
6. **Functional Core:** 8-monad `kernel/` (`Option`, `Result`, `Validation`, `NonEmptyList`, `Reader`, `IO`, `State`, `Writer`) with `platform/Contracts` scoped to `Option`, `Result`, `Validation`, `NonEmptyList`, and `EntitledLease<TApp>`, enforced by PHPStan `max` + custom null-ban rules on `Domain/` and `Application/`.
7. **Delivery Sequence:** Phase 1a (Kernel + Platform Core + RBAC + PG Cache + Chinook) -> Phase 1b (Herd RustFS + Reverb) -> Phase 2 (BFI proving zero-diff Application Contract).

### Staging Next Steps
1. Done. The design was drafted and saved to `docs/05-designs/0502-saasamples.md`. See the design document, section "Reconciliation Against the Brief".
2. Run unblocked Wayfinder prototype spikes `T4` (PHP 8.5 `|>` + PHPStan `max` monad kernel) and `T5` (PG 18 Three-Ring RLS + Livewire epoch harness on Herd PG `:5437`) before full implementation under `unlazy` `GATES.md`.
