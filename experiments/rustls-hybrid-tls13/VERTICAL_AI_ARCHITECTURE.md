# Vertical AI Architecture for AEGIS-PQ

**Status:** Proposed architecture baseline; not an implementation or production-readiness claim.  
**Scope:** Vertical AI models and agent capabilities that use AEGIS-PQ's identity, authorization, cryptographic transport, durable execution, and audit controls.

## 1. Product direction

AEGIS-PQ should support domain-specialized AI systems rather than become a single monolithic model. The product direction takes inspiration from the general idea of vertical AI products and extensible business applications (including Croma.ai and Twenty), without depending on or reproducing their proprietary implementations.

The intended outcome is a platform where a business can deploy domain-focused AI assistants and agents over governed enterprise data and tools, while AEGIS-PQ remains the independent authority and execution-security layer.

## 2. Four-layer architecture

1. **Vertical model layer**
   - Frontier general-purpose models for broad reasoning and language tasks.
   - Domain-specialized models for classification, extraction, prediction, and structured decisions.
   - Tenant-private retrieval over approved enterprise content.
   - Model providers are replaceable; no model vendor is a trust authority.

2. **Agent runtime**
   - Planning, bounded task execution, tool selection, workflow state, and human handoff.
   - Context assembly with tenant, principal, purpose, and resource-level access checks.
   - Typed tool contracts, schema validation, timeouts, budgets, and traceable model/tool versions.
   - Treat model output, retrieved documents, and tool responses as untrusted input.

3. **AEGIS-PQ authority and execution layer**
   - Authenticated workload and user identity; tenant/principal mapping.
   - Policy evaluation, least-privilege tool grants, approval gates, and separation of duties.
   - TLS 1.3 protected service communication under the approved opaque pass-through reference architecture where applicable.
   - Durable idempotency, transactional outbox, worker fencing, reconciliation, and tamper-evident audit evidence.
   - A model may propose an action; it cannot grant itself authority or bypass policy.

4. **Enterprise data and integration layer**
   - PostgreSQL and MySQL/InnoDB as authoritative transactional stores, with equivalent conformance requirements.
   - Qdrant, Milvus, and Elasticsearch as optional retrieval/search systems, never authoritative for authorization, transaction state, or execution outcome.
   - Governed connectors and typed APIs/MCP tools behind the same authorization boundary.

## 3. Initial vertical model families

Build reusable capabilities and evaluate each vertical before expanding:

| Vertical | Candidate capabilities | High-impact action examples requiring policy/approval |
|---|---|---|
| Finance | Invoice extraction, reconciliation suggestions, expense classification, cash-flow explanations | Payment, refund, ledger posting, bank-detail changes |
| CRM and sales | Account research, lead qualification, enrichment, pipeline summaries, follow-up drafting | Sending external messages, changing ownership, issuing quotes |
| Customer operations | Intent classification, response drafting, case summarization, knowledge retrieval | Refunds, account changes, disclosure of customer data |
| HR | Policy Q&A, document extraction, onboarding checklists, skills matching | Hiring decisions, compensation changes, access changes |
| Compliance and risk | Evidence collection, control mapping, anomaly triage, policy comparison | Regulatory filing, account restriction, risk disposition |
| Commerce | Catalog enrichment, order analysis, merchandising recommendations | Price changes, order cancellation, inventory or payout changes |

These are product capability hypotheses, not claims that models are trained, validated, or suitable for regulated decisions. High-impact decisions require human governance and domain-specific validation.

## 4. Model gateway and routing

Introduce a provider-neutral model gateway and registry before adding multiple verticals.

The gateway should:
- Register model/provider identifiers, versions, supported tasks, regions, data-handling terms, and evaluation status.
- Route by task suitability, measured quality, latency, cost, availability, privacy/residency constraints, and output schema compatibility.
- Support explicit tenant and workload policy; never route restricted data to an unapproved provider.
- Enforce request/response size limits, timeouts, rate limits, budget ceilings, and fallback rules.
- Record model, prompt/template, retrieval index, and tool versions for reproducibility.
- Fail closed when policy disallows a provider; do not silently fall back to a less trusted model or region.

Routing is a policy-controlled decision, not an autonomous model decision.

