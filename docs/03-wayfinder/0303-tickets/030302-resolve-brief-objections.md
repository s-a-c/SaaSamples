---
type: decision
title: T1 — Resolve Step 3 Concepts Brief Objections
description: Wayfinder ticket S-335, closed. The author's rulings on the five Goldfish objections to the brainstorm brief, plus a correction from design drafting that superseded its role model.
tags: [wayfinder, saasamples, architecture]
timestamp: 2026-12-02
provenance: mixed
status: stable
related: [docs/0302, docs/0502]
---
# T1 — Resolve Step 3 Concepts Brief Objections

<!-- generated-toc -->
<details>
  <summary style="font-size: 1.25em; font-weight: bold; margin: 0.83em 0; cursor: pointer;">
    Expand for Table of Contents
  </summary>

- [1. ❓ Question](#1--question)
- [2. ✅ Resolution](#2--resolution)
- [3. 🔍 Correction (2026-12-01, design drafting)](#3--correction-2026-12-01-design-drafting)

</details>

---
- **Type:** `wayfinder:grilling` (HITL)
- **Status:** Closed
- **Blocked by:** None
- **Linear:** [S-335](https://linear.app/s-a-c/issue/S-335)
- **Superseded in part:** see the correction below and the note at the end. The design draft is the authority.

## 1. ❓ Question

Which stance should SaaSamples take on each of the five Goldfish objections?

## 2. ✅ Resolution

Resolved on 2026-12-01 and folded into [concepts_brief.md](../../../build/egm_artefacts/concepts_brief.md).

1. **Monad kernel scope:** Keep all 8 monads (`Option`, `Result`, `Validation`, `NonEmptyList`, `Reader`, `IO`, `State`, `Writer`) in the isolated `kernel/` package. `platform/Contracts` and Filament boundary adapters use only `Option`, `Result`, `Validation`, `NonEmptyList`, and `EntitledLease<TApp>`, with `Reader`/`IO`/`State`/`Writer` opt-in inside pure Domain pipelines.
2. **Panel topology:** Keep 3 distinct Filament 5 panels (`/platform`, `/tenant/{tenant}`, `/app/{tenant}`) with a unified `/` login hub and one-click cross-panel switcher without re-authenticating.
3. **Phasing:** Phase 1a = Kernel + Platform Core + RBAC + PG Cache + Chinook. Phase 1b = Herd RustFS + Reverb. Phase 2 = BFI (proving Application #2 plugs in with zero Platform Core edits).
4. **Identity and stack floor:** Minimum **Laravel 13** + **Filament 5** + **PHP 8.5** + **PostgreSQL 18**. Use **Dual-Key**: retain the Eloquent default `BIGINT GENERATED ALWAYS AS IDENTITY` as the private persistence PK/FK, paired with `uuid UUID NOT NULL DEFAULT uuidv7()` + `CHECK (uuid_extract_version(uuid) = 7)` populated pre-insert via Laravel 13 `HasUuids` (`uniqueIds() => ['uuid']`). `uuid` is the canonical identity across Domain, routing, APIs, Reverb channels, and RustFS prefixes. `BIGINT id` never enters Domain or Application namespaces.
5. **Reverb + RustFS timing:** Ship the `AssetStore` port and `ShouldBroadcastAfterCommit` contracts in Phase 1a, on local disk with synchronous Policy/RLS/epoch enforcement. Wire Herd RustFS and Reverb in Phase 1b, once the core RLS gates pass.

## 3. 🔍 Correction (2026-12-01, design drafting)

Design drafting overruled part of the brainstorm-era role model this ticket inherited. The author ruled for the draft in each case.

- **Runtime roles.** Not one role per panel. The roles are `role_platform`, `role_tenant`, `role_impersonator`, and `role_auth_bootstrap`, plus `role_migrator`. The Platform-versus-Tenant boundary is a missing grant. Tenant Administrator versus Member is decided by RBAC policies.
- **Operator support access.** A new, time-bounded `role_impersonator` with `SELECT`-only grants. It did not exist in the brainstorm.
- **No cached decisions.** Entitlement and permission lookups are read live on every call.
- **Epoch drift.** Every mismatch returns `409` and shows the modal, with an explicit Reconnect.

Unchanged: Dual-Key identity, Laravel 13 + Filament 5, all eight monads in `kernel/` with a lean `platform/Contracts`, and three panels with a unified login hub. The Phase 1a → 1b → 2 sequence is also unchanged.

The full list with the author's rulings is in `build/egm_artefacts/design_draft.md`, section "Reconciliation Against the Brief".

**Superseded in part on 2026-12-02, when the platform moved to Laravel Rust.** Resolution items 1, 2, and 4, and the closing "Unchanged" line, are replaced. Items 3 and 5 still hold, and so does the Dual-Key identity of item 4. The current decisions are in the design's "Re-Platform Decisions" section and in section 3.3 of the [map](../0302-saasamples-map.md).
