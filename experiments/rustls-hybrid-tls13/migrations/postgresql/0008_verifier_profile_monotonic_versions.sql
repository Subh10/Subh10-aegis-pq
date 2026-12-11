-- Enforce monotonic, non-reusable verifier profile versions per tenant/profile.
-- Concurrent registrations serialize on a transaction-scoped advisory lock.
-- Registered versions cannot be deleted and then silently reused.
-- Experimental PostgreSQL reference implementation; administrative superuser
-- operations such as dropping/truncating the table remain outside this boundary.
BEGIN;

CREATE FUNCTION aegis_authority.enforce_verifier_profile_version_allocation()
RETURNS trigger
LANGUAGE plpgsql
AS $$
DECLARE
    expected_version bigint;
BEGIN
    IF TG_OP = 'DELETE' THEN
        RAISE EXCEPTION 'registered verifier profile versions cannot be deleted'
            USING ERRCODE = 'restrict_violation';
    END IF;

    -- The lock key is scoped to the tenant and profile. Hash collisions only
    -- serialize unrelated registrations; they cannot weaken correctness.
    PERFORM pg_advisory_xact_lock(
        hashtextextended(NEW.tenant_id || chr(31) || NEW.profile_id, 0)
    );

    SELECT COALESCE(MAX(profile_version), 0) + 1
      INTO expected_version
      FROM aegis_authority.workload_verifier_profiles
     WHERE tenant_id = NEW.tenant_id
       AND profile_id = NEW.profile_id;

    IF NEW.profile_version <> expected_version THEN
        RAISE EXCEPTION
            'verifier profile version must be the next version for tenant/profile (expected %, got %)',
            expected_version, NEW.profile_version
            USING ERRCODE = 'check_violation';
    END IF;

    RETURN NEW;
END;
$$;

CREATE TRIGGER workload_verifier_profile_version_allocation
    BEFORE INSERT OR DELETE ON aegis_authority.workload_verifier_profiles
    FOR EACH ROW
    EXECUTE FUNCTION aegis_authority.enforce_verifier_profile_version_allocation();

COMMIT;
