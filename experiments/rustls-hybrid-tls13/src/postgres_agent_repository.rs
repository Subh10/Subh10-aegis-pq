//! PostgreSQL-backed agent registry repository for the isolated experiment.
//!
//! The caller must supply an authenticated, tenant-scoped administrator
//! context produced by the service's trusted authentication/authorization
//! boundary. This module does not authenticate humans or issue credentials.
//! It is not yet wired to a production tool-execution service.

use chrono::{DateTime, Utc};
use serde_json::json;
use sqlx::{PgPool, Postgres, Transaction};

/// Opaque tenant-administrator context passed by a trusted server boundary.
///
/// External crates cannot construct this value. The crate-private constructor
/// is a trust boundary: only call it after authenticating the caller and
/// authorizing tenant-administrator privileges. This type does not itself
/// verify credentials or establish administrator authority.
#[derive(Clone, Debug)]
pub struct TenantAdministrator {
    tenant_id: String,
    subject_id: String,
}

impl TenantAdministrator {
    /// Construct only from a verified server-side identity and admin decision.
    ///
    /// This is crate-private intentionally; never expose it through an
    /// untrusted API, deserializer, model output, or user-controlled input.
    pub(crate) fn from_verified_context(
        tenant_id: String,
        subject_id: String,
    ) -> Result<Self, &'static str> {
        if tenant_id.trim().is_empty() || subject_id.trim().is_empty() {
            return Err("tenant and administrator subject must be non-empty");
        }
        Ok(Self { tenant_id, subject_id })
    }

    pub fn tenant_id(&self) -> &str {
        &self.tenant_id
    }

    pub fn subject_id(&self) -> &str {
        &self.subject_id
    }
}

#[derive(Clone, Debug)]
pub struct NewAgent {
    pub agent_id: String,
    pub display_name: String,
    pub purpose: String,
    pub agent_type: String,
    pub environment: String,
    pub owner_subject_id: String,
    pub model_policy_id: String,
    pub binding_id: String,
    pub binding_principal_type: String,
    pub binding_subject_id: String,
    pub binding_not_before: DateTime<Utc>,
    pub binding_expires_at: DateTime<Utc>,
}

