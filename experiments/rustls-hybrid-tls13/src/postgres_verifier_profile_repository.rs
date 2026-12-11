//! Runtime-integrated verifier-profile allocation and registration.
//!
//! The allocator is invoked only through this repository. Tenant and actor
//! identity are carried by a non-deserializable context constructed by trusted
//! in-crate authentication code. A reservation and profile registration occur
//! in one PostgreSQL transaction; failed registration rolls the reservation
//! back, while a separately committed reservation remains permanently burned.
//!
//! Experimental reference implementation; production PKI and role provisioning
//! remain deployment responsibilities.

use chrono::{DateTime, Utc};
use sqlx::{PgPool, Postgres, Transaction};

#[derive(Clone, Debug)]
pub struct VerifiedRegistrarContext {
    tenant_id: String,
    actor_subject_id: String,
}

impl VerifiedRegistrarContext {
    /// Only trusted server-side authentication/authorization code may construct
    /// this context. Do not expose it through request parsing or model output.
    pub(crate) fn from_verified_server_context(
        tenant_id: String,
        actor_subject_id: String,
    ) -> Result<Self, ProfileRegistrationError> {
        if tenant_id.trim().is_empty() || actor_subject_id.trim().is_empty() {
            return Err(ProfileRegistrationError::InvalidTrustedContext);
        }
        Ok(Self { tenant_id, actor_subject_id })
    }
}

#[derive(Clone, Debug)]
pub struct NewVerifierProfile {
    pub profile_id: String,
    pub issuer_id: String,
    pub environment: String,
    pub trust_anchor_sha256: [u8; 32],
    pub not_before: DateTime<Utc>,
    pub not_after: DateTime<Utc>,
    pub reason_code: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RegisteredVerifierProfile {
    pub profile_id: String,
    pub profile_version: i64,
    pub reservation_id: uuid::Uuid,
    pub tenant_id: String,
    pub environment: String,
}

#[derive(Debug)]
pub enum ProfileRegistrationError {
    InvalidTrustedContext,
    InvalidInput,
    Database(sqlx::Error),
    ReservationNotConsumed,
}

impl From<sqlx::Error> for ProfileRegistrationError {
    fn from(error: sqlx::Error) -> Self { Self::Database(error) }
}

pub struct PostgresVerifierProfileRepository {
    pool: PgPool,
}

impl PostgresVerifierProfileRepository {
    pub fn new(pool: PgPool) -> Self { Self { pool } }

    /// Allocate and register a profile atomically.
    ///
    /// The tenant and actor GUCs are derived only from the verified context.
    /// The application DB role must be granted EXECUTE on the allocator
    /// function, SELECT on reservation rows, and INSERT on profile rows; it
    /// must not receive direct write privileges on counters/reservations/events.
    pub async fn reserve_and_register(
        &self,
        registrar: &VerifiedRegistrarContext,
        profile: &NewVerifierProfile,
    ) -> Result<RegisteredVerifierProfile, ProfileRegistrationError> {
        if profile.profile_id.trim().is_empty()
            || profile.profile_id.len() > 200
            || profile.issuer_id.trim().is_empty()
            || profile.environment.trim().is_empty()
            || profile.reason_code.trim().is_empty()
            || profile.reason_code.len() > 200
            || profile.not_after <= profile.not_before
        {
            return Err(ProfileRegistrationError::InvalidInput);
        }

        let mut tx = self.pool.begin().await?;
        set_verified_context(&mut tx, &registrar.tenant_id, &registrar.actor_subject_id).await?;

        let reservation: (i64, uuid::Uuid) = sqlx::query_as(
            r#"SELECT allocated_version, allocated_reservation_id
             FROM aegis_authority.reserve_workload_verifier_profile_version(
               $1, $2, $3, $4, $5, $6, $7)"#
        )
        .bind(&profile.profile_id)
        .bind(&profile.issuer_id)
        .bind(&profile.environment)
        .bind(profile.trust_anchor_sha256.as_slice())
        .bind(profile.not_before)
        .bind(profile.not_after)
        .bind(&profile.reason_code)
        .fetch_one(&mut *tx)
        .await?;

        // Read back the immutable reservation rather than copying caller
        // values into the profile row. The INSERT trigger independently checks
        // every immutable field and consumes this exact reservation.
        let registered: Option<i64> = sqlx::query_scalar(
            r#"INSERT INTO aegis_authority.workload_verifier_profiles (
               tenant_id, profile_id, profile_version, version_reservation_id,
               issuer_id, environment, trust_anchor_sha256, status,
               not_before, not_after, created_by
             ) SELECT tenant_id, profile_id, profile_version, reservation_id,
                      issuer_id, environment, trust_anchor_sha256, 'pending',
                      not_before, not_after, created_by
               FROM aegis_authority.workload_verifier_profile_version_reservations
              WHERE tenant_id = $1 AND profile_id = $2 AND profile_version = $3
                AND reservation_id = $4 AND status = 'reserved'
             RETURNING profile_version"#
        )
        .bind(&registrar.tenant_id)
        .bind(&profile.profile_id)
        .bind(reservation.0)
        .bind(reservation.1)
        .fetch_optional(&mut *tx)
        .await?;

