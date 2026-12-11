//! Runtime workload identity resolution for the isolated AEGIS-PQ experiment.
//!
//! The TLS connection must have completed TLS 1.3 with mandatory client-certificate
//! verification configured by the server. The caller must supply a tenant context
//! derived from a trusted server-side routing/authentication boundary, never from
//! request fields, model output, or worker/job metadata. Registry state is read from
//! PostgreSQL on every call; no positive identity or revocation cache is used.
//!
//! This is experimental integration code, not a production PKI or deployment.

use rustls::{pki_types::CertificateDer, server::ServerConnection, NamedGroup, ProtocolVersion};
use sha2::{Digest, Sha256};
use sqlx::{PgPool, Postgres, Transaction};
use x509_parser::prelude::{FromDer, GeneralName, X509Certificate};

#[derive(Clone, Debug)]
pub struct VerifiedTenantContext {
    tenant_id: String,
}

impl VerifiedTenantContext {
    /// Only trusted in-crate authentication/routing code may construct this value.
    /// Never expose this constructor through an untrusted API or deserializer.
    pub(crate) fn from_verified_server_context(tenant_id: String) -> Result<Self, IdentityError> {
        if tenant_id.trim().is_empty() {
            return Err(IdentityError::InvalidTrustedContext);
        }
        Ok(Self { tenant_id })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerifiedWorkloadPrincipal {
    pub tenant_id: String,
    pub workload_id: String,
    pub subject_id: String,
    pub environment: String,
    pub leaf_certificate_sha256: [u8; 32],
}

#[derive(Debug)]
pub enum IdentityError {
    InvalidTrustedContext,
    IncompleteHandshake,
    WrongTlsProfile,
    MissingPeerCertificate,
    InvalidCertificate,
    MissingOrAmbiguousDnsSan,
    InvalidDnsSan,
    RegistryRejected,
    Database(sqlx::Error),
}

impl From<sqlx::Error> for IdentityError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}

fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

fn canonical_dns_san(leaf: &CertificateDer<'_>) -> Result<String, IdentityError> {
    let (remaining, certificate) =
        X509Certificate::from_der(leaf.as_ref()).map_err(|_| IdentityError::InvalidCertificate)?;
    if !remaining.is_empty() {
        return Err(IdentityError::InvalidCertificate);
    }
    let san = certificate
        .subject_alternative_name()
        .map_err(|_| IdentityError::InvalidCertificate)?
        .ok_or(IdentityError::MissingOrAmbiguousDnsSan)?;
    let names: Vec<&str> = san
        .value
        .general_names
        .iter()
        .filter_map(|name| match name {
            GeneralName::DNSName(value) => Some(*value),
            _ => None,
        })
        .collect();
    if names.len() != 1 {
        return Err(IdentityError::MissingOrAmbiguousDnsSan);
    }
    let name = names[0];
    if name.is_empty()
        || name.len() > 253
        || name.contains('*')
        || name.contains(':')
        || name.ends_with('.')
        || name != name.to_ascii_lowercase()
        || !name.contains('.')
    {
        return Err(IdentityError::InvalidDnsSan);
    }
    Ok(name.to_owned())
}

async fn set_tenant(
    tx: &mut Transaction<'_, Postgres>,
    tenant_id: &str,
) -> Result<(), sqlx::Error> {
    if tenant_id.trim().is_empty() {
        return Err(sqlx::Error::Protocol("trusted tenant context is empty".into()));
    }
    sqlx::query("SELECT set_config('aegis.tenant_id', $1, true)")
        .bind(tenant_id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub struct PostgresWorkloadIdentityRepository {
    pool: PgPool,
}

impl PostgresWorkloadIdentityRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Resolve a completed, certificate-authenticated TLS peer against current
    /// tenant-scoped registry state. Every invocation opens a transaction and
    /// reads issuer, workload, and leaf-certificate status/validity from the DB.
    ///
    /// expected_environment must come from trusted deployment configuration.
    /// The registered issuer fingerprint must occur in the peer-presented chain;
    /// deployments that omit the trust anchor from that chain fail closed and
    /// need a separately reviewed trust-anchor binding design.
    pub async fn resolve_authenticated_peer(
        &self,
        tenant: &VerifiedTenantContext,
        connection: &ServerConnection,
        expected_environment: &str,
    ) -> Result<VerifiedWorkloadPrincipal, IdentityError> {
        if connection.is_handshaking() {
            return Err(IdentityError::IncompleteHandshake);
        }
        if connection.protocol_version() != Some(ProtocolVersion::TLSv1_3)
            || connection
                .negotiated_key_exchange_group()
                .map(|group| group.name())
                != Some(NamedGroup::X25519MLKEM768)
        {
            return Err(IdentityError::WrongTlsProfile);
        }

        let chain = connection
            .peer_certificates()
            .filter(|certificates| !certificates.is_empty())
            .ok_or(IdentityError::MissingPeerCertificate)?;
        let leaf = &chain[0];
        let dns_san = canonical_dns_san(leaf)?;
        let leaf_fingerprint = sha256(leaf.as_ref());
        let presented_chain_fingerprints: Vec<Vec<u8>> = chain
            .iter()
            .map(|certificate| sha256(certificate.as_ref()).to_vec())
            .collect();

        let mut tx = self.pool.begin().await?;
        set_tenant(&mut tx, &tenant.tenant_id).await?;

        // Authoritative per-request check: no positive identity or revocation
        // cache may override a disabled/revoked issuer, workload, or certificate.
        let row = sqlx::query_as::<_, (String, String)>(
            "SELECT wi.workload_id, wi.principal_subject_id \
             FROM aegis_authority.workload_certificates AS wc \
             JOIN aegis_authority.workload_identities AS wi \
               ON wi.tenant_id = wc.tenant_id AND wi.workload_id = wc.workload_id \
              AND wi.environment = wc.environment AND wi.dns_san = wc.dns_san \
             JOIN aegis_authority.workload_trust_issuers AS issuer \
               ON issuer.tenant_id = wc.tenant_id AND issuer.issuer_id = wc.issuer_id \
              AND issuer.environment = wc.environment \
             WHERE wc.tenant_id = $1 AND wc.environment = $2 AND wc.dns_san = $3 \
               AND wc.certificate_fingerprint = $4 \
               AND issuer.certificate_fingerprint = ANY($5::bytea[]) \
               AND wc.status = 'active' AND wi.status = 'active' AND issuer.status = 'active' \
               AND wc.certificate_not_before <= clock_timestamp() \
               AND wc.certificate_not_after > clock_timestamp() \
               AND wc.registration_not_before <= clock_timestamp() \
               AND wc.registration_not_after > clock_timestamp() \
               AND issuer.not_before <= clock_timestamp() AND issuer.not_after > clock_timestamp()",
        )
        .bind(&tenant.tenant_id)
        .bind(expected_environment)
        .bind(&dns_san)
        .bind(leaf_fingerprint.to_vec())
        .bind(presented_chain_fingerprints)
        .fetch_optional(&mut *tx)
        .await?;

        let (workload_id, subject_id) = row.ok_or(IdentityError::RegistryRejected)?;
        tx.commit().await?;
        Ok(VerifiedWorkloadPrincipal {
            tenant_id: tenant.tenant_id.clone(),
            workload_id,
            subject_id,
            environment: expected_environment.to_owned(),
            leaf_certificate_sha256: leaf_fingerprint,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_trusted_tenant_context() {
        assert!(matches!(
            VerifiedTenantContext::from_verified_server_context(" ".to_owned()),
            Err(IdentityError::InvalidTrustedContext)
        ));
    }

    #[test]
    fn extracts_only_one_canonical_dns_san_from_der_certificate() {
        let identity = rcgen::generate_simple_self_signed(vec![
            "worker.prod.workloads.example".to_owned(),
        ])
        .expect("generate certificate");
        let cert: CertificateDer<'static> = identity.cert.der().clone();
        assert_eq!(
            canonical_dns_san(&cert).expect("canonical SAN"),
            "worker.prod.workloads.example"
        );
    }

    #[test]
    fn rejects_wildcard_and_noncanonical_sans() {
        for san in [
            "*.prod.workloads.example",
            "Worker.prod.workloads.example",
            "worker.prod.workloads.example.",
        ] {
            let identity = rcgen::generate_simple_self_signed(vec![san.to_owned()])
                .expect("generate certificate");
            let cert: CertificateDer<'static> = identity.cert.der().clone();
            assert!(
                matches!(
                    canonical_dns_san(&cert),
                    Err(IdentityError::InvalidDnsSan)
                ),
                "must reject {san}"
            );
        }
    }
}
