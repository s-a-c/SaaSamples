# SaaSamples

A multi-tenant SaaS platform sample where Applications are enabled or disabled per Tenant by Subscription. Its design uses Laravel Rust and PostgreSQL 19 row-level security. Its purpose is to show many Applications under one tenancy model, one access model, and one subscription model.

> [!IMPORTANT]
> **Status: design.** `main` holds documents and no application code. The design is a draft and has not had its adversarial review. For now, the design is the deliverable.

## What It Shows

Three decisions run through the whole platform:

1. **Access is enforced in four layers.** A disabled Application is hidden in the UI and rejected by the policies. It is impossible to serve in the Domain layer. PostgreSQL Row-Level Security filters it out. No layer carries the rule alone.
2. **No SQL column is nullable.** Absence is `Option<T>` in Rust and a row in a separate fact table in PostgreSQL. A test reads the catalog and fails on any nullable column.
3. **Identity has two keys.** A `BIGINT` key serves joins and foreign keys. A `UUIDv7` key goes everywhere a value leaves the database.

Three portals serve three kinds of user:

- **Platform Portal**, where Platform Operators govern Tenants, Plans, Subscriptions, and the Application catalog.
- **Tenant Admin Portal**, where Tenant Administrators manage Members, Roles, Permissions, and settings.
- **Application Portal**, where Members use their enabled Applications.

The first two Applications are sample domains. **Chinook** is a digital media catalogue, customer, and invoicing workspace. **BFI** is a UK cinema box office catalogue. A third Application is one new crate and one registry line. The Platform does not change.

## Stack

| Layer | Choice |
| --- | --- |
| Language and framework | Rust `1.100.1`, edition `2024`, `laravel-rust 0.1.4` |
| Data access | SQLx `0.9.1`, Axum `0.8`, Tokio |
| Frontend | Inertia `3.8.0`, React `19.3`, TypeScript `5.9`, Tailwind `4.3` |
| Build and scripts | Vite Plus `8.3`, Bun `1.4.5` |
| Database | PostgreSQL `19.0` from Postgres.app. It holds business data and cache. |
| Local services | Herd runs both binaries as native sites and provides Reverb for WebSockets and RustFS for object storage. |

## Shape of the System

The repository will be one Cargo workspace with two binaries and five library crates. No code is on `main` yet. An arrow points from a crate to a crate it depends on, and the diagram shows the main dependencies only. A dotted arrow points to the database schema that a crate owns.

```mermaid
---
title: Shape of the system
config:
  theme: redux-dark-color
  themeVariables:
    background: "#1e1e2e"
    primaryColor: "#89b4fa"
    primaryTextColor: "#1e1e2e"
    primaryBorderColor: "#74c7ec"
    lineColor: "#74c7ec"
    secondaryColor: "#cba6f7"
    secondaryTextColor: "#1e1e2e"
    secondaryBorderColor: "#b4befe"
    tertiaryColor: "#94e2d5"
    tertiaryTextColor: "#1e1e2e"
    tertiaryBorderColor: "#89dceb"
    mainBkg: "#89b4fa"
    secondBkg: "#cba6f7"
    tertiaryBkg: "#94e2d5"
    textColor: "#cdd6f4"
    nodeBorder: "#74c7ec"
    clusterBkg: "#313244"
    clusterBorder: "#b4befe"
    edgeLabelBackground: "#1e1e2e"
    titleColor: "#cdd6f4"
    fontSize: 16px
  flowchart:
    wrappingWidth: 320
    nodeSpacing: 40
    rankSpacing: 60
---
flowchart LR
    browser["Browser<br/>two origins, one cookie and key each"]

    subgraph binaries["Binaries: glue only"]
        platform["apps/platform<br/>Platform Portal"]
        tenant["apps/tenant<br/>Tenant Admin Portal<br/>Application Portal"]
    end

    subgraph libraries["Library crates"]
        shared["crates/platform<br/>tenancy, leases, entitlement gate, RBAC"]
        apps["Application crates<br/>app-chinook and app-bfi"]
        contracts["crates/platform-contracts<br/>ApplicationContract, AssetStore, BillingGateway"]
        kernel["crates/kernel<br/>no dependency on laravel-rust"]
    end

    db[("PostgreSQL 19<br/>schemas: platform, chinook, bfi")]

    browser --> platform
    browser --> tenant
    tenant --> apps
    platform --> shared
    tenant --> shared
    shared --> contracts
    apps --> contracts
    contracts --> kernel
    shared -.- db
    apps -.- db

    classDef binary fill:#89b4fa,stroke:#74c7ec,color:#1e1e2e
    classDef library fill:#cba6f7,stroke:#b4befe,color:#1e1e2e
    classDef base fill:#94e2d5,stroke:#89dceb,color:#1e1e2e
    classDef store fill:#313244,stroke:#74c7ec,color:#cdd6f4
    class platform,tenant binary
    class shared,apps,contracts library
    class kernel base
    class db store
```

