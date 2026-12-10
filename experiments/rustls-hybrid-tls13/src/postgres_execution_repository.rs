//! Tenant-scoped durable execution intent and lease operations.
//!
//! This is a PostgreSQL reference repository only. It does not call external
//! providers; dispatch remains disabled until provider fencing/reconciliation
//! has been independently implemented and reviewed.

use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

async fn set_tenant(tx: &mut Transaction<'_, Postgres>, tenant_id: &str) -> Result<(), sqlx::Error> {
    if tenant_id.trim().is_empty() {
        return Err(sqlx::Error::Protocol("tenant context must be non-empty".into()));
    }
    sqlx::query("SELECT set_config('aegis.tenant_id', $1, true)")
        .bind(tenant_id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

/// Principal constructed only after server-side authentication and tenant mapping.
#[derive(Clone, Debug)]
pub struct VerifiedExecutionPrincipal {
    tenant_id: String,
    principal_type: String,
    subject_id: String,
}

impl VerifiedExecutionPrincipal {
    pub(crate) fn from_verified_context(
        tenant_id: String,
        principal_type: String,
        subject_id: String,
    ) -> Result<Self, &'static str> {
        if tenant_id.trim().is_empty()
            || subject_id.trim().is_empty()
            || !matches!(principal_type.as_str(), "human" | "agent" | "service")
        {
            return Err("invalid verified execution principal");
        }
        Ok(Self { tenant_id, principal_type, subject_id })
    }
}

#[derive(Clone, Debug)]
pub struct NewExecutionIntent {
    pub agent_id: String,
    pub grant_id: String,
    pub operation_id: String,
    pub resource_id: String,
    pub idempotency_key: String,
    /// SHA-256 over versioned canonical semantic request bytes.
    pub request_digest: [u8; 32],
    /// Validated, secret-free semantic intent. Never pass raw model output.
    pub intent: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreatedExecution {
    pub execution_id: Uuid,
    pub grant_version: i64,
    pub already_existed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimedExecution {
    pub execution_id: Uuid,
    pub fencing_token: i64,
    pub lease_owner: String,
}

#[derive(Debug)]
pub enum CreateExecutionError {
    Database(sqlx::Error),
    NotAuthorized,
    IdempotencyConflict,
    InvalidInput,
}

impl From<sqlx::Error> for CreateExecutionError {
    fn from(value: sqlx::Error) -> Self { Self::Database(value) }
}

pub struct PostgresExecutionRepository {
    pool: PgPool,
}

impl PostgresExecutionRepository {
    pub fn new(pool: PgPool) -> Self { Self { pool } }

    /// Revalidates persisted authority and durably reserves an idempotency key.
    /// This method never performs network I/O.
    pub async fn create_intent(
        &self,
        principal: &VerifiedExecutionPrincipal,
        request: &NewExecutionIntent,
    ) -> Result<CreatedExecution, CreateExecutionError> {
        if request.agent_id.trim().is_empty()
            || request.grant_id.trim().is_empty()
            || request.operation_id.trim().is_empty()
            || request.resource_id.trim().is_empty()
            || !(22..=200).contains(&request.idempotency_key.len())
            || !request.intent.is_object()
        {
            return Err(CreateExecutionError::InvalidInput);
        }

        let mut tx = self.pool.begin().await?;
        set_tenant(&mut tx, &principal.tenant_id).await?;

        // Lock in the global order: agent, binding, grant. Revocation must use
        // the same order when it is extended to cancel pending/leased intents.
        let agent_ok: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM aegis_authority.agents WHERE tenant_id=$1 AND agent_id=$2 AND status='active' AND (expires_at IS NULL OR expires_at > clock_timestamp()) FOR SHARE)"
        )
        .bind(&principal.tenant_id).bind(&request.agent_id)
        .fetch_one(&mut *tx).await?;
        let binding_ok: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM aegis_authority.agent_invocation_bindings WHERE tenant_id=$1 AND agent_id=$2 AND principal_type=$3 AND subject_id=$4 AND not_before <= clock_timestamp() AND expires_at > clock_timestamp() AND revoked_at IS NULL FOR SHARE)"
        )
        .bind(&principal.tenant_id).bind(&request.agent_id)
        .bind(&principal.principal_type).bind(&principal.subject_id)
        .fetch_one(&mut *tx).await?;
        let grant_version: Option<i64> = sqlx::query_scalar(
            "SELECT grant_version FROM aegis_authority.tool_grants WHERE tenant_id=$1 AND agent_id=$2 AND grant_id=$3 AND operation_id=$4 AND resource_scope @> jsonb_build_object('ids', jsonb_build_array($5::text)) AND not_before <= clock_timestamp() AND expires_at > clock_timestamp() AND revoked_at IS NULL FOR SHARE"
        )
        .bind(&principal.tenant_id).bind(&request.agent_id).bind(&request.grant_id)
        .bind(&request.operation_id).bind(&request.resource_id)
        .fetch_optional(&mut *tx).await?;

        if !agent_ok || !binding_ok || grant_version.is_none() {
            tx.rollback().await?;
            return Err(CreateExecutionError::NotAuthorized);
        }
        let grant_version = grant_version.expect("checked above");
        let proposed_id = Uuid::new_v4();
        let inserted: Option<Uuid> = sqlx::query_scalar(
            "INSERT INTO aegis_authority.tool_execution_intents (tenant_id, execution_id, agent_id, grant_id, grant_version, principal_type, principal_subject_id, operation_id, idempotency_key, request_digest, intent, status) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,'pending') ON CONFLICT (tenant_id, principal_type, principal_subject_id, operation_id, idempotency_key) DO NOTHING RETURNING execution_id"
        )
        .bind(&principal.tenant_id).bind(proposed_id).bind(&request.agent_id)
        .bind(&request.grant_id).bind(grant_version).bind(&principal.principal_type)
        .bind(&principal.subject_id).bind(&request.operation_id).bind(&request.idempotency_key)
        .bind(request.request_digest.as_slice()).bind(&request.intent)
        .fetch_optional(&mut *tx).await?;

        let result = if let Some(execution_id) = inserted {
            CreatedExecution { execution_id, grant_version, already_existed: false }
        } else {
            let existing: (Uuid, Vec<u8>, i64) = sqlx::query_as(
                "SELECT execution_id, request_digest, grant_version FROM aegis_authority.tool_execution_intents WHERE tenant_id=$1 AND principal_type=$2 AND principal_subject_id=$3 AND operation_id=$4 AND idempotency_key=$5"
            )
            .bind(&principal.tenant_id).bind(&principal.principal_type)
            .bind(&principal.subject_id).bind(&request.operation_id).bind(&request.idempotency_key)
            .fetch_one(&mut *tx).await?;
            if existing.1.as_slice() != request.request_digest.as_slice() {
                tx.rollback().await?;
                return Err(CreateExecutionError::IdempotencyConflict);
            }
            CreatedExecution { execution_id: existing.0, grant_version: existing.2, already_existed: true }
        };
        tx.commit().await?;
        Ok(result)
    }

    /// Atomically claims one pending/expired pre-dispatch intent for this tenant.
    /// The monotonically increasing token fences stale database writers.
    pub async fn claim_one(
        &self,
        tenant_id: &str,
        worker_id: &str,
        lease_seconds: i64,
    ) -> Result<Option<ClaimedExecution>, sqlx::Error> {
        if tenant_id.trim().is_empty() || worker_id.trim().is_empty()
            || !(1..=300).contains(&lease_seconds)
        {
            return Err(sqlx::Error::Protocol("invalid lease claim parameters".into()));
        }
        let mut tx = self.pool.begin().await?;
        set_tenant(&mut tx, tenant_id).await?;
        let claimed: Option<(Uuid, i64)> = sqlx::query_as(
            "WITH candidate AS (SELECT tenant_id, execution_id FROM aegis_authority.tool_execution_intents WHERE tenant_id=$1 AND (status='pending' OR (status='leased' AND lease_expires_at <= clock_timestamp())) ORDER BY created_at FOR UPDATE SKIP LOCKED LIMIT 1) UPDATE aegis_authority.tool_execution_intents i SET status='leased', lease_owner=$2, lease_expires_at=clock_timestamp() + ($3 * interval '1 second'), fencing_token=i.fencing_token + 1, updated_at=clock_timestamp() FROM candidate c WHERE i.tenant_id=c.tenant_id AND i.execution_id=c.execution_id RETURNING i.execution_id, i.fencing_token"
        )
        .bind(tenant_id).bind(worker_id).bind(lease_seconds)
        .fetch_optional(&mut *tx).await?;

        if let Some((execution_id, token)) = claimed {
            sqlx::query(
                "INSERT INTO aegis_authority.tool_execution_lease_events (event_id, tenant_id, execution_id, fencing_token, lease_owner, event_type) VALUES ($1,$2,$3,$4,$5,'acquired')"
            )
            .bind(Uuid::new_v4()).bind(tenant_id).bind(execution_id).bind(token).bind(worker_id)
            .execute(&mut *tx).await?;
            tx.commit().await?;
            Ok(Some(ClaimedExecution { execution_id, fencing_token: token, lease_owner: worker_id.to_owned() }))
        } else {
            tx.commit().await?;
            Ok(None)
        }
    }
}