        let Some(profile_version) = registered else {
            tx.rollback().await?;
            return Err(ProfileRegistrationError::ReservationNotConsumed);
        };

        tx.commit().await?;
        Ok(RegisteredVerifierProfile {
            profile_id: profile.profile_id.clone(),
            profile_version,
            reservation_id: reservation.1,
            tenant_id: registrar.tenant_id.clone(),
            environment: profile.environment.clone(),
        })
    }
}

async fn set_verified_context(
    tx: &mut Transaction<'_, Postgres>,
    tenant_id: &str,
    actor_subject_id: &str,
) -> Result<(), sqlx::Error> {
    if tenant_id.trim().is_empty() || actor_subject_id.trim().is_empty() {
        return Err(sqlx::Error::Protocol("verified tenant and actor context are required".into()));
    }
    sqlx::query(
        r#"SELECT set_config('aegis.tenant_id', $1, true),
                set_config('aegis.actor_subject_id', $2, true)"#
    )
    .bind(tenant_id)
    .bind(actor_subject_id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_missing_verified_tenant_or_actor() {
        assert!(matches!(
            VerifiedRegistrarContext::from_verified_server_context(" ".into(), "human:1".into()),
            Err(ProfileRegistrationError::InvalidTrustedContext)
        ));
        assert!(matches!(
            VerifiedRegistrarContext::from_verified_server_context("tenant-a".into(), "".into()),
            Err(ProfileRegistrationError::InvalidTrustedContext)
        ));
    }

    #[tokio::test]
    async fn rejects_invalid_profile_window_before_database_access() {
        let registrar = VerifiedRegistrarContext::from_verified_server_context(
            "tenant-a".into(), "human:registrar".into()
        ).expect("trusted context");
        let now = Utc::now();
        let profile = NewVerifierProfile {
            profile_id: "profile".into(),
            issuer_id: "issuer".into(),
            environment: "prod".into(),
            trust_anchor_sha256: [7u8; 32],
            not_before: now,
            not_after: now,
            reason_code: "initial".into(),
        };
        let pool = PgPool::connect_lazy("postgres://unused:unused@127.0.0.1:1/unused")
            .expect("lazy pool");
        let repository = PostgresVerifierProfileRepository::new(pool);
        assert!(matches!(
            repository.reserve_and_register(&registrar, &profile).await,
            Err(ProfileRegistrationError::InvalidInput)
        ));
}
}


// Runtime lifecycle operations are deliberately separate from profile allocation.
// A server authorization layer must construct this context after checking the
// operator's tenant-scoped lifecycle permissions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProfileLifecycleAction {
    Activate,
    Disable,
    Revoke,
}

