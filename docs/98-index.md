---
type: index
title: SaaSamples Documentation — Index
description: Topic index and glossary for the SaaSamples documentation tree. Alphabetical entry points into the Wayfinder map and the design document.
tags: [saasamples, navigation]
timestamp: 2026-12-02
provenance: agent
status: stable
---
# SaaSamples Documentation — Index

<!-- generated-toc -->
<details>
  <summary style="font-size: 1.25em; font-weight: bold; margin: 0.83em 0; cursor: pointer;">
    Expand for Table of Contents
  </summary>

- [1. 🧭 Topics](#1--topics)
- [2. 📖 Glossary](#2--glossary)

</details>

---
Semantic index for the whole documentation tree. This is the root and has no parent. Folder listing: [SaaSamples Documentation — Contents](01-contents.md). Each subfolder has its own index: [Wayfinder — Index](03-wayfinder/0398-index.md) and [Designs — Index](05-designs/0598-index.md).

## 1. 🧭 Topics

- **Access control, roles and permissions**: [Designs — Index](05-designs/0598-index.md#1--topics), under RBAC
- **Adding a new Application**: [Design, CUJ 11](05-designs/0502-saasamples.md#911--cuj-11-adding-the-third-application)
- **BFI Application**: [Designs — Index](05-designs/0598-index.md#1--topics), under BFI data and credits
- **Chinook Application**: [Designs — Index](05-designs/0598-index.md#1--topics), under Chinook sample data
- **Current open work**: [Map, Frontier](03-wayfinder/0302-saasamples-map.md#4--frontier-open-unblocked-unclaimed)
- **Decisions, how they were reached**: [Wayfinder — Index](03-wayfinder/0398-index.md#1--topics)
- **Design document**: [SaaSamples: Multi-Tenant Subscribable Application Platform](05-designs/0502-saasamples.md)
- **Domain terms**: [Glossary](#2--glossary), and `CONTEXT.md` at the repository root
- **Getting started reading**: [SaaSamples Documentation — Contents](01-contents.md)
- **Goals and non-goals**: [Design, Goals](05-designs/0502-saasamples.md#3--goals), [Design, Non-Goals](05-designs/0502-saasamples.md#4--non-goals)
- **Implementation plan**: [Design, Detailed Implementation Plan](05-designs/0502-saasamples.md#13--detailed-implementation-plan)
- **Local setup, ports and pins**: [Map, Notes](03-wayfinder/0302-saasamples-map.md#2--notes). The pins of the first design are in [T2 — Pin Versions](03-wayfinder/0303-tickets/030304-pin-stack-versions.md#21--local-herd-services--ports), superseded on 2026-12-02
- **Multi-tenancy**: [Design, Tenancy](05-designs/0502-saasamples.md#104--tenancy)
- **Open questions**: [Map, Not yet specified](03-wayfinder/0302-saasamples-map.md#5--not-yet-specified)
- **PostgreSQL RLS**: [Designs — Index](05-designs/0598-index.md#1--topics), under RLS
- **Problem statement**: [Design, The Problem](05-designs/0502-saasamples.md#2--the-problem)
- **Re-platform decisions, the ten of 2026-12-02 and the later ruling R11**: [Design, Re-Platform Decisions](05-designs/0502-saasamples.md#8--re-platform-decisions)
- **Stack, versions and tools**: [Map, Notes](03-wayfinder/0302-saasamples-map.md#2--notes)
- **Subscriptions and Entitlements**: [Designs — Index](05-designs/0598-index.md#1--topics), under Subscriptions and Entitlements
- **Wayfinder map**: [SaaSamples Architecture & Delivery](03-wayfinder/0302-saasamples-map.md)
- **Where the design disagrees with the brainstorm brief**: [Design, Reconciliation Against the Brief](05-designs/0502-saasamples.md#7--reconciliation-against-the-brief)

## 2. 📖 Glossary

Terms specific to this project. General programming terms are defined in the subfolder indexes where they are used.

- **Application**: An independently subscribable domain product, such as Chinook or BFI, enabled or disabled per Tenant.
- **Application Contract**: The interface an Application implements to plug into the Platform.
- **Chinook**: The first Application. A digital media catalogue, customer, and invoicing workspace modelled on the Chinook sample database.
- **BFI**: The second Application. A UK cinema box office catalogue modelled on British Film Institute industry data.
- **Dual-Key**: The identity scheme with a `BIGINT` internal primary and foreign key and a `UUIDv7` external key.
- **Entitlement**: The time-bounded authorisation for a Tenant to use an Application.
- **Frontier**: The open Wayfinder tickets whose blockers are all closed.
- **Kernel**: The `crates/kernel` library of the Laravel Rust design. It ships `Validation`, `NonEmptyVec`, and the typed identifiers, and depends on no framework crate.
- **Lease**: A short transaction that sets the Tenant context before any query runs.
- **Member**: An identity's association with a single Tenant inside that Tenant's security boundary.
- **Plan**: A named commercial tier that bundles a baseline set of Applications.
- **Platform**: The service that hosts Tenants, Subscriptions, and the Application catalog.
- **Platform Operator**: A separately authenticated administrator who governs Tenants across Tenant boundaries.
- **RLS**: Row-Level Security. A PostgreSQL feature that filters rows by policy.
- **SaaSamples**: This project. A multi-tenant SaaS platform where Applications are enabled or disabled per Tenant by Subscription.
- **Subscription**: A commercial agreement attaching a Tenant to a Plan and optional Add-ons.
- **Tenant**: An isolated subscribing organisation that holds memberships, subscriptions, and domain data.
- **Tenant Administrator**: A Member authorized to manage memberships, roles, and settings inside one Tenant.
- **Wayfinder**: A planning method that charts a route to a destination as a map of decision tickets, and works them one at a time.
