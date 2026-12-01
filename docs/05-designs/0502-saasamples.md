---
type: spec
title: SaaSamples: Multi-Tenant Subscribable Application Platform
description: Design for a multi-tenant Laravel 13 + Filament 5 SaaS on Herd PostgreSQL 18, where Applications are enabled or disabled per Tenant by Subscription. Covers four-layer access enforcement, Dual-Key identity, RLS roles, null-impossible Domain layers, and a 14-stage implementation plan.
tags: [architecture, saasamples, laravel, filament, postgresql]
timestamp: 2026-12-01
provenance: mixed
status: draft
related: [docs/0302, docs/030302, docs/030304, docs/030307, docs/030308, docs/030311]
---
# SaaSamples: Multi-Tenant Subscribable Application Platform

<!-- generated-toc -->
<details>
  <summary style="font-size: 1.25em; font-weight: bold; margin: 0.83em 0; cursor: pointer;">
    Expand for Table of Contents
  </summary>

- [1. 🧭 Overview](#1--overview)
- [2. 🐛 The Problem](#2--the-problem)
- [3. 🎯 Goals](#3--goals)
- [4. 🚫 Non-Goals](#4--non-goals)
- [5. ❓ Open Questions](#5--open-questions)
- [6. ✅ Resolved Questions](#6--resolved-questions)
- [7. 🔍 Reconciliation Against the Brief](#7--reconciliation-against-the-brief)
- [8. 🧪 Critical User Journeys (CUJs)](#8--critical-user-journeys-cujs)
  - [8.1. 🧪 CUJ 1: A Platform Operator disables an Application for a Tenant](#81--cuj-1-a-platform-operator-disables-an-application-for-a-tenant)
  - [8.2. 🧪 CUJ 2: A Member opens an Application they are not entitled to](#82--cuj-2-a-member-opens-an-application-they-are-not-entitled-to)
  - [8.3. 🧪 CUJ 3: Two Tenants share an Application without seeing each other's data](#83--cuj-3-two-tenants-share-an-application-without-seeing-each-others-data)
  - [8.4. 🧪 CUJ 4: A stale Livewire snapshot is replayed after a revocation](#84--cuj-4-a-stale-livewire-snapshot-is-replayed-after-a-revocation)
  - [8.5. 🧪 CUJ 5: A queued job outlives its Entitlement](#85--cuj-5-a-queued-job-outlives-its-entitlement)
  - [8.6. 🧪 CUJ 6: A query runs with no Tenant context](#86--cuj-6-a-query-runs-with-no-tenant-context)
  - [8.7. 🧪 CUJ 7: A Platform Operator's action is rolled back](#87--cuj-7-a-platform-operators-action-is-rolled-back)
  - [8.8. 🧪 CUJ 8: An Application is disabled and then re-enabled](#88--cuj-8-an-application-is-disabled-and-then-re-enabled)
  - [8.9. 🧪 CUJ 9: A Member holds different roles in two Applications](#89--cuj-9-a-member-holds-different-roles-in-two-applications)
  - [8.10. 🧪 CUJ 10: A Tenant Administrator cannot reach the Platform](#810--cuj-10-a-tenant-administrator-cannot-reach-the-platform)
  - [8.11. 🧪 CUJ 11: Adding the third Application](#811--cuj-11-adding-the-third-application)
  - [8.12. 🧪 CUJ 12: The database restarts uncleanly](#812--cuj-12-the-database-restarts-uncleanly)
- [9. 🏛 Technical Plan (Architecture)](#9--technical-plan-architecture)
  - [9.1. 🏛 Shape of the system](#91--shape-of-the-system)
  - [9.2. 🏛 Packages](#92--packages)
  - [9.3. 🏛 Identity: Dual-Key](#93--identity-dual-key)
  - [9.4. 🏛 Tenancy](#94--tenancy)
  - [9.5. 🏛 Leases: the unit of work](#95--leases-the-unit-of-work)
  - [9.6. 🏛 Database roles](#96--database-roles)
  - [9.7. 🏛 Row-Level Security](#97--row-level-security)
  - [9.8. 🏛 Monotonic epochs](#98--monotonic-epochs)
  - [9.9. 🏛 Livewire binding](#99--livewire-binding)
  - [9.10. 🏛 Entitlement in the Domain layer](#910--entitlement-in-the-domain-layer)
  - [9.11. 🏛 Functional kernel](#911--functional-kernel)
  - [9.12. 🏛 Null boundary](#912--null-boundary)
  - [9.13. 🏛 Identity, authentication, and RBAC](#913--identity-authentication-and-rbac)
  - [9.14. 🏛 Cache](#914--cache)
  - [9.15. 🏛 Herd services](#915--herd-services)
  - [9.16. 🏛 Observability](#916--observability)
  - [9.17. 🏛 Phasing](#917--phasing)
- [10. 🔀 Alternatives Considered](#10--alternatives-considered)
  - [10.1. 🔀 Alternative A: A single `UUIDv7` primary key, no `BIGINT`](#101--alternative-a-a-single-uuidv7-primary-key-no-bigint)
  - [10.2. 🔀 Alternative B: Database-generated identity only, PHP-side identity only](#102--alternative-b-database-generated-identity-only-php-side-identity-only)
  - [10.3. 🔀 Alternative C: One PostgreSQL schema with table prefixes](#103--alternative-c-one-postgresql-schema-with-table-prefixes)
  - [10.4. 🔀 Alternative D: One runtime role per panel](#104--alternative-d-one-runtime-role-per-panel)
  - [10.5. 🔀 Alternative E: One runtime role with a per-transaction scope setting](#105--alternative-e-one-runtime-role-with-a-per-transaction-scope-setting)
  - [10.6. 🔀 Alternative F: Permanent read grants for Operators, gated by an audited setting](#106--alternative-f-permanent-read-grants-for-operators-gated-by-an-audited-setting)
  - [10.7. 🔀 Alternative G: No live Operator access, Tenant-approved exports](#107--alternative-g-no-live-operator-access-tenant-approved-exports)
  - [10.8. 🔀 Alternative H: Entitlement read from a per-lease setting](#108--alternative-h-entitlement-read-from-a-per-lease-setting)
  - [10.9. 🔀 Alternative I: `spatie/laravel-permission` with Filament Shield](#109--alternative-i-spatielaravel-permission-with-filament-shield)
  - [10.10. 🔀 Alternative J: Session-level `SET`, or one transaction per request](#1010--alternative-j-session-level-set-or-one-transaction-per-request)
  - [10.11. 🔀 Alternative K: Redirect immediately on revocation](#1011--alternative-k-redirect-immediately-on-revocation)
  - [10.12. 🔀 Alternative L: A parked-drafts table](#1012--alternative-l-a-parked-drafts-table)
  - [10.13. 🔀 Alternative M: Locks and sessions in `UNLOGGED` tables, or `Cache::tags()`](#1013--alternative-m-locks-and-sessions-in-unlogged-tables-or-cachetags)
  - [10.14. 🔀 Alternative N: External PHP functional libraries](#1014--alternative-n-external-php-functional-libraries)
  - [10.15. 🔀 Alternative O: Shipping Chinook and BFI together](#1015--alternative-o-shipping-chinook-and-bfi-together)
  - [10.16. 🔀 Alternative P: Two Filament panels instead of three](#1016--alternative-p-two-filament-panels-instead-of-three)
  - [10.17. 🔀 Alternative Q: Pruning `Reader`, `IO`, `State`, and `Writer`](#1017--alternative-q-pruning-reader-io-state-and-writer)
  - [10.18. 🔀 Alternative R: Caching Entitlement lookups in an `UNLOGGED` table](#1018--alternative-r-caching-entitlement-lookups-in-an-unlogged-table)
  - [10.19. 🔀 Alternative S: Automatic re-signing of drift that only adds access](#1019--alternative-s-automatic-re-signing-of-drift-that-only-adds-access)
- [11. 📐 Non-Functional Requirements](#11--non-functional-requirements)
- [12. 🧱 Detailed Implementation Plan](#12--detailed-implementation-plan)
  - [12.1. 🧱 Stage 1: Skeleton and toolchain](#121--stage-1-skeleton-and-toolchain)
  - [12.2. 🧱 Stage 2: Database roles and the lease runner](#122--stage-2-database-roles-and-the-lease-runner)
  - [12.3. 🧱 Stage 3: Identity and Dual-Key](#123--stage-3-identity-and-dual-key)
  - [12.4. 🧱 Stage 4: Subscriptions, Entitlements, and the Application catalog](#124--stage-4-subscriptions-entitlements-and-the-application-catalog)
  - [12.5. 🧱 Stage 5: Application Contract, impersonation, and the policy function](#125--stage-5-application-contract-impersonation-and-the-policy-function)
  - [12.6. 🧱 Stage 6: Chinook schema, RLS, and isolation tests](#126--stage-6-chinook-schema-rls-and-isolation-tests)
  - [12.7. 🧱 Stage 7: RBAC and the `EntitledLease`](#127--stage-7-rbac-and-the-entitledlease)
  - [12.8. 🧱 Stage 8: The functional kernel](#128--stage-8-the-functional-kernel)
  - [12.9. 🧱 Stage 9: Null-boundary decoders](#129--stage-9-null-boundary-decoders)
  - [12.10. 🧱 Stage 10: The three panels and the Livewire epoch binding](#1210--stage-10-the-three-panels-and-the-livewire-epoch-binding)
  - [12.11. 🧱 Stage 11: Chinook Domain, Filament surface, and the queue envelope](#1211--stage-11-chinook-domain-filament-surface-and-the-queue-envelope)
  - [12.12. 🧱 Stage 12: Cache, storage, Reverb, and the Chinook import](#1212--stage-12-cache-storage-reverb-and-the-chinook-import)
  - [12.13. 🧱 Stage 13: Observability and the diagnostic command](#1213--stage-13-observability-and-the-diagnostic-command)
  - [12.14. 🧱 Stage 14: BFI](#1214--stage-14-bfi)
  - [12.15. 🧱 Verification Plan](#1215--verification-plan)
  - [12.16. 📚 Additional Resources](#1216--additional-resources)
  - [12.17. 🔮 Future Improvements](#1217--future-improvements)

</details>

---
## 1. 🧭 Overview

SaaSamples is a multi-tenant SaaS platform. A customer organisation (a Tenant) pays for access to independent Applications. The Platform switches each Application on or off for that Tenant, according to what it has paid for.

It is built as a Laravel 13 application whose every user-facing surface is a Filament 5 panel. It runs on Laravel Herd with PostgreSQL 18 as its only datastore for both business data and cache. The first two Applications are Chinook (a digital media catalogue, customer, and invoicing workspace) and BFI (a UK cinema box office catalogue). Both are sample domains. The purpose of the project is to show how a platform can host many Applications under one tenancy, security, and billing model. It is not to ship a commercial media business.

Three things set this project apart from a conventional multi-tenant Laravel application, and they drive most of the design:

* **Access is enforced in four layers, not one.** Disabling an Application for a Tenant takes four steps. It hides the Application in the UI and rejects it in Laravel Policies. It makes the Application impossible to construct in the Domain layer. It filters the Application out in PostgreSQL Row-Level Security. No single layer is trusted to carry the rule alone.
* **The Domain and Application layers cannot represent an absent value as `null`.** Absence is an explicit type. This requires a deliberate boundary, because Eloquent, Livewire, and Filament are all built around nullable values.
* **Identity has two keys.** A `BIGINT` key is used internally for joins and foreign keys. A `UUIDv7` key is used everywhere a value leaves the database: routes, APIs, the Domain layer, Reverb channels, and object storage paths.

## 2. 🐛 The Problem

**A single rule, "this Tenant may use this Application", has to hold everywhere at once, and the framework gives no single place to put it.**

Filament registers every Resource, Page, Widget, and Global Search provider at boot, before any Tenant is known. Hiding an item from the navigation does not prevent a direct URL, a Livewire action, a queued job, or a WebSocket subscription from reaching it. Livewire makes this harder: every table sort, filter, and form submit posts to one shared endpoint, `/livewire/update`, which carries no Tenant in its URL.

**Eloquent's defaults are the wrong shape for this rule.** A single `users` table with an "is admin" flag turns one wrong row into a cross-tenant key. A table owner silently bypasses Row-Level Security. A session setting that says "I am acting as the platform" can be set by any code that runs on that connection. `spatie/laravel-permission` models team scope as a nullable column, which is the exact shape the null-impossible rule forbids.

**The sample data has real gaps.** In Chinook, 977 of 3,503 tracks have no composer and 202 of 412 invoices have no billing state. A `NOT NULL` column cannot hold that. A nullable column is forbidden. The schema needs a third option.

**The PHP functional tooling does not fit out of the box.** PHP has no higher-kinded types, so a monad library is hand-written per type. Existing libraries are not maintained for PHP 8.5. The pipe operator (`|>`) only passes a single value, which makes composing typed errors awkward.

## 3. 🎯 Goals

* **G1 — Subscription controls access.** A Platform Operator can enable or disable any Application for any Tenant from the Platform Portal. The change takes effect on the Tenant's next request.
* **G2 — Disabling preserves data.** No Tenant data is removed when an Application is disabled. Re-enabling restores access to exactly what was there.
* **G3 — Tenant isolation is enforced by the database.** A query that runs without Tenant context, or with another Tenant's context, returns an error rather than another Tenant's rows or a silently empty result.
* **G4 — Every user-facing surface is Filament.** There are exactly three panels: Platform Portal, Tenant Admin Portal, and Application Portal.
* **G5 — The Domain and Application layers contain no nullable types.** This is enforced by static analysis, not by convention.
* **G6 — Every entity has a UUIDv7 identity.** All routes, APIs, and stored references outside the database use it.
* **G7 — Adding an Application does not change the Platform.** Application number three is a new package plus one registry line.
* **G8 — Roles and permissions are scoped per Tenant, per Application.** A Member can be a catalogue editor in Chinook and a read-only viewer in BFI.
* **G9 — The cache lives in PostgreSQL.** No Redis or Memcached dependency.
* **G10 — The functional kernel covers the full monad set.** `Option`, `Result`, `Validation`, `NonEmptyList`, `Reader`, `IO`, `State`, and `Writer` all exist and are typed.

## 4. 🚫 Non-Goals

* A public, unauthenticated storefront, checkout flow, or marketing pages. All Application surfaces are authenticated Filament panels.
* Live Stripe or Paddle integration. Billing is modelled internally behind a `BillingGateway` port. A provider plugs in later.
* Subdomain or custom-domain Tenancy with wildcard TLS. Tenancy is path-based in v1.
* Foreign keys, shared queries, or direct event listeners between Applications. Chinook and BFI never reference each other.
* Tenant-defined database schemas or runtime DDL.
* Redistribution of BFI box office data under an open licence. The source data is not openly licensed.
* High availability, read replicas, or horizontal scaling. This runs on one Herd machine.

## 5. ❓ Open Questions

None open.

## 6. ✅ Resolved Questions

* **Q1 — Cast and director credits for BFI (resolved 2026-12-01).** Source credits from Wikidata (CC0). No synthetic fixtures.
* **Q2 — Visual direction (resolved 2026-12-01).** Delegated to the designer. Each of the three panels gets its own theme and token set, so a user can tell at a glance which portal they are in.
* **Q3 — Chinook workflows (resolved 2026-12-01).** The Application Portal exposes all three: catalogue curation, invoicing, and audio preview.
* **Q4 — Monads (resolved 2026-12-01).** All eight stay. A monad that fails the PHPStan spike (S-338) is a candidate for reshaping, not for removal.
* **Q5 — Mid-session revocation (resolved 2026-12-01).** Block and preserve in tab.
  * On an epoch mismatch, the server rejects writes with `409`. The Filament component stays mounted, with its form state intact, behind a modal. The modal reads "This Application was disabled for your organisation. Your changes are kept in this tab until you leave."
  * Read-only components redirect to the Application-disabled page. No new tables are needed. The draft lives in browser memory only, and is lost if the tab closes. A Reverb push and a periodic epoch poll both trigger the check.
  * C, redirect immediately, was chosen first and then withdrawn in favour of A.
  * **On re-enable while the tab is still open**, the modal offers a Reconnect action. Reconnect gets the current epochs, re-signs the snapshot, and leaves the form state untouched, so the user can submit. If the underlying record changed while the Application was dark, the submit fails validation and the conflicting fields are shown. A preserved draft is therefore always submittable once access returns.
* **Q6 — RustFS presign host (resolved 2026-12-01).** `https://rustfs.herd.test`. The S3 endpoint, the temporary-URL host, and the host the browser calls must all be this value.

## 7. 🔍 Reconciliation Against the Brief

This draft was written from `build/egm_artefacts/concepts_brief.md`. Every place the two disagree is listed here. In each case the author ruled for the draft on 2026-12-01, and the brief is superseded.

| # | The brief says | The draft says | Authority |
| --- | --- | --- | --- |
| 1 | Four runtime roles: `role_platform`, `role_tenant_admin`, `role_workspace`, `role_auth_bootstrap` | `role_platform`, `role_tenant`, `role_impersonator`, `role_auth_bootstrap`. Tenant Administrator versus Member is decided by RBAC policies | Author decision during drafting (two roles) |
| 2 | Silent on where the policy reads Entitlement state | A `STABLE SECURITY DEFINER` function reads `platform.entitlements` directly | Author decision during drafting |
| 3 | The Entitlement gate is backed by an `UNLOGGED` lookup keyed by Tenant and Application | Entitlement and permission decisions are never cached | Author ruling at reconciliation |
| 4 | Drift that only adds access re-signs the snapshot automatically | Every mismatch returns `409` and shows the modal. Reconnect is explicit. No access history is stored | Author ruling at reconciliation |
| 5 | Reverb contracts in Phase 1a, wiring in Phase 1b | The same. The event and channel classes are Phase 1a, the `LISTEN` worker is Phase 1b | Not a contradiction. Wording only |
| A | Not raised | `platform.impersonation_grants` and `platform.impersonation_revocations` tables | Author decision during drafting |
| B | Absent from the brief's locked role list | `role_auth_bootstrap`, with `SELECT` on four key tables' identity columns | Author approval of the Technical Plan |

Items 3 and 4 remove two mechanisms the brainstorm proposed. They are recorded under Alternatives Considered so they are not proposed again without the reason being known.

## 8. 🧪 Critical User Journeys (CUJs)

Each journey states its preconditions, its trigger, and what must be true afterwards. The "Then" clauses are the acceptance criteria.

### 8.1. 🧪 CUJ 1: A Platform Operator disables an Application for a Tenant

* **Given**: Tenant "Acme" has an active Subscription with the Chinook Add-on. A Member of Acme is viewing the Chinook track list in a Filament table. `platform.tenant_epochs` holds Acme's `tenant_epoch` at 4.
* **When**: A Platform Operator opens Acme in the Platform Portal and sets Chinook to disabled.
* **Then**:
  * The Entitlement Ledger gains one append-only entry recording the change, the Operator, and the reason code.
  * Acme's `tenant_epoch` becomes 5, incremented in the same transaction as the ledger write.
  * No row in any `chinook.*` table is modified or removed. A row count taken before and after is identical.
  * Acme's next request that touches a `chinook.*` table is rejected. The Member sees the Application-disabled page or the revocation modal, not an empty table.
  * The Platform Portal shows Chinook as disabled for Acme, with the Operator's name and the time.

### 8.2. 🧪 CUJ 2: A Member opens an Application they are not entitled to

* **Given**: Acme has no BFI Entitlement. A Member of Acme is authenticated.
* **When**: The Member navigates directly to `/app/acme/bfi/films`.
* **Then**:
  * The request is refused before any `bfi.*` table is queried. A query log for the request contains no `bfi` table.
  * The response is an explicit "not entitled" page with the Application's name. It is not a 404 and not an empty list.
  * A refusal record is written with the Member, Tenant, Application, and a correlation identifier.

### 8.3. 🧪 CUJ 3: Two Tenants share an Application without seeing each other's data

* **Given**: Acme and Tenant "Globex" both have Chinook enabled. Each has created its own albums.
* **When**: A Member of Acme lists, searches, sorts, filters, and exports albums, including by guessing a Globex album's UUID.
* **Then**:
  * Every result set contains only Acme albums.
  * A request for a Globex album's UUID returns the same "not found" response as a UUID that does not exist. The two cases are indistinguishable to the Member.
  * Every query in the request ran with `app.tenant_id` set to Acme. This is verified by the query log, not assumed.

### 8.4. 🧪 CUJ 4: A stale Livewire snapshot is replayed after a revocation

* **Given**: A Member of Acme has the Chinook track list open in two tabs. Tab 1 was loaded while Acme's `tenant_epoch` was 4. Acme's Chinook Entitlement is then revoked, which raises the epoch to 5, and then restored, which raises it to 6.
* **When**: The Member clicks a column sort in tab 1, which sends a snapshot signed at epoch 4.
* **Then**:
  * The epoch check runs before Livewire hydrates any model or runs any query against a `chinook.*` table.
  * The write is rejected with `409`. No domain query runs.
  * The component stays mounted. The modal appears with a Reconnect action.
  * When the Member activates Reconnect, the snapshot is re-signed at epoch 6 and the sort succeeds without a page reload.

### 8.5. 🧪 CUJ 5: A queued job outlives its Entitlement

* **Given**: A Member of Acme starts a large catalogue export, which is queued. Acme's Chinook Entitlement is revoked before the worker picks up the job.
* **When**: The worker starts the job.
* **Then**:
  * The job middleware opens a transaction, sets the Tenant context, and checks the Entitlement before running any job logic.
  * The job ends with a terminal `EntitlementRevoked` outcome. It is not retried.
  * The job does not appear in `failed_jobs` as an error. It appears in a job-outcome log with the revocation reason and the Tenant.
  * No `chinook.*` table was queried.

### 8.6. 🧪 CUJ 6: A query runs with no Tenant context

* **Given**: A developer writes a new Eloquent query against a tenant-owned table and forgets to wrap it in a lease. This runs in a test under the runtime role.
* **When**: The test executes the query.
* **Then**:
  * PostgreSQL raises an error. The query does not return an empty result.
  * The error names the missing setting.
  * The test fails, so the mistake is caught in the test suite and not in production.

### 8.7. 🧪 CUJ 7: A Platform Operator's action is rolled back

* **Given**: A Platform Operator changes a Tenant's Plan from the Platform Portal. The change writes an audit entry.
* **When**: A later statement in the same transaction fails and the transaction rolls back.
* **Then**:
  * The Tenant's Plan is unchanged.
  * The audit entry is still present, and it records that the action was attempted and rolled back. It was written on a separate connection and was not part of the rolled-back transaction.

### 8.8. 🧪 CUJ 8: An Application is disabled and then re-enabled

* **Given**: Acme has 312 albums and 4,006 tracks in Chinook.
* **When**: A Platform Operator disables Chinook for Acme, waits one week, and re-enables it.
* **Then**:
  * After re-enabling, Acme has exactly 312 albums and 4,006 tracks.
  * A Member of Acme can open, edit, and export them.
  * No migration, backfill, or repair step was needed.

### 8.9. 🧪 CUJ 9: A Member holds different roles in two Applications

* **Given**: Member "Dana" is `CatalogEditor` in Chinook and `Viewer` in BFI, within Acme. Both Applications are enabled.
* **When**: Dana opens a Chinook album and edits its title, then opens a BFI film and tries to edit its title.
* **Then**:
  * The Chinook edit succeeds.
  * The BFI edit is refused with a "not permitted" response. The edit action is not rendered in the BFI UI.
  * Dana's `principal_epoch` changes only when an Administrator edits Dana's roles, not when Dana switches Application.

### 8.10. 🧪 CUJ 10: A Tenant Administrator cannot reach the Platform

* **Given**: A Member is a Tenant Administrator of Acme and holds the strongest tenant-scoped role that exists.
* **When**: The Member requests `/platform/tenants/globex`, or attempts to grant themselves a `platform`-scoped role through any form or forged request.
* **Then**:
  * `/platform` refuses the request, because the Platform Portal uses a different guard with a different session from the tenant panels.
  * The grant is refused by the "thymic" grant validator, because a tenant-scoped Administrator may not create a `platform`-scoped assignment.
  * Both attempts are recorded as refusals.

### 8.11. 🧪 CUJ 11: Adding the third Application

* **Given**: Chinook and BFI are deployed and working.
* **When**: A developer adds Application "Library" as a new Composer package and adds one line to the Application registry.
* **Then**:
  * `composer install` and `php artisan migrate` create a `library` schema with Library's tables, RLS policies, and Dual-Key columns.
  * Library's Resources appear in the Application Portal, gated by Entitlement, with no edit to any Platform file.
  * The generated isolation test matrix includes Library and passes: a Tenant with only Chinook reads nothing from Library.
  * A test that diffs the Platform package against its previous commit reports no change.

### 8.12. 🧪 CUJ 12: The database restarts uncleanly

* **Given**: The system is running with entries in the read cache and two held distributed locks.
* **When**: PostgreSQL crashes and recovers.
* **Then**:
  * The two locks are still held. They live in a logged table.
  * The read cache is empty and is rebuilt on demand from source tables. No business decision depends on a cache entry that cannot be rebuilt.
  * No Entitlement or permission decision was served from the cache during the gap, because those are never cached across requests.

## 9. 🏛 Technical Plan (Architecture)

### 9.1. 🏛 Shape of the system

The repository is a Laravel 13 application whose own `app/` directory holds glue only: panel providers, exception handling, console kernel. Everything else lives in Composer path packages with a one-directional dependency rule.

```text
            ┌─────────────────────────────────────────────────────┐
            │  Browser                                             │
            │  /platform  ·  /tenant/{tenant}  ·  /app/{tenant}    │
            └───────┬─────────────────┬──────────────────┬──────────┘
                    │                 │                  │
            ┌───────▼──────┐  ┌───────▼───────┐  ┌───────▼───────┐
            │  Platform    │  │  Tenant Admin  │  │  Application  │
            │  Portal      │  │  Portal        │  │  Portal       │
            │  (Filament)  │  │  (Filament)    │  │  (Filament)   │
            └───────┬──────┘  └───────┬───────┘  └───────┬───────┘
                    │                 │                  │
            ┌───────▼─────────────────▼──────────────────▼─────────┐
            │  Platform-owned request pipeline                     │
            │  TenantResolver · Lease runner · Epoch guard · RBAC  │
            └───────┬─────────────────┬──────────────────┬─────────┘
                    │                 │                  │
             ┌──────▼──────┐   ┌──────▼───────┐   ┌──────▼──────┐
             │  platform/   │   │ applications │   │  kernel/     │
             │  (Contracts, │   │  /Chinook/   │   │  (8 monads,  │
             │   Domain,    │   │  /Bfi/       │   │   no Laravel)│
             │   Filament)  │   │  /Library/   │   │             │
             └──────┬───────┘   └──────┬───────┘   └─────────────┘
                    │                  │
            ┌───────▼──────────────────▼──────────────────────────┐
            │  PostgreSQL 18                                         │
            │  schemas: public · platform · chinook · bfi · ...    │
            │  roles:   role_migrator · role_platform ·            │
            │           role_tenant · role_impersonator ·          │
            │           role_auth_bootstrap                         │
            └───────────────────────────────────────────────────────┘
```

**Dependency rule.** `applications/*` import `platform/Contracts` and `kernel/` and nothing else. `platform/` imports `kernel/`. Nothing imports `applications/*` except the root `composer.json` and a one-line Application registry. Laravel's container is the only thing that knows every Application exists.

### 9.2. 🏛 Packages

| Package | Owns | May not |
| --- | --- | --- |
| `kernel/` | The eight monads, `EntitledLease<TApp>`, `Uuid7`, `TenantId`, `ApplicationId` | Import Laravel, Eloquent, or any other package |
| `platform/` | Contracts, Tenancy, Subscriptions, Entitlements, RBAC, the three panels' shells, `platform` schema migrations, the Application registry | Import any `applications/*` package |
| `applications/Chinook/` | Domain, Application services, Eloquent adapters, Filament Resources, `chinook` schema migrations | Import `platform/` outside `Contracts`, import `applications/Bfi/`, reference a `bfi.*` table |
| `applications/Bfi/` | The same, for `bfi` | The same, mirrored |
| `app/` | Service providers, panel registration, exception handling, console kernel | Hold domain logic |

### 9.3. 🏛 Identity: Dual-Key

Every owned table has two keys.

| Column | Type | Purpose | Visible to |
| --- | --- | --- | --- |
| `id` | `BIGINT GENERATED ALWAYS AS IDENTITY`, primary key | Joins, foreign keys, Eloquent relations | `Infrastructure/Eloquent/` only |
| `uuid` | `UUID NOT NULL DEFAULT uuidv7()`, unique per Tenant | Routes, APIs, Domain entities, Reverb channels, object storage paths | Everything outside the Eloquent adapter |

A check constraint, `CHECK (uuid_extract_version(uuid) = 7)`, rejects any non-v7 value at insert time. Laravel's `HasUuids` trait with `uniqueIds() => ['uuid']` fills `uuid` before insert, so a Domain entity is constructed with its identity and never has an identity-less state. The database default covers raw SQL, triggers, and bulk seeders.

Foreign keys between owned tables are composite: `(tenant_id, parent_id)`. A child row cannot reference a parent in another Tenant, because no such pair exists.

A table classification decides which tables carry `tenant_id`:

| Class | Carries `tenant_id` | RLS | Examples |
| --- | --- | --- | --- |
| Platform core | No | Policy on `role_platform` only | `plans`, `applications`, `platform_operators`, `identities` |
| Tenant-owned | Yes, `NOT NULL` | Tenant + Entitlement policy | `tenants`, `tenant_memberships`, `subscriptions`, every `chinook.*` and `bfi.*` table |
| Shared reference | No | Readable by `role_tenant`, writable by `role_platform` | `genres`, `media_types`, `countries`, `currencies` |

### 9.4. 🏛 Tenancy

Tenancy is path-based. A `TenantResolver` with one method turns a request into a `TenantId`. Its v1 implementation reads `{tenant}` from the route and looks up the Tenant by `uuid`. Applications never read the route parameter. They receive a `TenantId` from the lease.

Filament's built-in tenant model handles the initial page load. Livewire updates do not carry `{tenant}`, so the same resolution runs again through `Livewire::addPersistentMiddleware`, before model hydration. The resolved `TenantId` must match the Tenant recorded in the component's signed snapshot. A mismatch is a `409`.

### 9.5. 🏛 Leases: the unit of work

All database access inside the Platform and the Applications goes through a lease. Application code never calls `DB::transaction()` or `SET`.

A lease opens a transaction, sets the transaction-local settings, runs the caller's closure, and commits.

| Lease | Transaction | Settings it sets | Used for |
| --- | --- | --- | --- |
| `ReadLease<TApp>` | `BEGIN TRANSACTION READ ONLY` | `app.tenant_id`, `app.application_id`, `app.actor_id` | Filament tables, infolists, widgets, exports |
| `WriteLease<TApp>` | `BEGIN TRANSACTION` | The same, plus `app.lease_id` | Filament actions, Application command handlers |
| `TenantScopeLease` | `BEGIN TRANSACTION` | `app.tenant_id`, `app.actor_id` | Tenant Admin Portal, where no single Application applies |
| `PlatformLease` | None on the tenant connection | Nothing | Platform Portal, runs on the platform connection |

Every tenant-scoped policy reads `current_setting('app.tenant_id', true)`. An empty string raises an error inside a `STABLE` function rather than casting to a zero UUID or returning no rows. This is what makes CUJ 6 true.

### 9.6. 🏛 Database roles

| Role | Owns | Grants | Backs |
| --- | --- | --- | --- |
| `role_migrator` | All schemas and tables | DDL only | `php artisan migrate` |
| `role_platform` | Nothing | DML on `platform.*`, DDL on `public.*` framework tables as Laravel requires | Platform Portal (`pgsql_platform` connection) |
| `role_tenant` | Nothing | DML on `platform.*` tenant tables and all Application tables, filtered by policy | Tenant Admin Portal and Application Portal (`pgsql_tenant` connection) |
| `role_impersonator` | Nothing | `SELECT` on Application tables only | Operator support sessions (`pgsql_impersonator` connection) |
| `role_auth_bootstrap` | Nothing | `SELECT` on `identities`, `tenant_memberships`, `platform_operators`, `tenants` (key columns only) | Login and Tenant lookup before a lease exists |

All four runtime roles are `NOBYPASSRLS`. Every table owned by `role_migrator` has `FORCE ROW LEVEL SECURITY`, so even the owner is subject to policy when connecting as a different role. `role_platform` and `role_tenant` are separate roles so that the Platform-versus-Tenant boundary is a missing grant rather than a setting.

### 9.7. 🏛 Row-Level Security

Each Application table carries one policy template, instantiated for that Application. The policy has three clauses, OR-ed.

| Clause | Grants access when | Backed by |
| --- | --- | --- |
| Tenant | `tenant_id = current_tenant()` and the Tenant has an open Entitlement for this Application | `platform.entitlement_is_open(tenant, application)` |
| Impersonation | `app.impersonation_grant_id` names an unexpired grant covering this Tenant and Application | `platform.impersonation_allows(grant, tenant, application)` |
| Platform | Never, for Application tables | The absence of a grant |

`platform.entitlement_is_open` is `STABLE` and `SECURITY DEFINER`, with `search_path` pinned to `pg_catalog, platform`. It reads `platform.entitlements` directly. Being `STABLE` and independent of the row, the planner evaluates it once per statement as an InitPlan. Wayfinder ticket S-339 measures this with `EXPLAIN (ANALYZE, BUFFERS)`. If it evaluates per row, the function body is replaced with a read from a trigger-maintained projection and every policy stays unchanged.

Entitlement validity is a range, not a flag. `platform.entitlements` holds `validity tstzrange NOT NULL`, open-ended for an active Entitlement, with an exclusion constraint on `(tenant_id, application_id, validity) WHERE validity @> now()` so two open Entitlements cannot overlap.

### 9.8. 🏛 Monotonic epochs

Two counters change when access changes.

| Counter | Lives in | Increments when | Consumed by |
| --- | --- | --- | --- |
| `tenant_epoch` | `platform.tenant_epochs`, one row per Tenant | Any Subscription or Entitlement change for that Tenant | Livewire snapshot signature, cache key prefix, Reverb channel name |
| `principal_epoch` | `platform.tenant_memberships.principal_epoch` | That Member's roles or membership change | The same, for that Member only |

Splitting the two keeps a single Member's role change from invalidating every other Member's open tabs and the Tenant's whole cache.

A trigger increments the counter in the same transaction as the change that caused it and issues `NOTIFY`. A change that rolls back does not increment.

### 9.9. 🏛 Livewire binding

Every Filament component snapshot carries a signed token: `(tenant_uuid, panel_id, actor_uuid, tenant_epoch, principal_epoch)`, HMAC-signed with the application key. A persistent middleware verifies the signature and compares the epochs to the live values before the component hydrates.

| Drift | Meaning | Response |
| --- | --- | --- |
| None | Access unchanged | Proceed |
| Actor or Tenant differs from the authenticated session | Cross-tenant or cross-user replay | `409`, component stays mounted, modal with Reconnect |
| Epochs differ | Access changed since the snapshot was taken | `409`, component stays mounted, modal with Reconnect |

Reconnect is a Filament action. It gets the live epochs, re-signs the snapshot, and leaves the form state untouched. A subsequent submit that conflicts with a record changed in the meantime fails validation on the conflicting fields.

### 9.10. 🏛 Entitlement in the Domain layer

An Application's command handlers require an `EntitledLease<TApp>` as their first parameter. The type is `final` and its constructor is private. The only code that can mint one is `EntitlementGate::withinLease()`, which opens a `WriteLease`, checks the Entitlement, and passes the lease to the closure. A handler for Chinook typed against `EntitledLease<ChinookApplication>` cannot be called with a BFI lease. A custom PHPStan rule rejects `new EntitledLease` outside the gate.

### 9.11. 🏛 Functional kernel

`kernel/` is a Composer package with no Laravel dependency. It ships eight monads. The pipe operator (`|>`) composes them.

| Monad | Used for | Appears in `platform/Contracts` |
| --- | --- | --- |
| `Option<T>` | A value that may be absent | Yes |
| `Result<T, E>` | An operation that may fail with a typed error | Yes |
| `Validation<E, T>` | Collecting several errors before failing | Yes, at Filament and Eloquent boundaries |
| `NonEmptyList<T>` | A list that must have at least one element | Yes |
| `Reader<R, T>` | Reading an environment without passing it as an argument | No, opt-in in Domain pipelines |
| `IO<T>` | Deferring a side effect until it is run | No, opt-in |
| `State<S, T>` | A computation that threads state through | No, opt-in |
| `Writer<W, T>` | Accumulating an output alongside a value | No, opt-in |

Contracts and Filament adapters use the first four only. Wayfinder ticket S-338 tests whether all eight hold PHPStan `level: max` inference across `|>`. A monad that fails is reshaped, not removed.

### 9.12. 🏛 Null boundary

The rule that no type may be nullable applies to `Domain/` and `Application/` in every package. It does not apply to `Infrastructure/Eloquent/`, `Filament/`, or `vendor/`.

| At the boundary | Direction | Mechanism |
| --- | --- | --- |
| Eloquent row to Domain | Outward | A `Validation` decoder per entity. A `NULL` column becomes a field absence, which the entity type does not have, because absent facts live in their own tables. |
| Filament form to Domain | Inward | A `Validation` decoder per form. Empty inputs become field absences or typed errors, never `null` in a command. |
| Domain result to Filament | Outward | `Result` is unwrapped in the Filament Page or Action. `Err` maps to a notification, a form error, or an error page. Monads never sit on a Livewire property, because Livewire cannot serialise them. |

Absent facts are modelled as rows in separate tables, not as nullable columns.

| Source column | Source NULLs | Becomes |
| --- | --- | --- |
| `track.composer` | 977 of 3,503 | `chinook.track_composers` (2,526 rows) |
| `employee.reports_to` | 1 of 8 | `chinook.employee_reporting_lines` (7 rows) |
| `customer.company` | 49 of 59 | `chinook.customer_companies` (10 rows) |
| `customer.fax` | 47 of 59 | `chinook.customer_faxes` |
| `customer.state`, `customer.postal_code` | 29, 4 of 59 | `chinook.customer_regions` |
| `invoice.billing_state`, `invoice.billing_postal_code` | 202, 28 of 412 | `chinook.invoice_billing_regions` |
| BFI film release date | Year-only or unknown | `bfi.film_release_dates` with a precision column (`day`, `month`, `year`) |
| BFI film runtime | Unknown for lost films | `bfi.film_runtimes` |
| Subscription end | Open while active | `validity tstzrange`, upper bound infinity |

A column that is nullable in the Chinook source but has zero NULLs in the data (`track.album_id`, `track.genre_id`, `track.bytes`, and others) becomes `NOT NULL` directly.

### 9.13. 🏛 Identity, authentication, and RBAC

| Table | Holds | Separate because |
| --- | --- | --- |
| `platform.platform_operators` | Platform Operator credentials | Own guard, own session cookie. A Tenant cannot authenticate against it. |
| `platform.identities` | Human credentials | One person, many Tenants |
| `platform.tenant_memberships` | Identity to Tenant, plus `principal_epoch` | Membership is per Tenant |
| `platform.roles`, `platform.permissions` | Definitions | Shared vocabulary |
| `platform.platform_role_assignments` | Operator to role, Access Scope `platform` | `NOT NULL` throughout |
| `platform.tenant_role_assignments` | Membership to role, Access Scope `tenant` | |
| `platform.tenant_application_role_assignments` | Membership to role to Application, Access Scope `tenant-application` | `application_id NOT NULL` |

Three assignment tables, not one with a nullable scope column. A "thymic" validator runs when a grant is created. It rejects any assignment whose scope exceeds the grantor's. A Tenant Administrator cannot create a `platform`-scoped assignment. A Tenant-scoped role cannot carry a `platform` permission. This is what makes CUJ 10 true.

RBAC has one evaluator: Laravel Policies, fed by the assignment tables. RLS does not evaluate permissions. It answers two questions only, "is this the right Tenant" and "is the Application enabled", so the two mechanisms cannot disagree about a permission.

### 9.14. 🏛 Cache

| Store | Table | Logged | Connection | Holds |
| --- | --- | --- | --- | --- |
| Read cache | `public.cache` | No (`UNLOGGED`, `fillfactor 70`) | `pgsql_cache` | Rebuildable derived reads: parsed BFI spreadsheets, rendered exports, computed aggregates |
| Locks | `public.cache_locks` | Yes | `pgsql_cache` | Distributed locks |
| Sessions, jobs, failed jobs | `public.*` | Yes | `pgsql_platform` or `pgsql_tenant` | Framework state |

The cache connection is separate from the lease connections and runs in autocommit. So a lock taken inside a lease is visible to other workers at once, and it does not roll back with the lease. Cache keys carry both epochs: `t:{tenant_uuid}:te:{tenant_epoch}:pe:{principal_epoch}:{key}`. Changing access changes the key. Old entries are therefore never read, and a sweeper removes them. Entitlement and permission decisions are not cached at all.

### 9.15. 🏛 Herd services

| Service | Local endpoint | Used for | Phase |
| --- | --- | --- | --- |
| PostgreSQL 18 | `127.0.0.1:5437` | All data and cache | 1a |
| Reverb | `127.0.0.1:8383`, `https://reverb.herd.test` | Pushing epoch changes to open tabs | 1b |
| RustFS | `127.0.0.1:9000`, `https://rustfs.herd.test` | Audio previews, artwork, exports | 1b |

In Phase 1a the `AssetStore` port and the `ShouldBroadcastAfterCommit` events exist, backed by the local disk and by the epoch poll alone. Phase 1b swaps in RustFS and Reverb without touching the contract.

RustFS presigned URLs are signed for and served from `https://rustfs.herd.test`, with path-style addressing. Buckets are private. Object keys are `tenants/{tenant_uuid}/{application_slug}/{uuidv7}`. URLs are short-lived, and minting one requires an active Entitlement.

### 9.16. 🏛 Observability

Every request, Livewire update, and queue job carries a structured context: `correlation_id`, `panel`, `actor_uuid`, `access_scope`, `tenant_uuid`, `application_slug`, `database_role`, and whether a lease was open. A refusal, whether from a Policy, the epoch guard, or the Entitlement gate, writes a refusal record with the same context. RLS filtering itself is silent by design, so the Platform pipeline logs the reason *before* the query runs.

A diagnostic command, `app:diagnose-access`, takes a Member, a Tenant, and an Application. It prints each layer's verdict in order: membership, Entitlement, roles, permissions, and the RLS policy that would apply.

### 9.17. 🏛 Phasing

| Phase | Delivers | Proves |
| --- | --- | --- |
| 1a | `kernel/`, `platform/`, leases, RLS, RBAC, cache, Chinook on local disk | CUJ 1 to 3, 5 to 11 |
| 1b | RustFS and Reverb wired in | CUJ 4 with a real push, audio preview and artwork |
| 2 | BFI | CUJ 11 with a real third package arriving afterwards |

## 10. 🔀 Alternatives Considered

Each alternative below was evaluated and not chosen. Where the author made the call, the reason is marked as such.

### 10.1. 🔀 Alternative A: A single `UUIDv7` primary key, no `BIGINT`

Every table keyed on `uuid`, with composite `(tenant_id_uuid, uuid)` foreign keys.

* **Pros**: One key per table and one fewer unique index. The internal and external identity are the same value, so there is no translation step and no second key to keep consistent.
* **Cons**: Foreign keys and their indexes double in size, 32 bytes against 16 for a composite pair, across every table. The 6NF fact tables that the null boundary requires multiply the number of foreign keys. Every third-party Composer package that assumes a `BIGINT` `users.id` needs its published migrations rewritten to `uuid` or `uuidMorphs()`. That covers Sanctum's `morphs()`, Filament's `exports` and `imports`, Cashier, and the Spatie packages. If the database generates the key, a Domain entity has no identity until it is persisted. That breaks the null-impossible construction of a parent and its children in memory.
* **Reason for Rejection**: Rejected by author: Composer packages stay drop-in with `BIGINT` keys, and the fact-table foreign keys stay compact. Domain entities are constructed with their identity. The `UUIDv7` column keeps every property that mattered about the single-key design.

### 10.2. 🔀 Alternative B: Database-generated identity only, PHP-side identity only

Two sub-variants of a single key were each considered on their own. Database-only `DEFAULT uuidv7()` left entities identity-less before insert and needed a custom Eloquent `insertAndSetId()` override on every model. PHP-only generation failed for raw SQL, triggers, and bulk seeders, which then had no key.
* **Reason for Rejection**: Rejected by author: each half fails on its own. Dual-Key keeps both authorities, with PHP generating for Domain and Eloquent writes and the database default covering everything else.

### 10.3. 🔀 Alternative C: One PostgreSQL schema with table prefixes

All tables in `public`, named `platform_*`, `chinook_*`, `bfi_*`.

* **Pros**: No schema-qualified `$table` on Eloquent models. No `search_path` configuration. Laravel's defaults work unchanged.
* **Cons**: At twenty Applications `public` holds roughly six hundred tables in one flat namespace. A migration cannot be granted `CREATE` on one Application's tables alone. Nothing stops `chinook_tracks` gaining a `bfi_film_id` column. Uninstalling an Application means dropping tables one by one.
* **Reason for Rejection**: One schema per context makes uninstall a `DROP SCHEMA`, lets the migrator role be scoped per Application, and lets a `pg_constraint` test assert foreign-key direction. The accepted cost is a schema-qualified `$table` on every model.

### 10.4. 🔀 Alternative D: One runtime role per panel

Separate `NOBYPASSRLS` roles and Laravel connections for the Platform Portal, the Tenant Admin Portal, and the Application Portal.

* **Pros**: Panel isolation is enforced by grants alone. A Tenant Administrator's connection has no grant on `platform.subscriptions`, so no middleware bug can expose it.
* **Cons**: Three connection pools, and every queue job must choose the right one. The Tenant Administrator versus Member distinction is a business role. The RBAC tables and Laravel Policies already enforce it, so a third role duplicates that check at the database. It still left the Operator support path unsolved.
* **Reason for Rejection**: Rejected by author: the boundary worth a database role is Platform against Tenant. Two roles cover it. The finer distinction is carried by policies fed from the RBAC tables.

### 10.5. 🔀 Alternative E: One runtime role with a per-transaction scope setting

A single `role_runtime` for all panels. The lease sets `app.access_scope`, and each policy checks it.

* **Pros**: One connection pool. The least to operate.
* **Cons**: Panel separation is a setting on a shared connection. Any code able to set `app.tenant_id` is able to set `app.access_scope = 'platform'`. Protecting the `platform` value then depends on a `SECURITY DEFINER` function being the only way to set it. That is a weaker guarantee than a grant that does not exist.
* **Reason for Rejection**: The escalation risk. A missing grant cannot be set by mistake.

### 10.6. 🔀 Alternative F: Permanent read grants for Operators, gated by an audited setting

`role_platform` granted `SELECT` on all Application tables, with a policy that admits rows when `app.impersonating_tenant` is set through an audited function.

* **Pros**: The least machinery. One function, one setting, no new role.
* **Cons**: The grant exists permanently. The only thing between an Operator and every Tenant's data is a session setting. A bug in the function, or any code path that sets the setting directly, exposes all of it. Widening the grant to writes is a one-line change that is easy to make by accident.
* **Reason for Rejection**: Rejected by author: cross-tenant reads are the highest-risk operation in the system and the one place where extra machinery earns its cost. Read-only and time-bounded should be properties the database enforces.

### 10.7. 🔀 Alternative G: No live Operator access, Tenant-approved exports

Operators hold no grant on Application tables. A support request asks the Tenant to approve an export, which runs under the Tenant's role.

* **Pros**: No cross-tenant read path exists. Nothing to audit and nothing to leak.
* **Cons**: Every investigation is a round trip to the Tenant. Unusable for an urgent support case.
* **Reason for Rejection**: Rejected by author: too slow to be a real support workflow. The impersonation role gives live access with database-enforced bounds.

### 10.8. 🔀 Alternative H: Entitlement read from a per-lease setting

The lease sets `app.enabled_applications` as a bitmap when it opens. The policy checks a bit.

* **Pros**: The cheapest possible policy, one integer comparison per row and no subquery.
* **Cons**: The setting is a snapshot. A revocation committed after the lease opened is invisible to that transaction, for as long as the lease lasts. It also needs a stable registry-assigned integer per Application, which is a new coupling between the Platform and every Application.
* **Reason for Rejection**: Revocation has to be visible on the next statement to be trustworthy. The cost question is answered by measurement in S-339 rather than assumed.

### 10.9. 🔀 Alternative I: `spatie/laravel-permission` with Filament Shield

The standard Laravel permissions package, wrapped for Filament.

* **Pros**: Widely used, well documented, ships Filament integration, and would eliminate a large amount of custom work.
* **Cons**: It models team scope as a nullable `team_id` column, which is the exact shape the null boundary forbids. It caches all permissions for a user under one key, with no per-Application dimension. So a Member's Chinook roles and BFI roles share a cache entry.
* **Reason for Rejection**: The nullable scope column and the single cache key both conflict with decisions already made. Three `NOT NULL` assignment tables with epoch-keyed invalidation fit the model without adaptation.

### 10.10. 🔀 Alternative J: Session-level `SET`, or one transaction per request

Either `SET app.tenant_id` for the database session, or a single write transaction wrapping each HTTP request.

* **Pros**: The simplest possible lease. No per-operation decision about scope.
* **Cons**: A session setting outlives the request and leaks across requests on a pooled or long-lived connection. A request-wide write transaction holds locks while PHP renders and turns any caught SQL error into an aborted transaction (`25P02`) unless every statement uses a savepoint.
* **Reason for Rejection**: Both failure modes are silent or confusing. Transaction-local settings inside short leases fail loudly and hold nothing.

### 10.11. 🔀 Alternative K: Redirect immediately on revocation

On an epoch mismatch, send the client to the Application-disabled page. No draft handling.

* **Pros**: The least code. Nothing to preserve, nothing to reconnect.
* **Cons**: Any unsaved form state is lost. On a Reverb push it is also unreliable, because a backgrounded tab or a dropped socket misses the event.
* **Reason for Rejection**: Rejected by author, after selecting it first: unsaved work is discarded. Block-and-preserve with Reconnect keeps the draft and makes it submittable once access returns.

### 10.12. 🔀 Alternative L: A parked-drafts table

On revocation, write a copy of the unsaved form state to a Platform-owned table and offer a download.

* **Pros**: The draft survives a closed tab.
* **Cons**: It is the only place where Tenant data about an Application outlives the Entitlement, outside that Application's schema. So it needs a new table, and a policy that is exempt from Application Entitlement. It also adds an export route.
* **Reason for Rejection**: Rejected by author: in-tab preservation with Reconnect covers the common case with no new tables. That case is a billing lapse reversed in the same session. This remains the next step if lost drafts are shown to matter.

### 10.13. 🔀 Alternative M: Locks and sessions in `UNLOGGED` tables, or `Cache::tags()`

* **Pros**: `UNLOGGED` tables skip the write-ahead log, so they are faster to write.
* **Cons**: PostgreSQL truncates every `UNLOGGED` table after an unclean shutdown, which silently releases every held distributed lock mid-flight. Laravel's `DatabaseStore` throws `BadMethodCallException` on `Cache::tags()`, so tag-based invalidation cannot be used at all.
* **Reason for Rejection**: Lost locks break mutual exclusion for Subscription changes. Epoch-prefixed keys give invalidation without tags.

### 10.14. 🔀 Alternative N: External PHP functional libraries

An existing monad library instead of `kernel/`.

* **Pros**: Less code to write and maintain.
* **Cons**: The available libraries are not maintained for PHP 8.5 and do not account for the pipe operator's unary-only signature.
* **Reason for Rejection**: Rejected during brainstorm: no maintained option fit the toolchain.

### 10.15. 🔀 Alternative O: Shipping Chinook and BFI together

Both Applications in the first phase.

* **Pros**: Both sample domains available from the start.
* **Cons**: Doubles the schema and UI surface before the Application Contract and the RLS harness are proven. If the Contract is wrong, two Applications are built on the mistake.
* **Reason for Rejection**: Rejected by author: BFI in Phase 2 is the live proof that a second Application plugs in with no Platform change. That is the point of the project.

### 10.16. 🔀 Alternative P: Two Filament panels instead of three

Merge the Tenant Admin Portal into the Application Portal as a policy-gated navigation group.

* **Pros**: One fewer panel's configuration, middleware, and tenancy wiring. Administrators do not switch portals to manage the Tenant they are working in.
* **Cons**: The three surfaces serve three different kinds of user with different guards.
* **Reason for Rejection**: Rejected by author: the three portals were a stated requirement. The cost is reduced by a single `/` login hub and a one-click switcher.

### 10.17. 🔀 Alternative Q: Pruning `Reader`, `IO`, `State`, and `Writer`

Ship only `Option`, `Result`, `Validation`, and `NonEmptyList`. Four of six review lenses recommended this.

* **Pros**: Those four cover the concrete needs at the Filament and Eloquent boundaries. PHP has no higher-kinded types, so each monad is hand-written and the extra four are the ones with the least call-site justification.
* **Cons**: The project's goal is a full monad set. Dropping four removes that goal rather than meeting it.
* **Reason for Rejection**: Rejected by author: all eight ship. The cost is contained by keeping the four out of `platform/Contracts`, so an Application author is never required to use them.

### 10.18. 🔀 Alternative R: Caching Entitlement lookups in an `UNLOGGED` table

An `UNLOGGED` table keyed by `(tenant_id, application_id)`, versioned by `tenant_epoch`, consulted by `EntitlementGate` before the ledger.

* **Pros**: Saves an indexed lookup on the entitlements table for every request.
* **Cons**: A cached entry can outlive the revocation it describes whenever the epoch comparison is skipped or wrong. To be safe the gate must compare the cached epoch against the live `tenant_epochs` row on every call. That comparison is itself a primary-key read, of the same cost as the lookup it replaces. The cache also truncates on an unclean restart, which is harmless only because nothing depends on it.
* **Reason for Rejection**: Rejected by author at reconciliation: the cache saves nothing once it is repaired, and a broken version is a security defect. Entitlement and permission decisions are read live on every call.

### 10.19. 🔀 Alternative S: Automatic re-signing of drift that only adds access

Classify an epoch mismatch by its effect. If the Member's access only grew, re-sign the snapshot silently and let the request through. If access shrank, show the modal.

* **Pros**: A Member whose roles were widened is never interrupted.
* **Cons**: Classifying a drift as additive requires the Member's effective permission set as of the old epoch. The design reads permissions live from the assignment tables and keeps no history, so that set does not exist. Storing it means a table, a write for every affected Member on every role change, and unbounded growth. Classifying by the kind of change instead does not work either, because a `principal_epoch` change can widen or narrow access and the component cannot tell which.
* **Reason for Rejection**: Rejected by author at reconciliation: a misclassified revocation is a security defect, and the benefit is sparing the user one click. Every mismatch shows the modal and Reconnect is explicit.

## 11. 📐 Non-Functional Requirements

| Concern | Requirement | Verified by |
| --- | --- | --- |
| Tenant isolation | No query returns another Tenant's rows under any runtime role | The isolation matrix generated from the Application registry, run as `role_tenant` |
| Fail-closed context | A query without Tenant context raises an error, never an empty result | CUJ 6 as a Pest test under `role_tenant` |
| Revocation latency | A revoked Entitlement is refused on the Tenant's next request | CUJ 1, with the ledger write and the subsequent request in one test |
| Static typing | PHPStan `level: max` passes with no `@phpstan-ignore` in `Domain/` or `Application/` | The analyser, plus an arch test that counts ignore lines in those namespaces and requires zero |
| Test honesty | Tests run as the runtime role, not the table owner | A bootstrap assertion that `current_user` is not `role_migrator` |
| Data preservation | Disabling an Application changes no Application row | CUJ 8, row counts and checksums before and after |
| Audit durability | An Operator's action is recorded even when its transaction rolls back | CUJ 7 |
| Cache rebuild | No business decision depends on an `UNLOGGED` entry | CUJ 12, plus an arch test that bans cache reads inside `EntitlementGate` and the Policy evaluator |

Rollout has no feature flags, because nothing is deployed. Rollback of a migration is tested: every migration's `down()` runs in CI after `up()`, as `role_migrator`, and the schema is diffed against its pre-migration state.

## 12. 🧱 Detailed Implementation Plan

The plan is ordered by dependency. Each stage's files depend only on earlier stages. Paths are relative to the repository root. Signatures are given in pseudocode form.

### 12.1. 🧱 Stage 1: Skeleton and toolchain

Creates the Laravel application, the five Composer packages, and the static-analysis and test configuration that every later stage is measured against.

| File | Create or modify | What and why |
| --- | --- | --- |
| `composer.json` | Create | Root manifest. `php ^8.5`, `laravel/framework ^13.44`, `filament/filament ^5.12`, `livewire/livewire ^4.4.9`, `laravel/reverb ^1.14`, `league/flysystem-aws-s3-v3 ^3.35`. Dev: `phpstan/phpstan ^2.3.5`, `larastan/larastan ^3.15`, `pestphp/pest ^5.3` and its Laravel and Livewire plugins. `phpunit/phpunit` is deliberately absent, because Pest 5 conflicts with versions above 13.4.7 and the skeleton pins 12.x. Declares the five path repositories and maps their namespaces. |
| `kernel/composer.json` | Create | No dependencies beyond `php`. Its empty `require` list is the proof that it imports nothing. |
| `platform/composer.json` | Create | `requires` `kernel/kernel`. Declares the `platform/contracts` virtual package that Applications depend on, so an Application cannot reach `platform`'s internals. |
| `applications/Chinook/composer.json` | Create | `requires` `platform/contracts` and `kernel/kernel` only. The absence of any `applications/bfi` entry is what Composer enforces for G7. |
| `applications/Bfi/composer.json` | Create | The same, mirrored. Created in Stage 1 as an empty package so the registry and the isolation matrix have two Applications to test against from the start. |
| `phpstan.neon` | Create | `level: max`. Paths for all five packages. Registers the two custom rules and asserts that every targeted glob matches at least one file. |
| `phpstan-rules/NoNullableInDomainRule.php` | Create | Bans nullable types in `*/src/Domain/**` and `*/src/Application/**`. Reports the approved wrapper (`Option::fromNullable`) in its error message, so a failure tells the developer what to repair. |
| `phpstan-rules/LeaseMintingRule.php` | Create | Rejects `new EntitledLease` anywhere except inside `EntitlementGate`. |
| `tests/Architecture/RulePathsAreNotEmptyTest.php` | Create | Every glob the rules target matches at least one file. A glob that matches nothing fails, so a misplaced `Domain` directory cannot silently escape the rules. |
| `pest.php` | Create | `directories` for `tests/` and each package's `tests/`. Sets the test connection to the runtime role. |
| `tests/Pest.php` | Create | Loads `pest-plugin-laravel` and asserts the connection is not the migrator. Database reset uses the truncation harness from Stage 2, not `RefreshDatabase`, because `RefreshDatabase` wraps each test in a transaction and suppresses `afterCommit` hooks. |
| `.env.example` | Create | `DB_PORT=5437`. Separate `DB_PLATFORM_*`, `DB_TENANT_*`, `DB_IMPERSONATOR_*`, `DB_CACHE_*`, and `DB_MIGRATOR_*` blocks. `FILESYSTEM_DISK=local` for Phase 1a. |
| `.gitignore` | Create | Ignores `build/` except `build/egm_artefacts/`. The design artefacts there, the brief, the draft, and the divergent exploration, are tracked as the record of how the design was reached. Everything else under `build/` is scratch. Also ignores `.video_agent/`, a tool marker holding a machine-specific path. |

**Verification for Stage 1:** `composer install` succeeds. `vendor/bin/phpstan analyse` passes on the empty packages with zero errors, which proves the rules load. `vendor/bin/pest` runs zero tests and exits zero.

### 12.2. 🧱 Stage 2: Database roles and the lease runner

The security foundation. Everything after this depends on a lease being the only way to reach the database.

| File | Create or modify | What and why |
| --- | --- | --- |
| `database/sql/00_roles.sql` | Create | Idempotent role bootstrap, run once by hand as the Herd superuser before any migration. Creates `role_migrator`, `role_platform`, `role_tenant`, `role_impersonator`, and `role_auth_bootstrap`. Sets `NOBYPASSRLS` on all four runtime roles. Not a migration, because a migration runs as `role_migrator` and cannot create the role it will run as. |
| `database/sql/01_schemas.sql` | Create | Creates schemas `platform`, `chinook`, `bfi`. Grants `CREATE` to `role_migrator` in each and `USAGE` to the runtime roles. Kept separate from Application migrations so that an Application's migrations assume their schema exists and never create it. |
| `config/database.php` | Modify | Connections `pgsql_platform`, `pgsql_tenant`, `pgsql_impersonator`, `pgsql_cache`, `pgsql_migrator`, and `pgsql_auth`. Each names its role's credentials. `pgsql_cache` has no transaction wrapper, so locks taken on it commit immediately. |
| `platform/src/Tenancy/Lease/LeaseKind.php` | Create | Closed set: `read`, `write`, `tenantScope`. |
| `platform/src/Tenancy/Lease/ReadLease.php` | Create | `final readonly class ReadLease<TApp>`. Holds `TenantId`, `ApplicationId`, `ActorId`, and the transaction handle. Cannot be constructed outside the runner. |
| `platform/src/Tenancy/Lease/WriteLease.php` | Create | The same shape, carrying `LeaseId`. A separate type from `ReadLease`, so a read path cannot be handed to a command handler, which requires `WriteLease`. |
| `platform/src/Tenancy/Lease/TenantScopeLease.php` | Create | For the Tenant Admin Portal. Carries `TenantId` and `ActorId` with no Application. |
| `platform/src/Tenancy/Lease/LeaseRunner.php` | Create | The single entry point. `run(LeaseKind, TenantId, callable): Result`. Opens the transaction on `pgsql_tenant`, calls `platform.enter_tenant_scope()`, runs the closure, commits, and maps any `Throwable` to `Result\Err`. |
| `platform/src/Tenancy/PlatformScope.php` | Create | For the Platform Portal. Opens no transaction and sets no Tenant setting, because the platform connection's grants are the scope. Gives Platform code a symmetric entry point that an arch test can require. |
| `platform/database/migrations/0_platform_0001_create_enter_scope_functions.php` | Create | `SECURITY DEFINER` functions `platform.enter_tenant_scope(tenant uuid, application text, actor uuid)` and `platform.current_tenant()`. `current_tenant()` is `STABLE`, reads `current_setting('app.tenant_id', true)`, and raises an exception naming the setting when it is empty. It does not return `NULL` or cast an empty string. `search_path` is pinned. `EXECUTE` is granted to `role_tenant` only. |
| `tests/Architecture/NoRawTransactionOrSetTest.php` | Create | Arch test. No class under `platform/src` or `applications/*/src` calls `DB::transaction`, `DB::beginTransaction`, or `DB::statement` with a `SET` statement, except `LeaseRunner`. |
| `tests/Feature/Tenancy/MissingContextFailsLoudTest.php` | Create | CUJ 6. Opens a connection as `role_tenant`, runs no lease, queries a tenant table, and asserts a `PDOException` naming `app.tenant_id`. |

**Verification for Stage 2:** As `role_tenant` without a lease, `SELECT` on a tenant table raises an error. Within a `ReadLease`, the same query succeeds and `current_setting('app.tenant_id')` equals the lease's Tenant. After the lease closes, the setting is empty on the same connection. All three are asserted in `MissingContextFailsLoudTest`.

### 12.3. 🧱 Stage 3: Identity and Dual-Key

| File | Create or modify | What and why |
| --- | --- | --- |
| `kernel/src/Ids/Uuid7.php` | Create | `final readonly class` wrapping a checked v7 UUID string. Its constructor rejects any other version. |
| `kernel/src/Ids/TenantId.php`, `ApplicationId.php`, `ActorId.php`, `LeaseId.php` | Create | Typed identifiers, each wrapping a `Uuid7`. Distinct types, so a `TenantId` cannot be passed where an `ApplicationId` is expected. |
| `platform/src/Infrastructure/Eloquent/DualKey.php` | Create | Trait. Applies `HasUuids`, overrides `uniqueIds()` to `['uuid']`, and sets `getRouteKeyName()` to `uuid`. Every owned model uses it. |
| `platform/src/Infrastructure/Eloquent/QualifiesSchema.php` | Create | Base model that builds `$table` as `{schema}.{table}`. Eloquent does not qualify table names per model by default, and the design never relies on `search_path`. |
| `platform/database/migrations/0_platform_0002_create_identity.php` | Create | `platform.identities`, `platform.platform_operators`, `platform.tenants`, `platform.tenant_memberships`, `platform.tenant_epochs`. All with `id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY` and `uuid UUID NOT NULL DEFAULT uuidv7()`. Each `uuid` carries `CHECK (uuid_extract_version(uuid) = 7)`. `UNIQUE (uuid)` on the platform tables, `UNIQUE (tenant_id, uuid)` on `tenant_memberships`. `tenant_epochs.tenant_epoch` is `BIGINT NOT NULL DEFAULT 1`. |
| `platform/database/migrations/0_platform_0003_create_epoch_triggers.php` | Create | Triggers on `tenant_epochs` and `tenant_memberships` that increment the counter and issue `NOTIFY`. They fire inside the writing transaction, so a rollback does not increment. |
| `platform/database/migrations/0_platform_0004_grant_auth_bootstrap.php` | Create | `SELECT` on the identity columns of the four key tables for `role_auth_bootstrap`, and nothing else. |
| `platform/src/Infrastructure/Eloquent/Identity.php`, `Tenant.php`, `TenantMembership.php`, `PlatformOperator.php` | Create | Eloquent adapters. They expose `id` and `uuid` to Infrastructure code only and are never returned from a Domain or Application service. |
| `tests/Feature/Identity/DualKeyTest.php` | Create | Creating a model through Eloquent yields a `uuid` that `uuid_extract_version` reports as 7. Inserting a row with a v4 `uuid` by raw SQL fails the check constraint. A factory-made model has a `uuid` before it is saved. |
| `tests/Feature/Identity/EpochTriggerTest.php` | Create | An Entitlement change increments `tenant_epoch` by one. A membership role change increments that row's `principal_epoch` and no other. A rolled-back change increments nothing. |

**Verification for Stage 3:** `DualKeyTest` and `EpochTriggerTest` pass as `role_tenant` and `role_platform` respectively.

### 12.4. 🧱 Stage 4: Subscriptions, Entitlements, and the Application catalog

| File | Create or modify | What and why |
| --- | --- | --- |
| `platform/src/Domain/Subscriptions/Plan.php`, `Subscription.php`, `Entitlement.php` | Create | Entities. `Entitlement` holds `TenantId`, `ApplicationId`, and a `DateRange` value object whose upper bound may be open. The open bound is a value, not a `null`. |
| `platform/src/Domain/Subscriptions/SubscriptionState.php` | Create | A closed set: `trial`, `active`, `past_due`, `suspended`, `cancelled`. Allowed transitions are rows in a table, not an enum column, so they are data a test can read. |
| `platform/src/Domain/Subscriptions/EntitlementLedgerEntry.php` | Create | The append-only entry type. Records the change, the Actor, a reason code, and the time. There is no update or delete path. |
| `platform/src/Domain/Subscriptions/ChangeEntitlement.php` | Create | Command. Requires a reason code. Carries the Tenant, the Application, and the new validity range. |
| `platform/src/Application/Subscriptions/ChangeEntitlementHandler.php` | Create | Requires a `PlatformLease`. Writes the ledger entry and the Entitlement range in one transaction on the platform connection. |
| `platform/src/Application/Subscriptions/BillingGateway.php` | Create | The port interface. One method, `synchronise(TenantId): Result`. |
| `platform/src/Infrastructure/Billing/InternalBillingGateway.php` | Create | The single v1 implementation. Reads the ledger and returns it unchanged. It exists so the port has a concrete class and is not a test-only abstraction. |
| `platform/database/migrations/0_platform_0005_create_subscriptions.php` | Create | `platform.plans`, `plan_applications`, `subscriptions`, `subscription_state_transitions`, `entitlements`, `entitlement_ledger`. `entitlements.validity` is `tstzrange NOT NULL`. An exclusion constraint with `btree_gist` on `(tenant_id, application_id, validity)` prevents two open Entitlements for the same pair. The `entitlement_ledger` table has an `INSERT`-only grant and a trigger that rejects `UPDATE` and `DELETE`. |
| `platform/database/migrations/0_platform_0006_create_entitlement_is_open.php` | Create | `STABLE SECURITY DEFINER` function `platform.entitlement_is_open(tenant bigint, application text)`. Reads `platform.entitlements` for a row with matching `tenant_id` and `application_id` where `validity @> now()`. `EXECUTE` granted to `role_tenant` and `role_impersonator`. |
| `platform/database/migrations/0_platform_0007_create_applications.php` | Create | `platform.applications` with `id`, `uuid`, `slug`, `schema_name`, and `storage_prefix`. A unique constraint on `slug`. |
| `platform/src/Application/Applications/ApplicationRegistry.php` | Create | The in-memory list of installed Applications, each with slug, manifest UUID, schema name, and migration path. One line per Application. |
| `platform/src/Application/Applications/VerifyCatalogMatchesRegistry.php` | Create | A deploy-time check. Compares `platform.applications` to the registry and fails on any difference in slug or UUID. |
| `platform/src/Filament/Platform/Resources/PlanResource.php`, `SubscriptionResource.php`, `TenantResource.php` | Create | Platform Portal screens. `SubscriptionResource` includes the action that disables an Application for a Tenant, which calls `ChangeEntitlementHandler`. |
| `tests/Feature/Subscriptions/EntitlementLifecycleTest.php` | Create | CUJ 1. Disabling writes one ledger entry, increments `tenant_epoch`, and leaves Application row counts unchanged. |
| `tests/Feature/Subscriptions/ExclusionConstraintTest.php` | Create | A second open Entitlement for the same Tenant and Application fails at insert. |
| `tests/Feature/Subscriptions/LedgerIsAppendOnlyTest.php` | Create | `UPDATE` and `DELETE` on the ledger raise an error as `role_platform`. |

**Verification for Stage 4:** The three tests pass. `VerifyCatalogMatchesRegistry` exits zero after seeding and exits non-zero after a deliberate registry edit.

### 12.5. 🧱 Stage 5: Application Contract, impersonation, and the policy function

The Platform-side pieces that every Application depends on. No Application tables exist yet.

| File | Create or modify | What and why |
| --- | --- | --- |
| `platform/contracts/src/ApplicationContract.php` | Create | The interface an Application implements. `manifest(): ApplicationManifest` and `contribution(): PortalContribution`. No method receives a panel, a request, a router, or a connection. |
| `platform/contracts/src/ApplicationManifest.php` | Create | `final readonly class` carrying the hard-coded UUIDv7, slug, schema name, storage prefix, permission prefix, and migration path. |
| `platform/contracts/src/PortalContribution.php` | Create | `final readonly class` listing the Application's Resources, Pages, Widgets, and navigation items as class strings. The Platform applies these to the panel itself. |
| `platform/contracts/src/EnableTenant.php`, `PurgeTenant.php` | Create | The two hooks. Interfaces with a default no-op, so an Application implements them only if it has work to do on enable or purge. |
| `platform/src/Filament/ApplicationPortal/ApplyApplicationContributions.php` | Create | The one place contributions reach a panel. Iterates the registry and registers each contribution. |
| `platform/database/migrations/0_platform_0008_create_impersonation.php` | Create | `platform.impersonation_grants` with `operator_id`, `tenant_id`, an array of `application_id`, `reason_code`, and `expires_at NOT NULL`. A revoked grant is a row in `platform.impersonation_revocations`, not a nullable column on the grant. Function `platform.impersonation_allows(grant bigint, tenant bigint, application text)` checks expiry against `now()`. |
| `platform/database/migrations/0_platform_0009_create_application_rows_visible.php` | Create | `STABLE SECURITY DEFINER` function `platform.application_rows_visible(application text)`. It ORs the Tenant clause (`tenant_id = current_tenant()` and `entitlement_is_open(current_tenant(), application)`) with the impersonation clause. `search_path` pinned. `EXECUTE` granted to `role_tenant` and `role_impersonator`. This is the only function an Application policy calls. |
| `platform/database/migrations/0_platform_0010_grant_impersonator.php` | Create | `SELECT` on Application tables and on `impersonation_grants` for `role_impersonator`, and no write grant of any kind. Run after Stage 6 creates the Application tables, which the migration ordering in Stage 8 covers. |
| `platform/src/Application/Impersonation/StartSupportSession.php` | Create | Command carrying the Operator, the Tenant, the Applications in scope, and a reason code. |
| `platform/src/Application/Impersonation/StartSupportSessionHandler.php` | Create | Mints a grant valid for at most thirty minutes. Requires a `PlatformLease`. |
| `platform/src/Filament/Platform/Pages/StartSupportSession.php` | Create | The Platform Portal page an Operator uses to start a session. |
| `tests/Feature/Impersonation/GrantIsTimeBoundedTest.php` | Create | A grant reads rows before `expires_at` and none after. |

**Verification for Stage 5:** `GrantIsTimeBoundedTest` passes once Stage 6 supplies Application tables to read. Before that, the migration runs and the function exists.

### 12.6. 🧱 Stage 6: Chinook schema, RLS, and isolation tests

Chinook's tables, the policy on each, and the tests that prove isolation. The isolation tests are generated from the registry, so the same files cover BFI when it arrives.

| File | Create or modify | What and why |
| --- | --- | --- |
| `applications/Chinook/src/ChinookApplication.php` | Create | Implements `ApplicationContract`. Its manifest UUID is a constant, the same in every environment. Slug `chinook`, schema `chinook`. |
| `applications/Chinook/database/migrations/0_chinook_0001_create_reference_tables.php` | Create | `chinook.genres`, `media_types`. Shared reference: no `tenant_id`, readable by `role_tenant`, writable by `role_platform`. |
| `applications/Chinook/database/migrations/0_chinook_0002_create_catalogue.php` | Create | `chinook.artists`, `albums`, `tracks`, `playlists`, `playlist_tracks`, `track_composers`. Every table carries `tenant_id BIGINT NOT NULL`, `id BIGINT GENERATED ALWAYS AS IDENTITY`, `uuid UUID NOT NULL DEFAULT uuidv7()` with the version check, and `UNIQUE (tenant_id, uuid)`. Foreign keys are composite `(tenant_id, parent_id)`. `bytes` and `unit_price` are `BIGINT` minor units with a currency code, not `NUMERIC`. |
| `applications/Chinook/database/migrations/0_chinook_0003_create_customers_and_invoices.php` | Create | `chinook.customers`, `customer_companies`, `customer_faxes`, `customer_regions`, `employees`, `employee_reporting_lines`, `invoices`, `invoice_billing_regions`, `invoice_lines`. The same Dual-Key and composite foreign key pattern. The fact tables hold what the source stored as `NULL`. |
| `applications/Chinook/database/migrations/0_chinook_0004_enable_rls.php` | Create | For every table in the two previous migrations: `ENABLE ROW LEVEL SECURITY`, `FORCE ROW LEVEL SECURITY`, and one policy `tenant_isolation` whose `USING` and `WITH CHECK` both call `platform.application_rows_visible('chinook')`. Grants `SELECT, INSERT, UPDATE, DELETE` to `role_tenant`. |
| `applications/Chinook/database/migrations/0_chinook_0005_seed_for_matrix.php` | Create | Creates two seed Tenants and assigns each a copy of the catalogue. The isolation matrix then has real rows in two Tenants from the first run. The full Chinook import is Stage 12. |
| `tests/Architecture/ApplicationPackageIsolationTest.php` | Create | Reads `vendor/composer/installed.json`. Asserts no `applications/*` package requires another `applications/*` package. |
| `tests/Architecture/ForeignKeysPointInwardTest.php` | Create | Queries `pg_constraint`. Asserts every foreign key from an Application schema resolves to the same schema or to `platform`, and none from `platform` resolves to an Application schema. |
| `tests/Architecture/EveryTenantTableHasForcedRlsTest.php` | Create | Queries `pg_class`. For every table in every Application schema, `relrowsecurity` and `relforcerowsecurity` are both true. A newly added table without a policy fails this test. |
| `tests/Feature/Isolation/TenantIsolationMatrixTest.php` | Create | Generated from the registry. For every pair of Tenants and every Application, a Tenant that holds only Application A reads zero rows of Application B. Covers CUJ 3 and CUJ 11. |
| `tests/Feature/Isolation/MissingContextFailsLoudTest.php` | Modify | The Stage 2 test now runs against real Chinook tables instead of a placeholder. |
| `tests/Feature/Isolation/RevocationBlocksAtDatabaseTest.php` | Create | Revokes an Entitlement, then runs a `SELECT` in a fresh lease. Asserts zero rows and that `entitlement_is_open` returned false, so the result is explained rather than mysterious. |
| `tests/Feature/Isolation/EntitlementCheckEvaluatesOnceTest.php` | Create | Resolves the measurement half of Wayfinder ticket S-339. Captures `EXPLAIN (ANALYZE, BUFFERS)` for a join across two large Chinook tables and asserts the entitlement function appears as an InitPlan, not once per row. |
| `tests/Feature/Isolation/ImpersonationTest.php` | Create | A grant scoped to one Tenant and one Application reads that Application's rows, cannot read another Application's, cannot write, and stops working after `expires_at`. Runs once Stage 6 tables exist. |

**Verification for Stage 6:** The isolation matrix passes for two Tenants and two Applications. `ForeignKeysPointInwardTest`, `ApplicationPackageIsolationTest`, and `EveryTenantTableHasForcedRlsTest` pass. `EntitlementCheckEvaluatesOnceTest` passes, or it names the per-row evaluation and the projection swap in Decision 2 is triggered.

### 12.7. 🧱 Stage 7: RBAC and the `EntitledLease`

| File | Create or modify | What and why |
| --- | --- | --- |
| `platform/database/migrations/0_platform_0011_create_rbac.php` | Create | `platform.roles`, `permissions`, `platform_role_assignments`, `tenant_role_assignments`, `tenant_application_role_assignments`. Every column `NOT NULL`. `tenant_application_role_assignments.application_id` is `NOT NULL`, which is the difference from a nullable scope column. |
| `platform/src/Domain/Access/Role.php`, `Permission.php`, `AccessScope.php` | Create | `AccessScope` is a closed set: `platform`, `tenant`, `tenant-application`. `Permission` carries an Application prefix, so `chinook.album.edit` and `bfi.film.edit` are distinct permissions. |
| `platform/src/Domain/Access/GrantValidator.php` | Create | The "thymic" check. Given the grantor's assignments and a proposed assignment, returns `Result`. It rejects any assignment whose scope exceeds the grantor's. It also rejects one that attaches a `platform` permission to a tenant-scoped role. Makes CUJ 10 true. |
| `platform/src/Application/Access/AssignRoleHandler.php` | Create | Requires a `TenantScopeLease` or a `PlatformLease` according to the scope being granted. Calls `GrantValidator` before writing. |
| `platform/src/Application/Access/PermissionResolver.php` | Create | The one evaluator. Given a membership and an Application, returns the set of effective permissions. Read straight from the assignment tables on every call, with no cache. |
| `platform/src/Policies/TenantModelPolicy.php` | Create | Base Laravel Policy. Delegates to `PermissionResolver`. Every Application Policy extends it. |
| `platform/src/Tenancy/Entitlement/EntitledLease.php` | Create | `final readonly class EntitledLease<TApp>`. Private constructor. Carries the `WriteLease` or `ReadLease`, the Tenant, the Application, the Actor, and the resolved permissions. |
| `platform/src/Tenancy/Entitlement/EntitlementGate.php` | Create | The only code that mints an `EntitledLease`. `withinLease(TenantId, ActorId, TApp, callable): Result`. Opens the lease, calls `entitlement_is_open`, and returns `Err(EntitlementDenied)` without running the closure if it is not open. |
| `platform/src/Tenancy/Entitlement/EntitlementDenied.php` | Create | The typed error. Carries the Tenant, Application, and a correlation identifier, so a refusal can be traced. |
| `platform/src/Filament/Shared/EntitlementMiddleware.php` | Create | Persistent Livewire middleware. Runs the Entitlement check before a component hydrates. A denial renders the explicit not-entitled page from CUJ 2, never an empty table or a 404. |
| `platform/src/Filament/Shared/RecordsRefusal.php` | Create | Writes a refusal record with the request's structured context. Called from the middleware, the Policy, and the epoch guard, so all three leave the same shape of evidence. |
| `platform/src/Filament/TenantAdmin/Resources/MemberResource.php`, `RoleResource.php` | Create | Tenant Admin Portal screens for memberships and roles. The role-assignment form calls `AssignRoleHandler`. |
| `tests/Feature/Access/GrantValidatorTest.php` | Create | CUJ 10. A Tenant Administrator cannot create a `platform`-scoped assignment or attach a `platform` permission to a tenant role. |
| `tests/Feature/Access/PerApplicationRolesTest.php` | Create | CUJ 9. A Member who is `CatalogEditor` in Chinook and `Viewer` in BFI can edit a Chinook album and cannot edit a BFI film. |
| `tests/Feature/Access/GateDeniesWithoutEntitlementTest.php` | Create | `withinLease` returns `Err(EntitlementDenied)` for an unentitled Tenant and never runs the closure. |
| `tests/Architecture/LeaseMintingTest.php` | Create | Mirrors the PHPStan rule at runtime. Only `EntitlementGate` may hold a constructing call to `EntitledLease`. |

**Verification for Stage 7:** The four tests pass. `vendor/bin/phpstan analyse` reports no `LeaseMintingRule` or `NoNullableInDomainRule` violations.

### 12.8. 🧱 Stage 8: The functional kernel

The eight monads, with no Laravel dependency. Stage 8 is where Wayfinder ticket S-338 is resolved: the type-inference test is the gate.

| File | Create or modify | What and why |
| --- | --- | --- |
| `kernel/src/Fp/Option.php` | Create | `Option<T>`. `some(T)`, `none()`, `fromNullable(T|null)`. `map`, `flatMap`, `getOrElse`, `match`. `fromNullable` is the single approved crossing from a nullable framework value. The custom PHPStan rule names it in every error. |
| `kernel/src/Fp/Result.php` | Create | `Result<T, E>`. `ok(T)`, `err(E)`, `map`, `mapErr`, `flatMap`, `getOrElse`, `match`. |
| `kernel/src/Fp/Validation.php` | Create | `Validation<E, T>`. `success(T)`, `failure(NonEmptyList<E>)`. `map`, `flatMap`, `zip`. `zip` accumulates errors instead of stopping at the first, which is what form decoding needs. |
| `kernel/src/Fp/NonEmptyList.php` | Create | `NonEmptyList<T>`. Constructible only through `of(T, T ...)`, so the type carries its own guarantee. |
| `kernel/src/Fp/Reader.php` | Create | `Reader<R, T>`. `run(R): T`. `map`, `flatMap`. Used for reading the lease's Tenant and Actor without passing them through every signature. |
| `kernel/src/Fp/IO.php` | Create | `IO<T>`. A deferred effect, `run(): T`. `map`, `flatMap`. Constructible only through `IO::defer(callable)`. |
| `kernel/src/Fp/State.php` | Create | `State<S, T>`. `run(S): Pair<S, T>`. `map`, `flatMap`. |
| `kernel/src/Fp/Writer.php` | Create | `Writer<W, T>`. `run(): Pair<W, T>`. `map`, `flatMap`, `tell(W)`. `W` is constrained to have a monoid: a combine operation and an identity. |
| `kernel/src/Fp/Monoid.php` | Create | The combine-and-identity contract `Writer` needs. Implemented for `NonEmptyList`, string lists, and a log-entry list. |
| `kernel/tests/Fp/MonadLawsTest.php` | Create | For each of the eight: left identity, right identity, and associativity. These are the tests that make the word "monad" a checked claim rather than a label. |
| `kernel/tests/Fp/TypeInferenceTest.php` | Create | Resolves S-338. A piped chain of at least four stages per monad, with PHPStan `level: max` assertions on the inferred type of the final value. Asserts the precise type and zero `@phpstan-ignore`. |
| `kernel/tests/Fp/PipeChainTest.php` | Create | One end-to-end chain mixing `Validation`, `Result`, and `Option` through the pipe operator, typed through a Laravel-free decoder. |

**Verification for Stage 8:** `MonadLawsTest` passes for all eight. `TypeInferenceTest` passes under `vendor/bin/phpstan analyse`. A monad that fails inference is reshaped until it passes, per the Q4 decision, and the reshape is recorded in the ticket.

### 12.9. 🧱 Stage 9: Null-boundary decoders

| File | Create or modify | What and why |
| --- | --- | --- |
| `platform/src/Infrastructure/Decoding/RowDecoder.php` | Create | Base class. Turns an Eloquent row's attributes into a `Validation` of a Domain entity. A missing or mistyped key is an accumulated error, not a `null`. |
| `platform/src/Infrastructure/Decoding/FormDecoder.php` | Create | Base class. Turns a Filament form's state array into a `Validation` of a command. Empty inputs become field absences or typed errors. |
| `platform/src/Infrastructure/Decoding/ValidationError.php` | Create | The error type. Carries a field name and a reason. Filament maps it to a form error by field name. |
| `applications/Chinook/src/Infrastructure/Decoding/AlbumRowDecoder.php`, `TrackRowDecoder.php`, `InvoiceRowDecoder.php` | Create | One per aggregate root. Child entities are decoded by their own decoder and composed through `Validation::zip`. |
| `applications/Chinook/src/Infrastructure/Decoding/AlbumFormDecoder.php`, `TrackFormDecoder.php` | Create | One per Filament form. |
| `tests/Feature/Decoding/RowDecoderTest.php` | Create | A row with a missing key yields `failure(NonEmptyList<ValidationError>)` naming the key. It never yields a `null` field. |
| `tests/Feature/Decoding/FormDecoderTest.php` | Create | An empty form input yields a typed error or an absent field, never `null` in the resulting command. |

**Verification for Stage 9:** Both tests pass. `vendor/bin/phpstan analyse` reports no nullable type in any `Domain/` or `Application/` namespace.

### 12.10. 🧱 Stage 10: The three panels and the Livewire epoch binding

| File | Create or modify | What and why |
| --- | --- | --- |
| `platform/src/Filament/Platform/PlatformPanelProvider.php` | Create | Panel at `/platform`. Its own guard and session cookie. Uses the `pgsql_platform` connection. |
| `platform/src/Filament/TenantAdmin/TenantAdminPanelProvider.php` | Create | Panel at `/tenant/{tenant}` with Filament's tenant model. Uses the `pgsql_tenant` connection. |
| `platform/src/Filament/ApplicationPortal/ApplicationPanelProvider.php` | Create | Panel at `/app/{tenant}`. Contributions are applied here by `ApplyApplicationContributions`. Uses the `pgsql_tenant` connection. |
| `platform/src/Filament/Shared/LoginHub.php` | Create | The `/` page. One login form. On success, lists the Tenant portals the identity belongs to and, for an Operator, the Platform Portal. |
| `platform/src/Filament/Shared/PanelSwitcher.php` | Create | A page-level component rendering one link per portal the actor may enter. No re-authentication, because the tenant panels share a guard. |
| `platform/src/Filament/Shared/ResolveTenant.php` | Create | The `TenantResolver` implementation. `fromRequest(Request): Result<TenantId>`. Looks up by `uuid`. Applications never read `{tenant}` themselves. |
| `platform/src/Tenancy/Epoch/EpochToken.php` | Create | The signed token. `sign(tenant, panel, actor, tenant_epoch, principal_epoch)` and `verify(string): Result<EpochClaims>`. HMAC with the application key. |
| `platform/src/Tenancy/Epoch/BindEpochToSnapshot.php` | Create | Livewire hooks. Adds the token on dehydrate and verifies it on hydrate, before any model is restored. |
| `platform/src/Tenancy/Epoch/EpochGuard.php` | Create | Compares the token's epochs to the live values. Returns `Proceed`, `Drift`, or `Replay`. |
| `platform/src/Tenancy/Epoch/Reconnect.php` | Create | The Filament action behind the modal's Reconnect button. Gets live epochs and re-signs the snapshot. Does not touch form state. |
| `platform/src/Filament/Shared/RevocationModal.php` | Create | The block-and-preserve modal. Rendered by the component on `Drift`. Offers Reconnect and Leave. |
| `platform/src/Filament/Shared/PollEpoch.php` | Create | A `wire:poll` on the panel layouts, every sixty seconds, that runs `EpochGuard` so an idle tab notices a change without user interaction. |
| `platform/src/Filament/Shared/EpochStatusController.php` | Create | The lightweight endpoint the poll calls. Returns the live epochs. No database write. |
| `platform/src/Filament/Shared/NotEntitledPage.php` | Create | The explicit page from CUJ 2. Names the Application. Not a 404. |
| `platform/src/Filament/Shared/DisabledApplicationPage.php` | Create | Where read-only components are sent on a mismatch. States that data is preserved. |
| `platform/resources/views/filament/shared/revocation-modal.blade.php` | Create | The modal's Blade view. |
| `platform/src/Http/Middleware/AttachRequestContext.php` | Create | Adds the structured context to the log channel for every request. |
| `tests/Feature/Epoch/ReplayedSnapshotIsRejectedTest.php` | Create | CUJ 4. A snapshot signed at an old epoch is rejected with `409` before any Chinook query. Asserted by asserting no `chinook` table appears in the query log. |
| `tests/Feature/Epoch/ReconnectResignsTest.php` | Create | After a Reconnect, the same component's next request succeeds and its form state is unchanged. |
| `tests/Feature/Epoch/CrossTenantReplayIsRejectedTest.php` | Create | A snapshot signed for Tenant A sent in a session for Tenant B is rejected. |
| `tests/Feature/Portal/LoginHubTest.php` | Create | A Member of two Tenants sees both. An Operator sees the Platform Portal. A Member does not. |

**Verification for Stage 10:** The four tests pass. `ReplayedSnapshotIsRejectedTest` is the one that makes path-based tenancy safe under Livewire.

### 12.11. 🧱 Stage 11: Chinook Domain, Filament surface, and the queue envelope

| File | Create or modify | What and why |
| --- | --- | --- |
| `applications/Chinook/src/Domain/Album.php`, `Track.php`, `Artist.php`, `Playlist.php`, `Customer.php`, `Invoice.php`, `InvoiceLine.php` | Create | Entities. Every constructor parameter non-nullable. Each carries its `Uuid7`, so it is fully identified before persistence. `Invoice` holds a `NonEmptyList<InvoiceLine>`, so an invoice with no lines is unrepresentable. |
| `applications/Chinook/src/Domain/Money.php` | Create | Value object. Minor units as `BIGINT` plus a currency code. Replaces `NUMERIC(10,2)`. |
| `applications/Chinook/src/Domain/CataloguePolicy.php`, `InvoicingPolicy.php` | Create | Laravel Policies extending `TenantModelPolicy`. Check `PermissionResolver`. |
| `applications/Chinook/src/Application/Catalogue/CreateAlbumHandler.php`, `UpdateAlbumHandler.php`, `CreateTrackHandler.php` | Create | Command handlers. Each takes an `EntitledLease<ChinookApplication>` as its first parameter and a `WriteLease`. |
| `applications/Chinook/src/Application/Catalogue/ListAlbumsHandler.php`, `ListTracksHandler.php` | Create | Read handlers. Take `EntitledLease<ChinookApplication>` over a `ReadLease`. |
| `applications/Chinook/src/Application/Invoicing/CreateInvoiceHandler.php` | Create | Writes the invoice and its lines in one `WriteLease`. |
| `applications/Chinook/src/Application/Preview/IssuePreviewUrlHandler.php` | Create | Mints a short-lived audio preview URL. Requires an `EntitledLease`. In Phase 1a the `AssetStore` is local disk, so it returns a signed local route. |
| `applications/Chinook/src/Infrastructure/Eloquent/AlbumModel.php`, `TrackModel.php`, and the rest | Create | Eloquent adapters. Use `DualKey` and `QualifiesSchema`. Map to Domain entities through the Stage 9 decoders. |
| `applications/Chinook/src/Filament/Resources/AlbumResource.php`, `TrackResource.php`, `ArtistResource.php`, `PlaylistResource.php`, `CustomerResource.php`, `InvoiceResource.php` | Create | One Filament Resource per aggregate root. Table queries run inside a `ReadLease`. Actions run inside `WriteLease` through the handlers. `canAccess` and each action's authorization call the Stage 7 Policies. |
| `applications/Chinook/src/Filament/Resources/AlbumResource/Pages/ListAlbums.php`, `CreateAlbum.php`, `EditAlbum.php` | Create | Page classes. The same pattern for every Resource. Class names carry the aggregate name, so two Applications cannot collide on a Livewire component name. |
| `applications/Chinook/src/Filament/Widgets/CatalogueOverviewWidget.php` | Create | A dashboard widget. Gated by the same Entitlement middleware as Resources. |
| `applications/Chinook/src/ChinookPermissionCatalog.php` | Create | The Application's permission list, prefixed `chinook.`. Seeded into `platform.permissions` by the Application's own migration. |
| `applications/Chinook/database/migrations/0_chinook_0006_seed_permissions.php` | Create | Inserts the permission catalog. The only `platform.*` write an Application makes, and it is insert-only on its own prefixed rows. |
| `platform/src/Tenancy/Jobs/CarriesTenantContext.php` | Create | Job interface. Every tenant-scoped job carries `tenant_uuid`, `application_slug`, `actor_uuid`, and the epochs at enqueue time. |
| `platform/src/Tenancy/Jobs/RestoreTenantContext.php` | Create | Job middleware. Opens a lease, checks the Entitlement, and either runs the job or ends it with a terminal `EntitlementRevoked` outcome. Never retries on that outcome. |
| `platform/src/Tenancy/Jobs/JobOutcome.php` | Create | The terminal outcome type. Recorded to a job-outcome log with the Tenant and reason. |
| `applications/Chinook/src/Application/Catalogue/ExportCatalogueJob.php` | Create | Implements `CarriesTenantContext`. The large export used by CUJ 5. |
| `platform/src/Filament/Shared/RunQueryInsideLease.php` | Create | The helper Filament table queries call, so a Resource's `getTableQuery` is one line inside a `ReadLease`. |
| `tests/Feature/Chinook/CreateAlbumTest.php` | Create | An entitled Member with `chinook.album.create` creates an album. A Member without the permission is refused. An unentitled Tenant never reaches the handler. |
| `tests/Feature/Chinook/InvoiceRequiresLinesTest.php` | Create | An invoice with an empty line list fails validation. The type `NonEmptyList<InvoiceLine>` cannot be built empty. |
| `tests/Feature/Jobs/JobOutlivingEntitlementTest.php` | Create | CUJ 5. A queued job whose Entitlement was revoked ends with `EntitlementRevoked`, is not retried, does not appear in `failed_jobs`, and queried no Chinook table. |

**Verification for Stage 11:** The three tests pass. Every Chinook handler's first parameter is an `EntitledLease<ChinookApplication>`, which the PHPStan `LeaseMintingRule` and the arch test together make checkable.

### 12.12. 🧱 Stage 12: Cache, storage, Reverb, and the Chinook import

Phase 1a closes at the end of this stage, except for the RustFS and Reverb rows, which are Phase 1b.

| File | Create or modify | What and why |
| --- | --- | --- |
| `config/cache.php` | Modify | Default store `database` on the `pgsql_cache` connection. No Redis or Memcached store is configured anywhere. |
| `platform/database/migrations/0_platform_0012_split_cache_tables.php` | Create | Alters `cache` to `UNLOGGED` with `fillfactor = 70` and tuned autovacuum. Leaves `cache_locks`, `sessions`, `jobs`, and `failed_jobs` logged. |
| `platform/src/Cache/ScopedCacheKey.php` | Create | `final readonly class`. Built only from `TenantId`, both epochs, and a purpose string. A raw string cache key cannot be constructed in Domain or Application code. |
| `platform/src/Cache/SweepStaleEpochs.php` | Create | A scheduled command removing entries whose key carries an epoch older than the live one. |
| `platform/contracts/src/AssetStore.php` | Create | The port. `store(TenantId, ApplicationId, bytes): Result<AssetRef>` and `previewUrl(AssetRef, ttl): Result<string>`. |
| `platform/src/Infrastructure/Assets/LocalAssetStore.php` | Create | Phase 1a implementation. Writes under `storage/app/media/tenants/{tenant_uuid}/{application_slug}/`, the same key shape RustFS will use. |
| `platform/src/Infrastructure/Assets/RustFsAssetStore.php` | Create | Phase 1b implementation. Same methods. Endpoint, signing host, and public host are all `https://rustfs.herd.test`, with path-style addressing. Created in Phase 1b. |
| `config/filesystems.php` | Modify | A `media` disk on `local` for Phase 1a. Phase 1b changes the driver to `s3` and nothing else. |
| `platform/src/Broadcasting/EntitlementChanged.php` | Create | The event. Implements `ShouldBroadcastAfterCommit`, so it is never dispatched before the ledger write commits. Carries the Tenant and the new epochs. |
| `platform/src/Broadcasting/Channels/TenantEpochChannel.php` | Create | Channel name includes the Tenant and the epochs. Authorization requires a live membership, checked on subscribe. |
| `platform/src/Console/ListenForEpochChange.php` | Create | A `LISTEN tenant_epoch` worker. On a `NOTIFY` it dispatches `EntitlementChanged`, which reaches open tabs through Reverb. Created in Phase 1b. |
| `applications/Chinook/database/seeders/ChinookSeeder.php` | Create | Imports Chinook v1.4.5. Assigns every row to a seed Tenant, generates Dual-Key columns, and splits the source's `NULL` columns into the Stage 6 fact tables. Idempotent on re-run. |
| `applications/Chinook/database/seeders/ChinookSourceParser.php` | Create | Parses the upstream `Chinook_PostgreSql.sql`. Kept separate from the seeder so the parser is unit-testable without a database. |
| `tests/Feature/Cache/LocksSurviveCacheLossTest.php` | Create | CUJ 12. Truncates `cache` and asserts a held lock in `cache_locks` is still held. |
| `tests/Feature/Cache/NoCachedDecisionsTest.php` | Create | Arch test. No cache read occurs inside `EntitlementGate`, `PermissionResolver`, or any Policy. |
| `tests/Feature/Assets/AssetKeyShapeTest.php` | Create | An asset stored for Tenant A has a key under A's prefix, and `previewUrl` requires an active Entitlement. |
| `tests/Feature/Broadcasting/DispatchesAfterCommitTest.php` | Create | `EntitlementChanged` is not dispatched when the enclosing transaction rolls back. Uses the truncation harness, because `RefreshDatabase` would suppress the hook. |
| `tests/Feature/Chinook/SeedCountsTest.php` | Create | After the import: 347 albums, 3,503 tracks, 412 invoices, 2,240 invoice lines, 2,526 rows in `track_composers`, 7 in `employee_reporting_lines`. The counts come from S-337. |

**Verification for Stage 12:** The five tests pass. Phase 1a is complete when they do, with RustFS and Reverb still unwired. Phase 1b is the two AssetStore and broadcasting rows.

### 12.13. 🧱 Stage 13: Observability and the diagnostic command

| File | Create or modify | What and why |
| --- | --- | --- |
| `platform/src/Observability/RequestContext.php` | Create | `final readonly class` carrying `correlation_id`, `panel`, `actor_uuid`, `access_scope`, `tenant_uuid`, `application_slug`, `database_role`, and `lease_open`. |
| `platform/src/Observability/RefusalRecord.php` | Create | The refusal type written by `RecordsRefusal`. Carries the context and the layer that refused: `policy`, `epoch_guard`, or `entitlement_gate`. |
| `platform/src/Observability/ExplainAccess.php` | Create | The logic behind `app:diagnose-access`. Given a Member, a Tenant, and an Application, returns each layer's verdict in order: membership, Entitlement, roles, permissions, and the RLS policy that would apply. |
| `platform/src/Console/DiagnoseAccessCommand.php` | Create | `app:diagnose-access`. Prints `ExplainAccess` as a table. Runs on the platform connection so it can read across Tenants, and records its own access as a refusal-free audit entry. |
| `platform/src/Console/VerifyRlsCoverage.php` | Create | `app:verify-rls`. A deploy-time command that runs the same checks as `EveryTenantTableHasForcedRlsTest` and exits non-zero on any gap. |
| `platform/src/Console/VerifyCatalogMatchesRegistryCommand.php` | Create | `app:verify-catalog`. Wraps the Stage 4 check as a command. |
| `platform/src/Health/ReadinessCheck.php` | Create | Checks five things. PostgreSQL is version 18 or later. The runtime connection's role is not the migrator. Every tenant table has forced RLS. Reverb is reachable. The media disk is writable. |
| `tests/Feature/Observability/DiagnoseAccessTest.php` | Create | For a Member with a revoked Entitlement, the output names the Entitlement layer and no other. |
| `tests/Feature/Observability/RefusalIsRecordedTest.php` | Create | A Policy denial, an epoch rejection, and a gate denial each write one `RefusalRecord` with the right layer. |

**Verification for Stage 13:** Both tests pass. `app:verify-rls` and `app:verify-catalog` exit zero on a sound system and non-zero after a deliberate fault.

### 12.14. 🧱 Stage 14: BFI

Phase 2. Nothing in this stage edits a file outside `applications/Bfi/` or the registry. That is the claim CUJ 11 tests.

| File | Create or modify | What and why |
| --- | --- | --- |
| `applications/Bfi/src/BfiApplication.php` | Create | Implements `ApplicationContract`. Slug `bfi`, schema `bfi`. |
| `applications/Bfi/database/migrations/0_bfi_0001_create_films.php` | Create | `bfi.films`, `distributors`, `film_titles`, `film_release_dates` (with a precision column: `day`, `month`, `year`), `film_runtimes`, `film_certifications`. Dual-Key on every table. |
| `applications/Bfi/database/migrations/0_bfi_0002_create_releases.php` | Create | `bfi.releases`, `weekend_charts`, `annual_admissions`. |
| `applications/Bfi/database/migrations/0_bfi_0003_create_credits.php` | Create | `bfi.people`, `film_credits` with a role column. Sourced from Wikidata. |
| `applications/Bfi/database/migrations/0_bfi_0004_enable_rls.php` | Create | The same policy pattern as Chinook, calling `platform.application_rows_visible('bfi')`. |
| `applications/Bfi/database/migrations/0_bfi_0005_seed_permissions.php` | Create | The `bfi.` permission catalog. |
| `applications/Bfi/database/seeders/BfiBoxOfficeSeeder.php` | Create | Parses the weekly Weekend Box Office `.ods` files. Skips the title row and any non-data row, including the "Hello to Jason Isaacs" row. |
| `applications/Bfi/database/seeders/BfiYearbookSeeder.php` | Create | Parses the Statistical Yearbook top-films and admissions tables. |
| `applications/Bfi/database/seeders/BfiCreditsSeeder.php` | Create | Loads credits from a Wikidata extract that was downloaded ahead of time. Attributes the source. |
| `applications/Bfi/database/seeders/OdsParser.php` | Create | A small `.ods` reader. Unzips the file and reads `content.xml`. Kept separate from the seeders so it is unit-testable. |
| `applications/Bfi/src/Domain/Film.php`, `Release.php`, `Person.php`, `Credit.php`, `Distributor.php` | Create | Entities. Non-nullable throughout. A partial release date is a value with a precision, not a nullable date. |
| `applications/Bfi/src/Filament/Resources/FilmResource.php`, `ReleaseResource.php`, `PersonResource.php` | Create | The Application Portal surface for BFI. |
| `applications/Bfi/src/Filament/Widgets/WeekendChartWidget.php`, `AdmissionsTrendWidget.php` | Create | The analytics dashboards. |
| `platform/src/Application/Applications/ApplicationRegistry.php` | Modify | Add BFI's one line. This is the only Platform edit, and it is the one CUJ 11 allows. |
| `tests/Feature/Bfi/OdsParserSkipsNonDataRowsTest.php` | Create | A fixture containing the Easter egg row yields only data rows. |
| `tests/Feature/Isolation/TenantIsolationMatrixTest.php` | Unchanged | Listed to make explicit that no edit is needed. The test reads the registry, so BFI is covered the moment its registry line lands. |

**Verification for Stage 14:** The isolation matrix passes with two Applications. A diff of `platform/` against its Phase 1 commit shows exactly one changed line, in the registry.

### 12.15. 🧱 Verification Plan

| Check | Command | Passes when |
| --- | --- | --- |
| Static analysis | `vendor/bin/phpstan analyse --memory-limit=2G` | Zero errors at `level: max`. Zero `@phpstan-ignore` under any `Domain/` or `Application/` namespace. |
| Tests | `vendor/bin/pest` | Every test passes, run as the runtime roles. |
| Arch tests | `vendor/bin/pest --testsuite=architecture` | Package isolation, foreign-key direction, forced RLS coverage, no raw transactions, and lease minting all pass. |
| RLS coverage | `php artisan app:verify-rls` | Exit zero. |
| Catalog | `php artisan app:verify-catalog` | Exit zero. |
| Migrations, up and down | `php artisan migrate && php artisan migrate:rollback && php artisan migrate` | All three succeed as `role_migrator`, and the schema dump after the third matches the dump after the first. |
| Readiness | `php artisan app:health` | Every readiness check passes. |
| CUJ 1 to 12 | The named tests in Stages 2 to 13 | Each journey's "Then" clauses are asserted by at least one test. |
| G7, zero Platform diff | `git diff --stat <phase-1-commit> -- platform/` after Stage 14 | One changed line, in `ApplicationRegistry.php`. |

--------------------------------------------------------------------------------

### 12.16. 📚 Additional Resources

* `CONTEXT.md` at the repository root. The domain glossary.
* `build/egm_artefacts/concepts_brief.md`. The brainstorm brief this design was drafted from.
* `build/egm_artefacts/adhd_exploration.md`. The divergent exploration.
* [Wayfinder map S-334](https://linear.app/s-a-c/issue/S-334) and its child tickets on Linear, project `P-S-9`.
* Chinook source data: [lerocha/chinook-database](https://github.com/lerocha/chinook-database), v1.4.5, MIT.
* BFI source data: [BFI Industry Data and Insights](https://www.bfi.org.uk/industry-data-insights). Not openly licensed. Used for a non-commercial local demo only, attributed, and never redistributed.

### 12.17. 🔮 Future Improvements

* **A third real Application.** CUJ 11 claims a zero-diff Platform. A throwaway "Library" package built after BFI would prove the claim on something that was not designed alongside the Platform.
* **Tenant-approved exports for Operators.** Alternative G, kept as the next step if the impersonation role proves too broad.
* **A parked-drafts table.** Alternative L, kept as the next step if lost drafts are shown to matter.
* **Subdomain Tenancy.** The `TenantResolver` has one method and one implementation. A second implementation is the whole change.

--------------------------------------------------------------------------------

*Drafted with EGM*