#[derive(Clone, Debug)]
pub struct VerifiedProfileLifecycleContext {
    tenant_id: String,
    actor_subject_id: String,
    correlation_id: String,
    allowed_actions: Vec<ProfileLifecycleAction>,
}

impl VerifiedProfileLifecycleContext {
    pub(crate) fn from_authorized_server_context(
        tenant_id: String,
        actor_subject_id: String,
        correlation_id: String,
        allowed_actions: Vec<ProfileLifecycleAction>,
    ) -> Result<Self, ProfileLifecycleError> {
        if tenant_id.trim().is_empty()
            || actor_subject_id.trim().is_empty()
            || correlation_id.trim().is_empty()
            || allowed_actions.is_empty()
        {
            return Err(ProfileLifecycleError::InvalidTrustedContext);
        }
        Ok(Self { tenant_id, actor_subject_id, correlation_id, allowed_actions })
    }

    fn permits(&self, action: ProfileLifecycleAction) -> bool {
        self.allowed_actions.contains(&action)
    }
}

#[derive(Clone, Debug)]
pub struct ProfileLifecycleCommand {
    pub profile_id: String,
    pub profile_version: i64,
    pub expected_row_version: i64,
    pub action: ProfileLifecycleAction,
    pub reason_code: String,
    /// When activating a replacement, name the currently active version.
    /// The old version remains active during an explicit overlap window.
    pub rotation_from: Option<(i64, i64)>, // (old profile version, expected row_version)
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProfileLifecycleResult {
    pub profile_id: String,
    pub profile_version: i64,
    pub status: String,
    pub row_version: i64,
    pub audit_event_type: String,
}

#[derive(Debug)]
pub enum ProfileLifecycleError {
    InvalidTrustedContext,
    Unauthorized,
    InvalidInput,
    NotFound,
    StaleVersion,
    InvalidTransition,
    InvalidRotation,
    Database(sqlx::Error),
}

impl From<sqlx::Error> for ProfileLifecycleError {
    fn from(error: sqlx::Error) -> Self { Self::Database(error) }
}

impl PostgresVerifierProfileRepository {
    /// Apply a tenant-scoped, optimistic-concurrency-guarded lifecycle change.
    ///
    /// For rotation, the replacement activation and verification of the old
    /// active version occur under row locks in ascending version order. Both
    /// versions remain active after this operation; retirement of the old
    /// version is a separate, explicit disable/revoke command.
    pub async fn apply_lifecycle(
        &self,
        operator: &VerifiedProfileLifecycleContext,
        command: &ProfileLifecycleCommand,
    ) -> Result<ProfileLifecycleResult, ProfileLifecycleError> {
        if !operator.permits(command.action) {
            return Err(ProfileLifecycleError::Unauthorized);
        }
        if command.profile_id.trim().is_empty()
            || command.profile_version <= 0
            || command.expected_row_version <= 0
            || command.reason_code.trim().is_empty()
            || command.reason_code.len() > 200
            || (command.rotation_from.is_some()
                && command.action != ProfileLifecycleAction::Activate)
            || command.rotation_from.is_some_and(|(version, row_version)| {
                version <= 0 || version == command.profile_version || row_version <= 0
            })
        {
            return Err(ProfileLifecycleError::InvalidInput);
        }

        let mut tx = self.pool.begin().await?;
        set_verified_context(&mut tx, &operator.tenant_id, &operator.actor_subject_id).await?;

        // Lock both versions in a stable order to avoid rotation deadlocks.
        let mut versions = vec![command.profile_version];
        if let Some((old_version, _)) = command.rotation_from {
            versions.push(old_version);
            versions.sort_unstable();
        }
        let rows: Vec<(i64, String, i64)> = sqlx::query_as(
            r#"SELECT profile_version, status, row_version
                 FROM aegis_authority.workload_verifier_profiles
                WHERE tenant_id = $1 AND profile_id = $2
                  AND profile_version = ANY($3)
                ORDER BY profile_version
                FOR UPDATE"#
        )
        .bind(&operator.tenant_id)
        .bind(&command.profile_id)
        .bind(&versions)
        .fetch_all(&mut *tx)
        .await?;

        let Some((_, current_status, current_row_version)) =
            rows.iter().find(|(version, _, _)| *version == command.profile_version)
        else {
            tx.rollback().await?;
            return Err(ProfileLifecycleError::NotFound);
        };
        if *current_row_version != command.expected_row_version {
            tx.rollback().await?;
            return Err(ProfileLifecycleError::StaleVersion);
        }

        let (new_status, event_type, rotation_from_version) = match command.action {
            ProfileLifecycleAction::Activate => {
                if current_status != "pending" {
                    tx.rollback().await?;
                    return Err(ProfileLifecycleError::InvalidTransition);
                }
                if let Some((old_version, old_row_version)) = command.rotation_from {
                    let Some((_, old_status, actual_old_row_version)) =
                        rows.iter().find(|(version, _, _)| *version == old_version)
                    else {
                        tx.rollback().await?;
                        return Err(ProfileLifecycleError::InvalidRotation);
                    };
                    if old_status != "active" || *actual_old_row_version != old_row_version {
                        tx.rollback().await?;
                        return Err(ProfileLifecycleError::InvalidRotation);
                    }
                    ("active", "profile_rotated", Some(old_version))
                } else {
                    ("active", "profile_activated", None)
                }
            }
            ProfileLifecycleAction::Disable => {
                if current_status != "active" {
                    tx.rollback().await?;
                    return Err(ProfileLifecycleError::InvalidTransition);
                }
                ("disabled", "profile_disabled", None)
            }
            ProfileLifecycleAction::Revoke => {
                if !matches!(current_status.as_str(), "pending" | "active" | "disabled") {
                    tx.rollback().await?;
                    return Err(ProfileLifecycleError::InvalidTransition);
                }
                ("revoked", "profile_revoked", None)
            }
        };

        let updated: Option<i64> = sqlx::query_scalar(
            r#"UPDATE aegis_authority.workload_verifier_profiles
                  SET status = $1,
                      revoked_at = CASE WHEN $1 = 'revoked'
                                        THEN clock_timestamp() ELSE NULL END,
                      reason_code = $2,
                      row_version = row_version + 1,
                      updated_at = clock_timestamp()
                WHERE tenant_id = $3 AND profile_id = $4
                  AND profile_version = $5 AND row_version = $6
                RETURNING row_version"#
        )
        .bind(new_status)
        .bind(&command.reason_code)
        .bind(&operator.tenant_id)
        .bind(&command.profile_id)
        .bind(command.profile_version)
        .bind(command.expected_row_version)
        .fetch_optional(&mut *tx)
        .await?;
        let Some(new_row_version) = updated else {
            tx.rollback().await?;
            return Err(ProfileLifecycleError::StaleVersion);
        };

        let details = match rotation_from_version {
            Some(old_version) => serde_json::json!({
                "from_profile_version": old_version,
                "to_profile_version": command.profile_version,
                "overlap": "explicit"
            }),
            None => serde_json::json!({
                "profile_version": command.profile_version
            }),
        };
        sqlx::query(
            r#"INSERT INTO aegis_authority.workload_verifier_profile_audit_events
               (tenant_id, event_id, profile_id, profile_version, event_type,
                actor_subject_id, correlation_id, reason_code, details)
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)"#
        )
        .bind(&operator.tenant_id)
        .bind(uuid::Uuid::new_v4().to_string())
        .bind(&command.profile_id)
        .bind(command.profile_version)
        .bind(event_type)
        .bind(&operator.actor_subject_id)
        .bind(&operator.correlation_id)
        .bind(&command.reason_code)
        .bind(details)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(ProfileLifecycleResult {
            profile_id: command.profile_id.clone(),
            profile_version: command.profile_version,
            status: new_status.to_owned(),
            row_version: new_row_version,
            audit_event_type: event_type.to_owned(),
        })
    }
}


