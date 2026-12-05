---
type: index
title: Wayfinder Map: SaaSamples Architecture & Delivery
description: Local mirror of the master Wayfinder map (Linear S-334) for the SaaSamples multi-tenant platform. Destination, standing notes, decisions so far, frontier tickets, and scope.
tags: [architecture, wayfinder, saasamples]
timestamp: 2026-12-05
provenance: agent
status: stable
related: [docs/0502, docs/030302, docs/030304, docs/030307, docs/030308, docs/030311, docs/030313]
---
# Wayfinder Map: SaaSamples Architecture & Delivery

<!-- generated-toc -->
<details>
  <summary style="font-size: 1.25em; font-weight: bold; margin: 0.83em 0; cursor: pointer;">
    Expand for Table of Contents
  </summary>

- [1. 🧭 Destination](#1--destination)
- [2. 📌 Notes](#2--notes)
- [3. ✅ Decisions so far](#3--decisions-so-far)
  - [3.1. 💡 From brainstorming](#31--from-brainstorming)
  - [3.2. 🧩 From design drafting (2026-12-01)](#32--from-design-drafting-2026-12-01)
  - [3.3. 🧩 From the Laravel Rust re-platform (2026-12-02)](#33--from-the-laravel-rust-re-platform-2026-12-02)
  - [3.4. 🧩 From the S-340 spike (2026-12-02)](#34--from-the-s-340-spike-2026-12-02)
  - [3.5. 🧩 From the S-339 spike (2026-12-03)](#35--from-the-s-339-spike-2026-12-03)
  - [3.6. 🧩 From the rulings after the draft (2026-12-05)](#36--from-the-rulings-after-the-draft-2026-12-05)
- [4. 🗺 Frontier (open, unblocked, unclaimed)](#4--frontier-open-unblocked-unclaimed)
- [5. 🌫 Not yet specified](#5--not-yet-specified)
- [6. 🚫 Out of scope](#6--out-of-scope)

</details>

---
- **Label:** `wayfinder:map`
- **Master (source of truth):** [SaaSamples Architecture & Delivery](https://linear.app/s-a-c/issue/S-334) on Linear, project `P-S-9` (SaaSamples), team `S-a-c`.
- **This file:** a local markdown mirror. Linear wins if the two disagree.

## 1. 🧭 Destination

The destination has two parts. The first is a locked, adversarially reviewed architectural design at [`docs/05-designs/0502-saasamples.md`](../05-designs/0502-saasamples.md). It was re-platformed onto Laravel Rust on 2026-12-02. The second is a runnable, `unlazy`-gated Cargo workspace on Herd. It has two binaries, five library crates, PostgreSQL 19 from Postgres.app on port 5445, and Herd's Reverb and RustFS. It ships Platform Core, Chinook (Phase 1), and BFI (Phase 2). It carries verified PostgreSQL RLS, a schema with no nullable column, and Dual-Key (`BIGINT` + `UUIDv7`) identity.

## 2. 📌 Notes

- **Domain glossary:** [CONTEXT.md](../../CONTEXT.md)
- **Design document (the authority):** [`docs/05-designs/0502-saasamples.md`](../05-designs/0502-saasamples.md). Where it and the brainstorm brief disagree, the design wins. Its "Re-Platform Decisions" section holds the ten decisions of 2026-12-02 and the later ruling R11.
- **Concepts brief (brainstorm record, superseded in part):** [concepts_brief.md](../../build/egm_artefacts/concepts_brief.md)
- **Divergent explorations:** [adhd_exploration.md](../../build/egm_artefacts/adhd_exploration.md) of 2026-12-01, and [adhd_exploration_rust.md](../../build/egm_artefacts/adhd_exploration_rust.md) of 2026-12-02
- **Sample project:** `~/Herd/myrustapp`. The Laravel Rust application the design was checked against, with seven skills under `.agents/skills/` for the installed framework version.
- **Skills every session should consult:** `domain-modeling`, `grilling`, `karpathy-guidelines`, `i-have-adhd`, `unlazy` (before implementation), `hallmark` + `modern-web-guidance` (before portal UI or theming), the seven skills under the sample project (for every framework API), `supabase:supabase-postgres-best-practices`.
- **Standing constraints:** `laravel-rust 0.1.4`, `rustc 1.100.1`, edition `2024`, SQLx `0.9.1`. Inertia `3.8.0`, and live props need `3.11` or later. React `19.3`, Tailwind `4.3`, Bun `1.4.5`. PostgreSQL `19.0` from Postgres.app at `127.0.0.1:5445`. Herd Reverb at `127.0.0.1:8383`, reached through Caddy as `wss://reverb.herd.test`. Caddy is the TLS edge on this machine, and its README requires `herd-caddy-reapply --reapply-live` after every `herd restart`. Herd RustFS at `127.0.0.1:9000` and `https://rustfs.herd.test`. Laravel Rust allows one session guard per binary, so the Platform Portal and the tenant portals are two binaries. No git init, commit, or push without explicit approval.

## 3. ✅ Decisions so far

Each line gists a decision. The detail lives in the linked ticket or in the design document, never in both.

### 3.1. 💡 From brainstorming

These were decided for the first design, which targeted a different stack. The stack-specific items are superseded by the re-platform section below. They stay as the record of the route.

- **Clarification rounds 1 and 2** (see [concepts_brief.md](../../build/egm_artefacts/concepts_brief.md)):
  - Path-based tenancy.
  - An internal Subscription and Entitlement Ledger behind a `BillingGateway` port.
  - A null-impossible Domain/Application boundary with thin adapters.
  - PostgreSQL RLS.
  - Postgres-native per-Tenant-per-Application RBAC.
  - A curated BFI UK cinema schema.
- **Six-lens Goldfish and five-frame ADHD review** (see [concepts_brief.md](../../build/egm_artefacts/concepts_brief.md)):
  - Schema-per-context (`platform`, `chinook`, `bfi`).
  - `role_migrator` and `FORCE ROW LEVEL SECURITY`.
  - Dual-axis `(tenant_epoch, principal_epoch)` binding.
  - `LOGGED` locks versus an `UNLOGGED` read cache on a dedicated connection.
  - Separate `platform_operators` from `identities`.
- [Resolve Step 3 Concepts Brief Objections](https://linear.app/s-a-c/issue/S-335) (`S-335`, Done. Superseded in part on 2026-12-02. Local copy [030302](0303-tickets/030302-resolve-brief-objections.md)):
  - Dual-Key identity, `BIGINT` internal PK/FK plus `UUIDv7` external key. Still holds.
  - Phase 1a → Phase 1b → Phase 2. Still holds.
  - Its stack rows and its eight-monad kernel were superseded. See 3.3.
- [Pin Laravel, Filament, Livewire & Herd Versions](https://linear.app/s-a-c/issue/S-336) (`S-336`, Done. Local copy [030304](0303-tickets/030304-pin-stack-versions.md)): the Composer pins of the first design, superseded on 2026-12-02 by the standing constraints above. The Herd service ports still hold.
- [Source BFI Industry Data & Chinook PG Schema](https://linear.app/s-a-c/issue/S-337) (`S-337`, Done. Local copy [030307](0303-tickets/030307-source-chinook-bfi-datasets.md)):
  - Chinook v1.4.5: MIT, 11 tables, 15,607 rows, exact NULL inventory.
  - BFI publishes `.ods`/`.xlsx` box office and yearbook tables under non-commercial site terms.
  - BFI Filmography was retired in 2022.

### 3.2. 🧩 From design drafting (2026-12-01)

These have no child ticket yet. Each is recorded in the design document, and each was ruled on by the author. Two are marked superseded. The rest carried into the Laravel Rust design unchanged.

- **Database roles:** two runtime roles for portals, `role_platform` and `role_tenant`, plus `role_impersonator` for Operator support sessions and `role_auth_bootstrap` for login. Not one role per portal.
- **RLS Entitlement check:** the policy calls a `STABLE SECURITY DEFINER` function that reads the Ledger directly. Ticket S-339 measured it on 2026-12-03. A call in a policy runs once per row, so the design writes it as a scalar subquery. See 3.5.
- **Operator access to Application data:** time-bounded, `SELECT`-only impersonation grants scoped to one Tenant and named Applications.
- **Cached decisions:** none. Entitlement and permissions are read live on every call.
- **Epoch drift:** every mismatch returns `409` and shows the modal. Reconnect is explicit. No automatic re-signing.
- **Mid-session revocation (Q5):** block and preserve the draft in tab, with a Reconnect action that re-signs and keeps form state.
- **Package layout:** `kernel/`, `platform/`, `applications/*` as sibling Composer path repositories. Superseded on 2026-12-02. See 3.3.
- **Migrations:** per-package, registered from the root through the Application registry. Now per-crate, run by the tenant binary.
- **BFI credits (Q1):** sourced from Wikidata (CC0).
- **Visual direction (Q2):** a separate theme and token set per portal.
- **Chinook workflows (Q3):** catalogue curation, invoicing, and audio preview.
- **Monads (Q4):** all eight stay. Superseded on 2026-12-02. See 3.3.
- **RustFS presign host (Q6):** `https://rustfs.herd.test`.

### 3.3. 🧩 From the Laravel Rust re-platform (2026-12-02)

The author answered ten grilling questions. The design's "Re-Platform Decisions" section holds each answer with its reasoning. These have no child ticket yet. R11 is a later ruling from the same day.

- **Portals (Q1):** three Inertia v3 portals over React 19 and TypeScript, with one shared portal kit and one Hallmark theme each. Laravel Rust has no panel framework.
- **Kernel (Q2):** Rust's own `Option` and `Result` replace the eight hand-written monads. `kernel` ships `Validation`, `NonEmptyVec`, and the typed identifiers.
- **Absence (Q3):** the zero-`NULL` schema stays. `Option<T>` is the explicit absence type in Rust.
- **Workspace (Q4):** five library crates and two binaries in one Cargo workspace. Cargo enforces the one-directional dependency rule.
- **Two binaries (Q6):** the Platform Portal and the tenant portals are separate processes. Each has one session guard, its own `APP_KEY`, and its own Herd site. One binary with a `RequestGuard` was rejected.
- **Dual-Key (Q7):** kept. The question was put again for Rust. It stays for fact-table key width and for keeping internal keys out of URLs, channels, and storage paths.
- **Epoch binding (Q8):** a signed `X-SaaSamples-Epoch` header on every Inertia request. Drift is a `409` JSON body with no `X-Inertia-Location`, shown as a React modal. Inertia's own version conflict is not used.
- **Epoch triggers (R11):** ruled on 2026-12-02 after the author asked why a poll stands next to Reverb. Reverb pushes. Three event triggers call the poll at once: socket reconnect, tab visible, Echo disconnect. The periodic poll stays as the floor. Push only was rejected.
- **Queues (Q9):** a job whose Entitlement was revoked writes a `job_outcomes` row and is removed with `attempt.delete()`. Long work uses `#[workflow]`.
- **Local services (Q10):** PostgreSQL 19 on port 5445 from Postgres.app. Herd's PostgreSQL on `5437` is not used. Herd provides Reverb and RustFS. The phasing is unchanged.
- **Schema guard:** `platform.assert_application_isolated` runs at the end of every Application migration. A `ddl_command_end` event trigger was deferred until S-339 answered whether a migration runs in one transaction. S-339 answered on 2026-12-03. A migration that takes a transaction rolls back when the guard raises. See 3.5.

### 3.4. 🧩 From the S-340 spike (2026-12-02)

[Laravel Rust Portals and Epoch Spike](https://linear.app/s-a-c/issue/S-340) (`S-340`, Done. Local copy [030313](0303-tickets/030313-laravel-rust-portals-epoch-spike.md)) ran on 2026-12-02 and closed on 2026-12-03. The design takes these lines from it.

- **Drift response:** a `409` JSON body with no `X-Inertia` header reaches React through the router's `httpException` event, which the page cancels. No reload.
- **Revocation dialog:** `cancel` is prevented and the `close` handler reopens while revoked. Chrome 158 closes on the third `Esc`. Safari kept it open through nine.
- **Echo events:** bind to `pusher.connection.bind('state_change')`. `Echo.connector.onConnectionChange` reports `unavailable` as `failed` and never reports `reconnecting`. The first connect is also `connecting -> connected`.
- **Crate pages and routes:** a crate registers routes in its `ServiceProvider::register`, and its pages resolve over one hoisted `node_modules` at the workspace root.
- **Herd:** both binaries call `trust_proxies` for the loopback proxy. No portal page calls a secure-context API before the site is on `https://`. Caddy is the TLS edge on this machine, and `wss://reverb.herd.test` answered `101` behind it on 2026-12-03. The Rust server's publish to `https://reverb.herd.test` reached Herd's Reverb behind Caddy on 2026-12-03, and answered `200` with Herd's own app. The reapply must carry the forwarded-scheme patch of the tool and its stop and start of RustFS around the swap. Its nginx-only restarts keep the regular PHP-FPM pool running. It moves the `services` folder across at the swap, so a restore keeps the RustFS store.

### 3.5. 🧩 From the S-339 spike (2026-12-03)

[PG 19 RLS, Lease, and Test Harness Spike](https://linear.app/s-a-c/issue/S-339) (`S-339`, Done. Local copy [030311](0303-tickets/030311-pg18-rls-livewire-epoch-spike.md)) ran on 2026-12-03 and closed on 2026-12-04. It measured nine claims on PostgreSQL 19.0 and `laravel-rust 0.1.4`. Five hold as written, and two hold with corrected wording. Claim 3 fails as written and holds as a scalar subquery. Claim 9 holds for `cargo test` and fails for nextest. The design takes these lines from it.

- **Lease:** `set_config(..., true)` ends with the transaction, and a read without a lease raises. `SET TRANSACTION READ ONLY` is accepted in either order. A lease cancelled between two statements returns a clean connection. `platform.current_tenant()` tests for `NULL` and for an empty string.
- **RLS:** the four `NOBYPASSRLS` roles are isolated. A `SECURITY DEFINER` function owned by `role_migrator` reads an empty table without a policy for the owner. `role_auth_bootstrap` needs a `FOR SELECT` policy on each table it reads.
- **Entitlement check:** a function call in a policy runs once per row. Written as a scalar subquery, it runs once per statement. A trigger-kept projection runs once per row too, and it cannot follow time.
- **Schema guard:** the guard raises one aggregated error. A migration that takes `&mut AnyTransaction` rolls back with its `migrations` row. `drop_all()` reaches every schema on `search_path`. One platform migration creates the schemas, and Application migrations sort after the platform's.
- **Test harness:** `refresh_database()` moves only the default connection to the slot and pins every named connection. The role connections under test are built in the test body. A pool belongs to one test process, under either runner.

The author ruled on four of the spike's five choices on 2026-12-03 and on the fifth on 2026-12-04. The scalar subquery is the remedy for claim 3, and the design holds the five rulings as Q7 to Q12 under "Resolved Questions". The hygiene check runs at the end of every test. No choice stays open.

### 3.6. 🧩 From the rulings after the draft (2026-12-05)

The author ruled on two questions raised after the spikes closed. The design holds each ruling under "Rulings after the draft".

- **Storage model (R12):** one schema per Application that every Tenant shares, with RLS. The author raised a schema per Tenant and a schema per Tenant per Application for stronger isolation, and rejected both. See Alternative Z of the design.
- **Impersonation grants (R13):** `role_impersonator` holds `SELECT` on Application tables only, and `tenant_table!` grants it. It holds no grant on a `platform.*` table. No `0_platform_*` migration grants on an Application table, because every Application table is created later by an Application migration with a `1_` prefix.

## 4. 🗺 Frontier (open, unblocked, unclaimed)

None on 2026-12-04. The last spike on it closed that day and sits under 3.5.

## 5. 🌫 Not yet specified

In-scope questions that are not yet sharp enough to ticket.

- Hallmark visual direction. A separate theme per portal is decided. Which themes are not.
- The source of the seed Tenants' BFI data beyond box office, given that BFI publishes no filmography.
- RustFS bucket bootstrap on Herd.
- The RustFS presign flow's cross-origin request from a browser. The presign round trip works against Herd's own RustFS through Caddy, measured 2026-12-03. A browser's request from another origin was not made, and it needs a CORS rule on the bucket.
- The two Herd site names. `platform.saasamples.test` and `saasamples.test` are proposed in the design.
- Formal decision records under `docs/06-adr/` for the hard-to-reverse decisions, once the design is reviewed.
- Owning tickets for the thirteen drafting decisions in 3.2, the ten re-platform decisions in 3.3, and the two rulings in 3.6.

## 6. 🚫 Out of scope

Work ruled beyond the destination. Closed, and never graduates back.

- Public unauthenticated storefront, checkout, and SEO landing pages.
- Live Stripe or Paddle billing integration (deferred behind the `BillingGateway` port).
- Subdomain and custom-domain routing with wildcard TLS.
- Cross-application foreign keys, shared queries, or direct inter-application event listeners.
- Redistribution of BFI `.ods` box office data as open-licence datasets.
- Caching Entitlement or permission decisions, and automatic re-signing of epoch drift. Both were proposed and struck. See the design's Alternatives R and S.
- The [PHP 8.5 pipe and static-analysis monad spike](https://linear.app/s-a-c/issue/S-338) (`S-338`). Superseded by the re-platform and cancelled without running. Its local copy [030308](0303-tickets/030308-php85-monad-phpstan-spike.md) records why.
- Laravel Cloud deployment, scale-to-zero, Redis, and SQS. Laravel Rust offers them. This project runs on one machine with PostgreSQL only.
