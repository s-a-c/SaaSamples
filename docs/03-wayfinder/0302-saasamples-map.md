---
type: index
title: Wayfinder Map: SaaSamples Architecture & Delivery
description: Local mirror of the master Wayfinder map (Linear S-334) for the SaaSamples multi-tenant platform. Destination, standing notes, decisions so far, frontier tickets, and scope.
tags: [architecture, wayfinder, saasamples]
timestamp: 2026-12-01
provenance: agent
status: stable
related: [docs/0502, docs/030302, docs/030304, docs/030307, docs/030308, docs/030311]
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
- [4. 🗺 Frontier (open, unblocked, unclaimed)](#4--frontier-open-unblocked-unclaimed)
- [5. 🌫 Not yet specified](#5--not-yet-specified)
- [6. 🚫 Out of scope](#6--out-of-scope)

</details>

---
- **Label:** `wayfinder:map`
- **Master (source of truth):** [SaaSamples Architecture & Delivery](https://linear.app/s-a-c/issue/S-334) on Linear, project `P-S-9` (SaaSamples), team `S-a-c`.
- **This file:** a local markdown mirror. Linear wins if the two disagree.

## 1. 🧭 Destination

The destination has two parts. The first is a locked, Goldfish-reviewed architectural design at [`docs/05-designs/0502-saasamples.md`](../05-designs/0502-saasamples.md). The second is a runnable, `unlazy`-gated Laravel 13 + Filament 5 repository on Herd, with PHP 8.5, PostgreSQL 18, Reverb, and RustFS. It ships Platform Core, Chinook (Phase 1), and BFI (Phase 2). It carries verified PostgreSQL RLS, null-impossible Domain/Application layers, and Dual-Key (`BIGINT` + `UUIDv7`) identity.

## 2. 📌 Notes

- **Domain glossary:** [CONTEXT.md](../../CONTEXT.md)
- **Design document (the authority):** [`docs/05-designs/0502-saasamples.md`](../05-designs/0502-saasamples.md). Where it and the brainstorm brief disagree, the design wins.
- **Concepts brief (brainstorm record, superseded in part):** [concepts_brief.md](../../build/egm_artefacts/concepts_brief.md)
- **Divergent exploration:** [adhd_exploration.md](../../build/egm_artefacts/adhd_exploration.md)
- **Skills every session should consult:** `domain-modeling`, `grilling`, `karpathy-guidelines`, `i-have-adhd`, `unlazy` (before implementation), `hallmark` + `modern-web-guidance` (before Filament UI/theming), `laravel-best-practices`, `supabase:supabase-postgres-best-practices`.
- **Standing constraints:** PHP `^8.5` (Herd `8.5.13`), Laravel `^13.44`, Filament `^5.12` + Livewire `^4.4.9`. Herd PostgreSQL `18.0` is at `127.0.0.1:5437` (port `5432` is Homebrew PG `18.7`). Herd Reverb is at `127.0.0.1:8383` / `https://reverb.herd.test`, and Herd RustFS at `127.0.0.1:9000` / `https://rustfs.herd.test`. No git init/commit/push without explicit approval.

## 3. ✅ Decisions so far

Each line gists a decision. The detail lives in the linked ticket or in the design document, never in both.

### 3.1. 💡 From brainstorming

- **Clarification rounds 1 and 2** (see [concepts_brief.md](../../build/egm_artefacts/concepts_brief.md)):
  - Path-based tenancy.
  - An internal Subscription and Entitlement Ledger behind a `BillingGateway` port.
  - A null-impossible Domain/Application boundary with thin Eloquent and Filament adapters.
  - PostgreSQL 18 RLS.
  - Postgres-native per-Tenant-per-Application RBAC.
  - A curated BFI UK cinema schema.
- **Six-lens Goldfish and five-frame ADHD review** (see [concepts_brief.md](../../build/egm_artefacts/concepts_brief.md)):
  - Schema-per-context (`platform`, `chinook`, `bfi`).
  - `role_migrator` and `FORCE ROW LEVEL SECURITY`.
  - Dual-axis `(tenant_epoch, principal_epoch)` binding.
  - `LOGGED` locks versus an `UNLOGGED` read cache on a dedicated connection.
  - Separate `platform_operators` from `identities`.
- [Resolve Step 3 Concepts Brief Objections](https://linear.app/s-a-c/issue/S-335) (`S-335`, Done. Local copy [030302](0303-tickets/030302-resolve-brief-objections.md)):
  - Laravel 13 + Filament 5.
  - Dual-Key identity (`BIGINT` internal PK/FK plus `UUIDv7` external key via `uniqueIds() => ['uuid']`).
  - A full 8-monad `kernel/` with lean `platform/Contracts`.
  - 3 Filament panels with a unified `/` login hub.
  - Phase 1a → Phase 1b → Phase 2.
  - Its role model was later superseded, see 3.2.
- [Pin Laravel, Filament, Livewire & Herd Versions](https://linear.app/s-a-c/issue/S-336) (`S-336`, Done. Local copy [030304](0303-tickets/030304-pin-stack-versions.md)): the exact Composer pins, the Herd service ports, and the Pest 5 / PHPUnit `>13.4.7` conflict.
- [Source BFI Industry Data & Chinook PG Schema](https://linear.app/s-a-c/issue/S-337) (`S-337`, Done. Local copy [030307](0303-tickets/030307-source-chinook-bfi-datasets.md)):
  - Chinook v1.4.5: MIT, 11 tables, 15,607 rows, exact NULL inventory.
  - BFI publishes `.ods`/`.xlsx` box office and yearbook tables under non-commercial site terms.
  - BFI Filmography was retired in 2022.

### 3.2. 🧩 From design drafting (2026-12-01)

These have no child ticket yet. Each is recorded in the design document under "Reconciliation Against the Brief" or in its Technical Plan, and each was ruled on by the author. They are listed on the master as a comment until their owning tickets are created.

- **Database roles:** two runtime roles for panels, `role_platform` and `role_tenant`, plus `role_impersonator` for Operator support sessions and `role_auth_bootstrap` for login. Not one role per panel.
- **RLS Entitlement check:** the policy calls a `STABLE SECURITY DEFINER` function that reads the Ledger directly. Ticket S-339 measures single evaluation.
- **Operator access to Application data:** time-bounded, `SELECT`-only impersonation grants scoped to one Tenant and named Applications.
- **Cached decisions:** none. Entitlement and permissions are read live on every call.
- **Epoch drift:** every mismatch returns `409` and shows the modal. Reconnect is explicit. No automatic re-signing.
- **Mid-session revocation (Q5):** block and preserve the draft in tab, with a Reconnect action that re-signs and keeps form state.
- **Package layout:** `kernel/`, `platform/`, `applications/*` as sibling Composer path repositories at the repository root.
- **Migrations:** per-package, registered from the root through the Application registry.
- **BFI credits (Q1):** sourced from Wikidata (CC0).
- **Visual direction (Q2):** a separate theme and token set per panel.
- **Chinook workflows (Q3):** catalogue curation, invoicing, and audio preview.
- **Monads (Q4):** all eight stay. A monad that fails the spike is reshaped, not removed.
- **RustFS presign host (Q6):** `https://rustfs.herd.test`.

## 4. 🗺 Frontier (open, unblocked, unclaimed)

1. [PHP 8.5 Pipe + PHPStan Max Monad Spike](https://linear.app/s-a-c/issue/S-338) (`S-338`, `wayfinder:prototype`. Local copy [030308](0303-tickets/030308-php85-monad-phpstan-spike.md)). Both blockers are Done, so this is takeable. In the design it is `TypeInferenceTest` in Stage 8. It must prove generic inference and zero-`@phpstan-ignore` ergonomics for the 8-monad `kernel/` + `EntitledLease<TApp>`, under `phpstan/phpstan ^2.3.5` + `larastan/larastan ^3.15`.
2. [PG 18 RLS + Livewire Epoch Harness Spike](https://linear.app/s-a-c/issue/S-339) (`S-339`, `wayfinder:prototype`. Local copy [030311](0303-tickets/030311-pg18-rls-livewire-epoch-spike.md)). Both blockers are Done, so this is takeable. In the design it is `EntitlementCheckEvaluatesOnceTest` in Stage 6 and the epoch tests in Stage 10. It must prove five things against Herd PostgreSQL `18.0` (`:5437`): fail-loud `SET LOCAL` leases, `FORCE ROW LEVEL SECURITY`, Dual-Key composite `(tenant_id, id)` index locality, `/livewire/update` epoch rejection, and rollback-surviving audit writes.

## 5. 🌫 Not yet specified

In-scope questions that are not yet sharp enough to ticket.

- Hallmark visual direction and Filament 5 theme tokens. A separate theme per panel is decided. Which themes are not.
- The source of the seed Tenants' BFI data beyond box office, given that BFI publishes no filmography.
- RustFS bucket bootstrap on Herd and `livewire-tmp/` expiry rules.
- Reverb `wss://` configuration under Herd.
- Formal decision records (`docs/`) for the hard-to-reverse decisions, once the design is reviewed.
- Owning tickets for the drafting decisions in 3.2.

## 6. 🚫 Out of scope

Work ruled beyond the destination. Closed, and never graduates back.

- Public unauthenticated storefront, checkout, and SEO landing pages.
- Live Stripe or Paddle billing integration (deferred behind the `BillingGateway` port).
- Subdomain and custom-domain routing with wildcard TLS.
- Cross-application foreign keys, shared queries, or direct inter-application event listeners.
- Redistribution of BFI `.ods` box office data as open-licence datasets.
- Caching Entitlement or permission decisions, and automatic re-signing of epoch drift. Both were proposed and struck. See the design's Alternatives R and S.
