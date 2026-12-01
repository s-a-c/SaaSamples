---
type: index
title: Wayfinder — Index
description: Topic index and glossary for the SaaSamples Wayfinder folder. Alphabetical entry points into the master map by heading.
tags: [wayfinder, saasamples, navigation]
timestamp: 2026-12-01
provenance: agent
status: stable
---
# Wayfinder — Index

<!-- generated-toc -->
<details>
  <summary style="font-size: 1.25em; font-weight: bold; margin: 0.83em 0; cursor: pointer;">
    Expand for Table of Contents
  </summary>

- [1. 🧭 Topics](#1--topics)
- [2. 📖 Glossary](#2--glossary)

</details>

---
Semantic index for this folder's substantive direct child, the master map. Parent index: [SaaSamples Documentation — Index](../98-index.md). Folder listing: [Wayfinder — Contents](0301-contents.md). The tickets folder has its own index: [Wayfinder Tickets — Index](0303-tickets/030398-index.md).

## 1. 🧭 Topics

- **Add-on**: see Glossary.
- **Application Contract**: [Map, Not yet specified](0302-saasamples-map.md#5--not-yet-specified). The design document defines it in full.
- **Billing port**: [Map, Decisions so far](0302-saasamples-map.md#31--from-brainstorming)
- **BFI credits, source of**: [Map, Decisions so far](0302-saasamples-map.md#32--from-design-drafting-2026-12-01)
- **Cached decisions**: [Map, Decisions so far](0302-saasamples-map.md#32--from-design-drafting-2026-12-01)
- **Database roles**: [Map, Decisions so far](0302-saasamples-map.md#32--from-design-drafting-2026-12-01)
- **Destination**: [Map, Destination](0302-saasamples-map.md#1--destination)
- **Dual-Key identity**: [Map, Decisions so far](0302-saasamples-map.md#31--from-brainstorming)
- **Epoch drift**: [Map, Decisions so far](0302-saasamples-map.md#32--from-design-drafting-2026-12-01)
- **Frontier, current**: [Map, Frontier](0302-saasamples-map.md#4--frontier-open-unblocked-unclaimed)
- **Herd service ports**: [Map, Notes](0302-saasamples-map.md#2--notes)
- **Impersonation grants for Operators**: [Map, Decisions so far](0302-saasamples-map.md#32--from-design-drafting-2026-12-01)
- **Mid-session revocation**: [Map, Decisions so far](0302-saasamples-map.md#32--from-design-drafting-2026-12-01)
- **Monad kernel**: [Map, Decisions so far](0302-saasamples-map.md#31--from-brainstorming)
- **Package layout**: [Map, Decisions so far](0302-saasamples-map.md#32--from-design-drafting-2026-12-01)
- **Phasing**: [Map, Decisions so far](0302-saasamples-map.md#31--from-brainstorming)
- **Reverb**: [Map, Notes](0302-saasamples-map.md#2--notes)
- **RLS Entitlement check**: [Map, Decisions so far](0302-saasamples-map.md#32--from-design-drafting-2026-12-01)
- **RustFS**: [Map, Notes](0302-saasamples-map.md#2--notes)
- **Scope, what is out**: [Map, Out of scope](0302-saasamples-map.md#6--out-of-scope)
- **Skills to consult**: [Map, Notes](0302-saasamples-map.md#2--notes)
- **Stack pins**: [Map, Notes](0302-saasamples-map.md#2--notes)
- **Subscription and Entitlement Ledger**: [Map, Decisions so far](0302-saasamples-map.md#31--from-brainstorming)
- **Tenancy, path-based**: [Map, Decisions so far](0302-saasamples-map.md#31--from-brainstorming)
- **Tickets, the open spikes**: [Map, Frontier](0302-saasamples-map.md#4--frontier-open-unblocked-unclaimed)

## 2. 📖 Glossary

- **Application**: An independently subscribable domain product, such as Chinook or BFI, enabled or disabled per Tenant.
- **Application Contract**: The boundary an Application implements to plug into the Platform. It names the Application's identity, schema, permissions, and portal contributions.
- **Billing port**: The `BillingGateway` interface. Billing is modelled internally behind it, so a payment provider can be attached later without changing the Subscription model.
- **Cached decisions**: Entitlement and permission lookups. The design never caches them, so a revocation is visible on the next statement.
- **Destination**: What reaching the end of the Wayfinder map looks like. For SaaSamples, a reviewed design document and a working repository.
- **Dual-Key**: The identity scheme with a `BIGINT` internal primary and foreign key and a `UUIDv7` external key.
- **Epoch drift**: A difference between the epochs recorded in a Livewire snapshot and the live epochs. Every mismatch shows the modal. There is no automatic re-signing.
- **Frontier**: The open tickets whose blockers are all closed. The edge of what can be worked now.
- **Impersonation grant**: A time-bounded, read-only permission that lets a Platform Operator look at one Tenant's Application data for support. Held by `role_impersonator`.
- **Lease**: A short transaction that sets the Tenant context before any query runs.
- **Map**: The master Wayfinder issue. An index of decisions and open questions, never a store of their detail.
- **Monad**: A typed container with a `flatMap` operation that obeys identity and associativity. The kernel ships eight.
- **Phasing**: The delivery sequence. Phase 1a is the kernel, Platform, and Chinook. Phase 1b adds RustFS and Reverb. Phase 2 adds BFI.
- **RLS**: Row-Level Security. A PostgreSQL feature that filters rows by policy. The last line of Tenant isolation.
- **Subscription**: A commercial agreement attaching a Tenant to a Plan and optional Add-ons.
- **Tenant**: An isolated subscribing organisation that holds memberships, subscriptions, and domain data.
- **Wayfinder**: A planning method that charts a route to a destination. The route is a map of decision tickets on an issue tracker, worked one at a time.
