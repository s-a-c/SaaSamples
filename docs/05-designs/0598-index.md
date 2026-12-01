---
type: index
title: Designs — Index
description: Topic index and glossary for the SaaSamples design document. Alphabetical entry points into the platform design by heading.
tags: [saasamples, architecture, navigation]
timestamp: 2026-12-01
provenance: agent
status: stable
---
# Designs — Index

<!-- generated-toc -->
<details>
  <summary style="font-size: 1.25em; font-weight: bold; margin: 0.83em 0; cursor: pointer;">
    Expand for Table of Contents
  </summary>

- [1. 🧭 Topics](#1--topics)
- [2. 📖 Glossary](#2--glossary)

</details>

---
Semantic index for this folder's substantive direct child, the platform design. Parent index: [SaaSamples Documentation — Index](../98-index.md). Folder listing: [Designs — Contents](0501-contents.md). The heading numbers below match the design's numbered sections.

## 1. 🧭 Topics

- **Access Scope**: [Glossary](#2--glossary). Defined in the design's "Identity, authentication, and RBAC".
- **Alternatives weighed**: [Design, Alternatives Considered](0502-saasamples.md#10--alternatives-considered)
- **Application Contract**: [Design, Packages](0502-saasamples.md#92--packages)
- **AssetStore port**: [Design, Herd services](0502-saasamples.md#915--herd-services)
- **Audit, survives rollback**: [Design, Critical User Journeys](0502-saasamples.md#8--critical-user-journeys-cujs), CUJ 7
- **BFI data and credits**: [Design, Null boundary](0502-saasamples.md#912--null-boundary), and Stage 14 in the implementation plan
- **Cache, PostgreSQL**: [Design, Cache](0502-saasamples.md#914--cache)
- **Chinook sample data**: [Design, Null boundary](0502-saasamples.md#912--null-boundary)
- **CUJs, all twelve**: [Design, Critical User Journeys](0502-saasamples.md#8--critical-user-journeys-cujs)
- **Database roles**: [Design, Database roles](0502-saasamples.md#96--database-roles)
- **Diagnostic command**: [Design, Observability](0502-saasamples.md#916--observability)
- **Dual-Key identity**: [Design, Identity: Dual-Key](0502-saasamples.md#93--identity-dual-key)
- **Entitlement in the Domain layer**: [Design, Entitlement in the Domain layer](0502-saasamples.md#910--entitlement-in-the-domain-layer)
- **Epochs, monotonic**: [Design, Monotonic epochs](0502-saasamples.md#98--monotonic-epochs)
- **Filament panels**: [Design, Phasing](0502-saasamples.md#917--phasing), and Stage 10 in the implementation plan
- **Functional kernel, eight monads**: [Design, Functional kernel](0502-saasamples.md#911--functional-kernel)
- **Goals, G1 to G10**: [Design, Goals](0502-saasamples.md#3--goals)
- **G7, adding an Application without Platform changes**: [Design, CUJ 11](0502-saasamples.md#811--cuj-11-adding-the-third-application)
- **Implementation plan, fourteen stages**: [Design, Detailed Implementation Plan](0502-saasamples.md#12--detailed-implementation-plan)
- **Impersonation grants**: [Design, Row-Level Security](0502-saasamples.md#97--row-level-security), and Alternative F
- **Leases**: [Design, Leases: the unit of work](0502-saasamples.md#95--leases-the-unit-of-work)
- **Livewire binding**: [Design, Livewire binding](0502-saasamples.md#99--livewire-binding)
- **Mid-session revocation**: [Design, Livewire binding](0502-saasamples.md#99--livewire-binding), and Alternatives K and L
- **Non-functional requirements**: [Design, Non-Functional Requirements](0502-saasamples.md#11--non-functional-requirements)
- **Non-goals**: [Design, Non-Goals](0502-saasamples.md#4--non-goals)
- **Null boundary**: [Design, Null boundary](0502-saasamples.md#912--null-boundary)
- **Open and resolved questions**: [Design, Resolved Questions](0502-saasamples.md#6--resolved-questions)
- **Package layout**: [Design, Packages](0502-saasamples.md#92--packages)
- **Phasing**: [Design, Phasing](0502-saasamples.md#917--phasing)
- **Problem statement**: [Design, The Problem](0502-saasamples.md#2--the-problem)
- **RBAC**: [Design, Identity, authentication, and RBAC](0502-saasamples.md#913--identity-authentication-and-rbac)
- **Reconciliation with the brief**: [Design, Reconciliation Against the Brief](0502-saasamples.md#7--reconciliation-against-the-brief)
- **Reverb**: [Design, Herd services](0502-saasamples.md#915--herd-services)
- **RLS, row-level security**: [Design, Row-Level Security](0502-saasamples.md#97--row-level-security)
- **RustFS**: [Design, Herd services](0502-saasamples.md#915--herd-services)
- **Schema per context**: [Design, Packages](0502-saasamples.md#92--packages), and Alternative C
- **Subscriptions and Entitlements**: [Design, Row-Level Security](0502-saasamples.md#97--row-level-security), and Stage 4 in the implementation plan
- **Tenancy, path-based**: [Design, Tenancy](0502-saasamples.md#94--tenancy)
- **UUIDv7**: [Design, Identity: Dual-Key](0502-saasamples.md#93--identity-dual-key)
- **Verification plan**: [Design, Verification Plan](0502-saasamples.md#1215--verification-plan)

## 2. 📖 Glossary

- **Access Scope**: The boundary within which a role assignment takes effect. One of `platform`, `tenant`, or `tenant-application`.
- **Add-on**: An individual Application Entitlement attached to a Tenant's Subscription outside its baseline Plan.
- **Application**: An independently subscribable domain product, enabled or disabled per Tenant.
- **Application Contract**: The interface an Application implements to plug into the Platform. Its methods never receive a panel, a request, a router, or a connection.
- **CUJ**: Critical User Journey. An end-to-end journey written as Given, When, Then, where each Then is something a test can check.
- **Dual-Key**: The identity scheme with a `BIGINT` internal primary and foreign key and a `UUIDv7` external key.
- **Entitlement**: The time-bounded authorisation for a Tenant to use an Application. Stored as a range, so an active Entitlement has an open upper bound rather than a flag.
- **Entitlement Ledger**: The append-only record of Subscription and Entitlement changes. Current access is derived from it.
- **EntitledLease**: A type an Application's command handlers require as their first parameter. Only the `EntitlementGate` can mint one, so an unentitled Tenant cannot reach the handler.
- **Epoch drift**: A difference between the epochs in a Livewire snapshot and the live epochs. Every mismatch shows the modal.
- **Impersonation grant**: A time-bounded, read-only permission for a Platform Operator to look at one Tenant's Application data for support.
- **InitPlan**: A subquery the planner evaluates once per statement. The Entitlement function must be one.
- **Lease**: A short transaction that sets the Tenant context before any query runs. Reads and writes use different lease types.
- **Monad**: A typed container with a `flatMap` operation that obeys identity and associativity. The kernel ships eight, and the laws are tested for each.
- **Null boundary**: The line across which nullable framework values are converted into explicit types. It runs around `Domain/` and `Application/`. Eloquent, Filament, and vendor code are outside it.
- **Plan**: A named commercial tier that bundles a baseline set of Applications.
- **Principal epoch**: A per-Member counter that increments when that Member's roles or membership change.
- **Reconnect**: The modal action that re-signs a stale Livewire snapshot and leaves the form state untouched.
- **RLS**: Row-Level Security. A PostgreSQL feature that filters rows by policy.
- **Stable function**: A PostgreSQL function marked `STABLE`, which promises the same result for the same arguments within a statement. The planner may evaluate it once.
- **Subscription**: A commercial agreement attaching a Tenant to a Plan and optional Add-ons over a lifecycle state.
- **Tenant**: An isolated subscribing organisation that holds memberships, subscriptions, and domain data.
- **Tenant epoch**: A per-Tenant counter that increments when its Subscription or Entitlements change.
