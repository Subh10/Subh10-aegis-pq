//! Server-side tool-execution gate for the isolated AEGIS-PQ experiment.
//!
//! This wrapper derives tenant, principal, and environment only from an
//! opaque actor created by the trusted authentication boundary. It performs
//! a persisted authorization query immediately before invoking the dispatcher.
//!
//! IMPORTANT LIMITATION: authorization and an external side effect are not one
//! atomic transaction. A grant may be revoked after the query returns and
//! before/during dispatch. Consequential tools therefore remain disabled here
//! until an execution-lease/fencing and downstream reconciliation design is
//! implemented. This module is an experimental boundary, not production
//! middleware or a complete revocation-race solution.

use std::future::Future;

use crate::postgres_agent_repository::{
    PostgresAgentRepository, ToolAuthorization,
};

/// Authenticated invocation identity supplied by trusted server middleware.
/// Fields are private so request JSON/model output cannot forge this context.
#[derive(Clone, Debug)]
pub struct VerifiedInvocationActor {
    tenant_id: String,
    subject_id: String,
    principal_type: String,
    environment: String,
}

impl VerifiedInvocationActor {
    /// Call only after validating credentials and mapping them to a server-side
    /// principal, tenant, principal type, and environment.
    pub(crate) fn from_verified_authentication(
        tenant_id: String,
        subject_id: String,
        principal_type: String,
        environment: String,
    ) -> Result<Self, &'static str> {
        if tenant_id.trim().is_empty()
            || subject_id.trim().is_empty()
            || principal_type.trim().is_empty()
            || environment.trim().is_empty()
        {
            return Err("verified actor fields must be non-empty");
        }
        Ok(Self { tenant_id, subject_id, principal_type, environment })
    }
}

/// Untrusted/model-proposed operation fields. No tenant or principal fields
/// exist here; those are taken exclusively from VerifiedInvocationActor.
#[derive(Clone, Debug)]
pub struct ToolInvocation {
    pub agent_id: String,
    pub tool_id: String,
    pub operation_id: String,
    pub schema_version: i32,
    pub side_effect_class: String,
    pub resource_id: String,
}

#[derive(Debug)]
pub enum ToolExecutionError<E> {
    Repository(sqlx::Error),
    Denied,
    Dispatch(E),
}

/// The only supported route from an invocation request to a dispatcher in
/// this experimental module. The dispatcher is never called on denial or on
/// an authorization database error. Callers must not add a parallel bypass.
pub struct AuthorizedToolExecutor {
    repository: PostgresAgentRepository,
}

impl AuthorizedToolExecutor {
    pub fn new(repository: PostgresAgentRepository) -> Self {
        Self { repository }
    }

    /// Re-checks persisted authorization immediately before dispatch.
    ///
    /// The closure must dispatch only the exact immutable invocation supplied
    /// here; it must not broaden target, operation, schema, resource, or effect.
    /// Do not use this path for consequential external side effects until the
    /// documented lease/fencing and reconciliation gates are implemented.
    pub async fn execute<T, E, F, Fut>(
        &self,
        actor: &VerifiedInvocationActor,
        invocation: &ToolInvocation,
        dispatch: F,
    ) -> Result<T, ToolExecutionError<E>>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<T, E>>,
    {
        if invocation.agent_id.trim().is_empty()
            || invocation.tool_id.trim().is_empty()
            || invocation.operation_id.trim().is_empty()
            || invocation.schema_version <= 0
            || invocation.side_effect_class.trim().is_empty()
            || invocation.resource_id.trim().is_empty()
        {
            return Err(ToolExecutionError::Denied);
        }

        let request = ToolAuthorization {
            tenant_id: actor.tenant_id.clone(),
            agent_id: invocation.agent_id.clone(),
            principal_type: actor.principal_type.clone(),
            subject_id: actor.subject_id.clone(),
            environment: actor.environment.clone(),
            tool_id: invocation.tool_id.clone(),
            operation_id: invocation.operation_id.clone(),
            schema_version: invocation.schema_version,
            side_effect_class: invocation.side_effect_class.clone(),
            resource_id: invocation.resource_id.clone(),
        };

        let allowed = self.repository
            .is_tool_call_authorized(&request)
            .await
            .map_err(ToolExecutionError::Repository)?;
        if !allowed {
            return Err(ToolExecutionError::Denied);
        }

        dispatch().await.map_err(ToolExecutionError::Dispatch)
    }
}