// PostgreSQL-backed lifecycle contract tests. The CI job supplies a disposable
// PostgreSQL 16 database; without DATABASE_URL these tests are skipped locally.
#[cfg(test)]
mod lifecycle_tests {
    use super::*;
    use sqlx::postgres::PgPoolOptions;

    async fn seed_issuer(pool: &PgPool, tenant: &str, issuer: &str, fingerprint: &[u8; 32]) {
        let mut tx = pool.begin().await.expect("begin issuer fixture");
        set_verified_context(&mut tx, tenant, "human:lifecycle-test")
            .await.expect("set trusted fixture context");
        sqlx::query(
            r#"INSERT INTO aegis_authority.workload_trust_issuers
               (tenant_id, issuer_id, environment, trust_domain, issuer_name,
                certificate_fingerprint, status, not_before, not_after, created_by)
               VALUES ($1, $2, 'prod', 'lifecycle.test', 'Lifecycle test issuer',
                       $3, 'active', clock_timestamp() - interval '1 hour',
                       clock_timestamp() + interval '2 days', 'human:lifecycle-test')"#
        )
        .bind(tenant)
        .bind(issuer)
        .bind(fingerprint.as_slice())
        .execute(&mut *tx).await.expect("insert test issuer");
        tx.commit().await.expect("commit issuer fixture");
    }