## 5. Retrieval, memory, and enterprise context

- Apply tenant, principal, purpose, and resource authorization before retrieval; filter again before returning results.
- Treat embeddings and vector similarity as relevance signals, not access-control decisions.
- Keep canonical records and transaction state in PostgreSQL/MySQL; vector indexes are derived, rebuildable projections.
- Propagate source deletion, retention, legal hold, and permission changes to indexes with verifiable reconciliation.
- Prevent cross-tenant retrieval, cache leakage, prompt injection, and retrieval of revoked or stale content.
- Separate conversation/task memory from durable business records; define retention and user/tenant deletion semantics.
- Cite source records in generated answers where possible and expose uncertainty or missing evidence.

## 6. Tool execution and authority boundary

Every tool must have a typed schema, declared side-effect class, required scopes, tenant/resource constraints, timeout, idempotency behavior, and audit policy.

Read-only tools may run under narrowly scoped access. Consequential tools must pass AEGIS-PQ authorization independently of model output and must use durable idempotency and reconciliation. Human approval is required where policy says so. Never let a model-generated plan, retrieved text, prompt, or tool result modify its own permissions.

Do not expose raw database credentials or unrestricted SQL, shell, cloud-admin, or payment credentials to a model. Use narrow service APIs and short-lived workload credentials.

## 7. Evaluation and release gates

Each vertical needs:
- A representative, permission-aware evaluation set with documented provenance and privacy controls.
- Task quality metrics (for example extraction accuracy, retrieval relevance, groundedness, and calibrated abstention).
- Security tests for prompt injection, data exfiltration, cross-tenant access, tool misuse, policy bypass, and unsafe fallback.
- Operational tests for latency, cost, rate limits, provider outages, retries, and reproducibility.
- Human review for high-impact outputs and a documented rollback/disable path.
- Versioned model, prompt, retrieval, and tool configurations with auditable release decisions.

A model is not production-approved merely because an integration test or benchmark passes.

## 8. Recommended implementation sequence

1. Define the model gateway/registry contract, provider policy, telemetry, and evaluation harness.
2. Define the agent runtime's typed tool contract and permission-aware context assembly.
3. Add a CRM/customer-operations read-only vertical as the first end-to-end demonstrator.
4. Add finance document extraction and reconciliation suggestions; keep payments and ledger mutations behind explicit approvals and the durable execution boundary.
5. Implement Qdrant as the first optional vector adapter, then validate the same adapter contract against Elasticsearch and Milvus.
6. Add HR, compliance/risk, and commerce capabilities only after their domain evaluations and governance requirements are defined.
7. Consider fine-tuning or tenant-specific adaptation only when data rights, isolation, evaluation, deletion, and model lifecycle controls are established.

## 9. Decisions deliberately left open

- Model vendors, specific frontier or vertical model names, hosting, and inference hardware.
- Whether any model is self-hosted, fine-tuned, or externally hosted.
- Actual enterprise connector set and MCP server implementations.
- Per-vertical regulatory scope, evaluation thresholds, human approval policy, and data residency.
- Production database versions/hosting and vector database deployment topology.
- Whether any detached response-signature mechanism is needed beyond authenticated transport.

These decisions require workload, jurisdiction, threat-model, and deployment evidence. This document does not select a model provider or assert production deployment.

## 10. Acceptance criteria for the first demonstrator

- A model can answer a read-only CRM/customer-operations question using only authorized tenant context.
- Tests prove that a user from tenant A cannot retrieve tenant B content through direct queries, vector search, caches, or tool calls.
- Prompt-injection content cannot expand scopes or invoke ungranted tools.
- Every model and retrieval result is traceable to versioned configuration and source references.
- A consequential tool call is denied unless AEGIS-PQ independently authorizes it; duplicate and ambiguous submissions follow the durable idempotency profile.
- Provider outage, timeout, and disallowed-region scenarios fail safely without unauthorized fallback.
- Evaluation results, limitations, and reviewer sign-off are recorded before any production claim.


## 11. Corrected product references: Corma and Twenty