Both binaries hold glue only: `main.rs`, `app.rs`, routes, middleware, handlers, and Inertia pages. Everything else lives in the library crates and in the shared portal kit, `packages/portal-ui`. `crates/kernel` depends on no other crate in the workspace and not on Laravel Rust. Every other crate and binary depends on `crates/kernel`. The full rule is in the section "Shape of the system" of the [design document](docs/05-designs/0502-saasamples.md).

## Repository Layout

```text
.
├── AGENTS.md              Where coding agents find the tracker, the labels, and the glossary
├── CONTEXT.md             The domain glossary
├── LICENSE                MIT
├── build/egm_artefacts/   The brainstorm brief and the design draft: the record of the route to the design
├── docs/
│   ├── 01-contents.md     Entry page of the documentation tree
│   ├── 03-wayfinder/      The Wayfinder map and its six research tickets
│   ├── 05-designs/        The published design document
│   ├── 98-index.md        Topic index and glossary of the tree
│   └── agents/            Notes for agents: issue tracker, triage labels, domain docs
└── scripts/               The link checker and the prose-lint notes
```

The tracker is a private Linear project. `AGENTS.md` is the door to it for coding agents.

## Where To Start

Read in this order:

1. [CONTEXT.md](CONTEXT.md), for the words: Platform, Tenant, Application, Subscription, Entitlement, and the rest.
2. The [design document](docs/05-designs/0502-saasamples.md), for the problem, the goals, the architecture, 26 alternatives, and a fourteen-stage implementation plan.
3. The [Wayfinder map](docs/03-wayfinder/0302-saasamples-map.md), for how the design was reached: the decisions so far, the open questions, and the scope.
4. [AGENTS.md](AGENTS.md), if you are a coding agent that will work in this repository.

## Branches

| Branch | Holds | Record |
| --- | --- | --- |
| `main` | The design documents, the glossary, and the Wayfinder record. No application code. | This page |
| `spike/s-339` | Code of the PostgreSQL 19 RLS, lease, and test-harness spike, run on 2026-12-03. Kept as evidence. | [Ticket S-339](docs/03-wayfinder/0303-tickets/030311-pg18-rls-livewire-epoch-spike.md) |
| `spike/s-340` | Code of the Laravel Rust portals and epoch spike, run on 2026-12-02. Kept as evidence. | [Ticket S-340](docs/03-wayfinder/0303-tickets/030313-laravel-rust-portals-epoch-spike.md) |

## Plan

| Phase | Delivers |
| --- | --- |
| 1a | `kernel`, `platform`, leases, RLS, the schema guard, RBAC, cache, the portal kit, both binaries, and Chinook on local disk |
| 1b | RustFS, Reverb, `PgListener`, live props |
| 2 | BFI |

The fourteen stages of the implementation plan are in the [design document](docs/05-designs/0502-saasamples.md).

## Licence

[MIT](LICENSE). No dataset is in this repository. The Chinook sample data is MIT-licensed upstream. The BFI box office data is not openly licensed, and this repository will not redistribute it.