    #[tokio::test]
    async fn runtime_lifecycle_enforces_rotation_overlap_permissions_and_audit() {
        let Ok(database_url) = std::env::var("DATABASE_URL") else { return; };
        let pool = PgPoolOptions::new().max_connections(6)
            .connect(&database_url).await.expect("connect PostgreSQL");
        let tenant = format!("lifecycle-tenant-{}", uuid::Uuid::new_v4());
        let issuer = uuid::Uuid::new_v4().to_string();
        let profile_id = format!("verifier-{}", uuid::Uuid::new_v4());
        let fingerprint = [0x5au8; 32];
        seed_issuer(&pool, &tenant, &issuer, &fingerprint).await;

        let registrar = VerifiedRegistrarContext::from_verified_server_context(
            tenant.clone(), "human:registrar".into()
        ).expect("verified registrar");
        let repository = PostgresVerifierProfileRepository::new(pool.clone());
        let now = Utc::now();
        let make_profile = |reason: &str| NewVerifierProfile {
            profile_id: profile_id.clone(),
            issuer_id: issuer.clone(),
            environment: "prod".into(),
            trust_anchor_sha256: fingerprint,
            not_before: now - chrono::Duration::minutes(1),
            not_after: now + chrono::Duration::hours(2),
            reason_code: reason.into(),
        };
        let v1 = repository.reserve_and_register(&registrar, &make_profile("initial"))
            .await.expect("register v1");
        let v2 = repository.reserve_and_register(&registrar, &make_profile("rotation"))
            .await.expect("register v2");
        assert_eq!((v1.profile_version, v2.profile_version), (1, 2));

        let operator = VerifiedProfileLifecycleContext::from_authorized_server_context(
            tenant.clone(), "human:security-admin".into(), uuid::Uuid::new_v4().to_string(),
            vec![ProfileLifecycleAction::Activate, ProfileLifecycleAction::Disable,
                 ProfileLifecycleAction::Revoke]
        ).expect("authorized lifecycle operator");

        let activated = repository.apply_lifecycle(&operator, &ProfileLifecycleCommand {
            profile_id: profile_id.clone(), profile_version: 1, expected_row_version: 1,
            action: ProfileLifecycleAction::Activate, reason_code: "initial-activation".into(),
            rotation_from: None,
        }).await.expect("activate v1");
        assert_eq!(activated.status, "active");
        assert_eq!(activated.row_version, 2);

        let rotated = repository.apply_lifecycle(&operator, &ProfileLifecycleCommand {
            profile_id: profile_id.clone(), profile_version: 2, expected_row_version: 1,
            action: ProfileLifecycleAction::Activate, reason_code: "planned-rotation".into(),
            rotation_from: Some((1, activated.row_version)),
        }).await.expect("activate v2 for explicit overlap");
        assert_eq!(rotated.audit_event_type, "profile_rotated");

        let statuses: Vec<(i64, String)> = {
            let mut tx = pool.begin().await.expect("begin status read");
            set_verified_context(&mut tx, &tenant, "human:security-admin")
                .await.expect("set status tenant");
            let rows = sqlx::query_as(
                r#"SELECT profile_version, status
                     FROM aegis_authority.workload_verifier_profiles
                    WHERE tenant_id=$1 AND profile_id=$2 ORDER BY profile_version"#
            ).bind(&tenant).bind(&profile_id).fetch_all(&mut *tx).await
                .expect("read overlap statuses");
            tx.commit().await.expect("commit status read");
            rows
        };
        assert_eq!(statuses, vec![(1, "active".into()), (2, "active".into())]);

        let unauthorized = VerifiedProfileLifecycleContext::from_authorized_server_context(
            tenant.clone(), "human:read-only".into(), uuid::Uuid::new_v4().to_string(),
            vec![ProfileLifecycleAction::Activate]
        ).expect("verified read-only principal");
        let denied = repository.apply_lifecycle(&unauthorized, &ProfileLifecycleCommand {
            profile_id: profile_id.clone(), profile_version: 1,
            expected_row_version: activated.row_version, action: ProfileLifecycleAction::Disable,
            reason_code: "not-authorized".into(), rotation_from: None,
        }).await;
        assert!(matches!(denied, Err(ProfileLifecycleError::Unauthorized)));

        let disabled = repository.apply_lifecycle(&operator, &ProfileLifecycleCommand {
            profile_id: profile_id.clone(), profile_version: 1,
            expected_row_version: activated.row_version, action: ProfileLifecycleAction::Disable,
            reason_code: "retire-old-version".into(), rotation_from: None,
        }).await.expect("disable old version after overlap");
        assert_eq!(disabled.status, "disabled");

        let stale = repository.apply_lifecycle(&operator, &ProfileLifecycleCommand {
            profile_id: profile_id.clone(), profile_version: 1,
            expected_row_version: activated.row_version, action: ProfileLifecycleAction::Revoke,
            reason_code: "stale-command".into(), rotation_from: None,
        }).await;
        assert!(matches!(stale, Err(ProfileLifecycleError::StaleVersion)));

        let revoked = repository.apply_lifecycle(&operator, &ProfileLifecycleCommand {
            profile_id: profile_id.clone(), profile_version: 2,
            expected_row_version: rotated.row_version, action: ProfileLifecycleAction::Revoke,
            reason_code: "emergency-revoke".into(), rotation_from: None,
        }).await.expect("revoke replacement");
        assert_eq!(revoked.status, "revoked");

        let mut tx = pool.begin().await.expect("begin audit read");
        set_verified_context(&mut tx, &tenant, "human:security-admin")
            .await.expect("set audit tenant");
        let audit_count: i64 = sqlx::query_scalar(
            r#"SELECT count(*) FROM aegis_authority.workload_verifier_profile_audit_events
                WHERE tenant_id=$1 AND profile_id=$2"#
        ).bind(&tenant).bind(&profile_id).fetch_one(&mut *tx).await
            .expect("count lifecycle audit");
        tx.commit().await.expect("commit audit read");
        assert_eq!(audit_count, 4);
    }
}