The intended references are the official products at [corma.ai](https://www.corma.ai/) and [twenty.com](https://twenty.com/). They represent two complementary product patterns, not merely examples of vertical foundation models.

### Corma-inspired capability: SaaS, identity, and IT governance

Corma's public product positioning centers on SaaS/application discovery and management, license/spend visibility, identity and access governance, access reviews, provisioning/deprovisioning, and IT workflow automation. AEGIS-PQ can support an analogous vertical agent suite:

- **SaaS asset intelligence agent:** discover connected applications, owners, accounts, licenses, usage signals, contracts, and shadow-IT evidence from authorized connectors.
- **License and procurement agent:** identify unused/duplicate seats, upcoming renewals, spend anomalies, and negotiation opportunities; recommend rather than autonomously commit spend.
- **Identity governance agent:** assemble access-review evidence, detect orphaned/non-human identities, and recommend least-privilege changes.
- **Joiner/mover/leaver agent:** orchestrate approved onboarding, role changes, and offboarding across connected systems.
- **IT workflow agent:** coordinate tickets, approvals, notifications, and connector actions with a complete audit trail.

Provisioning, access revocation, role changes, and procurement actions are consequential. Each must use a typed connector action, explicit policy evaluation, approval where configured, durable idempotency, and reconciliation. Browser automation, if ever added, must be treated as a high-risk connector with constrained sessions and verifiable action evidence—not as a policy bypass.

### Twenty-inspired capability: extensible business application and CRM platform

Twenty's public product positioning emphasizes an open-source, customizable CRM/application foundation: configurable objects and fields, relationships, views, workflows, permissions, APIs, and AI agents that operate within the application's permission model. AEGIS-PQ can support an analogous application/agent platform:

- **Composable business objects:** tenant-defined entities, fields, relationships, and lifecycle rules with schema versioning.
- **Operational workspaces:** CRM, accounts, contacts, opportunities, projects, support cases, vendors, and other domain modules built on shared primitives.
- **Workflow builder:** event, schedule, webhook, and human-triggered workflows with typed steps and explicit side-effect declarations.
- **AI workspace agents:** answer questions, summarize records, enrich data, draft communications, and execute approved multi-step workflows.
- **Extensibility:** versioned APIs, webhooks, and MCP tools with scoped identity, object/field/record permissions, and auditability.

Do not assume Twenty's code or license is part of AEGIS-PQ. Reuse, integration, or forking would require a separate technical, license, security, and maintenance review. The architectural inspiration is its extensible application model and permission-aware agent experience.

### Combined AEGIS-PQ product thesis

The combined product direction is an **AI-native enterprise operations and governance platform**:

1. A configurable business data/application layer (Twenty-inspired).
2. A SaaS, identity, license, and IT governance vertical (Corma-inspired).
3. A shared agent/workflow runtime that can operate across both.
4. AEGIS-PQ as the independent identity, authorization, approval, durable-execution, and audit control plane.
5. Optional frontier/specialist model providers and retrieval backends behind governed interfaces.

The moat should not be described as owning a single "frontier vertical model." It should be the combination of governed enterprise context, high-quality domain workflows, connector coverage, reliable execution, and measurable outcomes. Domain-specific models can be added where evaluation shows a material advantage over general models plus retrieval and tools.

### Recommended first vertical slice

Start with **SaaS access governance and employee lifecycle automation**, because it exercises both reference patterns and the AEGIS-PQ authority layer:

- Read-only discovery of applications, users, groups, entitlements, license assignments, and owners.
- Explainable recommendations for unused licenses, excessive access, and orphaned identities.
- Approval workflow for access grants/removals and joiner/mover/leaver events.
- Connector execution with least-privilege credentials, idempotency, reconciliation, and evidence.
- A Twenty-style configurable workspace for employees, applications, access grants, reviews, requests, and workflow runs.

The initial slice should not autonomously revoke production access or purchase/cancel licenses. Those actions remain approval-gated until connector-specific guarantees, recovery behavior, and operational controls are validated.

### Official product references checked

- Corma: https://www.corma.ai/ — SaaS management, identity/access governance, license management, provisioning, and IT workflow automation.
- Twenty: https://twenty.com/ — open-source extensible CRM/application foundation, configurable data model, workflows, permissions, APIs, and AI agents.

This section corrects the product references and narrows the first implementation target. It remains a proposed architecture; it does not claim feature parity with either product or that these integrations have been implemented.
