---
type: spec
title: SaaSamples: Multi-Tenant Subscribable Application Platform
description: Design for a multi-tenant SaaS platform on Laravel Rust, where Applications are enabled or disabled per Tenant by Subscription. Covers four-layer access enforcement, Dual-Key identity, RLS roles, two binaries with Inertia portals, and a 14-stage plan.
tags: [architecture, saasamples, laravel-rust, rust, postgresql, inertia]
timestamp: 2026-12-02
provenance: mixed
status: draft
related: [docs/0302, docs/030302, docs/030304, docs/030307, docs/030308, docs/030311, docs/030313]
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
- [8. 🔁 Re-Platform Decisions](#8--re-platform-decisions)
  - [8.1. 🔁 The ten decisions](#81--the-ten-decisions)
  - [8.2. 🔁 Facts verified in `laravel-rust 0.1.4` and `myrustapp`](#82--facts-verified-in-laravel-rust-014-and-myrustapp)
  - [8.3. 🔁 What the framework does not provide](#83--what-the-framework-does-not-provide)
  - [8.4. 🔁 Rulings after the draft](#84--rulings-after-the-draft)
- [9. 🧪 Critical User Journeys (CUJs)](#9--critical-user-journeys-cujs)
  - [9.1. 🧪 CUJ 1: A Platform Operator disables an Application for a Tenant](#91--cuj-1-a-platform-operator-disables-an-application-for-a-tenant)
  - [9.2. 🧪 CUJ 2: A Member opens an Application they are not entitled to](#92--cuj-2-a-member-opens-an-application-they-are-not-entitled-to)
  - [9.3. 🧪 CUJ 3: Two Tenants share an Application without seeing each other's data](#93--cuj-3-two-tenants-share-an-application-without-seeing-each-others-data)
  - [9.4. 🧪 CUJ 4: A stale signed epoch token is replayed after a revocation](#94--cuj-4-a-stale-signed-epoch-token-is-replayed-after-a-revocation)
  - [9.5. 🧪 CUJ 5: A queued job outlives its Entitlement](#95--cuj-5-a-queued-job-outlives-its-entitlement)
  - [9.6. 🧪 CUJ 6: A query runs with no Tenant context](#96--cuj-6-a-query-runs-with-no-tenant-context)
  - [9.7. 🧪 CUJ 7: A Platform Operator's action is rolled back](#97--cuj-7-a-platform-operators-action-is-rolled-back)
  - [9.8. 🧪 CUJ 8: An Application is disabled and then re-enabled](#98--cuj-8-an-application-is-disabled-and-then-re-enabled)
  - [9.9. 🧪 CUJ 9: A Member holds different roles in two Applications](#99--cuj-9-a-member-holds-different-roles-in-two-applications)
  - [9.10. 🧪 CUJ 10: A Tenant Administrator cannot reach the Platform](#910--cuj-10-a-tenant-administrator-cannot-reach-the-platform)
  - [9.11. 🧪 CUJ 11: Adding the third Application](#911--cuj-11-adding-the-third-application)
  - [9.12. 🧪 CUJ 12: The database restarts uncleanly](#912--cuj-12-the-database-restarts-uncleanly)
- [10. 🏛 Technical Plan (Architecture)](#10--technical-plan-architecture)
  - [10.1. 🏛 Shape of the system](#101--shape-of-the-system)
  - [10.2. 🏛 Crates and binaries](#102--crates-and-binaries)
  - [10.3. 🏛 Identity: Dual-Key](#103--identity-dual-key)
  - [10.4. 🏛 Tenancy](#104--tenancy)
  - [10.5. 🏛 Leases: the unit of work](#105--leases-the-unit-of-work)
  - [10.6. 🏛 Database roles and connections](#106--database-roles-and-connections)
  - [10.7. 🏛 Row-Level Security](#107--row-level-security)
  - [10.8. 🏛 Schema guard at migration time](#108--schema-guard-at-migration-time)
  - [10.9. 🏛 Monotonic epochs](#109--monotonic-epochs)
  - [10.10. 🏛 Epoch binding](#1010--epoch-binding)
  - [10.11. 🏛 The portal kit](#1011--the-portal-kit)
  - [10.12. 🏛 Entitlement in the Domain layer](#1012--entitlement-in-the-domain-layer)
  - [10.13. 🏛 The kernel crate](#1013--the-kernel-crate)
  - [10.14. 🏛 Null boundary](#1014--null-boundary)
  - [10.15. 🏛 Identity, authentication, and RBAC](#1015--identity-authentication-and-rbac)
  - [10.16. 🏛 Two binaries and their guards](#1016--two-binaries-and-their-guards)
  - [10.17. 🏛 Cache](#1017--cache)
  - [10.18. 🏛 Queues and workflows](#1018--queues-and-workflows)
  - [10.19. 🏛 Local services](#1019--local-services)
  - [10.20. 🏛 Observability](#1020--observability)
  - [10.21. 🏛 Test harness](#1021--test-harness)
  - [10.22. 🏛 Phasing](#1022--phasing)
- [11. 🔀 Alternatives Considered](#11--alternatives-considered)
  - [11.1. 🔀 Alternative A: A single `UUIDv7` primary key, no `BIGINT`](#111--alternative-a-a-single-uuidv7-primary-key-no-bigint)
  - [11.2. 🔀 Alternative B: Database-generated identity only, Rust-side identity only](#112--alternative-b-database-generated-identity-only-rust-side-identity-only)
  - [11.3. 🔀 Alternative C: One PostgreSQL schema with table prefixes](#113--alternative-c-one-postgresql-schema-with-table-prefixes)
  - [11.4. 🔀 Alternative D: One binary, database role, and Herd site per portal](#114--alternative-d-one-binary-database-role-and-herd-site-per-portal)
  - [11.5. 🔀 Alternative E: One runtime role with a per-transaction scope setting](#115--alternative-e-one-runtime-role-with-a-per-transaction-scope-setting)
  - [11.6. 🔀 Alternative F: Permanent read grants for Operators, gated by an audited setting](#116--alternative-f-permanent-read-grants-for-operators-gated-by-an-audited-setting)
  - [11.7. 🔀 Alternative G: No live Operator access, Tenant-approved exports](#117--alternative-g-no-live-operator-access-tenant-approved-exports)
  - [11.8. 🔀 Alternative H: Entitlement read from a per-lease setting](#118--alternative-h-entitlement-read-from-a-per-lease-setting)
  - [11.9. 🔀 Alternative I: One binary with a `RequestGuard` for Platform Operators](#119--alternative-i-one-binary-with-a-requestguard-for-platform-operators)
  - [11.10. 🔀 Alternative J: Session-level `SET`, or one transaction per request](#1110--alternative-j-session-level-set-or-one-transaction-per-request)
  - [11.11. 🔀 Alternative K: Redirect immediately on revocation](#1111--alternative-k-redirect-immediately-on-revocation)
  - [11.12. 🔀 Alternative L: A parked-drafts table](#1112--alternative-l-a-parked-drafts-table)
  - [11.13. 🔀 Alternative M: Locks and sessions in `UNLOGGED` tables](#1113--alternative-m-locks-and-sessions-in-unlogged-tables)
  - [11.14. 🔀 Alternative N: Hand-rolled `Reader`, `IO`, `State`, and `Writer` in Rust](#1114--alternative-n-hand-rolled-reader-io-state-and-writer-in-rust)
  - [11.15. 🔀 Alternative O: Shipping Chinook and BFI together](#1115--alternative-o-shipping-chinook-and-bfi-together)
  - [11.16. 🔀 Alternative P: Two portals instead of three](#1116--alternative-p-two-portals-instead-of-three)
  - [11.17. 🔀 Alternative Q: Ship the eight monads as the PHP design did](#1117--alternative-q-ship-the-eight-monads-as-the-php-design-did)
  - [11.18. 🔀 Alternative R: Caching Entitlement lookups in an `UNLOGGED` table](#1118--alternative-r-caching-entitlement-lookups-in-an-unlogged-table)
  - [11.19. 🔀 Alternative S: Automatic re-signing of drift that only adds access](#1119--alternative-s-automatic-re-signing-of-drift-that-only-adds-access)
  - [11.20. 🔀 Alternative T: Inertia's `X-Inertia-Version` for epoch drift](#1120--alternative-t-inertias-x-inertia-version-for-epoch-drift)
  - [11.21. 🔀 Alternative U: Jinja templates with HTMX instead of Inertia and React](#1121--alternative-u-jinja-templates-with-htmx-instead-of-inertia-and-react)
  - [11.22. 🔀 Alternative V: One crate with module boundaries](#1122--alternative-v-one-crate-with-module-boundaries)
  - [11.23. 🔀 Alternative W: `SET LOCAL ROLE` on one test connection](#1123--alternative-w-set-local-role-on-one-test-connection)
  - [11.24. 🔀 Alternative X: An event trigger for the schema guard](#1124--alternative-x-an-event-trigger-for-the-schema-guard)
  - [11.25. 🔀 Alternative Y: Push only, with no poll](#1125--alternative-y-push-only-with-no-poll)
  - [11.26. 🔀 Alternative Z: A schema per Tenant, and a schema per Tenant per Application](#1126--alternative-z-a-schema-per-tenant-and-a-schema-per-tenant-per-application)
- [12. 📐 Non-Functional Requirements](#12--non-functional-requirements)
- [13. 🧱 Detailed Implementation Plan](#13--detailed-implementation-plan)
  - [13.1. 🧱 Stage 1: Skeleton and toolchain](#131--stage-1-skeleton-and-toolchain)
  - [13.2. 🧱 Stage 2: Database roles and the lease runner](#132--stage-2-database-roles-and-the-lease-runner)
  - [13.3. 🧱 Stage 3: Identity and Dual-Key](#133--stage-3-identity-and-dual-key)
  - [13.4. 🧱 Stage 4: Subscriptions, Entitlements, and the Application catalog](#134--stage-4-subscriptions-entitlements-and-the-application-catalog)
  - [13.5. 🧱 Stage 5: Application Contract, impersonation, and the policy function](#135--stage-5-application-contract-impersonation-and-the-policy-function)
  - [13.6. 🧱 Stage 6: Chinook schema, RLS, the schema guard, and isolation tests](#136--stage-6-chinook-schema-rls-the-schema-guard-and-isolation-tests)
  - [13.7. 🧱 Stage 7: RBAC and the `EntitledLease`](#137--stage-7-rbac-and-the-entitledlease)
  - [13.8. 🧱 Stage 8: The kernel crate](#138--stage-8-the-kernel-crate)
  - [13.9. 🧱 Stage 9: Null-boundary decoders](#139--stage-9-null-boundary-decoders)
  - [13.10. 🧱 Stage 10: The two portals and the epoch binding](#1310--stage-10-the-two-portals-and-the-epoch-binding)
  - [13.11. 🧱 Stage 11: Chinook Domain, Inertia surface, and the queue envelope](#1311--stage-11-chinook-domain-inertia-surface-and-the-queue-envelope)
  - [13.12. 🧱 Stage 12: Cache, storage, Reverb, and the Chinook import](#1312--stage-12-cache-storage-reverb-and-the-chinook-import)
  - [13.13. 🧱 Stage 13: Observability, the diagnostic commands, and the pool canary](#1313--stage-13-observability-the-diagnostic-commands-and-the-pool-canary)
  - [13.14. 🧱 Stage 14: BFI](#1314--stage-14-bfi)
  - [13.15. 🧱 Verification Plan](#1315--verification-plan)
  - [13.16. 📚 Additional Resources](#1316--additional-resources)
  - [13.17. 🔔 Future Improvements](#1317--future-improvements)

</details>

---
## 1. 🧭 Overview

SaaSamples is a multi-tenant SaaS platform. A customer organisation (a Tenant) pays for access to independent Applications. The Platform switches each Application on or off for that Tenant, according to what it has paid for.

It is built on Laravel Rust (`laravel-rust 0.1.4`) as one Cargo workspace with two compiled binaries. The tenant binary serves the Tenant Admin Portal and the Application Portal. The platform binary serves the Platform Portal. Every user-facing surface is an Inertia v3 page over React 19 and TypeScript. PostgreSQL 19 from Postgres.app, on port `5445`, is the only datastore for both business data and cache. Herd provides Reverb and RustFS, and runs both binaries as native app-server sites. The first two Applications are Chinook (a digital media catalogue, customer, and invoicing workspace) and BFI (a UK cinema box office catalogue). Both are sample domains. The purpose of the project is to show how a platform can host many Applications under one tenancy, security, and billing model. It is not to ship a commercial media business.

Three things set this project apart from a conventional multi-tenant Laravel Rust application, and they drive most of the design:

* **Access is enforced in four layers, not one.** Disabling an Application for a Tenant takes four steps. It hides the Application in the UI and rejects it in Laravel Rust policies. It makes the Application impossible to serve in the Domain layer, because no handler can run without an `EntitledLease` for that Application. It filters the Application out in PostgreSQL Row-Level Security. No single layer is trusted to carry the rule alone.
* **No SQL column is nullable.** Absence is an explicit type in Rust (`Option<T>`) and a row in a separate fact table in PostgreSQL. This requires a deliberate boundary. Laravel Rust maps a nullable column to `Option<T>` without complaint, and the sample data has real gaps.
* **Identity has two keys.** A `BIGINT` key is used internally for joins and foreign keys. A `UUIDv7` key is used everywhere a value leaves the database: routes, APIs, the Domain layer, Reverb channels, and object storage paths.

## 2. 🐛 The Problem

**A single rule, "this Tenant may use this Application", has to hold everywhere at once, and the framework gives no single place to put it.**

Laravel Rust registers every route, model, and job at compile time, before any Tenant is known. Hiding a page from the navigation does not prevent a direct URL, a form post, a queued job, or a WebSocket subscription from reaching it. Path-based tenancy helps in one way. Every Inertia request goes to a real route that carries `{tenant}`, so the Tenant is always in the URL. It does not help in another. A tab loaded before a revocation still submits with a valid session and a plausible URL.

**The framework's defaults are the wrong shape for this rule.** A `#[model]` query is not scoped to a Tenant unless a lease has set the context first. Transactions are task-local. Any query on the same connection inside the closure joins the transaction, and any query outside a lease runs with no Tenant setting at all. A table owner silently bypasses Row-Level Security. A session setting that says "I am acting as the platform" can be set by any code that runs on that connection. One binary can hold exactly one session guard, so Platform Operators and Tenant Members cannot have separate guards inside one process.

**The sample data has real gaps.** In Chinook, 977 of 3,503 tracks have no composer and 202 of 412 invoices have no billing state. A `NOT NULL` column cannot hold that. A nullable column is forbidden. The schema needs a third option.

**Laravel Rust `0.1.4` has gaps that raw SQL and custom code must fill.** Its schema builder emits `bigserial`, not `GENERATED ALWAYS AS IDENTITY`. It has no builder for `tstzrange`, exclusion constraints, RLS policies, or `SECURITY DEFINER` functions. It has no `LISTEN` or `NOTIFY` API. Its `drop_all()` reaches only the schemas on `search_path`. Its test harness redirects only the default connection to a slot database. Each gap is closed in one named place in this design.

## 3. 🎯 Goals

* **G1 — Subscription controls access.** A Platform Operator can enable or disable any Application for any Tenant from the Platform Portal. The change takes effect on the Tenant's next request.
* **G2 — Disabling preserves data.** No Tenant data is removed when an Application is disabled. Re-enabling restores access to exactly what was there.
* **G3 — Tenant isolation is enforced by the database.** A query that runs without Tenant context, or with another Tenant's context, returns an error rather than another Tenant's rows or a silently empty result.
* **G4 — Every user-facing surface is an Inertia page.** There are exactly three portals: Platform Portal, Tenant Admin Portal, and Application Portal. All three are React 19 and TypeScript over one shared portal kit, and each carries its own Hallmark theme tokens.
* **G5 — No SQL column is nullable, in any schema.** Absence in Rust is `Option<T>` or a fact-table row. A test reads `information_schema.columns` and fails on any nullable column.
* **G6 — Every entity has a UUIDv7 identity.** All routes, APIs, and stored references outside the database use it.
* **G7 — Adding an Application does not change the Platform.** Application number three is a new crate plus one registry line. Cargo refuses a dependency from one Application crate to another.
* **G8 — Roles and permissions are scoped per Tenant, per Application.** A Member can be a catalogue editor in Chinook and a read-only viewer in BFI.
* **G9 — The cache lives in PostgreSQL.** No Redis or Memcached dependency. Laravel Rust offers a `redis` feature, and it stays off.
* **G10 — The `kernel` crate is idiomatic Rust and free of the framework.** It ships `Validation<E, T>`, `NonEmptyVec<T>`, and the typed UUIDv7 identifiers. Rust's own `Option` and `Result` are the absence and failure types. `EntitledLease<TApp>` lives beside its gate in the `platform` crate, where a private constructor seals it.
* **G11 — Two binaries, one workspace.** The platform binary and the tenant binary share crates and share one database. Neither binary links the other's handlers. A session from one binary is invalid on the other.

## 4. 🚫 Non-Goals

* A public, unauthenticated storefront, checkout flow, or marketing pages. All Application surfaces are authenticated portals.
* Live Stripe or Paddle integration. Billing is modelled internally behind a `BillingGateway` port. A provider plugs in later.
* Subdomain or custom-domain Tenancy with wildcard TLS. Tenancy is path-based in v1.
* Foreign keys, shared queries, or direct event listeners between Applications. Chinook and BFI never reference each other.
* Tenant-defined database schemas or runtime DDL.
* Redistribution of BFI box office data under an open licence. The source data is not openly licensed.
* High availability, read replicas, horizontal scaling, or deployment to Laravel Cloud. This runs on one machine under Herd.

## 5. ❓ Open Questions

None. No design question was open before the spikes ran. Spike S-340 answered the portal claims on 2026-12-02, and spike S-339 the database and harness claims on 2026-12-03. S-339 left five choices for the author. The author ruled on four of them on 2026-12-03 and on the fifth on 2026-12-04. See Q8 to Q12 under "Resolved Questions". The author also settled the remedy for the policy call. See Q7.

## 6. ✅ Resolved Questions

* **Q1 — Cast and director credits for BFI (resolved 2026-12-01).** Source credits from Wikidata (CC0). No synthetic fixtures.
* **Q2 — Visual direction (resolved 2026-12-01).** Delegated to the designer. Each of the three portals gets its own Hallmark theme and token set. A user can tell at a glance which portal they are in.
* **Q3 — Chinook workflows (resolved 2026-12-01).** The Application Portal exposes all three: catalogue curation, invoicing, and audio preview.
* **Q4 — Monads (replaced on 2026-12-02).** The 2026-12-01 ruling kept all eight PHP monads. The Laravel Rust ruling, R2 below, replaces that. Rust's `Option` and `Result` are native, and `kernel` ships only what Rust lacks.
* **Q5 — Mid-session revocation (resolved 2026-12-01, restated for Inertia on 2026-12-02).** Block and preserve in tab.
  * On an epoch mismatch, the server rejects the request with `409`. The React page stays mounted, with its form state intact, behind a modal. The modal reads "This Application was disabled for your organisation. Your changes are kept in this tab until you leave."
  * Read-only pages redirect to the Application-disabled page. No new tables are needed. The draft lives in browser memory only, and is lost if the tab closes. A Reverb push, the three event triggers, and a periodic epoch poll all trigger the check. R11 lists them.
  * Redirect immediately was chosen first and then withdrawn in favour of block and preserve.
  * **On re-enable while the tab is still open**, the modal offers a Reconnect action. Reconnect gets the current epochs, re-signs the token, and leaves the form state untouched, so the user can submit. If the underlying record changed while the Application was dark, the submit fails validation and the conflicting fields are shown. A preserved draft is therefore always submittable once access returns.
* **Q6 — RustFS presign host (resolved 2026-12-01).** `https://rustfs.herd.test`. The S3 endpoint, the temporary-URL host, and the host the browser calls must all be this value.
* **Q7 — The remedy for the policy call (resolved 2026-12-03).** The Tenant clause calls `platform.application_rows_visible` as a scalar subquery, which runs once per statement. A trigger-kept projection was measured. It runs once per row and cannot follow time.
* **Q8 — Plan cache of `role_tenant` (resolved 2026-12-03).** `role_tenant` runs with `plan_cache_mode = force_custom_plan`, and `scripts/roles.sql` sets it. A generic plan cached under a lease otherwise returns zero rows and no error with no lease.
* **Q9 — Owner of the `SECURITY DEFINER` functions (resolved 2026-12-03).** `role_migrator` stays the owner. Each table the functions read carries a `FOR SELECT TO role_migrator USING (true)` policy. `BYPASSRLS` was not chosen.
* **Q10 — Text of an Application policy (resolved 2026-12-03).** The Impersonation clause takes its second shape. An uncorrelated scalar subquery returns the Tenant of the grant, and the row filter compares `tenant_id` with it. Stage 5 writes the policy's full text.
* **Q11 — The connection under test (resolved 2026-12-03).** Handlers take their connection as an argument, as the lease runner does.
* **Q12 — The pool canary (resolved 2026-12-04).** The hygiene check runs at the end of every test, as one call the harness offers. `aa_pool_hygiene` is not a file of its own. A pool belongs to one test process, so a file that runs first sees only its own pools.

## 7. 🔍 Reconciliation Against the Brief

This draft was first written from `build/egm_artefacts/concepts_brief.md` on 2026-12-01. Every place the two disagreed is listed here. In each case the author ruled for the draft, and the brief is superseded. The stack-specific rows describe the PHP design and are themselves superseded by the Re-Platform Decisions.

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

## 8. 🔁 Re-Platform Decisions

On 2026-12-02 the author moved the platform from Laravel 13 with Filament 5 panels on PHP 8.5 to Laravel Rust. The trigger was a working sample at `~/Herd/myrustapp`, built with `laravel new example-app --rust`. Ten grilling questions were put to the author in two rounds. Each decision below is the author's answer, with the reasoning that was put to them. The domain model is unchanged. The glossary at `CONTEXT.md` needed no edit.

### 8.1. 🔁 The ten decisions

* **R1 — Portals (Q1, yes).** Laravel Rust has no admin panel framework. The three Filament panels become three Inertia v3 portals over React 19, TypeScript, and Tailwind 4, with the stack `myrustapp` ships. They share one portal kit of table, form, and dialog components. Each portal has its own Hallmark theme tokens. The cost is accepted: the kit replaces what the panel framework gave for free, and without it three portals drift.
* **R2 — The kernel (Q2, yes).** Rust has no `null`. `Option<T>` and `Result<T, E>` are in the prelude, and `?` does what the pipe operator did. Hand-rolled `Reader`, `IO`, `State`, and `Writer` would fight Tokio's `Send` bounds and add nothing. `kernel` keeps `Validation<E, T>` for error accumulation, `NonEmptyVec<T>`, and the typed identifiers. `EntitledLease<TApp>` moves beside its gate in the `platform` crate, so a private constructor seals it. This reverses the 2026-12-01 ruling that kept all eight. See Alternatives N and Q.
* **R3 — Absence (Q3, yes).** The zero-`NULL` schema stays, with the same fact tables. Rust's `Option<T>` is the explicit absence type in Domain and adapters, because it is a type and not a nullable reference. G5 changes from "no nullable types in Domain" to "no nullable column in any schema".
* **R4 — Workspace (Q4, yes).** The five Composer path packages become a Cargo workspace of five library crates and two binary crates. Cargo enforces the one-directional dependency rule at compile time, where PHP needed arch tests. A module-boundary fallback was authorised only if a framework macro blocked multi-crate models. None does.
* **R5 — Two binaries (Q6, no to one binary).** Laravel Rust allows one session guard per binary and panics on a second. The author chose two binaries over a custom `RequestGuard` for Operators. The platform binary serves `/platform`. The tenant binary serves `/tenant/{tenant}` and `/app/{tenant}`. Each has its own session guard, its own `APP_KEY`, and its own Herd site. CUJ 10's separate guard and separate cookie are now properties of the process boundary and the origin, not of configuration. The cost is accepted: the unified `/` login hub lives on the tenant site only, and an Operator signs in again on the platform site. See Alternative I.
* **R6 — Dual-Key stays (Q7, yes).** The Composer-package argument for `BIGINT` keys no longer applies, so the question was put again. Dual-Key stays for two reasons. Composite foreign keys across the fact tables stay 16 bytes instead of 32. Internal keys never appear in a URL, a channel name, or a storage path.
* **R7 — Epoch binding without snapshots (Q8, yes).** Livewire's signed snapshot has no counterpart. Every Inertia request after the first carries an HMAC-signed `X-SaaSamples-Epoch` header. Inertia's own `X-Inertia-Version` mechanism is not used for drift, because its `409` forces a full page reload and destroys the form state Q5 preserves. On drift, the server answers `409` with a JSON body and no `X-Inertia-Location`. A React handler opens the block-and-preserve modal. See Alternative T.
* **R8 — Queued jobs and workflows (Q9, yes).** A job whose Entitlement was revoked ends with `attempt.delete()` inside job middleware, after a `platform.job_outcomes` row records `EntitlementRevoked`. `attempt.fail()` would write `failed_jobs`, which CUJ 5 forbids. Long multi-step work uses `#[workflow]`, whose steps checkpoint across restarts.
* **R9 — Local services (Q10).** The phasing stays 1a, then 1b, then 2. PostgreSQL is the user's Postgres.app `19.0` on `127.0.0.1:5445`, not Herd's `18.0` on `5437`. Herd provides Reverb and RustFS. `uuidv7()` was run on that server on 2026-12-02 and returned a version 7 value.
* **R10 — Process (Q5, yes).** Round 2 of grilling comes first. A five-frame divergent exploration on the three riskiest shifts comes second. This revision follows, in both design copies, the Wayfinder map, and Linear.

### 8.2. 🔁 Facts verified in `laravel-rust 0.1.4` and `myrustapp`

These were read from the installed crate sources under `~/.cargo/registry` and the sample project on 2026-12-02. Design text that depends on one names it.

| Area | What `0.1.4` provides |
| --- | --- |
| Toolchain | `rustc 1.100.1`, edition `2024`, `laravel-rust 0.1.4`, SQLx `0.9.1`, Axum `0.8`, Tokio. A binary crate keeps `[lib] name = "app"`, which `#[laravel::test]` and attribute discovery expect |
| Frontend | Inertia `3.8.0`, React `19.3`, TypeScript `5.9`, Tailwind `4.3`, Vite Plus `8.3`, Bun `1.4.5`. Live props need `@inertiajs/react` at `3.11` or later, plus the Echo packages, which the sample does not install |
| Connections | Named connections are first-class. `database.add_connection`, `db::connection("name")`, `db::using_connection("name", async { ... })`, and `#[model(connection = "name")]` |
| Transactions | Task-local. `db::connection("name")?.transaction(async |tx| { ... })`. Plain `BEGIN`, and a nested call becomes a savepoint. Model queries take no `tx` and join the task's transaction |
| Schemas | `#[model(table = "platform.tenants")]` and `db::table("chinook.albums")` compile to quoted, schema-qualified names |
| Models | One `#[key]` per model. Relations are single-column. Non-`Option` fields are required at compile time in `create!` |
| Auth | One session guard per binary. Further user types use a `RequestGuard`. Policies are `#[policy]` impl blocks. There is no Gate API |
| Cache | `memory`, `database`, `redis`, `failover`, and `discard`. The database store takes one connection for values and another for locks. Lock operations run `outside_transaction()` |
| Queues | `database` on PostgreSQL, `redis`, `sqs`, and `sync`. Job middleware is `#[laravel::queue::middleware]`. `attempt.delete()` drops a job without writing `failed_jobs`. Claiming is an optimistic compare-and-set on `attempts`, not `SKIP LOCKED` |
| Workflows | `#[workflow]` with checkpointed steps. `workflow::fatal(err)` ends a run without retry |
| Broadcasting | The `reverb` feature. `#[event(broadcast(private = "..."))]`. Channel authorisation lives in `routes/channels.rs`. Publishing waits for commit by default |
| Storage | The `s3` feature. `storage::temporary_url(path, ttl)`. Endpoint and path-style addressing come from the disk config. Measured against RustFS on 2026-12-03 |
| Testing | `#[laravel::test]` runs tests in parallel. `refresh_database()` leases slot databases named `<db>_N`. It moves the default connection to one and creates it as that connection's user, who needs `CREATEDB`. It pins every other registered connection into a single-connection outer transaction on its configured database. Measured in spike S-339 on 2026-12-03 |
| Test connections | `DatabaseManager::connect(config)` returns an ordinary connection named `on-demand`. No test mode pins it. A connection added under a registered name is pinned again, whatever its URL says. Measured 2026-12-03 |
| Test factory | `#[laravel::test(app = ...)]` calls the factory before the test body, inside the runtime. The factory cannot `await`. The slot's name is known only to a query on the default connection. Measured 2026-12-03 |
| Test commands | `app.command("migrate")` runs a console command in the test's process. Measured 2026-12-03 |
| Test order | `cargo test` runs the test binaries one at a time in name order. `cargo-nextest 0.9.152` runs each test in its own process and has no file order. Measured 2026-12-03 |
| Pinned connections | On a pinned connection an application transaction is a savepoint. `SET TRANSACTION READ ONLY` ends with that savepoint. A setting written with `set_config(..., true)` outlives it. Measured 2026-12-03 |
| Cancellation | A transaction future dropped between statements rolls back with the drop. One dropped during a statement abandons the connection, and the pool opens a new one. Measured 2026-12-03 |
| Migrations | A migration that takes `&mut AnyTransaction` runs with its `migrations` row in one transaction. One that takes `&AnyConnection` runs without. Migrations run in file-stem order across every registered set. `drop_all()` drops every table, view, routine, type, domain, and sequence in each schema on `search_path`. Measured 2026-12-03 |
| Query log | `db::listen` logs no `BEGIN` or `SAVEPOINT`. Its `joined_transaction` is `false` for a query on a pinned connection. Measured 2026-12-03 |
| Herd | Herd runs Laravel Rust sites natively through its app-server, and `herd secure` rewrites `vite.config.ts` for the site certificate. Herd proxies each site to the binary over loopback, so the binary calls `trust_proxies(["127.0.0.1", "::1"])`. Without it every absolute URL says `http` on a secured site. The spike measured this on 2026-12-02. On this machine a Caddy container is the TLS edge, and Herd's nginx is its plain-HTTP backend on `127.0.0.1:18080`. Herd's proxy config stamps `X-Forwarded-Proto` with its own scheme, which is `http` there. The overlay tool was patched on 2026-12-03 to pass the front's value on. Built on the earlier tool, a site says `http` even with `trust_proxies` |
| Browsers and TLS | `crypto.randomUUID` exists only in a secure context, an `https://` page or localhost. It is undefined in Safari and in Chrome on an unsecured `.test` site. The spike's page threw at module scope on 2026-12-02. `crypto.getRandomValues` works on both. A page on `https://` opens `wss://` only, so Reverb needs a certificate |
| Reverb and TLS | `reverb:start --hostname=<name>` loads Herd's certificate for that name and serves `wss://` (measured 2026-12-02). The framework's own `reverb:start` reads `REVERB_SERVER_TLS_CERT` and `REVERB_SERVER_TLS_KEY` (read in source, not run). The server publishes to the `REVERB_SCHEME`, `REVERB_HOST`, and `REVERB_PORT` the browser uses. Behind the Caddy front Reverb needs no certificate of its own. The upgrade on `wss://reverb.herd.test` answered `101` on 2026-12-03 |

### 8.3. 🔁 What the framework does not provide

Each row names where this design closes the gap, and which stage or spike verifies it.

| Gap | Closed by | Verified in |
| --- | --- | --- |
| `table.id()` emits `bigserial`, not `GENERATED ALWAYS AS IDENTITY` | Raw SQL in every table-creation migration | Stage 2 |
| No builder for `tstzrange`, `EXCLUDE`, RLS policies, or `SECURITY DEFINER` | Raw SQL in migrations | Stages 4, 5, 6 |
| No `LISTEN` or `NOTIFY` API | `laravel::db::sqlx::postgres::PgListener`, the re-exported SQLx listener | Phase 1b |
| No read-only transaction mode | `SET TRANSACTION READ ONLY` as the first statement of a read lease | Spike S-339, 2026-12-03. Holds. PostgreSQL accepts the statement in either order and never raises on it |
| One session guard per binary | Two binaries | Stage 10 |
| Two binaries in one workspace both need `[lib] name = "app"` | Cargo 1.100.1 warns that they collide on `target/debug/libapp.rlib`. Give each binary its own `target-dir` if the warning becomes an error | Spike "Laravel Rust Portals and Epoch", 2026-12-02 |
| No composite-key relations on `#[model]` | Composite foreign keys in DDL, explicit `db::table` joins, and no relation ever read across Tenants | Stage 6 |
| `refresh_database()` pins every registered connection into one outer transaction. Only the default connection moves to the slot. A write lease's Tenant setting then stays on the connection | Ordinary connections for the runtime roles, built in the test body with the slot database in the URL | Spike S-339, 2026-12-03. Holds, with that correction. A read lease runs and is read-only inside its savepoint |
| A lease future cancelled between statements returns its connection to the pool | A hygiene check at the end of each test, and a spike that cancels leases on purpose | Spike S-339, 2026-12-03. The connection comes back clean. A cancel during a statement abandons the connection |
| `drop_all()` reaches only schemas on `search_path` | The migrator connection sets `search_path` to every schema | Spike S-339, 2026-12-03. Holds. A schema outside the path keeps its tables |
| Whether a crate can register routes | The crate's `ServiceProvider::register` calls `app.routing().web(...)`, and the binary adds the provider with `with_providers` | Spike "Laravel Rust Portals and Epoch", 2026-12-02 |
| `https://reverb.herd.test` on port 443 failed from curl on this machine on 2026-12-02. Herd's nginx held loopback ports 80 and 443, so the Caddy front never saw the request | The Caddy overlay was applied on 2026-12-03. `wss://reverb.herd.test` then answered `101`, so Herd's own Reverb carries the socket. The Rust server's publish to that name reached Reverb on 2026-12-03, with `404` for an unknown app and `200` for Herd's own | Phase 1b |
| Whether a `409` JSON body reaches React without a hard reload | Inertia's `httpException` event, cancelled by the page, on a response with no `X-Inertia-Location` and no `X-Inertia` header | Spike "Laravel Rust Portals and Epoch", 2026-12-02. Holds. The `error` hook never fires |
| Whether Inertia resolves pages from several folders | A `createInertiaApp` resolver that globs every crate's `resources/js/pages`, over one hoisted `node_modules` | Spike "Laravel Rust Portals and Epoch", 2026-12-02. Holds under that condition |
| Whether `clippy.toml` bans `laravel::db::` free functions | `disallowed-methods` in each Application crate | Stage 1 |
| Whether a migration runs inside one transaction | The end-of-migration schema guard assumes that it does | Spike S-339, 2026-12-03. Holds when the migration takes `&mut AnyTransaction`. One that takes `&AnyConnection` runs without a transaction |
| A `SECURITY DEFINER` function reads a `FORCE ROW LEVEL SECURITY` table as empty when no policy names its owner | A `FOR SELECT TO role_migrator` policy on each table the functions read | Spike S-339, 2026-12-03. Found there. A policy on some of the tables fails open |
| `role_auth_bootstrap` reads zero rows from a `FORCE ROW LEVEL SECURITY` table on column grants alone | A `FOR SELECT` policy for the role on each of the four tables | Spike S-339, 2026-12-03. Found there |
| A function call written in a row predicate runs once per row, even when its arguments name no column | `tenant_table!` writes the call as a scalar subquery | Spike S-339, 2026-12-03. The claim fails as written and holds in that form |
| An exclusion constraint cannot carry `WHERE validity @> now()` | The constraint has no predicate and forbids any two overlapping ranges | Spike S-339, 2026-12-03. Found there |
| `grant` is a reserved word in PostgreSQL | The function's parameter is `grant_id` | Spike S-339, 2026-12-03. Found there |
| A slot database is new, and no script has created its schemas | A platform migration creates the schemas before any other migration | Spike S-339, 2026-12-03. Found there |
| `refresh_database()` cannot create a slot database without `CREATEDB` | `scripts/roles.sql` grants it to `role_migrator` | Spike S-339, 2026-12-03. Found there |
| Cold slot leases in parallel can exceed the test pool's five-second wait | "Test harness" names it. A first run with `--test-threads=1` builds the slots | Spike S-339, 2026-12-03. One boot failure in three parallel runs |

--------------------------------------------------------------------------------

### 8.4. 🔁 Rulings after the draft

* **R11 — Epoch triggers (ruled 2026-12-02).** The author asked why a poll stands next to Reverb, and ruled "event-driven plus a periodic poll leveller". A push is edge-triggered. It tells a tab that a change happened, at that moment, if the socket is up. A poll is level-triggered. It tells the tab what is true now. Both stay. In Phase 1a the periodic poll is the only signal, because Reverb is Phase 1b. In Phase 1b three client events also call the poll at once. The socket reconnects, the tab becomes visible, or Echo reports a disconnect. The periodic timer stays under them as the floor, for a socket that dies without Echo noticing. Its cadence does not change. Push alone was rejected. See Alternative Y.
* **R12 — Storage model (ruled 2026-12-05).** The author raised a schema per Tenant and a schema per Tenant per Application for stronger isolation. The author ruled for the one schema per Application that every Tenant shares, with RLS. See Alternative Z.
* **R13 — Grants of `role_impersonator` (ruled 2026-12-05).** The role holds `SELECT` on Application tables only, and `tenant_table!` grants it on each tenant-owned table. It holds no grant on a `platform.*` table. See "Database roles and connections".

## 9. 🧪 Critical User Journeys (CUJs)

Each journey states its preconditions, its trigger, and what must be true afterwards. The "Then" clauses are the acceptance criteria. A journey that crosses the two binaries is tested on each side against the same database. One script that boots both runs it end to end. See "Test harness".

### 9.1. 🧪 CUJ 1: A Platform Operator disables an Application for a Tenant

* **Given**: Tenant "Acme" has an active Subscription with the Chinook Add-on. A Member of Acme is viewing the Chinook track list in an Application Portal table. `platform.tenant_epochs` holds Acme's `tenant_epoch` at 4.
* **When**: A Platform Operator opens Acme in the Platform Portal and sets Chinook to disabled.
* **Then**:
  * The Entitlement Ledger gains one append-only entry recording the change, the Operator, and the reason code.
  * Acme's `tenant_epoch` becomes 5, incremented in the same transaction as the ledger write.
  * No row in any `chinook.*` table is modified or removed. A row count taken before and after is identical.
  * Acme's next request that touches a `chinook.*` table is rejected. The Member sees the Application-disabled page or the revocation modal, not an empty table.
  * The Platform Portal shows Chinook as disabled for Acme, with the Operator's name and the time.

### 9.2. 🧪 CUJ 2: A Member opens an Application they are not entitled to

* **Given**: Acme has no BFI Entitlement. A Member of Acme is authenticated.
* **When**: The Member navigates directly to `/app/acme/bfi/films`.
* **Then**:
  * The request is refused before any `bfi.*` table is queried. A query log for the request contains no `bfi` table.
  * The response is an explicit "not entitled" page with the Application's name. It is not a 404 and not an empty list.
  * A refusal record is written with the Member, Tenant, Application, and a correlation identifier.

### 9.3. 🧪 CUJ 3: Two Tenants share an Application without seeing each other's data

* **Given**: Acme and Tenant "Globex" both have Chinook enabled. Each has created its own albums.
* **When**: A Member of Acme lists, searches, sorts, filters, and exports albums, including by guessing a Globex album's UUID.
* **Then**:
  * Every result set contains only Acme albums.
  * A request for a Globex album's UUID returns the same "not found" response as a UUID that does not exist. The two cases are indistinguishable to the Member.
  * Every query in the request ran with `app.tenant_id` set to Acme. The test reads the `db::listen` query log to prove it. It does not assume it.

### 9.4. 🧪 CUJ 4: A stale signed epoch token is replayed after a revocation

* **Given**: A Member of Acme has the Chinook track list open in two tabs. Tab 1 was loaded while Acme's `tenant_epoch` was 4. Acme's Chinook Entitlement is then revoked, which raises the epoch to 5, and then restored, which raises it to 6.
* **When**: The Member clicks a column sort in tab 1, which sends an `X-SaaSamples-Epoch` token signed at epoch 4.
* **Then**:
  * The epoch check runs in middleware, before any handler runs and before any query against a `chinook.*` table.
  * The request is rejected with `409` and a JSON body. No domain query runs.
  * The page stays mounted. The modal appears with a Reconnect action. No full page reload happens.
  * When the Member activates Reconnect, the client receives a token signed at epoch 6 and the sort succeeds without a page reload.

### 9.5. 🧪 CUJ 5: A queued job outlives its Entitlement

* **Given**: A Member of Acme queues a large catalogue export. Acme's Chinook Entitlement is revoked before the worker picks up the job.
* **When**: The worker picks up the job.
* **Then**:
  * The job middleware opens a transaction, sets the Tenant context, and checks the Entitlement before running any job logic.
  * The job ends with a terminal `EntitlementRevoked` outcome. It is not retried.
  * The job does not appear in `failed_jobs` as an error. It appears in `platform.job_outcomes` with the revocation reason and the Tenant. It is removed from the queue with `attempt.delete()`.
  * No `chinook.*` table was queried.

### 9.6. 🧪 CUJ 6: A query runs with no Tenant context

* **Given**: A developer writes a new `#[model]` query against a tenant-owned table and leaves out the lease. This runs in a test under the runtime role.
* **When**: The test executes the query.
* **Then**:
  * PostgreSQL raises an error. The query does not return an empty result.
  * The error names the missing setting.
  * The test fails, so the mistake is caught in the test suite and not on the Herd site.

### 9.7. 🧪 CUJ 7: A Platform Operator's action is rolled back

* **Given**: A Platform Operator changes a Tenant's Plan from the Platform Portal. The change writes an audit entry.
* **When**: A later statement in the same transaction fails and the transaction rolls back.
* **Then**:
  * The Tenant's Plan is unchanged.
  * The audit entry is still present, and it records that the action was attempted and rolled back. It was written on a separate connection and was not part of the rolled-back transaction.

### 9.8. 🧪 CUJ 8: An Application is disabled and then re-enabled

* **Given**: Acme has 312 albums and 4,006 tracks in Chinook.
* **When**: A Platform Operator disables Chinook for Acme, waits one week, and re-enables it.
* **Then**:
  * After re-enabling, Acme has exactly 312 albums and 4,006 tracks.
  * A Member of Acme can open, edit, and export them.
  * No migration, backfill, or repair step was needed.

### 9.9. 🧪 CUJ 9: A Member holds different roles in two Applications

* **Given**: Member "Dana" is `CatalogEditor` in Chinook and `Viewer` in BFI, within Acme. Both Applications are enabled.
* **When**: Dana opens a Chinook album and edits its title, then opens a BFI film and tries to edit its title.
* **Then**:
  * The Chinook edit succeeds.
  * The BFI edit is refused with a "not permitted" response. The edit action is not rendered in the BFI pages.
  * Dana's `principal_epoch` changes only when an Administrator edits Dana's roles, not when Dana switches Application.

### 9.10. 🧪 CUJ 10: A Tenant Administrator cannot reach the Platform

* **Given**: A Member is a Tenant Administrator of Acme and holds the strongest tenant-scoped role that exists.
* **When**: The Member sends two requests to the platform site. One asks for `/platform/tenants/globex` with the tenant site's session cookie copied in. The other grants themselves a `platform`-scoped role through a forged form.
* **Then**:
  * The platform site refuses the request. The Platform Portal is served by the platform binary on its own origin. It verifies sessions with its own `APP_KEY`, so a cookie minted by the tenant binary fails verification and counts as a guest.
  * The grant is refused by the "thymic" grant validator, because a tenant-scoped Administrator may not create a `platform`-scoped assignment.
  * Both attempts are recorded as refusals.

### 9.11. 🧪 CUJ 11: Adding the third Application

* **Given**: Chinook and BFI are deployed and working.
* **When**: A developer adds Application "Library" as a new workspace crate, adds it to `apps/tenant/Cargo.toml`, and adds one line to the Application registry in `apps/tenant/src/app.rs`.
* **Then**:
  * `cargo build` and `laravel migrate` create a `library` schema with Library's tables, RLS policies, and Dual-Key columns.
  * Library's pages appear in the Application Portal, gated by Entitlement, with no edit to any file under `crates/platform/` or `apps/platform/`.
  * The generated isolation test matrix includes Library and passes: a Tenant with only Chinook reads nothing from Library.
  * A test that diffs `crates/platform/` and `apps/platform/` against their previous commit reports no change.

### 9.12. 🧪 CUJ 12: The database restarts uncleanly

* **Given**: The system is running with entries in the read cache and two held distributed locks.
* **When**: PostgreSQL crashes and recovers.
* **Then**:
  * The two locks are still held. They live in a logged table.
  * The read cache is empty and is rebuilt on demand from source tables. No business decision depends on a cache entry that cannot be rebuilt.
  * No Entitlement or permission decision was served from the cache during the gap, because those are never cached across requests.

--------------------------------------------------------------------------------

## 10. 🏛 Technical Plan (Architecture)

### 10.1. 🏛 Shape of the system

The repository is one Cargo workspace. Two binary crates under `apps/` hold glue only: `main.rs`, `app.rs`, routes, middleware, handlers, and Inertia pages. Five library crates under `crates/` hold everything else, with a one-directional dependency rule that Cargo enforces.

```text
            ┌──────────────────────────────────────────────────────────────┐
            │  Browser                                                      │
            │  platform.saasamples.test   ·   saasamples.test               │
            └───────┬──────────────────────────────┬───────────────────────┘
                    │ own origin, cookie, key      │ own origin, cookie, key
            ┌───────▼──────────────┐      ┌────────▼───────────────────────┐
            │  apps/platform       │      │  apps/tenant                    │
            │  Platform Portal     │      │  /tenant/{tenant}  /app/{tenant}│
            │  session guard       │      │  session guard                  │
            │  Inertia + React     │      │  Inertia + React                │
            └───────┬──────────────┘      └────────┬───────────────────────┘
                    │                              │
            ┌───────▼──────────────────────────────▼───────────────────────┐
            │  crates/platform                                               │
            │  public surface: tenancy only                                  │
            │  TenantResolver · Lease runner · Entitlement gate · RBAC      │
            └───────┬──────────────────────────────┬───────────────────────┘
                    │                              │
            ┌───────▼──────────────┐   ┌───────────▼───────────────────────┐
            │  crates/platform-    │   │  Application crates (tenant only)  │
            │  contracts           │   │  app-chinook · app-bfi · ...       │
            │  ApplicationContract │   │  domain · handlers · pages · SQL   │
            │  AssetStore          │   │                                   │
            └───────┬──────────────┘   └───────────┬───────────────────────┘
                    │                              │
            ┌───────▼──────────────────────────────▼───────────────────────┐
            │  crates/kernel                                                 │
            │  Validation · NonEmptyVec · typed UUIDv7 identifiers          │
            │  no dependency on laravel-rust                                  │
            └───────┬───────────────────────────────────────────────────────┘
                    │
            ┌───────▼──────────────────────────────────────────────────────┐
            │  PostgreSQL 19  (Postgres.app, 127.0.0.1:5445)                 │
            │  schemas: public · platform · chinook · bfi · ...              │
            │  roles:   role_migrator · role_platform · role_tenant ·        │
            │           role_impersonator · role_auth_bootstrap              │
            └───────────────────────────────────────────────────────────────┘
```

**Dependency rule.** `crates/kernel` depends on nothing in the workspace. `crates/platform-contracts` depends on `kernel`. `crates/platform` depends on `kernel` and `platform-contracts`. Each Application crate depends on `kernel` and `platform-contracts`, and on the `tenancy` module of `platform`. `apps/tenant` depends on all of them. `apps/platform` depends on `kernel`, `platform-contracts`, and `platform`, and on no Application crate. Cargo refuses every other edge. The tenant binary's `app.rs` is the only file outside an Application crate that names it.

**Public surface of `platform`.** Only its `tenancy` module is `pub`. The lease types, the lease runner, the entitlement gate, the epoch types, and the RBAC types are there. Everything else in the crate is `pub(crate)`. An Application crate can reach the lease and the gate, and no other part of the Platform.

**Registration from a crate.** Laravel Rust discovers attributes in the `app` crate only. Each library crate that ships migrations, listeners, or commands implements `ServiceProvider` and calls `config.discover`, `app.discover`, and `app.migrations().add(laravel::db::migrations!("database/migrations"))`. A crate that ships migrations has its own `build.rs`. Models, jobs, and workflows register through `inventory` without a call.

### 10.2. 🏛 Crates and binaries

| Crate or binary | Owns | May not |
| --- | --- | --- |
| `crates/kernel` | `Validation`, `NonEmptyVec`, `Uuid7`, `TenantId`, `ApplicationId`, `ActorId`, `LeaseId` | Depend on `laravel-rust` or any workspace crate |
| `crates/platform-contracts` | `ApplicationMarker`, `ApplicationContract`, `ApplicationManifest`, `PortalContribution`, `AssetStore`, `BillingGateway` | Depend on `laravel-rust`, or on `platform` |
| `crates/platform` | Tenancy, Subscriptions, Entitlements, RBAC, `platform` schema migrations, both portals' shells, epoch binding | Depend on any Application crate |
| `crates/app-chinook` | Domain, handlers, `#[model]` types, Inertia pages, `chinook` schema migrations and seeders | Depend on `crates/app-bfi`, reference a `bfi.*` table |
| `crates/app-bfi` | The same, for `bfi` | The same, mirrored |
| `apps/platform` | Platform Portal: `app.rs`, routes, middleware, handlers, pages, its session guard | Depend on an Application crate, hold domain logic |
| `apps/tenant` | Tenant Admin Portal and Application Portal, the Application registry, the only binary that runs migrations | Hold domain logic, reach `platform` outside `tenancy` |
| `packages/portal-ui` | The shared table, form, and dialog kit, and three Hallmark token files | Hold a page of its own |

### 10.3. 🏛 Identity: Dual-Key

Every owned table has two keys.

| Column | Type | Purpose | Visible to |
| --- | --- | --- | --- |
| `id` | `BIGINT GENERATED ALWAYS AS IDENTITY`, primary key | Joins, foreign keys, `#[model]` keys | `models/` and migrations only |
| `uuid` | `UUID NOT NULL DEFAULT uuidv7()`, unique per Tenant | Routes, APIs, Domain entities, Reverb channels, object storage paths | Everything outside the model layer |

A check constraint, `CHECK (uuid_extract_version(uuid) = 7)`, rejects any non-v7 value at insert time. `GENERATED ALWAYS` is kept over `bigserial`, so no statement can supply an `id` of its own. A Domain entity constructs its own `Uuid7` before insert, and the model's `uuid` field is filled from it. The database default covers raw SQL, triggers, and bulk seeders.

Laravel Rust's schema builder emits `bigserial` for `table.id()`. Every table-creation migration therefore writes the keys and the check constraint as raw SQL through a `tenant_table!` macro. The macro is the only place that spells a key.

Foreign keys between owned tables are composite: `(tenant_id, parent_id)`. A child row cannot reference a parent in another Tenant, because no such pair exists. `#[model]` relations are single-column in `0.1.4`. Composite keys are declared in DDL, joined explicitly through `db::table`, and no relation is ever read across Tenants.

A table classification decides which tables carry `tenant_id`:

| Class | Carries `tenant_id` | RLS | Examples |
| --- | --- | --- | --- |
| Platform core | No | Policy on `role_platform` only | `plans`, `applications`, `platform_operators`, `identities` |
| Tenant-owned | Yes, `NOT NULL` | Tenant + Entitlement policy | `tenants`, `tenant_memberships`, `subscriptions`, every `chinook.*` and `bfi.*` table |
| Shared reference | No | Readable by `role_tenant`, writable by `role_platform` | `genres`, `media_types`, `countries`, `currencies` |

### 10.4. 🏛 Tenancy

Tenancy is path-based. A `TenantResolver` with one method turns a request into a `TenantId`. Its v1 implementation reads `{tenant}` from the route parameters and looks up the Tenant by `uuid` on the `pgsql_auth` connection. Applications never read a route parameter for this. They receive a `TenantId` from the lease.

Every Inertia request, including partial reloads and form submits, goes to a route that carries `{tenant}`. There is no shared update endpoint. The resolver runs in middleware and stores the `TenantId` in `laravel::context`, which is task-local and propagates into queued jobs. The signed epoch token names the same Tenant. A mismatch between the route and the token is a `409`.

### 10.5. 🏛 Leases: the unit of work

All database access inside the Platform and the Applications goes through a lease. Application code never opens a transaction and never sets a setting.

A lease opens a transaction on a named connection, sets the transaction-local settings, runs the caller's closure, and commits. The closure receives the lease by value. Its type states what the closure may do.

| Lease | First statements | Settings it sets | Used for |
| --- | --- | --- | --- |
| `ReadLease<TApp>` | `BEGIN`, `SET TRANSACTION READ ONLY`, `SELECT platform.enter_tenant_scope(...)` | `app.tenant_id`, `app.application_id`, `app.actor_id` | Tables, detail pages, widgets, exports |
| `WriteLease<TApp>` | `BEGIN`, `SELECT platform.enter_tenant_scope(...)` | The same, plus `app.lease_id` | Form submits, Application command handlers |
| `TenantScopeLease` | `BEGIN`, `SELECT platform.enter_tenant_scope(...)` | `app.tenant_id`, `app.actor_id` | Tenant Admin Portal, where no single Application applies |
| `PlatformScope` | None on the tenant connection | Nothing | Platform Portal, which runs on the platform connection |

PostgreSQL accepts `SET TRANSACTION READ ONLY` before or after the scope call, and it never raises on the statement. The order in the table is the runner's rule. The spike measured this on 2026-12-03.

```rust
// Shape of a lease, in crates/platform/src/tenancy/lease.rs
let albums = LeaseRunner::read(&scope, async |lease: ReadLease<Chinook>| {
    Album::query().filter(Album::tenant_id.eq(lease.tenant_id())).get().await
}).await?;
```

`enter_tenant_scope` is `SECURITY DEFINER`, with `search_path` pinned. It writes each setting with `set_config(..., true)`, so the setting cannot outlive the transaction. Every tenant-scoped policy reads `current_setting('app.tenant_id', true)`. A `NULL` or an empty string raises an error inside a `STABLE` function. `current_setting(name, true)` returns `NULL` on a connection that never ran a lease, so `platform.current_tenant()` tests `NULLIF(current_setting('app.tenant_id', true), '') IS NULL`. It does not cast to a zero UUID or return no rows. This is what makes CUJ 6 true. The spike measured every statement of it on 2026-12-03.

**One corner of the plan cache (ruled on 2026-12-03, S-339).** A generic plan cached while a lease was open can run later with no lease. It returns zero rows and no error when no row matches. `plan_cache_mode = force_custom_plan` closes the corner, and the spike measured both sides on 2026-12-03. The author ruled that `role_tenant` runs with that setting, and `scripts/roles.sql` sets it. The setting plans every statement afresh, and its cost was not measured.

**Transactions are task-local, and the design depends on it.** A `#[model]` query takes no transaction handle. It joins the transaction of the task that runs it. So a lease is the task's scope, and a query outside a lease has no scope. Two consequences follow. `task::spawn` inside a lease fails, because the spawned task has no transaction. External I/O inside a lease holds its connection for the duration.

**Capability follows the lease type.** A port that writes outside the database takes `&WriteLease<TApp>` and cannot be called with a `ReadLease`. `AssetStore::store` is the first such port. A read-only page cannot upload.

**Hygiene.** The lease runner measures each lease and logs a warning above 50 ms. Each runtime role carries `idle_in_transaction_session_timeout`, `lock_timeout`, and `statement_timeout` from `00_roles.sql`. A wedged lease therefore ends inside PostgreSQL. A lease cancelled between two statements rolls back with the drop. The connection comes back with no transaction and no Tenant setting. A lease cancelled during a statement abandons the connection. The pool opens a new one, and the old backend runs its statement to the end. The spike measured both on 2026-12-03.

### 10.6. 🏛 Database roles and connections

| Role | Owns | Grants | Backs | Connection | Binary |
| --- | --- | --- | --- | --- | --- |
| `role_migrator` | All schemas and tables | DDL only, and `CREATEDB` for the test harness's slot databases | `laravel migrate` | `pgsql_migrator` | tenant, the only binary that migrates |
| `role_platform` | Nothing | DML on `platform.*` operator tables and on `public.platform_*` framework tables | Platform Portal | `pgsql_platform` | platform |
| `role_tenant` | Nothing | DML on `platform.*` tenant tables, on all Application tables filtered by policy, and on `public.tenant_*` framework tables | Tenant Admin Portal and Application Portal | `pgsql_tenant` | tenant |
| `role_impersonator` | Nothing | `SELECT` on Application tables only | Operator support sessions | `pgsql_impersonator` | tenant |
| `role_auth_bootstrap` | Nothing | `SELECT` on `identities`, `tenant_memberships`, `platform_operators`, `tenants` (key columns only), each with a `FOR SELECT` policy for the role | Login and Tenant lookup before a lease exists | `pgsql_auth` | both |
| The binary's runtime role | Nothing | DML on `public.cache` and `public.cache_locks` | Read cache and locks | `pgsql_cache` | both |

All four runtime roles are `NOBYPASSRLS`. Every table owned by `role_migrator` has `FORCE ROW LEVEL SECURITY`, so even the owner is subject to policy. `role_platform` and `role_tenant` are separate roles so that the Platform-versus-Tenant boundary is a missing grant rather than a setting.

**A `SECURITY DEFINER` function reads through its owner (ruled on 2026-12-03, S-339).** Migrations run as `role_migrator`, so it owns `platform.entitlement_is_open` and `platform.impersonation_allows` and the tables they read. `FORCE ROW LEVEL SECURITY` binds that owner. Without a policy for `role_migrator` the Entitlement is never open and no grant is ever allowed. Each table a `SECURITY DEFINER` function reads therefore carries a `FOR SELECT TO role_migrator USING (true)` policy. The policy must cover every table a function reads. A policy on some of them fails open, because a revoked grant then passes. The spike measured all three cases on 2026-12-03. Giving `role_migrator` `BYPASSRLS` would also work. The author ruled for the policy and not the flag.

PostgreSQL always lets an owner run its own function, so `role_migrator` can call `platform.enter_tenant_scope`. No policy names `role_migrator` on an Application table, so a lease on its connection reads no row.

`role_auth_bootstrap` reads before any lease exists. Its four tables are `FORCE ROW LEVEL SECURITY`, so column grants alone read zero rows. Each of the four carries a `FOR SELECT TO role_auth_bootstrap USING (true)` policy. A tenant-scoped policy would raise there, because no Tenant is set. The spike measured this on 2026-12-03.

`role_impersonator` holds no grant on a `platform.*` table (ruled on 2026-12-05, R13). It reads Application rows through their policy alone. The policy calls `platform.application_rows_visible`, a `SECURITY DEFINER` function, and that function reads `platform.impersonation_grants` through its owner. The handoff token names the grant, the Tenant, and the Applications, so a support session reads no table for its own scope. A `SELECT` grant on that table would read zero rows, because the table is `FORCE ROW LEVEL SECURITY` and no policy names the role.

**Two binaries share one database.** Each binary owns its framework tables and names them with a prefix, so they do not collide in `public`: `platform_sessions`, `platform_jobs`, `platform_failed_jobs`, and `tenant_sessions`, `tenant_jobs`, `tenant_failed_jobs`. The session, queue, and failed-job table names are configuration. Workflow tables exist in the tenant binary only.

**One migrator.** The tenant binary links every crate, so it is the only binary that sees every migration. `laravel migrate` runs there as `role_migrator`. The migrator connection sets `search_path` to `public, platform, chinook, bfi`, because the framework's `drop_all()` reaches only the schemas on that path. An Application's schema is added to the list in the same registry line that registers it. Migrations run in file-stem order across every registered set. An Application's migrations therefore carry a prefix that sorts after `0_platform`. A slot database is new, and no script runs against it, so a platform migration creates the schemas before any other migration. The spike measured both on 2026-12-03.

### 10.7. 🏛 Row-Level Security

Each Application table carries one policy template, instantiated for that Application. The policy has three clauses, OR-ed.

| Clause | Grants access when | Backed by |
| --- | --- | --- |
| Tenant | `tenant_id = current_tenant()` and the Tenant has an open Entitlement for this Application | `platform.entitlement_is_open(tenant, application)` |
| Impersonation | `app.impersonation_grant_id` names an unexpired grant covering this Tenant and Application | `platform.impersonation_allows(grant_id, tenant, application)` |
| Platform | Never, for Application tables | The absence of a grant |

**The text of an Application policy (ruled on 2026-12-03, S-339).** Stage 5's wrapper takes the Application alone, so `tenant_table!` writes it as a scalar subquery. The Impersonation clause names the row's `tenant_id` in its first shape, and a scalar subquery that reads a column of the row stays per row. The author ruled that the clause takes its second shape, measured below. This design does not spell the policy's full text. Stage 5 writes it, under the rule below.

**The rule.** `platform.entitlement_is_open` is `STABLE` and `SECURITY DEFINER`, with `search_path` pinned to `pg_catalog, platform`. It reads `platform.entitlements` directly. A function call written in the row predicate runs once per row, even when its arguments name no column. The spike measured 200,000 calls for 200,000 rows on 2026-12-03. Written as a scalar subquery, the planner runs the call once per statement as an InitPlan. One call took 113 ms, against 1,248 ms for 200,000. `tenant_table!` writes every policy call that way, as `(SELECT platform.application_rows_visible('<application>'))`. A second, restrictive policy does not help. The planner merges it into the row filter. A trigger-kept projection was measured and is not the remedy. It still runs once per row, and it cannot follow an Entitlement that ends by time. The author ruled for the scalar subquery on 2026-12-03.

The Impersonation clause also runs once per row in its first shape, because the row's `tenant_id` is an argument of `platform.impersonation_allows`. A read of 200,010 rows took 2167 ms and made 200,010 calls. The clause has a second shape, because one grant names one Tenant, and the author ruled on 2026-12-03 that it takes that shape. An uncorrelated scalar subquery returns the Tenant of the grant, and the row filter compares `tenant_id` with it: `tenant_id = (SELECT g.tenant_id FROM platform.impersonation_grants g WHERE g.id = NULLIF(current_setting('app.impersonation_grant_id', true), '')::bigint AND platform.impersonation_allows(g.id, g.tenant_id, '<application>'))`. That shape made one call, and the plan shows `InitPlan`. The read took 14 ms, against 2167 ms for the first shape. A revoked grant read zero rows with one call, and no grant read zero rows with none. The parameter of `platform.impersonation_allows` is `grant_id`, because `grant` is a reserved word in PostgreSQL.

Entitlement validity is a range, not a flag. `platform.entitlements` holds `validity tstzrange NOT NULL`, open-ended for an active Entitlement. An exclusion constraint on `(tenant_id, application_id, validity)` prevents two overlapping Entitlements for one pair, history included. It has no predicate, because PostgreSQL rejects `WHERE validity @> now()` in an index predicate. `now()` is not immutable. `tstzrange` and the constraint are raw SQL, and the range is read through SQLx's `PgRange`.

### 10.8. 🏛 Schema guard at migration time

The isolation tests read the catalog after migrations run. That is too late to stop a table without a policy from being committed. The guard runs inside the migration instead.

* **`platform.assert_application_isolated(schema text, reference_tables text[])`** is `SECURITY DEFINER`. For each table in the schema it checks five things. `relrowsecurity` and `relforcerowsecurity` are both true. At least one policy exists. Every tenant-owned table has `tenant_id BIGINT NOT NULL`. No column is nullable. `role_tenant` and `role_impersonator` hold the expected grants. On failure it raises one error that lists every unmet condition by table, for example `chinook.invoices: nullable columns [notes]; missing FORCE ROW LEVEL SECURITY`.
* **`tenant_table!`** is the macro that writes a compliant table. It emits the keys, `tenant_id`, the composite foreign keys, `ENABLE` and `FORCE ROW LEVEL SECURITY`, the policy, and the grants. It grants DML to `role_tenant` and `SELECT` alone to `role_impersonator`. Raw SQL is the exception and the guard is what catches it.
* **Every migration that creates or changes a table in an Application schema ends with a call to the guard.** Its `migrate` function takes `&mut AnyTransaction`. The framework then runs the migration and its `migrations` row in one transaction, so the failed check rolls both back. The spike measured this on 2026-12-03. A migration that takes `&AnyConnection` runs without a transaction, and its table stays after the guard raises.
* **Inside the guard the lists grow with `array_append`.** `problems := problems || 'text'` does not append to a `text[]`. PostgreSQL reads it as text concatenation and fails with `malformed array literal`. The spike's first guard had this fault, and it showed on the first broken table.
* **`rls:verify`** runs the same function for every Application schema. It runs at boot before the listener binds, and on demand.

A `ddl_command_end` event trigger would be stronger, because it could not be forgotten. It needs a superuser at bootstrap and a deferred check. It is recorded under Alternative X and stays deferred. The spike answered the transaction question on 2026-12-03, and the guard as written holds.

### 10.9. 🏛 Monotonic epochs

Two counters change when access changes.

| Counter | Lives in | Increments when | Consumed by |
| --- | --- | --- | --- |
| `tenant_epoch` | `platform.tenant_epochs`, one row per Tenant | Any Subscription or Entitlement change for that Tenant | The signed epoch token, cache key prefix, the epoch event |
| `principal_epoch` | `platform.tenant_memberships.principal_epoch` | That Member's roles or membership change | The same, for that Member only |

Splitting the two keeps a single Member's role change from invalidating every other Member's open tabs and the Tenant's whole cache.

A trigger increments the counter in the same transaction as the change that caused it and issues `NOTIFY`. A change that rolls back does not increment.

### 10.10. 🏛 Epoch binding

There is no component snapshot to sign. The client carries the signature instead.

**The token.** Every Inertia request after the first carries `X-SaaSamples-Epoch`. It holds `(tenant_uuid, panel, actor_uuid, tenant_epoch, principal_epoch)`, HMAC-signed with the tenant binary's `APP_KEY`. A persistent middleware verifies the signature and compares the epochs to the live values before any handler runs.

**The first visit.** A full page load has no token. It receives one in the always-shared prop `epoch` and in the response header, before any Inertia request is sent.

| Drift | Meaning | Response |
| --- | --- | --- |
| None | Access unchanged | Proceed |
| Token missing or badly signed | A request that never passed the first visit | `409` |
| Actor or Tenant differs from the session | Cross-tenant or cross-user replay | `409`, page stays mounted, modal with Reconnect |
| Epochs differ | Access changed since the token was signed | `409`, page stays mounted, modal with Reconnect |

**The `409` carries no `X-Inertia-Location` and does not change `X-Inertia-Version`.** Inertia treats either as a reason to reload the page, and a reload destroys the form state. The body is JSON: `{ "reason": "epoch_drift", "tenant_epoch": 5, "principal_epoch": 4 }`. Inertia raises its `httpException` event, which the page cancels and which opens the modal. The `error` hook does not fire. The response carries no `X-Inertia` header either, because with that header the client swaps the page out. The spike of 2026-12-02 showed this in Chrome without a reload.

**Every successful response states the current epochs.** It sets `X-SaaSamples-Epoch-Current` and refreshes the always-shared prop. The client compares them with its token after each visit. On a difference it opens the modal without waiting for a poll. On agreement it resets its poll timer. The timer is 60 seconds plus a random 0 to 15, so tabs do not poll together. In Phase 1b the timer is the floor under the event triggers.

**The poll.** `GET /app/{tenant}/epoch/status` is exempt from the token check. It returns the live epochs as JSON. It writes nothing. The timer calls it, and so do the three event triggers.

**The three event triggers (Phase 1b).** The client also calls the poll at once when the socket reconnects, when the tab becomes visible, and when the Pusher connection leaves `connected`. Each is a moment at which a push can have been missed. The result is compared with the token, and a difference opens the modal as a `409` does. Each call resets the timer. R11 records the ruling and why the timer stays. The triggers bind to `pusher.connection.bind('state_change')`. `Echo.connector.onConnectionChange` reports `unavailable` as `failed`, fires twice for `connected`, and never reports `reconnecting`. The spike of 2026-12-02 recorded the names.

**Reconnect.** `POST /app/{tenant}/epoch/reconnect` is exempt from the drift check and requires a live session and an open Entitlement. It returns a fresh token and the Member's current permissions. The client stores the token and closes the modal. Form state is untouched. If the Entitlement is still closed it returns `403` with `{ "reason": "entitlement_revoked" }`, and the modal stays.

**The push (Phase 1b).** `EntitlementChanged` is `#[derive(Event)]` with `#[event(broadcast(private = "tenant-epoch.{tenant_uuid}"))]`. The channel is named per Tenant, not per epoch, so a tab holding an old epoch still hears the change. Authorisation requires a live membership, checked on subscribe in `routes/channels.rs`. The client upgrades `@inertiajs/react` to `3.11` or later and adds the Echo packages, so the `epoch` prop can be `.live()`. A push that arrives triggers an Inertia request, which carries the token, which the middleware judges.

### 10.11. 🏛 The portal kit

A panel framework would have given the three portals their tables, forms, actions, widgets, and navigation. The kit replaces that, once, in `packages/portal-ui`.

| Part | Holds | Follows |
| --- | --- | --- |
| `DataTable`, `SortHeader` | A semantic `<table>` with a `<caption>`, a sort `<button>` in each sortable `th`, `aria-sort` on the sorted column only, and a scroll region with an accessible name for narrow screens | `sortable-table`, `responsive-table` |
| `Form`, `FormField`, `ErrorAnnouncer` | `aria-invalid` kept in step with `:user-invalid`. The error is listed in `aria-describedby` only while shown. One polite live region per page. Focus moves to the first invalid field after a failed submit | `accessible-error-announcement`, `forms` |
| `Dialog`, `RevocationDialog` | A native `<dialog>` opened with `showModal()`. No `role="dialog"`, no hand-written focus trap | `dialog` |
| `PortalLayout`, `PanelSwitcher`, `Notifier` | The navigation shell of a portal, the links to the other portals, the status messages | `accessibility` |

**The revocation modal cannot be dismissed by accident.** It is the one dialog with `closedby="none"`. Its `cancel` handler prevents the default, and its `close` handler reopens it while the Entitlement is still closed. The handlers are the guarantee and the attribute is the enhancement. Safari ignores `closedby`. Chrome 158 survives two prevented `cancel` events and closes the dialog on the third, as the spike of 2026-12-02 showed. The `close` handler is what holds there. Safari kept the dialog open through nine prevented `cancel` events, so it holds there on `cancel` alone. Safari was seen to fire `close` twice for one `close()` after two prevented cancels, so the handler checks that the dialog is shut before it reopens.

**Server-side sorting is an allow-list.** A column descriptor names the one `sort` key it accepts. The request's `sort` value is decoded into a closed enum. A value outside the enum is a validation error. Nothing from the request reaches `ORDER BY` as text.

**Tokens.** `tokens/platform.css`, `tokens/tenant-admin.css`, and `tokens/application.css` come from Hallmark's scaffold. A page consumes a token and never a literal colour or font. The Hallmark Floor binds every page, and `sloplint --render` runs on each portal in the verification plan. Browser support follows the guides: Baseline Widely available features are used without a fallback, and `closedby` and invoker commands get the feature-detected fallbacks the guides give.

**Application pages live in the Application crate.** Each Application crate ships `resources/js/pages/<Name>/`. The tenant binary's `createInertiaApp` resolver globs every crate's pages folder. Adding an Application adds its pages without a file in `apps/tenant/resources`. Two conditions come from the spike of 2026-12-02. One hoisted `node_modules` sits above the apps and the crates, or the build fails on `react/jsx-runtime`. Each root view loads `resources/js/app.tsx` alone, and the resolver brings in the pages.

### 10.12. 🏛 Entitlement in the Domain layer

An Application's command handlers require an `EntitledLease<TApp>` as their first parameter. The type is `pub` and its constructor is `pub(crate)`. The only code that can build one is `EntitlementGate::within_lease`, in the same crate. A handler for Chinook typed against `EntitledLease<Chinook>` cannot be called with a BFI lease, because `Chinook` and `Bfi` are different `ApplicationMarker` types. The compiler enforces what a static-analysis rule enforced in the PHP design, and no custom rule is needed.

```rust
// Shape of a handler, in crates/app-chinook/src/catalogue/create_album.rs
pub async fn create_album(
    lease: EntitledLease<Chinook>,
    command: CreateAlbum,
) -> Result<AlbumUuid, CatalogueError> { ... }
```

Two checks keep the seal honest. A `compile_fail` doctest asserts that `EntitledLease::new` is unreachable from outside `platform`, and that `EntitledLease<Bfi>` fails where `EntitledLease<Chinook>` is required. Each Application crate carries a `clippy.toml` with `disallowed-methods` for `laravel::db::transaction`, `laravel::db::connection`, and `laravel::db::table`. The reason string reads "Open a lease through `platform::tenancy`. See CUJ 6."

### 10.13. 🏛 The kernel crate

`crates/kernel` depends on no framework crate and on nothing else in the workspace. It ships what Rust lacks and nothing that Rust already has.

| Type | Used for | Appears in `platform-contracts` |
| --- | --- | --- |
| `Option<T>` (Rust's own) | A value that may be absent | Yes, by the language |
| `Result<T, E>` (Rust's own) | An operation that may fail with a typed error | Yes, by the language |
| `Validation<E, T>` | Collecting several errors before failing. `zip` accumulates instead of stopping at the first | Yes, at the row and form boundaries |
| `NonEmptyVec<T>` | A list that must have at least one element. Constructible only through `NonEmptyVec::try_from` or `of(head, tail)` | Yes |
| `Uuid7`, `TenantId`, `ApplicationId`, `ActorId`, `LeaseId` | Typed identifiers over a checked v7 UUID. Distinct types, so one cannot be passed where another is expected | Yes |
| `EntitledLease<TApp>` | The lease that proves an Entitlement. It lives in `platform` beside its gate | Through `platform::tenancy` |

A monad law test in the PHP design checked eight hand-written types against identity and associativity. Rust's `Option` and `Result` need no such test. `Validation` has one, because it is ours.

### 10.14. 🏛 Null boundary

The rule is now on the database. No column in any schema is nullable. In Rust, absence is `Option<T>`, which is a value of a type and not a missing reference. The deliberate boundary is where a row or a request becomes a Domain entity.

| At the boundary | Direction | Mechanism |
| --- | --- | --- |
| Model row to Domain | Outward | A `Validation` decoder per entity. A column that would have been `NULL` is not there. It is a row in a fact table, read in the same lease and zipped in |
| Typed request to Domain | Inward | `#[laravel::input]` with `#[validate(...)]` runs first. The handler then decodes the typed input into a command through `Validation`. An empty input is a typed error, never a blank value in a command |
| Domain result to Inertia | Outward | `Result` is unwrapped in the handler. `Err` maps to a redirect back with an error bag, a notification, or an error page |

Absent facts are modelled as rows in separate tables, not as nullable columns.

| Source column | Source blanks | Becomes |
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

A column that is nullable in the Chinook source but has no blank in the data (`track.album_id`, `track.genre_id`, `track.bytes`, and others) becomes `NOT NULL` directly.

### 10.15. 🏛 Identity, authentication, and RBAC

| Table | Holds | Separate because |
| --- | --- | --- |
| `platform.platform_operators` | Platform Operator credentials | Own binary, own guard, own session table. A Tenant cannot authenticate against it |
| `platform.identities` | Human credentials | One person, many Tenants |
| `platform.tenant_memberships` | Identity to Tenant, plus `principal_epoch` | Membership is per Tenant |
| `platform.roles`, `platform.permissions` | Definitions | Shared vocabulary |
| `platform.platform_role_assignments` | Operator to role, Access Scope `platform` | `NOT NULL` throughout |
| `platform.tenant_role_assignments` | Membership to role, Access Scope `tenant` | |
| `platform.tenant_application_role_assignments` | Membership to role to Application, Access Scope `tenant-application` | `application_id NOT NULL` |

Three assignment tables, not one with a nullable scope column. A "thymic" validator runs when a grant is created. It rejects any assignment whose scope exceeds the grantor's. A Tenant Administrator cannot create a `platform`-scoped assignment. A Tenant-scoped role cannot carry a `platform` permission. This is what makes CUJ 10 true.

RBAC has one evaluator: Laravel Rust `#[policy]` impl blocks, fed by the assignment tables. RLS does not evaluate permissions. It answers two questions only, "is this the right Tenant" and "is the Application enabled", so the two mechanisms cannot disagree about a permission. `PermissionResolver` reads the assignment tables live on every call and caches nothing. Laravel Rust has no Gate API. An ability with no model is a policy method that takes the user alone, such as `PlatformPolicy::view_tenants`.

### 10.16. 🏛 Two binaries and their guards

| | `apps/platform` | `apps/tenant` |
| --- | --- | --- |
| Herd site | `platform.saasamples.test` (proposed) | `saasamples.test` (proposed) |
| Serves | `/platform` | `/tenant/{tenant}`, `/app/{tenant}`, `/support/{grant}`, `/` |
| Session guard | `PlatformOperator` provider, table `public.platform_sessions` | `Identity` provider, table `public.tenant_sessions` |
| `APP_KEY` | Its own. Signs its cookies, its CSRF tokens, and its impersonation handoff | Its own. Signs its cookies, its CSRF tokens, and `X-SaaSamples-Epoch` |
| Runtime roles | `role_platform` | `role_tenant`, `role_impersonator` |
| Login | `/login` on the platform site | `/` login hub, which lists the Member's Tenants |
| Application crates | None | All of them |

The site names are set in Stage 1. Because the two sites are different hosts, the browser never sends one site's cookie to the other. Because the two `APP_KEY` values differ, a cookie copied across fails decryption. CUJ 10 rests on the origin and the key, not on a configuration value that one edit could change.

**Impersonation crosses the boundary once.** The platform binary mints the grant, then hands the Operator a URL on the tenant site. Only the tenant binary links the Application crates, so only it can render Application data. The URL carries a token signed with `IMPERSONATION_KEY`, which both binaries read from the environment. It names the grant, the Operator, the Tenant, the Applications, and an expiry no later than the grant's own. The tenant binary verifies the token, then opens a `ReadLease` on `pgsql_impersonator` with `app.impersonation_grant_id` set. The RLS function checks expiry and revocation again in the database, so a stolen token stops there. `/support` routes render the Application's list and detail pages read-only. No write route is registered under it.

### 10.17. 🏛 Cache

| Store | Table | Logged | Connection | Holds |
| --- | --- | --- | --- | --- |
| Read cache | `public.cache` | No. `ALTER TABLE public.cache SET UNLOGGED` runs in a migration | `pgsql_cache` | Rebuildable derived reads: parsed BFI spreadsheets, rendered exports, computed aggregates |
| Locks | `public.cache_locks` | Yes | `pgsql_cache` | Distributed locks |

The cache connection is separate from the lease connections. Cache value operations join a transaction open on their own connection, and none is. Lock operations already run outside any transaction in `0.1.4`. A lock taken inside a lease is therefore visible to other workers at once, and does not roll back with the lease. Cache keys carry both epochs: `t:{tenant_uuid}:te:{tenant_epoch}:pe:{principal_epoch}:{key}`. Changing access changes the key. Old entries are therefore never read, and a sweeper removes them. Entitlement and permission decisions are not cached at all.

The cache holds no Tenant column. It is not a Tenant-isolated store. `ScopedCacheKey`, built only from a `TenantId`, both epochs, and a purpose, is the one way to build a key, and nothing that decides access is stored there.

### 10.18. 🏛 Queues and workflows

| Piece | Shape | Why |
| --- | --- | --- |
| A tenant-scoped job | `#[derive(Queueable)]` and `impl CarriesTenantContext`, which supplies `tenant_uuid`, `application_slug`, `actor_uuid`, and both epochs at enqueue time | The worker may run in another process and after a revocation |
| `RestoreTenantContext` | `#[laravel::queue::middleware]`. Opens a lease and checks the Entitlement before `next` runs | CUJ 5 |
| A revoked job | `RestoreTenantContext` writes one `platform.job_outcomes` row with `EntitlementRevoked`, then calls `attempt.delete()` | `attempt.fail()` would write `failed_jobs`, which CUJ 5 forbids |
| A long export or import | `#[workflow]`. Each `run.step` that touches Tenant tables opens its own lease. A revoked Entitlement ends the run with `workflow::fatal(EntitlementRevoked)` | Steps checkpoint across restarts, and no step runs without a lease |

The database queue claims a job with an optimistic compare-and-set on `attempts`, not with `SKIP LOCKED`. One worker therefore cannot run a job twice, and `queue:work --concurrency=N` is safe. A job dispatched inside a transaction is deferred until commit by the framework.

### 10.19. 🏛 Local services

| Service | Local endpoint | Provided by | Used for | Phase |
| --- | --- | --- | --- | --- |
| PostgreSQL 19.0 | `127.0.0.1:5445` | Postgres.app | All data and cache | 1a |
| Reverb | `127.0.0.1:8383`, reached through Caddy as `wss://reverb.herd.test` on port 443. Measured 2026-12-03, the upgrade answered `101` | Herd | Pushing epoch changes to open tabs | 1b |
| RustFS | `127.0.0.1:9000`, reached through Caddy as `https://rustfs.herd.test`. Measured 2026-12-03, see below | Herd | Audio previews, artwork, exports | 1b |

Herd's own PostgreSQL on `5437` is not used. In Phase 1a the `AssetStore` port and the `EntitlementChanged` event exist, backed by the local disk and by the epoch poll alone. Phase 1b swaps in RustFS and Reverb without touching either. It also adds the three event triggers of R11. The periodic poll stays as the floor.

A browser on an `https://` page opens `wss://` only. On this machine Caddy is the TLS edge for `reverb.herd.test` and proxies to Herd's nginx, which proxies to Reverb on `8383`. The upgrade on `wss://reverb.herd.test` answered `101` on 2026-12-03. That needs the Herd overlay in place, which the README of `~/infra/caddy` requires after every `herd restart`. Without it the name has no route, and the socket fails. So Herd's own Reverb carries the socket, and Q10 holds as it stands. The Rust server's publish to `https://reverb.herd.test` ran on 2026-12-03. With the spike's own app Herd's Reverb refused it with `404`, and with Herd's app it answered `200`. So the route, the certificate, and the publish all work.

RustFS presigned URLs are signed for and served from `https://rustfs.herd.test`, with path-style addressing. The `media` disk sets `endpoint` and `path_style` for that host, and `storage::temporary_url` signs with the same client. `public_url` is not read for temporary URLs, and with the bare host it leaves the bucket out of `url`. Buckets are private. Object keys are `tenants/{tenant_uuid}/{application_slug}/{uuidv7}`. URLs are short-lived, and minting one requires an active Entitlement.

The presign flow was measured on 2026-12-03 with the `s3` feature of `laravel-rust 0.1.4`. Through Caddy with throwaway keys, the framework's client reached RustFS and got `403`, and a minted URL was refused `403` with `InvalidAccessKeyId`. On a second RustFS with known keys a presigned download returned `200`, a presigned upload took a plain `PUT`, and a two-second URL expired. The same round trip then ran against Herd's own RustFS through Caddy with its real keys, and every step answered `200`. The author allowed those keys to be read, and the test bucket was removed again. One part is not measured, a browser's cross-origin request to that host, which will need a CORS rule on the bucket.

### 10.20. 🏛 Observability

Every request and every queue job carries a structured context in `laravel::context` and a `tracing` span: `correlation_id`, `portal`, `actor_uuid`, `access_scope`, `tenant_uuid`, `application_slug`, `database_role`, and whether a lease is open. A refusal, whether from a policy, the epoch middleware, or the entitlement gate, writes a refusal record with the same context. RLS filtering itself is silent by design, so the pipeline logs the reason before the query runs.

A diagnostic command, `access:diagnose`, takes a Member, a Tenant, and an Application. It prints each layer's verdict in order: membership, Entitlement, roles, permissions, and the RLS policy that would apply.

### 10.21. 🏛 Test harness

Laravel Rust's test support covers one connection. This design has five roles, so the harness is ours.

| Piece | What it does |
| --- | --- |
| `apps/tenant/src/testing.rs` and `apps/platform/src/testing.rs` | A `test_app()` builder, used through `#[laravel::test(app = test_app)]` |
| The migrator connection | Goes through the framework's `refresh_database()`. It leases a slot database named `<db>_N`, migrates it, and keeps `search_path` on every schema so `drop_all()` reaches them. `role_migrator` needs `CREATEDB`, because the framework creates each slot as that user |
| The runtime-role connections | Are built inside the test body. A harness helper asks the default connection for the slot's name and calls `DatabaseManager::connect` with that name in the URL. `test_app()` cannot build them, because the framework calls it before the test body and the name needs a query. A connection registered under a name is pinned again, whatever its URL says |
| Row ownership | Tests in one slot database share it and own their rows by Tenant. A test creates its own Tenant and never counts on an empty table. The framework rolls back the pinned connections only. What an ordinary connection commits stays in the slot after the run |
| Query log | `db::listen` records every statement. CUJ 2, 3, and 4 assert on it that no forbidden table appears |
| The hygiene check | `assert_pool_hygiene`, one call for the end of every test, in both `testing.rs` files. It checks out each role connection of the test's own pools. It asserts `current_user`, an empty `app.tenant_id`, and no open transaction. On the tenant side a lease for another Tenant reads zero rows of a canary row |
| `scripts/e2e.sh` | Boots both binaries against one database and runs CUJ 1, 2, 4, and 10 across them |

Tests that cross the two binaries are split at the database. The platform side asserts that disabling writes the ledger entry and bumps the epoch. The tenant side asserts that a closed Entitlement and a bumped epoch refuse the next lease. The end-to-end script runs the whole journey.

`cargo test` runs the integration test files by name, one process each. `cargo-nextest` runs each test in its own process and has no file order. A pool belongs to one test process, so no test sees the pools of another. The spike measured both on 2026-12-03.

**The connection under test (ruled on 2026-12-03, S-339).** Production selects a connection by name. Under `refresh_database()` a name returns the pinned connection on the configured database, and never an ordinary one on the slot. Production code takes its connection as an argument, or it asks a lookup that the test replaces. The lease runner already takes a connection. The author ruled on 2026-12-03 that handlers take their connection as an argument too.

**The hygiene check (ruled on 2026-12-04, S-339).** A pool belongs to one test process and ends with it. A hygiene check catches a leak only inside the test that leaked it, before its application drops. The author ruled on 2026-12-04 that every test ends with that check, as one call the harness offers. `aa_pool_hygiene` is not a file of its own.

**Parallel tests and slot databases.** Each test that calls `refresh_database()` leases a slot database of its own, and the slot stays on the instance after the run. The framework's test pool waits five seconds for a connection. On a cold instance ten parallel leases exceeded that wait in the spike, and tests failed to boot. A first run with `--test-threads=1` builds the slots. Tests that share one database and one `migrations` table must not run in parallel.

**Pinned connections under test.** A named role connection stays on the configured database, not the slot, and its writes stay open in one transaction until the application drops. A write lease's Tenant setting stays on that connection. The role's `idle_in_transaction_session_timeout` ends the connection between two statements, and the pool replaces it without an error. A row written before the timeout is then gone. These are the reasons the role connections under test are ordinary ones.

### 10.22. 🏛 Phasing

| Phase | Delivers | Proves |
| --- | --- | --- |
| 1a | `kernel`, `platform`, leases, RLS, the schema guard, RBAC, cache, the portal kit, both binaries, Chinook on local disk | CUJ 1 to 3, 5 to 11 |
| 1b | RustFS, Reverb, `PgListener`, live props | CUJ 4 with a real push, audio preview and artwork |
| 2 | BFI | CUJ 11 with a real third crate arriving afterwards |

--------------------------------------------------------------------------------

## 11. 🔀 Alternatives Considered

Each alternative below was evaluated and not chosen. Where the author made the call, the reason is marked as such. Alternatives I, N, Q, T, U, V, and W were decided on 2026-12-02, when the platform moved to Laravel Rust. Alternative Z was decided on 2026-12-05.

### 11.1. 🔀 Alternative A: A single `UUIDv7` primary key, no `BIGINT`

Every table keyed on `uuid`, with composite `(tenant_uuid, uuid)` foreign keys. Evaluated on 2026-12-01 and again on 2026-12-02.

* **Pros**: One key per table and one fewer unique index. The internal and external identity are the same value, so there is no translation step.
* **Cons**: Foreign keys and their indexes double in size, 32 bytes against 16 for a composite pair, across every table. The fact tables that the zero-`NULL` schema requires multiply the number of foreign keys. A database-generated key leaves a Domain entity without identity before insert. A key generated in Rust keeps the entity's identity before insert. It leaves raw SQL, triggers, and seeders to generate their own.
* **Reason for Rejection**: Rejected by author on both dates. The Composer-package argument of 2026-12-01 no longer applies and is not the reason. Dual-Key stays for two reasons, in R6.

### 11.2. 🔀 Alternative B: Database-generated identity only, Rust-side identity only

Two sub-variants of a single key were each considered on their own. Database-only `DEFAULT uuidv7()` left entities identity-less before insert. Rust-only generation failed for raw SQL, triggers, and bulk seeders, which then had no key.
* **Reason for Rejection**: Rejected by author: each half fails on its own. Dual-Key keeps both authorities, with Rust generating for Domain writes and the database default covering everything else.

### 11.3. 🔀 Alternative C: One PostgreSQL schema with table prefixes

All tables in `public`, named `platform_*`, `chinook_*`, `bfi_*`.

* **Pros**: No schema-qualified table name on any model. Nothing to configure.
* **Cons**: At twenty Applications `public` holds roughly six hundred tables in one flat namespace. A migration cannot be granted `CREATE` on one Application's tables alone. Nothing stops `chinook_tracks` gaining a `bfi_film_id` column. Uninstalling an Application means dropping tables one by one.
* **Reason for Rejection**: One schema per context makes uninstall a `DROP SCHEMA`, lets the migrator role be scoped per Application, and lets a `pg_constraint` test assert foreign-key direction. The accepted cost is a schema-qualified name on every model.

### 11.4. 🔀 Alternative D: One binary, database role, and Herd site per portal

A binary and a `NOBYPASSRLS` role each for the Platform Portal, the Tenant Admin Portal, and the Application Portal.

* **Pros**: Portal isolation is enforced by grants alone. A Tenant Administrator's connection has no grant on `platform.subscriptions`, so no middleware bug can expose it.
* **Cons**: Three processes, three connection pools, and every queue job must choose the right one. Tenant Administrator versus Member is a business role. The RBAC tables and the policies already enforce it. It still left the Operator support path unsolved.
* **Reason for Rejection**: Rejected by author: the boundary worth a process and a database role is Platform against Tenant. Two cover it. The finer distinction is carried by policies fed from the RBAC tables.

### 11.5. 🔀 Alternative E: One runtime role with a per-transaction scope setting

A single runtime role for both binaries. The lease sets `app.access_scope`, and each policy checks it.

* **Pros**: One connection pool. The least to operate.
* **Cons**: Portal separation is a setting on a shared connection. Any code able to set `app.tenant_id` is able to set `app.access_scope = 'platform'`. Protecting the `platform` value then depends on a `SECURITY DEFINER` function being the only way to set it. That is a weaker guarantee than a grant that does not exist.
* **Reason for Rejection**: The escalation risk. A missing grant cannot be set by mistake.

### 11.6. 🔀 Alternative F: Permanent read grants for Operators, gated by an audited setting

`role_platform` granted `SELECT` on all Application tables, with a policy that admits rows when `app.impersonating_tenant` is set through an audited function.

* **Pros**: The least machinery. One function, one setting, no new role.
* **Cons**: The grant exists permanently. The only thing between an Operator and every Tenant's data is a session setting. A bug in the function, or any code path that sets the setting directly, exposes all of it. Widening the grant to writes is a one-line change that is easy to make by accident.
* **Reason for Rejection**: Rejected by author: cross-tenant reads are the highest-risk operation in the system and the one place where extra machinery earns its cost. Read-only and time-bounded should be properties the database enforces.

### 11.7. 🔀 Alternative G: No live Operator access, Tenant-approved exports

Operators hold no grant on Application tables. A support request asks the Tenant to approve an export, which runs under the Tenant's role.

* **Pros**: No cross-tenant read path exists. Nothing to audit and nothing to leak.
* **Cons**: Every investigation is a round trip to the Tenant. Unusable for an urgent support case.
* **Reason for Rejection**: Rejected by author: too slow to be a real support workflow. The impersonation role gives live access with database-enforced bounds.

### 11.8. 🔀 Alternative H: Entitlement read from a per-lease setting

The lease sets `app.enabled_applications` as a bitmap when it opens. The policy checks a bit.

* **Pros**: The cheapest possible policy, one integer comparison per row and no subquery.
* **Cons**: The setting is a snapshot. A revocation committed after the lease opened is invisible to that transaction, for as long as the lease lasts. It also needs a stable registry-assigned integer per Application, which is a new coupling between the Platform and every Application.
* **Reason for Rejection**: Revocation has to be visible on the next statement to be trustworthy. The cost question is answered by measurement in the spike rather than assumed.

### 11.9. 🔀 Alternative I: One binary with a `RequestGuard` for Platform Operators

Laravel Rust allows one session guard per binary and points at `RequestGuard` for further user types. The tenant portals would use the built-in guard. `/platform` would use a custom guard with its own cookie, its own session table, and hand-written login and logout handlers.

* **Pros**: One binary, one Herd site, one `/` login hub. No cross-binary handoff for impersonation.
* **Cons**: The Operator realm's session handling is custom code on the most security-sensitive boundary. The built-in `login`, `logout`, and `update_password` calls do not work for a `RequestGuard` type. The separate cookie that CUJ 10 relies on would be a configuration value, not an origin.
* **Reason for Rejection**: Rejected by author on 2026-12-02, in R5. A process boundary and an origin are harder to misconfigure than a cookie path.

### 11.10. 🔀 Alternative J: Session-level `SET`, or one transaction per request

Either `SET app.tenant_id` for the database session, or a single write transaction wrapping each HTTP request.

* **Pros**: The simplest possible lease. No per-operation decision about scope.
* **Cons**: A session setting outlives the request and leaks across requests on a pooled connection. A request-wide write transaction holds locks while the response renders. It also turns any caught SQL error into an aborted transaction (`25P02`) unless every statement uses a savepoint.
* **Reason for Rejection**: Both failure modes are silent or confusing. Transaction-local settings inside short leases fail loudly and hold nothing.

### 11.11. 🔀 Alternative K: Redirect immediately on revocation

On an epoch mismatch, send the client to the Application-disabled page. No draft handling.

* **Pros**: The least code. Nothing to preserve, nothing to reconnect.
* **Cons**: Any unsaved form state is lost. On a push it is also unreliable, because a backgrounded tab or a dropped socket misses the event.
* **Reason for Rejection**: Rejected by author, after selecting it first: unsaved work is discarded. Block-and-preserve with Reconnect keeps the draft and makes it submittable once access returns.

### 11.12. 🔀 Alternative L: A parked-drafts table

On revocation, write a copy of the unsaved form state to a Platform-owned table and offer a download.

* **Pros**: The draft survives a closed tab.
* **Cons**: It is the only place where Tenant data about an Application outlives the Entitlement, outside that Application's schema. So it needs a new table, and a policy that is exempt from Application Entitlement. It also adds an export route.
* **Reason for Rejection**: Rejected by author: in-tab preservation with Reconnect covers the common case with no new tables. That case is a billing lapse reversed in the same session. This remains the next step if lost drafts are shown to matter.

### 11.13. 🔀 Alternative M: Locks and sessions in `UNLOGGED` tables

* **Pros**: `UNLOGGED` tables skip the write-ahead log, so they are faster to write.
* **Cons**: PostgreSQL truncates every `UNLOGGED` table after an unclean shutdown, which silently releases every held distributed lock mid-flight.
* **Reason for Rejection**: Lost locks break mutual exclusion for Subscription changes. Only the read cache is `UNLOGGED`, and nothing depends on an entry that cannot be rebuilt.

### 11.14. 🔀 Alternative N: Hand-rolled `Reader`, `IO`, `State`, and `Writer` in Rust

Port the four effect monads from the PHP kernel, so that all eight ship as before.

* **Pros**: Parity with the 2026-12-01 goal of a full monad set.
* **Cons**: Rust has no `null` and a native `Result`. `IO<T>` is a `Future<Output = T>`, `Reader<R, T>` is a closure over `R`, and both fight the `Send` and `'static` bounds that Tokio requires of a spawned future. No call site needs them.
* **Reason for Rejection**: Rejected by author on 2026-12-02, in R2. `kernel` ships only what Rust lacks.

### 11.15. 🔀 Alternative O: Shipping Chinook and BFI together

Both Applications in the first phase.

* **Pros**: Both sample domains available in Phase 1.
* **Cons**: Doubles the schema and UI surface before the Application Contract and the RLS harness are proven. If the Contract is wrong, two Applications are built on the mistake.
* **Reason for Rejection**: Rejected by author: BFI in Phase 2 is the live proof that a second Application plugs in with no Platform change. That is the point of the project.

### 11.16. 🔀 Alternative P: Two portals instead of three

Merge the Tenant Admin Portal into the Application Portal as a policy-gated navigation group.

* **Pros**: One fewer portal's layout, theme, and tenancy wiring. Administrators do not switch portals to manage the Tenant they are working in.
* **Cons**: The three surfaces serve three different kinds of user. Two of them now live in different binaries with different guards.
* **Reason for Rejection**: Rejected by author: the three portals were a stated requirement. The cost is reduced by a single `/` login hub on the tenant site and a one-click switcher between its two portals.

### 11.17. 🔀 Alternative Q: Ship the eight monads as the PHP design did

On 2026-12-01 the author rejected pruning the four effect monads from the PHP kernel, because a hand-written `IO` was doing real work there. On Laravel Rust the question was put again, with Alternative N as the way to keep parity.

* **Reason for Rejection**: Rejected by author on 2026-12-02, in R2. The ruling reversed with the language. This entry records the reversal so that the 2026-12-01 ruling is not read as current.

### 11.18. 🔀 Alternative R: Caching Entitlement lookups in an `UNLOGGED` table

An `UNLOGGED` table keyed by `(tenant_id, application_id)`, versioned by `tenant_epoch`, consulted by `EntitlementGate` before the ledger.

* **Pros**: Saves an indexed lookup on the entitlements table for every request.
* **Cons**: A cached entry can outlive the revocation it describes whenever the epoch comparison is skipped or wrong. To be safe the gate must compare the cached epoch against the live `tenant_epochs` row on every call. That comparison is itself a primary-key read, of the same cost as the lookup it replaces. The cache also truncates on an unclean restart, which is harmless only because nothing depends on it.
* **Reason for Rejection**: Rejected by author at reconciliation: the cache saves nothing once it is repaired, and a broken version is a security defect. Entitlement and permission decisions are read live on every call.

### 11.19. 🔀 Alternative S: Automatic re-signing of drift that only adds access

Classify an epoch mismatch by its effect. If the Member's access only grew, re-sign the token silently and let the request through. If access shrank, show the modal.

* **Pros**: A Member whose roles were widened is never interrupted.
* **Cons**: Classifying a drift as additive requires the Member's effective permission set as of the old epoch. The design reads permissions live from the assignment tables and keeps no history, so that set does not exist. Storing it means a table, a write for every affected Member on every role change, and unbounded growth. Classifying by the kind of change instead does not work either, because a `principal_epoch` change can widen or narrow access and the middleware cannot tell which.
* **Reason for Rejection**: Rejected by author at reconciliation: a misclassified revocation is a security defect, and the benefit is sparing the user one click. Every mismatch shows the modal and Reconnect is explicit.

### 11.20. 🔀 Alternative T: Inertia's `X-Inertia-Version` for epoch drift

Put the epochs into Inertia's asset version, so that a stale tab receives Inertia's own `409`.

* **Pros**: No custom header, no custom middleware, no React handler.
* **Cons**: Inertia answers that `409` with a hard reload to `X-Inertia-Location`. The reload destroys the form state that Q5 preserves, which is the whole of block and preserve.
* **Reason for Rejection**: Rejected by author on 2026-12-02, in R7.

### 11.21. 🔀 Alternative U: Jinja templates with HTMX instead of Inertia and React

Laravel Rust ships MiniJinja views, and templates pair well with HTMX.

* **Pros**: No TypeScript, no Vite, no second build. Server-rendered HTML is the framework's default.
* **Cons**: The block-and-preserve modal needs client state that survives a failed request, which is script in the page either way. The sample project, the framework's bundled skills, and its documentation all focus on Inertia.
* **Reason for Rejection**: Rejected by author on 2026-12-02, in R1.

### 11.22. 🔀 Alternative V: One crate with module boundaries

Keep the workspace in one binary crate and separate Applications by module, enforced by a test that reads the source tree.

* **Pros**: No per-crate `ServiceProvider`, `build.rs`, and `discover` calls.
* **Cons**: A module boundary in Rust is advisory across `pub` items. The isolation is a test and not a compile error, and a test can be skipped.
* **Reason for Rejection**: Rejected by author on 2026-12-02, in R4. Cargo enforces the rule. The fallback was authorised only if a framework macro blocked multi-crate models, and none does.

### 11.23. 🔀 Alternative W: `SET LOCAL ROLE` on one test connection

Connect every test as the migrator and have the lease runner switch role with `SET LOCAL ROLE role_tenant` inside the transaction.

* **Pros**: One connection per test. The framework's `refresh_database()` works unchanged.
* **Cons**: The lease runner under test is not the lease runner in production. The code that selects a connection by role, the most security-sensitive line in the crate, is never exercised by a test.
* **Reason for Rejection**: Tests must run the production lease runner and the production connection selection. Only the database name is substituted.

### 11.24. 🔀 Alternative X: An event trigger for the schema guard

A `ddl_command_end` event trigger, installed by a superuser, that queues every Application table for a deferred check at commit.

* **Pros**: Cannot be forgotten. No migration has to remember the call.
* **Cons**: It needs a superuser at bootstrap, and a deferred constraint trigger to avoid rejecting the `CREATE TABLE` that precedes its own `ALTER TABLE`. In autocommit it would reject every legitimate migration. A migration that takes `&AnyConnection` runs without a transaction, and the guard function cannot cover it.
* **Reason for Rejection**: Deferred in this revision. The author has not ruled on it. The end-of-migration guard function covers v1, and the spike of 2026-12-03 showed that it holds. The trigger is the next step if a migration is ever merged without the call.

### 11.25. 🔀 Alternative Y: Push only, with no poll

Reverb alone tells a tab that an epoch changed. The status endpoint and its timer are dropped.

* **Pros**: The least client code. No background request is made while a tab is idle.
* **Cons**: A WebSocket keeps no history. An event published while the socket is down is lost, and reconnect does not replay it. The push chain has three links outside the tab, and any one can be down while the page works. An idle tab would then show a stale page until the user acts.
* **Reason for Rejection**: Rejected by author on 2026-12-02. The ruling is R11: event triggers plus a periodic poll as the floor.

### 11.26. 🔀 Alternative Z: A schema per Tenant, and a schema per Tenant per Application

One schema for each Tenant, or one for each Tenant and Application together, in place of the one schema per Application that every Tenant shares.

* **Pros**: Isolation then comes from the catalog and not only from the policy. A wrong policy leaks inside one Tenant and not across Tenants. Application tables carry no `tenant_id`, so a foreign key can be single-column and `#[model]` relations work. `DROP SCHEMA` and `pg_dump -n` handle the data of one Tenant in one step.
* **Cons**: Enabling an Application for a Tenant becomes DDL, and the Non-Goals exclude runtime DDL. Each Application migration then runs once per Tenant. The framework's migrator keeps one `migrations` ledger, with a name and a batch number for each migration and no schema. A privilege has no clock, so RLS stays inside every schema for the validity range of an Entitlement and for impersonation. `#[model]` takes `table` as a string literal, so a model loses its schema-qualified name and each lease sets `search_path`. `drop_all()` reaches only the schemas on `search_path`, so `migrate:fresh` cannot remove a Tenant schema. PostgreSQL keeps schemas flat. "Per Tenant and per Application" therefore means one schema per pair, such as `t42_chinook`, or a database per Tenant. No function reads the Entitlement Ledger across databases. The catalog grows with every Tenant. One table of two columns with an identity key costs 3 `pg_class` rows and 18 `pg_attribute` rows, measured on 2026-12-05.
* **Reason for Rejection**: Rejected by author on 2026-12-05, in R12. The author named stronger isolation as the job. `FORCE ROW LEVEL SECURITY` already makes a missing policy deny every row, and the isolation matrix generated from the registry covers a wrong policy. A lease bound to the wrong Tenant reads the rows of that Tenant in both models. Three conditions reopen this alternative. Per-Tenant restore becomes a requirement, per-Tenant custom tables become a goal, or isolation must survive a wrong policy by construction. PostgreSQL 19.0 accepts `GRANT tenant_role TO login_role WITH INHERIT FALSE, SET TRUE` (measured on 2026-12-05), so one pooled login role can then act as a per-Tenant role. A spike must still measure a lease that sets `search_path` under the task-local transaction, and the cost of one Tenant schema per test.

## 12. 📐 Non-Functional Requirements

| Concern | Requirement | Verified by |
| --- | --- | --- |
| Tenant isolation | No query returns another Tenant's rows under any runtime role | The isolation matrix generated from the Application registry, run as `role_tenant` |
| Fail-closed context | A query without Tenant context raises an error, never an empty result | CUJ 6 as a test under `role_tenant` |
| Revocation latency | A revoked Entitlement is refused on the Tenant's next request | CUJ 1, run across both binaries by `scripts/e2e.sh` |
| Type safety | `cargo clippy --all-targets -- -D warnings` passes. The `EntitledLease` seal holds | Clippy in the verification plan, and two `compile_fail` doctests |
| Schema shape | No column is nullable. Every Application table has forced RLS and a policy | `assert_application_isolated` inside each migration, and a test over `information_schema.columns` and `pg_class` |
| Crate isolation | No Application crate depends on another. `apps/platform` depends on no Application crate | A test over `cargo metadata` |
| Test honesty | Tests run as the runtime roles, not the owner | The hygiene check at the end of every test asserts `current_user` on each role connection |
| Connection hygiene | No pooled connection carries a Tenant setting between leases | The hygiene check at the end of every test, and the spike's deliberate cancellation |
| Data preservation | Disabling an Application changes no Application row | CUJ 8, row counts and checksums before and after |
| Audit durability | An Operator's action is recorded even when its transaction rolls back | CUJ 7 |
| Cache rebuild | No business decision depends on an `UNLOGGED` entry | CUJ 12, plus a test that `EntitlementGate` and `PermissionResolver` hold no cache handle |
| Portal UI | Every page meets the Hallmark Floor and the guides in the portal kit table | `sloplint --render` on each portal, and `bun run check` |

Rollout has no feature flags, because nothing is deployed. Migrations are forward-only in Laravel Rust, so the up-and-down test of the PHP design is replaced. `laravel migrate:fresh` from an empty database must succeed as `role_migrator`, and `drop_all()` must leave no table behind in any schema.

--------------------------------------------------------------------------------

## 13. 🧱 Detailed Implementation Plan

The plan is ordered by dependency. Each stage's files depend only on earlier stages. Paths are relative to `main/`, the worktree root. Signatures are given as Rust-shaped pseudocode. Tests that need an application live under the binary that serves them, because `#[laravel::test]` boots that binary's `app` crate.

### 13.1. 🧱 Stage 1: Skeleton and toolchain

Creates the workspace, the two binaries, the five library crates, and the settings that every later stage is measured against.

| File | Kind | What and why |
| --- | --- | --- |
| `Cargo.toml` | new | Workspace root. Members are the two binaries, the five crates, and later Application crates. `resolver = "3"`. `[workspace.lints.clippy] all = "deny"`. `laravel-rust` is a workspace dependency. Binaries enable `database-postgres`, `reverb`, and `s3`. Library crates depend on it with `default-features = false, features = ["database"]`, so no crate forces `inertia` on another |
| `rust-toolchain.toml` | new | Pins the installed `1.100.1`. Every crate uses edition `2024` |
| `crates/kernel/Cargo.toml` | new | Depends on `uuid` with the `v7` feature, and on `serde`. No workspace crate and no framework crate. Its dependency list is the proof |
| `crates/platform-contracts/Cargo.toml` | new | Depends on `kernel` only |
| `crates/platform/Cargo.toml`, `crates/platform/build.rs` | new | Depends on `kernel`, `platform-contracts`, and `laravel-rust` with `database`. `build.rs` re-runs when `database/migrations` changes |
| `crates/app-chinook/Cargo.toml`, `crates/app-chinook/build.rs` | new | Depends on `kernel`, `platform-contracts`, and `platform`. No edge to `app-bfi`. Cargo enforces G7 from this file |
| `crates/app-bfi/Cargo.toml`, `crates/app-bfi/build.rs` | new | The same, mirrored. Created as an empty crate so the registry and the isolation matrix have two Applications in Stage 1 |
| `apps/platform/Cargo.toml`, `apps/tenant/Cargo.toml` | new | Binary crates. Each keeps `[lib] name = "app"`, which `#[laravel::test]` and attribute discovery expect. Each sets `mimalloc` as the global allocator |
| `crates/app-chinook/clippy.toml`, `crates/app-bfi/clippy.toml` | new | `disallowed-methods` for `laravel::db::transaction`, `laravel::db::connection`, and `laravel::db::table`. The reason string names CUJ 6 |
| `package.json`, `bunfig.toml` | new | The Bun workspace root. Its members are `apps/*` and `packages/*`. `bunfig.toml` sets `linker = "hoisted"`, because Bun 1.4 installs isolated by default and an Application crate's pages must resolve React from above. The spike of 2026-12-02 set this |
| `packages/portal-ui/package.json`, `packages/portal-ui/tokens/{platform,tenant-admin,application}.css` | new | A Bun workspace package that both binaries' Vite apps import. Three token files from Hallmark's scaffold, one per portal |
| `scripts/roles.sql` | new | Idempotent role bootstrap, run once by hand as the Postgres.app superuser before any migration. Creates `role_migrator`, `role_platform`, `role_tenant`, `role_impersonator`, and `role_auth_bootstrap`. Sets `NOBYPASSRLS` on the four runtime roles, the per-role timeouts, and `plan_cache_mode = force_custom_plan` on `role_tenant`. It grants `CREATEDB` to `role_migrator`, which `refresh_database()` needs for a slot database. Not a migration, because a migration runs as `role_migrator` and cannot create roles |
| `crates/platform/database/migrations/0_platform_0000_create_schemas.rs` | new | Creates schemas `platform`, `chinook`, `bfi`. Grants `CREATE` to `role_migrator` in each and `USAGE` to the runtime roles. It is a migration and not a script, because a slot database is new and only migrations run on it. Its number sorts it before every other migration. An Application's migrations assume their schema exists |
| `apps/platform/.env.example`, `apps/tenant/.env.example` | new | Port `5445`. A block per connection: `DB_PLATFORM_*`, `DB_TENANT_*`, `DB_IMPERSONATOR_*`, `DB_AUTH_*`, `DB_CACHE_*`, `DB_MIGRATOR_*`. One `APP_KEY` per binary. `IMPERSONATION_KEY` in both. `FILESYSTEM_DISK=local` for Phase 1a |
| `.gitignore` | new | Ignores `/target`, `node_modules`, `.video_agent/`, and `build/` except `build/egm_artefacts/`. The design artefacts there are tracked as the record of how the design was reached |

One operator step belongs here too. Two Herd sites are linked to `apps/platform` and `apps/tenant`. The site names in "Two binaries and their guards" are set at this point. Each binary calls `trust_proxies(["127.0.0.1", "::1"])` in `with_middleware`, because Herd proxies the site over loopback. This step comes before any portal page runs, because a page on plain `http://` has no secure-context APIs. On this machine Caddy is the TLS edge for both sites. Its README requires `herd-caddy-reapply --reapply-live` after every `herd restart`. Each reapply replaces Herd's config directory, so the Caddy site list must be regenerated and the Caddy container restarted after it. The reapply must carry the forwarded-scheme patch of the tool, dated 2026-12-03, or the guest redirect says `http` even with `trust_proxies`.

**Verification for Stage 1:** `cargo build --workspace` succeeds. `cargo clippy --workspace --all-targets -- -D warnings` passes. `cargo test --workspace` runs zero tests and exits zero. A planted `laravel::db::transaction` call in `crates/app-chinook` fails clippy and prints the reason string.

### 13.2. 🧱 Stage 2: Database roles and the lease runner

The security foundation. Everything after this depends on a lease being the only way to reach the database.

| File | Kind | What and why |
| --- | --- | --- |
| `apps/tenant/src/config/database.rs` | new | Connections `pgsql_tenant`, `pgsql_impersonator`, `pgsql_auth`, `pgsql_cache`, and `pgsql_migrator`. Each names its role's credentials. `pgsql_migrator` initializes with `SET search_path TO public, platform, chinook, bfi`, so `drop_all()` reaches every schema. `pgsql_cache` is a separate pool with no transaction wrapper |
| `apps/platform/src/config/database.rs` | new | Connections `pgsql_platform`, `pgsql_auth`, and `pgsql_cache` |
| `crates/platform/src/tenancy/lease/scope.rs` | new | `Scope`: the `TenantId`, the `ActorId`, and an optional `ApplicationId` that a lease binds |
| `crates/platform/src/tenancy/lease/read_lease.rs` | new | `ReadLease<TApp>`. Holds the scope and the write capability it does not have. Constructed only by the runner |
| `crates/platform/src/tenancy/lease/write_lease.rs` | new | `WriteLease<TApp>`. The same shape, plus `LeaseId` and the write capability that ports such as `AssetStore::store` require. A separate type, so a read path cannot be handed to a command handler |
| `crates/platform/src/tenancy/lease/tenant_scope_lease.rs` | new | For the Tenant Admin Portal. Carries a Tenant and an Actor with no Application |
| `crates/platform/src/tenancy/lease/runner.rs` | new | The single entry point. `LeaseRunner::read`, `::write`, and `::tenant_scope` take a connection, open the transaction on it, run the first statements, call the closure, and commit. Production passes the named connection `pgsql_tenant`. Any error maps to `Result::Err` |
| `crates/platform/src/tenancy/lease/hygiene.rs` | new | Measures each lease and logs a warning above 50 ms, with the role and the portal |
| `crates/platform/src/tenancy/platform_scope.rs` | new | For the Platform Portal. Opens no tenant transaction and sets no tenant setting, because the platform connection's grants are the scope. Gives Platform code a symmetric entry point |
| `crates/platform/src/tenancy/macros.rs` | new | `tenant_table!` and `platform_table!`. Emit the two keys, `uuid_extract_version` check, `tenant_id`, composite foreign keys, `ENABLE` and `FORCE ROW LEVEL SECURITY`, the policy, and the grants, as raw SQL. The only place that spells a key or a policy, and the only place that grants on a tenant-owned table. Every policy call is a scalar subquery, `(SELECT platform.application_rows_visible('<application>'))`, so the planner runs it once per statement |
| `crates/platform/database/migrations/0_platform_0001_create_enter_scope_functions.rs` | new | `SECURITY DEFINER` functions `platform.enter_tenant_scope(tenant bigint, application text, actor uuid)` and `platform.current_tenant()`. The first writes each setting with `set_config(..., true)`. The second is `STABLE`, reads `current_setting('app.tenant_id', true)`, and raises an exception naming the setting when it is `NULL` or empty. `search_path` is pinned. `EXECUTE` is granted to `role_tenant` only. PostgreSQL still lets `role_migrator` run the function, because an owner may always run its own function |
| `apps/tenant/src/testing.rs` | new | `test_app()` and `role_connection(role)`. `test_app()` calls the framework's `refresh_database()` for the migrator connection. `role_connection` runs in the test body. It asks the default connection for the slot's name and calls `DatabaseManager::connect` with that name in the URL. It returns an ordinary connection. `test_app()` cannot do this, because the framework calls it before the test body |
| `apps/tenant/tests/tenancy/missing_context_fails_loud.rs` | new | CUJ 6. Connects as `role_tenant`, opens no lease, queries a tenant table, and asserts an error naming `app.tenant_id`. It does so on a connection that never ran a lease and on one that did |

**Verification for Stage 2:** As `role_tenant` without a lease, a `SELECT` on a tenant table raises an error. Within a `ReadLease` the same query succeeds and `current_setting('app.tenant_id')` equals the lease's Tenant. After the lease closes, the setting is empty on the same connection. All three are asserted in `missing_context_fails_loud`. A `ReadLease` rejects a write with a PostgreSQL error.

### 13.3. 🧱 Stage 3: Identity and Dual-Key

| File | Kind | What and why |
| --- | --- | --- |
| `crates/kernel/src/ids/uuid7.rs` | new | `Uuid7`, a newtype over a checked v7 UUID string. Its constructor rejects any other version |
| `crates/kernel/src/ids/{tenant_id,application_id,actor_id,lease_id}.rs` | new | Typed identifiers, each wrapping a `Uuid7`. Distinct types, so a `TenantId` cannot be passed where an `ApplicationId` is expected |
| `crates/platform/src/models/{identity,tenant,tenant_membership,platform_operator,tenant_epoch}.rs` | new | One file per model, holding the model, its factory, and its policy, as the framework's convention asks. `#[key]` sits on `id`. `uuid` is `#[default]`, so the database default fills it when a seeder leaves it out |
| `crates/platform/database/migrations/0_platform_0002_create_identity.rs` | new | `platform.identities`, `platform.platform_operators`, `platform.tenants`, `platform.tenant_memberships`, `platform.tenant_epochs`, written with `platform_table!`. `tenant_epochs.tenant_epoch` is `BIGINT NOT NULL DEFAULT 1` |
| `crates/platform/database/migrations/0_platform_0003_create_epoch_triggers.rs` | new | Triggers on `tenant_epochs` and `tenant_memberships` that increment the counter and run `NOTIFY`. They fire inside the writing transaction, so a rollback does not increment |
| `crates/platform/database/migrations/0_platform_0004_grant_auth_bootstrap.rs` | new | `SELECT` on the identity columns of the four key tables for `role_auth_bootstrap`, and a `FOR SELECT TO role_auth_bootstrap USING (true)` policy on each. The tables are `FORCE ROW LEVEL SECURITY`, so the grants alone read zero rows. The spike measured this on 2026-12-03 |
| `crates/platform/database/migrations/0_platform_0005_create_framework_tables.rs` | new | Session, queue, failed-job, and cache tables with the per-binary prefixes. `role_platform` receives DML on the `platform_*` ones and `role_tenant` on the `tenant_*` ones |
| `apps/tenant/tests/identity/dual_key.rs` | new | A model created through the framework yields a `uuid` that `uuid_extract_version` reports as 7. A row inserted with a v4 `uuid` by raw SQL fails the check constraint. A row inserted with an explicit `id` fails, because the identity column is `GENERATED ALWAYS` |
| `apps/tenant/tests/identity/epoch_trigger.rs` | new | An Entitlement change increments `tenant_epoch` by one. A membership role change increments that row's `principal_epoch` and no other. A rolled-back change increments nothing |

**Verification for Stage 3:** `dual_key` and `epoch_trigger` pass as `role_tenant` and `role_platform`.

### 13.4. 🧱 Stage 4: Subscriptions, Entitlements, and the Application catalog

| File | Kind | What and why |
| --- | --- | --- |
| `crates/platform/src/domain/subscriptions/{plan,subscription,entitlement,subscription_state,entitlement_ledger_entry,change_entitlement}.rs` | new | The entities. `Entitlement` holds a `TenantId`, an `ApplicationId`, and a validity range whose upper bound may be open. The open bound is a value, not a `None`. `ChangeEntitlement` requires a reason code |
| `crates/platform/src/application/subscriptions/change_entitlement_handler.rs` | new | Requires a `PlatformScope`. Writes the ledger entry and the Entitlement range in one transaction on the platform connection |
| `crates/platform-contracts/src/billing_gateway.rs`, `crates/platform/src/application/subscriptions/internal_billing_gateway.rs` | new | The port, one method `synchronise(TenantId)`, and its single v1 implementation. It reads the ledger and returns it unchanged. It exists so the port has a concrete class |
| `crates/platform/database/migrations/0_platform_0006_create_subscriptions.rs` | new | `platform.plans`, `plan_applications`, `subscriptions`, `subscription_state_transitions`, `entitlements`, `entitlement_ledger`. `validity` is `tstzrange NOT NULL`. An exclusion constraint with `btree_gist` on `(tenant_id, application_id, validity)` prevents two overlapping Entitlements for one pair, history included. It has no predicate, because PostgreSQL rejects `now()` in an index predicate. Both are raw SQL. The ledger has an `INSERT`-only grant and a trigger that rejects the other two statements |
| `crates/platform/database/migrations/0_platform_0007_create_entitlement_is_open.rs` | new | `STABLE SECURITY DEFINER` function `platform.entitlement_is_open(tenant bigint, application text)`. Reads `platform.entitlements` for a row whose `validity @> now()`. `EXECUTE` is granted to `role_tenant` and `role_impersonator` |
| `crates/platform/database/migrations/0_platform_0008_create_applications.rs` | new | `platform.applications` with `id`, `uuid`, `slug`, `schema_name`, and `storage_prefix`. A unique constraint on `slug`. An Application's own migration inserts its row |
| `crates/platform/src/application/applications/catalog.rs` | new | `ApplicationCatalog`, which reads `platform.applications`. The platform binary lists Applications from this table and links no Application crate |
| `crates/platform/src/console/catalog_verify.rs` | new | `catalog:verify`. Compares the catalog table with the registry and exits non-zero on any difference in slug or `uuid` |
| `apps/platform/src/http/handlers/{plans,subscriptions,tenants}.rs` | new | Platform Portal handlers, following the resource-oriented convention `index`, `show`, `create`, `store`, `edit`, `update`. `subscriptions` holds the action that disables an Application for a Tenant, which calls `change_entitlement_handler` |
| `apps/platform/resources/js/pages/{Plans,Subscriptions,Tenants}/*.tsx` | new | The Platform Portal pages over the portal kit |
| `apps/platform/tests/subscriptions/entitlement_lifecycle.rs` | new | CUJ 1, platform side. Disabling writes one ledger entry, increments `tenant_epoch`, and leaves Application row counts unchanged |
| `apps/platform/tests/subscriptions/exclusion_constraint.rs` | new | A second open Entitlement for the same Tenant and Application fails at insert |
| `apps/platform/tests/subscriptions/ledger_append_only.rs` | new | An `UPDATE` or a `DELETE` on the ledger raises an error as `role_platform` |

**Verification for Stage 4:** The three tests pass. `catalog:verify` exits zero after seeding and non-zero after a deliberate registry edit.

### 13.5. 🧱 Stage 5: Application Contract, impersonation, and the policy function

The Platform-side pieces that every Application depends on. No Application tables exist yet.

| File | Kind | What and why |
| --- | --- | --- |
| `crates/platform-contracts/src/application_marker.rs` | new | `ApplicationMarker`, implemented once per Application for a unit type such as `Chinook`. It carries `SLUG`, `SCHEMA`, and the manifest `UUID` as constants. `EntitledLease<TApp>` is generic over it |
| `crates/platform-contracts/src/application_contract.rs` | new | The trait an Application implements. `manifest()` and `contribution()`. No method receives a request, a router, or a connection |
| `crates/platform-contracts/src/application_manifest.rs` | new | The hard-coded UUIDv7, slug, schema name, storage prefix, permission prefix, and migration path |
| `crates/platform-contracts/src/portal_contribution.rs` | new | Lists the Application's `routes` function, its navigation items, the root of its Inertia pages, and its reference tables. The Platform applies these itself. No method receives a panel or a connection |
| `crates/platform-contracts/src/{hooks,asset_store}.rs` | new | The `EnableTenant` and `PurgeTenant` hooks, with default no-op methods. `AssetStore`, whose `store` takes `&WriteLease<TApp>` and whose `preview_url` takes any lease |
| `crates/platform/src/portal/contribution.rs` | new | The one place contributions reach a router. Loops over the registry and calls each `routes` function |
| `crates/platform/src/application/applications/registry.rs` | new | The in-memory list of installed Applications, one line each. It lives in `apps/tenant/src/app.rs`, and it is the one line CUJ 11 allows |
| `crates/platform/database/migrations/0_platform_0009_create_impersonation.rs` | new | `platform.impersonation_grants` with `operator_id`, `tenant_id`, an array of `application_id`, `reason_code`, and `expires_at NOT NULL`. A revoked grant is a row in `platform.impersonation_revocations`, not a nullable column. Function `platform.impersonation_allows(grant_id bigint, tenant bigint, application text)` checks expiry against `now()`. The parameter is not named `grant`, which is a reserved word in PostgreSQL |
| `crates/platform/database/migrations/0_platform_0010_create_application_rows_visible.rs` | new | `STABLE SECURITY DEFINER` function `platform.application_rows_visible(application text)`. It ORs the Tenant clause with the impersonation clause. `search_path` is pinned. `EXECUTE` is granted to `role_tenant` and `role_impersonator`. It is the only function an Application policy calls, and a policy calls it as a scalar subquery, so it runs once per statement |
| `crates/platform/database/migrations/0_platform_0011_create_assert_application_isolated.rs` | new | The schema guard, `platform.assert_application_isolated(schema text, reference_tables text[])`. One aggregated error lists every unmet condition by table |
| `crates/platform/database/migrations/0_platform_0013_admit_definer_owner.rs` | new | `FOR SELECT TO role_migrator USING (true)` policies on `platform.entitlements`, `platform.impersonation_grants`, and `platform.impersonation_revocations`. The `SECURITY DEFINER` functions read through `role_migrator`, and `FORCE ROW LEVEL SECURITY` binds it. Without these the Entitlement is never open and no grant is ever allowed. All three tables need the policy, or a revoked grant passes. The spike of 2026-12-03 measured both directions |
| `crates/platform/src/tenancy/impersonation/handoff_token.rs` | new | Signs and verifies the cross-binary token with `IMPERSONATION_KEY`. It names the grant, the Operator, the Tenant, the Applications, and an expiry no later than the grant's own |
| `apps/platform/src/http/handlers/support/start_support_session.rs` | new | Mints a grant valid for at most thirty minutes and returns the tenant-site URL that carries the handoff token. Requires a `PlatformScope` |
| `apps/platform/resources/js/pages/Support/StartSupportSession.tsx` | new | The page an Operator uses to open a support session |
| `crates/platform/src/tenancy/impersonation/support_middleware.rs` | new | On the tenant binary. Verifies the handoff token, then opens a `ReadLease` on `pgsql_impersonator` with `app.impersonation_grant_id` set |
| `apps/tenant/tests/impersonation/grant_is_time_bounded.rs` | new | A grant reads rows before `expires_at` and none after |

**Verification for Stage 5:** `grant_is_time_bounded` passes once Stage 6 supplies Application tables to read. Before that, the migrations run and the functions exist.

### 13.6. 🧱 Stage 6: Chinook schema, RLS, the schema guard, and isolation tests

Chinook's tables, the policy on each, and the tests that prove isolation. The isolation tests are generated from the registry, so the same files cover BFI when it arrives. Chinook's migrations are numbered `1_chinook_*`. Migrations run in file-stem order, so `0_platform_*` runs first.

| File | Kind | What and why |
| --- | --- | --- |
| `crates/app-chinook/src/{lib.rs,chinook.rs,chinook_application.rs,chinook_service_provider.rs}` | new | The marker type, the `ApplicationContract` implementation with a constant manifest UUID, and the `ServiceProvider` that calls `config.discover`, `app.discover`, and registers its migrations. Slug `chinook`, schema `chinook` |
| `crates/app-chinook/database/migrations/1_chinook_0001_create_reference_tables.rs` | new | `chinook.genres` and `chinook.media_types`. Shared reference: no `tenant_id`, readable by `role_tenant`, writable by `role_platform`. Ends with a call to the schema guard |
| `crates/app-chinook/database/migrations/1_chinook_0002_create_catalogue.rs` | new | `chinook.artists`, `albums`, `tracks`, `playlists`, `playlist_tracks`, `track_composers`, each from `tenant_table!`. `bytes` and `unit_price` are `BIGINT` minor units with a currency code, not `NUMERIC`. Ends with a call to the schema guard |
| `crates/app-chinook/database/migrations/1_chinook_0003_create_customers_and_invoices.rs` | new | `chinook.customers`, `customer_companies`, `customer_faxes`, `customer_regions`, `employees`, `employee_reporting_lines`, `invoices`, `invoice_billing_regions`, `invoice_lines`. The fact tables hold what the source stored as `NULL`. Ends with a call to the schema guard |
| `crates/app-chinook/database/migrations/1_chinook_0004_insert_catalog_row.rs` | new | Inserts the Application's row into `platform.applications`. Its only `platform.*` write, and it is an insert of its own row |
| `crates/app-chinook/database/migrations/1_chinook_0005_seed_for_matrix.rs` | new | Creates two seed Tenants and assigns each a copy of the catalogue. The isolation matrix then has real rows in two Tenants from the first run. The full Chinook import is Stage 12 |
| `crates/platform/src/console/rls_verify.rs` | new | `rls:verify`. Runs the schema guard for every Application schema and exits non-zero on any gap. It also checks that each table a `SECURITY DEFINER` function reads carries the policy for `role_migrator`. Also run at boot by the readiness check |
| `apps/tenant/tests/architecture/crate_isolation.rs` | new | Reads `cargo metadata`. Asserts that no Application crate depends on another, and that `apps/platform` depends on no Application crate |
| `apps/tenant/tests/architecture/foreign_keys_point_inward.rs` | new | Queries `pg_constraint`. Asserts every foreign key from an Application schema resolves to the same schema or to `platform`, and none from `platform` resolves to an Application schema |
| `apps/tenant/tests/architecture/no_nullable_column.rs` | new | Queries `information_schema.columns`. Asserts no column in any schema is nullable |
| `apps/tenant/tests/architecture/every_tenant_table_has_forced_rls.rs` | new | Queries `pg_class`. For every table in every Application schema, `relrowsecurity` and `relforcerowsecurity` are both true. A newly added table without a policy fails this test |
| `apps/tenant/tests/isolation/tenant_isolation_matrix.rs` | new | Generated from the registry. For every pair of Tenants and every Application, a Tenant that holds only Application A reads zero rows of Application B. Covers CUJ 3 and CUJ 11 |
| `apps/tenant/tests/isolation/revocation_blocks_at_database.rs` | new | Closes an Entitlement, then runs a `SELECT` in a fresh lease. Asserts zero rows and that `entitlement_is_open` returned false, so the result is explained rather than mysterious |
| `apps/tenant/tests/isolation/entitlement_check_evaluates_once.rs` | new | The measurement half of the PG spike. Captures `EXPLAIN (ANALYZE, BUFFERS)` for a join across two large Chinook tables and asserts the Entitlement function appears as an InitPlan, not once per row |
| `apps/tenant/tests/isolation/impersonation.rs` | new | A grant scoped to one Tenant and one Application reads that Application's rows, cannot read another Application's, cannot write, and stops working after `expires_at` |

**Verification for Stage 6:** The isolation matrix passes for two Tenants and two Applications. The four architecture tests pass. `entitlement_check_evaluates_once` passes, or it names the per-row evaluation and the projection swap in the RLS section is triggered.

### 13.7. 🧱 Stage 7: RBAC and the `EntitledLease`

| File | Kind | What and why |
| --- | --- | --- |
| `crates/platform/database/migrations/0_platform_0014_create_rbac.rs` | new | `platform.roles`, `permissions`, `platform_role_assignments`, `tenant_role_assignments`, `tenant_application_role_assignments`. Every column `NOT NULL`. `tenant_application_role_assignments.application_id` is `NOT NULL`, which is the difference from a nullable scope column. `platform.job_outcomes` is created here too, writable by `role_tenant` |
| `crates/platform/src/domain/access/{role,permission,access_scope}.rs` | new | `AccessScope` is a closed enum: `platform`, `tenant`, `tenant_application`. `Permission` carries an Application prefix, so `chinook.album.edit` and `bfi.film.edit` are distinct |
| `crates/platform/src/domain/access/grant_validator.rs` | new | The "thymic" check. Given the grantor's assignments and a proposed assignment, returns `Result`. It rejects any assignment whose scope exceeds the grantor's, and any that attaches a `platform` permission to a tenant-scoped role. Makes CUJ 10 true |
| `crates/platform/src/application/access/assign_role.rs` | new | Requires a `TenantScopeLease` or a `PlatformScope` according to the scope being granted. Calls `grant_validator` before writing |
| `crates/platform/src/application/access/permission_resolver.rs` | new | The one evaluator. Given a membership and an Application, returns the set of effective permissions. Reads the assignment tables on every call and holds no cache handle |
| `crates/platform/src/tenancy/entitlement/entitled_lease.rs` | new | `EntitledLease<TApp>`. `pub` type, `pub(crate)` constructor. Wraps a `WriteLease<TApp>` or a `ReadLease<TApp>`, the Tenant, the Application, the Actor, and the resolved permissions. Two `compile_fail` doctests in this file prove the seal |
| `crates/platform/src/tenancy/entitlement/entitlement_gate.rs` | new | The only code that builds an `EntitledLease`. `within_lease(scope, probe, open, f)`. Opens the lease, calls `entitlement_is_open`, and returns `Err(EntitlementDenied)` without running `f` when it is not |
| `crates/platform/src/tenancy/entitlement/entitlement_denied.rs` | new | The typed error. Carries the Tenant, the Application, and a correlation identifier, so a refusal can be traced |
| `crates/platform/src/http/middleware/entitlement_middleware.rs` | new | Runs the Entitlement check before any Application handler. A denial renders the explicit not-entitled page from CUJ 2, never an empty table or a 404 |
| `crates/platform/src/http/middleware/records_refusal.rs` | new | Writes a refusal record with the request's structured context. Called from the middleware, the policy, and the epoch middleware, so all three leave the same shape of evidence |
| `apps/tenant/src/http/handlers/admin/{members,roles}.rs`, `apps/tenant/resources/js/pages/Admin/{Members,Roles}/*.tsx` | new | Tenant Admin Portal pages for memberships and roles. The role form calls `assign_role` |
| `apps/tenant/tests/access/grant_validator.rs` | new | CUJ 10, grant side. A Tenant Administrator cannot create a `platform`-scoped assignment or attach a `platform` permission to a tenant role |
| `apps/tenant/tests/access/per_application_roles.rs` | new | CUJ 9. A Member who is `CatalogEditor` in Chinook and `Viewer` in BFI can edit a Chinook album and cannot edit a BFI film |
| `apps/tenant/tests/access/gate_denies_without_entitlement.rs` | new | `within_lease` returns `Err(EntitlementDenied)` for an unentitled Tenant and never runs the closure |
| `apps/platform/tests/access/tenant_admin_cannot_reach_platform.rs` | new | CUJ 10, cookie side. A request to `/platform/tenants` with a session cookie minted by the tenant binary is treated as a guest |

**Verification for Stage 7:** The five tests pass. The two `compile_fail` doctests fail to compile for the stated reason. Clippy reports no `disallowed-methods` violation.

### 13.8. 🧱 Stage 8: The kernel crate

What Rust lacks and nothing more. The type-inference gate of the PHP design is gone, because the compiler now enforces what a static-analysis rule used to check.

| File | Kind | What and why |
| --- | --- | --- |
| `crates/kernel/src/lib.rs` | new | Re-exports `Validation`, `NonEmptyVec`, and the identifiers. No `extern crate laravel` |
| `crates/kernel/src/validation.rs` | new | `Validation<E, T>`. `success`, `failure(NonEmptyVec<E>)`, `map`, `and_then`, and `zip`. `zip` accumulates errors instead of stopping at the first, which is what row and form decoding need |
| `crates/kernel/src/non_empty_vec.rs` | new | `NonEmptyVec<T>`. Constructible only through `try_from(Vec<T>)` or `of(head, tail)`, so the type carries its own guarantee |
| `crates/kernel/tests/validation_laws.rs` | new | Identity and associativity for `Validation`. `zip` of two failures holds both error lists, in order |
| `crates/kernel/tests/non_empty_vec.rs` | new | The empty vector is rejected. The head is always present. Iteration and `FromIterator` collect into a `Result` |

**Verification for Stage 8:** Both test files pass. `cargo tree -p kernel` lists no workspace crate and no framework crate.

### 13.9. 🧱 Stage 9: Null-boundary decoders

| File | Kind | What and why |
| --- | --- | --- |
| `crates/platform/src/infrastructure/decoding/row_decoder.rs` | new | The `RowDecoder` trait. Turns a model row and its fact-table rows into a `Validation` of a Domain entity. A missing or mistyped field is an accumulated error, never a blank value |
| `crates/platform/src/infrastructure/decoding/form_decoder.rs` | new | The `FormDecoder` trait. Turns a typed input into a `Validation` of a command, after the framework's rules have run. An empty input becomes a typed error or an absent optional field |
| `crates/platform/src/infrastructure/decoding/validation_error.rs` | new | The error type. Carries a field name and a reason. The handler maps it to an error bag entry by field name |
| `crates/app-chinook/src/infrastructure/decoding/{album_row,track_row,invoice_row,album_form,track_form}.rs` | new | One decoder per aggregate root and per form. Child entities are decoded by their own decoder and composed through `Validation::zip` |
| `apps/tenant/tests/decoding/row_decoder.rs` | new | A row with a missing field yields `failure` naming the field. It never yields a blank field on the entity |
| `apps/tenant/tests/decoding/form_decoder.rs` | new | An empty form input yields a typed error or an absent optional field, never a blank value in the resulting command |

**Verification for Stage 9:** Both tests pass. No Domain struct in any Application crate has a field that means "not filled in".

### 13.10. 🧱 Stage 10: The two portals and the epoch binding

| File | Kind | What and why |
| --- | --- | --- |
| `apps/platform/src/{main.rs,app.rs,routes/web.rs,http/middleware/handle_inertia_requests.rs}` | new | The platform binary. Its one session guard over `PlatformOperator`, its `APP_KEY`, its provider list, and the `web` middleware stack with Inertia appended |
| `apps/platform/resources/js/{layouts/platform.tsx,pages/Login/index.tsx,pages/Dashboard/index.tsx}` | new | The Platform Portal shell and its first pages, over the `platform` token file |
| `apps/tenant/src/{main.rs,app.rs}` | new | The tenant binary. Its one session guard over `Identity`. `with_providers` lists the registry: `ChinookServiceProvider`, `BfiServiceProvider`, one line each. This is the only file outside an Application crate that names it |
| `apps/tenant/src/routes/{web.rs,application.rs,support.rs,channels.rs}` | new | `web` holds `/`, the login hub, and the two portals' shared middleware. `application` calls `apply_contributions` so each Application's `routes` function runs. `support` holds the read-only impersonation routes. `channels` authorises the epoch channel |
| `apps/tenant/src/http/middleware/{resolve_tenant.rs,epoch_middleware.rs,attach_request_context.rs}` | new | `resolve_tenant` reads `{tenant}` and stores the `TenantId` in `laravel::context`. `epoch_middleware` verifies `X-SaaSamples-Epoch` before any handler, reading it as `x-saasamples-epoch` because header names arrive lower-cased. `attach_request_context` adds the structured context to the tracing span |
| `apps/tenant/src/http/handlers/epoch/{status.rs,reconnect.rs}` | new | The poll endpoint and the Reconnect endpoint. Both are exempt from the drift check. Neither writes Tenant data |
| `apps/tenant/resources/js/{layouts/tenant-admin.tsx,layouts/application.tsx,pages/LoginHub/index.tsx,app.tsx}` | new | The two tenant portals' shells over their token files, the `/` login hub, and `createInertiaApp` with the resolver that globs every crate's pages folder |
| `crates/platform/src/tenancy/epoch/{epoch_token.rs,epoch_guard.rs}` | new | `EpochToken::sign(tenant, portal, actor, tenant_epoch, principal_epoch)` and `verify`. `EpochGuard` compares a token with the live values and returns `Proceed`, `Replay`, or `Drift` |
| `crates/platform/src/http/{epoch_drift_response.rs,not_entitled_page.rs,disabled_application_page.rs}` | new | The `409` JSON body with no `X-Inertia-Location`. The explicit page from CUJ 2, which names the Application and is not a 404. The page read-only visits are sent to on a mismatch |
| `packages/portal-ui/src/{DataTable,SortHeader,Form,FormField,ErrorAnnouncer,Dialog,RevocationDialog,PortalLayout,PanelSwitcher,Notifier}.tsx` | new | The portal kit from the table in "The portal kit". `RevocationDialog` is the block-and-preserve modal, with Reconnect and Leave |
| `packages/portal-ui/src/epoch/{useEpoch.ts,pollWithJitter.ts,epochInterceptor.ts}` | new | The client half. Attaches the token to every Inertia request. Compares the epochs on each response and resets the timer. In Phase 1b `useEpoch.ts` also calls the poll on the three event triggers. It cancels the router's `httpException` event and opens `RevocationDialog` on a `409` whose body says `epoch_drift` |
| `apps/tenant/tests/epoch/replayed_token_is_rejected.rs` | new | CUJ 4, server side. A token signed at an old epoch is rejected with `409` before any Chinook query. Asserted through the `db::listen` log, which contains no `chinook` table |
| `apps/tenant/tests/epoch/reconnect_resigns.rs` | new | After a Reconnect, the next request with the new token succeeds |
| `apps/tenant/tests/epoch/cross_tenant_replay_is_rejected.rs` | new | A token signed for Tenant A sent in a session for Tenant B is rejected |
| `apps/tenant/tests/portal/login_hub.rs`, `apps/platform/tests/portal/login.rs` | new | A Member of two Tenants sees both on the hub. An Operator signs in on the platform site. A Member cannot |

**Verification for Stage 10:** The five tests pass. The spike "Laravel Rust Portals and Epoch" ran on 2026-12-02 and settled the client half. A `409` raises `httpException`, not `error`, and opens the modal without a reload. A reconnect keeps the form state.

### 13.11. 🧱 Stage 11: Chinook Domain, Inertia surface, and the queue envelope

| File | Kind | What and why |
| --- | --- | --- |
| `crates/app-chinook/src/domain/{album,track,artist,playlist,customer,invoice,invoice_line}.rs` | new | The entities. Every field is a value, an `Option<T>` that means a fact is absent, or a fact-table type. Each carries its `Uuid7`, so it is fully identified before persistence. `Invoice` holds a `NonEmptyVec<InvoiceLine>`, so an invoice with no lines is unrepresentable |
| `crates/app-chinook/src/domain/money.rs` | new | Minor units as `BIGINT` plus a currency code. Replaces `NUMERIC(10,2)` |
| `crates/app-chinook/src/models/*.rs` | new | One file per model, each holding its factory and its `#[policy]` block. Policies call `PermissionResolver` for the Application |
| `crates/app-chinook/src/catalogue/{create_album,update_album,create_track,list_albums,list_tracks}.rs` | new | Command and query handlers. Each takes an `EntitledLease<Chinook>` as its first parameter |
| `crates/app-chinook/src/invoicing/create_invoice.rs` | new | Writes the invoice and its lines in one `WriteLease` |
| `crates/app-chinook/src/preview/issue_preview_url.rs` | new | Mints a short-lived audio preview URL through `AssetStore::preview_url`. In Phase 1a the store is the local disk |
| `crates/app-chinook/resources/js/pages/Chinook/**/*.tsx`, `crates/app-chinook/resources/js/widgets/CatalogueOverview.tsx` | new | The Application Portal pages for albums, tracks, artists, playlists, customers, and invoices, and the dashboard widget. One folder per aggregate, `Index`, `Show`, and `Edit` in each. All sit inside the crate, and the tenant resolver finds them |
| `crates/app-chinook/src/chinook_permissions.rs`, `crates/app-chinook/database/migrations/1_chinook_0006_seed_permissions.rs` | new | The Application's permission list, prefixed `chinook.`. Its migration inserts the catalog into `platform.permissions`, on its own prefixed rows only |
| `crates/platform/src/tenancy/jobs/carries_tenant_context.rs` | new | The trait every tenant-scoped job implements. Supplies `tenant_uuid`, `application_slug`, `actor_uuid`, and both epochs at enqueue time |
| `crates/platform/src/tenancy/jobs/restore_tenant_context.rs` | new | `#[laravel::queue::middleware]`. Opens a lease and checks the Entitlement before `next`. On revocation it writes the `platform.job_outcomes` row and calls `attempt.delete()` |
| `crates/platform/src/tenancy/jobs/job_outcome.rs` | new | The terminal outcome enum. `EntitlementRevoked` carries the Tenant and the reason |
| `crates/app-chinook/src/catalogue/export_catalogue_job.rs` | new | Implements `CarriesTenantContext`. The large export used by CUJ 5 |
| `crates/app-chinook/src/catalogue/export_catalogue_workflow.rs` | new | `#[workflow]`. The same export as checkpointed steps, each opening its own lease |
| `crates/platform/src/tenancy/lease/table_query.rs` | new | The helper a list handler calls, so a table query is one call inside a `ReadLease` with an allow-listed sort key |
| `apps/tenant/tests/chinook/create_album.rs` | new | An entitled Member with `chinook.album.create` creates an album. A Member without the permission is refused. An unentitled Tenant never reaches the handler |
| `apps/tenant/tests/chinook/invoice_requires_lines.rs` | new | An invoice with an empty line list is rejected before the handler. `NonEmptyVec<InvoiceLine>` cannot be built empty |
| `apps/tenant/tests/jobs/job_outliving_entitlement.rs` | new | CUJ 5. A queued job whose Entitlement was revoked writes `EntitlementRevoked`, is not retried, does not appear in `failed_jobs`, and queried no Chinook table |

**Verification for Stage 11:** The three tests pass. Every Chinook handler's first parameter is an `EntitledLease<Chinook>`, which the compiler checks at every call site.

### 13.12. 🧱 Stage 12: Cache, storage, Reverb, and the Chinook import

Phase 1a closes at the end of this stage, except for the RustFS and Reverb rows, which are Phase 1b.

| File | Kind | What and why |
| --- | --- | --- |
| `apps/platform/src/config/cache.rs`, `apps/tenant/src/config/cache.rs` | new | `DatabaseStore` on `pgsql_cache`, values in `public.cache` and locks in `public.cache_locks`. No `redis` feature is enabled anywhere |
| `crates/platform/database/migrations/0_platform_0015_split_cache_tables.rs` | new | Runs `ALTER TABLE public.cache SET UNLOGGED` with `fillfactor = 70` and tuned autovacuum. Leaves `cache_locks` and every framework table logged |
| `crates/platform/src/cache/scoped_cache_key.rs` | new | Built only from a `TenantId`, both epochs, and a purpose string. A raw string cache key cannot be built in an Application crate, because the cache handle is not reachable there |
| `crates/platform/src/console/sweep_stale_epochs.rs` | new | A scheduled command that removes entries whose key carries an epoch older than the live one |
| `crates/platform/src/infrastructure/assets/local_asset_store.rs` | new | Phase 1a implementation. Writes under `storage/app/media/tenants/{tenant_uuid}/{application_slug}/`, the same key shape RustFS uses |
| `crates/platform/src/infrastructure/assets/rust_fs_asset_store.rs` | new | Phase 1b implementation. Same methods. The `media` disk sets endpoint, path-style, and public host to `https://rustfs.herd.test`, and `storage::temporary_url` uses that client |
| `apps/tenant/src/config/filesystems.rs` | new | A `media` disk on `local` for Phase 1a. Phase 1b changes the driver to `s3` and nothing else |
| `crates/platform/src/broadcasting/entitlement_changed.rs` | new | `#[derive(Event)]` with `#[event(broadcast(private = "tenant-epoch.{tenant_uuid}"))]`. Carries the Tenant and the new epochs. Publishing waits for commit |
| `apps/tenant/src/routes/channels.rs` | extend | Authorises the epoch channel. Requires a live membership of that Tenant, checked on subscribe |
| `apps/platform/src/console/listen_for_epoch_change.rs` | new | A `PgListener` worker on `tenant_epoch`. On a notification it dispatches `EntitlementChanged`, which reaches open tabs through Reverb. Created in Phase 1b |
| `apps/tenant/package.json` | extend | Phase 1b. Raises `@inertiajs/react` to `3.11` or later and adds `@laravel/echo-react`, `laravel-echo`, and `pusher-js`, so the `epoch` prop can be `.live()` |
| `packages/portal-ui/src/epoch/useEpoch.ts` | extend | Phase 1b. Adds the three event triggers of R11. It calls the poll when the socket reconnects, when the tab becomes visible, and when the Pusher connection leaves `connected`. It binds to `pusher.connection.bind('state_change')`. The spike of 2026-12-02 recorded the names |
| `crates/app-chinook/database/seeders/{chinook_seeder.rs,chinook_source_parser.rs}` | new | Imports Chinook v1.4.5. Assigns every row to a seed Tenant, fills the Dual-Key columns, and splits the source's blank columns into the fact tables. Idempotent on re-run. The parser is apart from the seeder, so it is unit-testable without a database |
| `apps/tenant/tests/cache/locks_survive_cache_loss.rs` | new | CUJ 12. Truncates `cache` and asserts a held lock in `cache_locks` is still held |
| `apps/tenant/tests/cache/no_cached_decisions.rs` | new | `EntitlementGate` and `PermissionResolver` hold no cache handle. Asserted by constructing both without a cache and running them |
| `apps/tenant/tests/assets/asset_key_shape.rs` | new | An asset stored for Tenant A has a key under A's prefix. `preview_url` requires an open Entitlement |
| `apps/platform/tests/broadcasting/dispatches_after_commit.rs` | new | `EntitlementChanged` is not dispatched when the enclosing transaction rolls back |
| `apps/tenant/tests/chinook/seed_counts.rs` | new | After the import: 347 albums, 3,503 tracks, 412 invoices, 2,240 invoice lines, 2,526 rows in `track_composers`, 7 in `employee_reporting_lines`. The counts come from the source research ticket |

**Verification for Stage 12:** The five tests pass. Phase 1a is complete when they do, with RustFS and Reverb still unwired. Phase 1b is the `RustFsAssetStore` file, the `PgListener` worker, the channel route, the `package.json` row, and the `useEpoch.ts` row.

### 13.13. 🧱 Stage 13: Observability, the diagnostic commands, and the pool canary

| File | Kind | What and why |
| --- | --- | --- |
| `crates/platform/src/observability/request_context.rs` | new | `correlation_id`, `portal`, `actor_uuid`, `access_scope`, `tenant_uuid`, `application_slug`, `database_role`, and `lease_open`, stored in `laravel::context` and attached to the tracing span |
| `crates/platform/src/observability/refusal_record.rs` | new | The refusal type written by `records_refusal`. Carries the context and the layer that refused: `policy`, `epoch_middleware`, or `entitlement_gate` |
| `crates/platform/src/observability/explain_access.rs` | new | The logic behind `access:diagnose`. Given a Member, a Tenant, and an Application, returns each layer's verdict in order: membership, Entitlement, roles, permissions, and the RLS policy that would apply |
| `apps/platform/src/console/{diagnose_access.rs,health.rs}` | new | `access:diagnose` prints `explain_access` as a table on the platform connection and records its own access as an audit entry. `health` runs the readiness checks |
| `apps/tenant/src/console/health.rs` | new | The readiness check for the tenant binary |
| `crates/platform/src/health/readiness.rs` | new | Checks five things. PostgreSQL is version 19 or later. The runtime connection's role is not the migrator. `rls:verify` passes for every schema. The media disk is writable. Reverb is reachable, from Phase 1b. It runs at boot, before the listener binds |
| `apps/tenant/src/testing.rs` and `apps/platform/src/testing.rs` | edit | `assert_pool_hygiene`, one call for the end of every test. It checks out each role connection of the test's own pools. It asserts `current_user`, an empty `app.tenant_id`, and no open transaction. On the tenant side a lease for another Tenant reads zero rows of a canary row |
| `scripts/e2e.sh` | new | Boots both binaries against one database and runs CUJ 1, 2, 4, and 10 across them |
| `apps/platform/tests/observability/diagnose_access.rs` | new | For a Member with a closed Entitlement, the output names the Entitlement layer and no other |
| `apps/tenant/tests/observability/refusal_is_recorded.rs` | new | A policy denial, an epoch rejection, and a gate denial each write one `RefusalRecord` with the right layer |

**Verification for Stage 13:** Both tests pass. `rls:verify` and `catalog:verify` exit zero on a sound system and non-zero after a deliberate fault. `scripts/e2e.sh` exits zero.

### 13.14. 🧱 Stage 14: BFI

Phase 2. Nothing in this stage touches a file outside `crates/app-bfi/` or the registry. That is the claim CUJ 11 tests.

| File | Kind | What and why |
| --- | --- | --- |
| `crates/app-bfi/src/{lib.rs,bfi.rs,bfi_application.rs,bfi_service_provider.rs}` | new | The marker type, the `ApplicationContract` implementation with slug `bfi` and schema `bfi`, and the `ServiceProvider` |
| `crates/app-bfi/database/migrations/1_bfi_0001_create_films.rs` | new | `bfi.films`, `distributors`, `film_titles`, `film_release_dates` with a precision column (`day`, `month`, `year`), `film_runtimes`, `film_certifications`. Dual-Key on every table. Ends with the schema guard |
| `crates/app-bfi/database/migrations/1_bfi_0002_create_releases.rs` | new | `bfi.releases`, `weekend_charts`, `annual_admissions` |
| `crates/app-bfi/database/migrations/1_bfi_0003_create_credits.rs` | new | `bfi.people`, `film_credits` with a role column. Sourced from Wikidata |
| `crates/app-bfi/database/migrations/1_bfi_0004_insert_catalog_row.rs` | new | The Application's row in `platform.applications` |
| `crates/app-bfi/database/migrations/1_bfi_0005_seed_permissions.rs` | new | The `bfi.` permission catalog |
| `crates/app-bfi/database/seeders/{bfi_box_office_seeder.rs,bfi_yearbook_seeder.rs,bfi_credits_seeder.rs,ods_parser.rs}` | new | Parse the weekly Weekend Box Office `.ods` files and the Statistical Yearbook tables. Skip the title row and any non-data row, including the "Hello to Jason Isaacs" row. Load credits from a Wikidata extract downloaded ahead of time, with the source attributed. The parser is apart from the seeders, so it is unit-testable |
| `crates/app-bfi/src/domain/{film,release,person,credit,distributor}.rs` | new | The entities. A partial release date is a value with a precision, not a missing date |
| `crates/app-bfi/src/models/*.rs`, `crates/app-bfi/src/**/handlers`, `crates/app-bfi/resources/js/pages/BFI/**/*.tsx` | new | The Application Portal surface for BFI, and the weekend-chart and admissions-trend widgets |
| `apps/tenant/src/app.rs`, `apps/tenant/Cargo.toml` | extend | BFI's one registry line and one dependency line. This is the only edit outside the crate, and it is the one CUJ 11 allows |
| `apps/tenant/tests/bfi/ods_parser_skips_non_data_rows.rs` | new | A fixture containing the Easter egg row yields only data rows |
| `apps/tenant/tests/isolation/tenant_isolation_matrix.rs` | unchanged | Listed to make explicit that no edit is needed. The test reads the registry, so BFI is covered the moment its registry line lands |

**Verification for Stage 14:** The isolation matrix passes with two Applications. A diff of `crates/platform/` and `apps/platform/` against their Phase 1 commit is empty.

### 13.15. 🧱 Verification Plan

| Check | Command | Passes when |
| --- | --- | --- |
| Static analysis | `cargo clippy --workspace --all-targets -- -D warnings` | Zero warnings. No `disallowed-methods` hit in any Application crate |
| Format | `cargo fmt --check` | No difference |
| Tests | `cargo test --workspace` | Every test passes, run as the runtime roles. A first run on a new machine uses `--test-threads=1`, so the slot databases are built one at a time |
| Architecture tests | The `tests/architecture` files of `apps/tenant` | Crate isolation, foreign-key direction, no nullable column, and forced RLS coverage all pass |
| Typestate | The two `compile_fail` doctests in `entitled_lease.rs` | Each fails to compile for the stated reason |
| Schema guard | `laravel rls:verify` from `apps/tenant` | Exit zero |
| Catalog | `laravel catalog:verify` from `apps/tenant` | Exit zero |
| Migrations | `laravel migrate:fresh` from `apps/tenant` as `role_migrator` | It succeeds, and a count of tables in each schema afterwards shows none left from before |
| Readiness | `laravel health` in each binary | Every readiness check passes |
| Portals | `bun run check`, then `sloplint --render` on each portal | Both are clean |
| CUJ 1 to 12 | The named tests in Stages 2 to 13, and `scripts/e2e.sh` | Each journey's "Then" clauses are asserted by at least one test |
| G7, zero Platform diff | `git diff --stat <phase-1-commit> -- crates/platform apps/platform` after Stage 14 | No output |

--------------------------------------------------------------------------------

### 13.16. 📚 Additional Resources

* `CONTEXT.md` at the repository root. The domain glossary. Unchanged by the re-platform.
* `build/egm_artefacts/concepts_brief.md`. The brainstorm brief the first design was drafted from.
* `build/egm_artefacts/adhd_exploration.md` and `build/egm_artefacts/adhd_exploration_rust.md`. The divergent explorations of 2026-12-01 and 2026-12-02.
* [Wayfinder map S-334](https://linear.app/s-a-c/issue/S-334) and its child tickets on Linear, project `P-S-9`. Both spikes, "PG 19 RLS, Lease, and Test Harness" and "Laravel Rust Portals and Epoch", ran on 2026-12-02 and 2026-12-03.
* `~/Herd/myrustapp`. The Laravel Rust sample this revision was checked against, and its `.agents/skills/` for the version-matched framework documentation.
* Chinook source data: [lerocha/chinook-database](https://github.com/lerocha/chinook-database), v1.4.5, MIT.
* BFI source data: [BFI Industry Data and Insights](https://www.bfi.org.uk/industry-data-insights). Not openly licensed. Used for a non-commercial local demo only, attributed, and never redistributed.

### 13.17. 🔔 Future Improvements

* **A third real Application.** CUJ 11 claims a zero-diff Platform. A throwaway "Library" crate built after BFI would prove the claim on something that was not designed alongside the Platform.
* **Tenant-approved exports for Operators.** Alternative G, kept as the next step if the impersonation role proves too broad.
* **A parked-drafts table.** Alternative L, kept as the next step if lost drafts are shown to matter.
* **The `ddl_command_end` trigger.** Alternative X, once the spike has answered whether a migration runs in one transaction.
* **Field-level draft reconciliation on Reconnect.** Today Reconnect re-signs the token and the next submit is judged as a whole. A diff of the preserved draft against the Member's current permissions could keep the permitted fields and name the withdrawn ones.
* **One leader tab per portal.** `BroadcastChannel` and Web Locks can elect one leader tab. It holds the Reverb socket, the poll timer, and the event triggers, and fans the result out to the others. Poll load then stops growing with the number of open tabs.
* **One query per screen for fact tables.** If profiling shows the zero-`NULL` joins cost, a `jsonb_build_object` query can return a screen's rows and their facts in one round trip.

--------------------------------------------------------------------------------

*Drafted with EGM*
