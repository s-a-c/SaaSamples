# SaaSamples

A multi-tenant SaaS platform that grants or revokes tenant access to independent domain applications based on active subscriptions.

## Language

### Platform and Tenancy

**Platform**:
The overarching multi-tenant service that hosts tenants, subscriptions, and the application catalog.
_Avoid_: System, host, master app

**Tenant**:
An isolated subscribing organization that holds memberships, subscriptions, and domain data.
_Avoid_: Account, company, workspace, client

**Identity**:
A human authentication credential that can hold memberships across one or more tenants.
_Avoid_: Account, profile, seat

**Member**:
An identity's active association with a single tenant inside that tenant's security boundary.
_Avoid_: Account holder, seat, tenant user

**Tenant Administrator**:
A member authorized to manage memberships, roles, permissions, and settings inside one tenant.
_Avoid_: Org admin, workspace owner

**Platform Operator**:
A separately authenticated platform administrator authorized to govern tenants, plans, and platform-wide operations across tenant boundaries.
_Avoid_: Superuser, god user, global admin

### Applications and Subscriptions

**Application**:
An independently subscribable domain product (such as Chinook or BFI) enabled or disabled per tenant.
_Avoid_: Module, plugin, feature, package

**Application Contract**:
The formal boundary defining an application's identity, schema ownership, permission catalog, and portal contributions to the platform.
_Avoid_: Plugin API, module hook

**Plan**:
A named commercial tier that bundles a baseline set of applications and limits offered to tenants.
_Avoid_: Package, SKU, bundle

**Add-on**:
An individual application entitlement attached to a tenant subscription outside its baseline plan.
_Avoid_: Extra, bolt-on, upgrade flag

**Subscription**:
A commercial agreement attaching a tenant to a plan and optional add-ons over a lifecycle state.
_Avoid_: License, billing record, contract

**Entitlement**:
The effective, time-bounded authorization granting a tenant access to a specific application under its active subscription or add-on.
_Avoid_: Feature flag, toggle, unlock

**Entitlement Ledger**:
The append-only record of subscription and entitlement state changes. Current tenant access is the ledger read as of now.
_Avoid_: Billing log, status flag

### Access Control

**Role**:
A named bundle of permissions assigned to an actor (a platform operator or a tenant member) within one access scope.
_Avoid_: Group, profile, level

**Permission**:
An atomic capability allowing an actor to perform one specific action on a domain resource.
_Avoid_: Privilege, right, claim

**Access Scope**:
The explicit boundary (`platform`, `tenant`, or `tenant-application`) within which a role assignment takes effect.
_Avoid_: Team, context, namespace

### Portals and Surfaces

**Platform Portal**:
The administrative surface used by platform operators to govern tenants, plans, subscriptions, and the application catalog.
_Avoid_: Super-admin, master backend

**Tenant Admin Portal**:
The administrative surface used by tenant administrators to manage members, roles, permissions, and tenant settings.
_Avoid_: Org dashboard, settings area

**Application Portal**:
The authenticated tenant surface where members operate their enabled applications.
_Avoid_: Frontend, storefront, public site, workspace