#[derive(Clone, Debug)]
pub struct NewToolGrant {
    pub grant_id: String,
    pub grant_version: i64,
    pub tool_id: String,
    pub operation_id: String,
    pub schema_version: i32,
    pub side_effect_class: String,
    pub resource_ids: Vec<String>,
    pub not_before: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

#[derive(Clone, Debug)]
pub struct ToolAuthorization {
    pub tenant_id: String,
    pub agent_id: String,
    pub principal_type: String,
    pub subject_id: String,
    pub environment: String,
    pub tool_id: String,
    pub operation_id: String,
    pub schema_version: i32,
    pub side_effect_class: String,
    pub resource_id: String,
}

pub struct PostgresAgentRepository {
    pool: PgPool,
}

impl PostgresAgentRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Atomically registers an agent, its initial invocation binding, and audit event.
    /// The administrator context must come from trusted server-side authentication.
    pub async fn register_agent(
        &self,
        actor: &TenantAdministrator,
        agent: &NewAgent,
    ) -> Result<(), sqlx::Error> {
        if actor.tenant_id.is_empty()
            || actor.subject_id.is_empty()
            || agent.agent_id.is_empty()
            || agent.binding_expires_at <= agent.binding_not_before
        {
            return Err(sqlx::Error::Protocol("invalid registration input".into()));
        }

        let mut tx: Transaction<'_, Postgres> = self.pool.begin().await?;
        sqlx::query(
            r#"INSERT INTO aegis_authority.agents
               (tenant_id, agent_id, display_name, purpose, owner_subject_id,
                agent_type, environment, status, model_policy_id)
               VALUES ($1,$2,$3,$4,$5,$6,$7,'pending',$8)"#,
        )
        .bind(&actor.tenant_id)
        .bind(&agent.agent_id)
        .bind(&agent.display_name)
        .bind(&agent.purpose)
        .bind(&agent.owner_subject_id)
        .bind(&agent.agent_type)
        .bind(&agent.environment)
        .bind(&agent.model_policy_id)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            r#"INSERT INTO aegis_authority.agent_invocation_bindings
               (tenant_id, agent_id, binding_id, principal_type, subject_id,
                environment, not_before, expires_at, created_by)
               VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9)"#,
        )
        .bind(&actor.tenant_id)
        .bind(&agent.agent_id)
        .bind(&agent.binding_id)
        .bind(&agent.binding_principal_type)
        .bind(&agent.binding_subject_id)
        .bind(&agent.environment)
        .bind(agent.binding_not_before)
        .bind(agent.binding_expires_at)
        .bind(&actor.subject_id)
        .execute(&mut *tx)
        .await?;

        insert_audit(
            &mut tx,
            "agent_registered",
            &actor.tenant_id,
            &agent.agent_id,
            "human",
            &actor.subject_id,
            "not_applicable",
            "registration",
        )
        .await?;

        tx.commit().await
    }

    /// Adds a grant under an authenticated tenant administrator context.
    pub async fn add_tool_grant(
        &self,
        actor: &TenantAdministrator,
        agent_id: &str,
        grant: &NewToolGrant,
    ) -> Result<(), sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        sqlx::query(
            r#"INSERT INTO aegis_authority.tool_grants
               (tenant_id, agent_id, grant_id, grant_version, tool_id, operation_id,
                schema_version, side_effect_class, resource_scope, constraints,
                not_before, expires_at, created_by)
               VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,'{}'::jsonb,$10,$11,$12)"#,
        )
        .bind(&actor.tenant_id)
        .bind(agent_id)
        .bind(&grant.grant_id)
        .bind(grant.grant_version)
        .bind(&grant.tool_id)
        .bind(&grant.operation_id)
        .bind(grant.schema_version)
        .bind(&grant.side_effect_class)
        .bind(json!({"ids": grant.resource_ids}))
        .bind(grant.not_before)
        .bind(grant.expires_at)
        .bind(&actor.subject_id)
        .execute(&mut *tx)
        .await?;

        insert_audit(
            &mut tx,
            "tool_grant_created",
            &actor.tenant_id,
            agent_id,
            "human",
            &actor.subject_id,
            "not_applicable",
            &grant.grant_id,
        )
        .await?;
        tx.commit().await
    }

    /// Evaluates persisted binding, agent status, grant, resource and validity
    /// in one SQL statement. False means deny; callers must fail closed on errors.
    pub async fn is_tool_call_authorized(
        &self,
        request: &ToolAuthorization,
    ) -> Result<bool, sqlx::Error> {
        let allowed: bool = sqlx::query_scalar(
            r#"SELECT EXISTS (
                SELECT 1
                FROM aegis_authority.agents a
                JOIN aegis_authority.agent_invocation_bindings b
                  ON b.tenant_id = a.tenant_id AND b.agent_id = a.agent_id
                JOIN aegis_authority.tool_grants g
                  ON g.tenant_id = a.tenant_id AND g.agent_id = a.agent_id
                WHERE a.tenant_id = $1
                  AND a.agent_id = $2
                  AND a.environment = $5
                  AND a.status = 'active'
                  AND (a.expires_at IS NULL OR a.expires_at > clock_timestamp())
                  AND b.principal_type = $3
                  AND b.subject_id = $4
                  AND b.environment = $5
                  AND b.not_before <= clock_timestamp()
                  AND b.expires_at > clock_timestamp()
                  AND b.revoked_at IS NULL
                  AND g.tool_id = $6
                  AND g.operation_id = $7
                  AND g.schema_version = $8
                  AND g.side_effect_class = $9
                  AND g.resource_scope @> jsonb_build_object('ids', jsonb_build_array($10::text))
                  AND g.not_before <= clock_timestamp()
                  AND g.expires_at > clock_timestamp()
                  AND g.revoked_at IS NULL
            )"#,
        )
        .bind(&request.tenant_id)
        .bind(&request.agent_id)
        .bind(&request.principal_type)
        .bind(&request.subject_id)
        .bind(&request.environment)
        .bind(&request.tool_id)
        .bind(&request.operation_id)
        .bind(request.schema_version)
        .bind(&request.side_effect_class)
        .bind(&request.resource_id)
        .fetch_one(&self.pool)
        .await?;
        Ok(allowed)
    }

    /// Revocation is a durable update; the next authorization query observes it.
    pub async fn revoke_tool_grant(
        &self,
        actor: &TenantAdministrator,
        agent_id: &str,
        grant_id: &str,
    ) -> Result<bool, sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        let result = sqlx::query(
            r#"UPDATE aegis_authority.tool_grants
               SET revoked_at = clock_timestamp(), grant_version = grant_version + 1
               WHERE tenant_id = $1 AND agent_id = $2
                 AND grant_id = $3 AND revoked_at IS NULL"#,
        )
        .bind(&actor.tenant_id)
        .bind(agent_id)
        .bind(grant_id)
        .execute(&mut *tx)
        .await?;
        if result.rows_affected() == 1 {
            insert_audit(
                &mut tx,
                "tool_grant_revoked",
                &actor.tenant_id,
                agent_id,
                "human",
                &actor.subject_id,
                "not_applicable",
                grant_id,
            )
            .await?;
        }
        tx.commit().await?;
        Ok(result.rows_affected() == 1)
    }
}

async fn insert_audit(
    tx: &mut Transaction<'_, Postgres>,
    event_type: &str,
    tenant_id: &str,
    agent_id: &str,
    actor_type: &str,
    actor_subject: &str,
    decision: &str,
    reason: &str,
) -> Result<(), sqlx::Error> {
    let event_id = format!("evt_{}", uuid::Uuid::new_v4());
    sqlx::query(
        r#"INSERT INTO aegis_authority.agent_audit_events
           (event_id, tenant_id, agent_id, event_type, actor_principal_type,
            actor_subject_id, correlation_id, decision, reason_code)
           VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9)"#,
    )
    .bind(event_id)
    .bind(tenant_id)
    .bind(agent_id)
    .bind(event_type)
    .bind(actor_type)
    .bind(actor_subject)
    .bind(format!("corr_{}", uuid::Uuid::new_v4()))
    .bind(decision)
    .bind(reason)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

