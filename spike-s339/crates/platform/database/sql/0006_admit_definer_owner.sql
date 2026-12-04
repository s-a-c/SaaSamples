-- Found by the spike, claim 2. Not in the design.
--
-- `platform.entitlement_is_open` and `platform.impersonation_allows` are `SECURITY DEFINER`,
-- and migrations make them as `role_migrator`. So `role_migrator` owns them and the tables they
-- read. It is `NOBYPASSRLS`, and `FORCE ROW LEVEL SECURITY` applies to an owner like that.
-- Inside each function the read runs as `role_migrator`, and without a policy that names the
-- role it reads no row.
--
-- The design has no such policy, so the Entitlement is never open and no grant is ever allowed.
-- Both fail closed. A policy on some of the tables and not all fails open: with the grants
-- readable and the revocations not, a revoked grant is allowed.
--
-- These three policies admit `role_migrator` to the three tables the functions read. The choice
-- of remedy is the author's. The ticket lists the others.

CREATE POLICY entitlements_definer_read
    ON platform.entitlements FOR SELECT TO role_migrator USING (true);

CREATE POLICY grants_definer_read
    ON platform.impersonation_grants FOR SELECT TO role_migrator USING (true);

CREATE POLICY revocations_definer_read
    ON platform.impersonation_revocations FOR SELECT TO role_migrator USING (true);
