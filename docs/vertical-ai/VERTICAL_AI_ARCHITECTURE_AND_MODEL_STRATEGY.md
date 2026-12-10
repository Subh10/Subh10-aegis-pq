# Vertical AI Architecture and Model Strategy

**Status:** Initial architecture proposal. This is a separate application/platform architecture track; it does not change the cryptographic TLS experiment, and it does not claim models, agents, or integrations are implemented or production-ready.

## 1. Product thesis and boundaries

Build a vertical intelligence platform that combines specialized models, permission-aware agents, enterprise data access, and controlled execution. The intended product experience draws inspiration from:
- Specialized/domain-focused AI model capabilities (the exact Croma product/reference must be confirmed before making feature-level comparisons).
- Twenty's extensible CRM data model, workflows, permissions, and AI-assisted operations.

AEGIS-PQ should provide the security and authority foundation for consequential actions. The vertical AI platform is a separate layer that consumes those capabilities through documented APIs. Do not turn the TLS/protocol core into a CRM, model host, or agent framework.

## 2. Layered architecture

1. **Model gateway and registry** — provider-neutral interface to hosted and self-hosted foundation models; model/version registry; routing policies; quotas; observability; provider health; explicit data-handling policy.
2. **Vertical intelligence services** — task-specific extraction, classification, forecasting, ranking, speech and document understanding services.
3. **Agent runtime** — planning, bounded tool calling, workflow orchestration, durable task state, context assembly, retries, human approvals, and audit correlation.
4. **Enterprise context and retrieval** — tenant-scoped objects, documents, events, and retrieval. PostgreSQL/MySQL remain authoritative transactional stores. Qdrant, Milvus, and Elasticsearch remain optional derived retrieval systems under the approved vector boundary.
5. **Authority and security** — authenticated workload identity, policy decision/enforcement, scoped delegated authority, approvals, idempotency, response binding, audit, and secure transport. Consequential execution must be authorized independently of model output.
6. **Connectors and user experience** — CRM, ERP, finance, HR, commerce, support, communications, and MCP/API integrations; human review and operational dashboards.

## 3. Initial vertical model families

Start with bounded task models and services, not six independently pretrained foundation models.

| Vertical | Initial capabilities | High-risk boundary |
|---|---|---|
| Finance | Invoice/document extraction, transaction categorization, reconciliation suggestions, anomaly signals, cash-flow analysis | No autonomous payment or ledger mutation without explicit policy and approval |
| CRM and sales | Lead/account enrichment, classification, pipeline summaries, next-best-action suggestions, follow-up drafts | No unauthorized contact, disclosure, or CRM mutation |
| Customer support | Speech/text intent, sentiment and topic classification, summarization, response drafting, knowledge retrieval | Human escalation for sensitive, disputed, or high-impact cases |
| HR | Resume/document extraction, workflow assistance, policy Q&A, workforce analytics | No automated adverse employment decision; enforce sensitive-data restrictions |
| Compliance and risk | Evidence extraction, policy mapping, control-gap suggestions, risk triage | Model output is not legal/regulatory determination or final approval |
| Commerce | Catalog enrichment, product matching, demand signals, inventory and order analysis | No price, refund, fulfillment, or order action without scoped authorization |

Each vertical is a product capability family, not necessarily a distinct foundation model. Reuse base models where possible; add specialized models only where evaluation demonstrates a material quality, latency, privacy, or cost advantage.

## 4. Model strategy

Use a staged portfolio:
- **Foundation models:** select hosted or self-hosted models per task using quality, latency, cost, availability, data residency, and contractual privacy criteria.
- **Prompting and structured outputs:** begin with constrained schemas, tool contracts, retrieval grounding, and task-specific evaluations.
- **Small specialized models:** use for stable high-volume tasks such as OCR post-processing, classification, entity extraction, intent detection, and ranking.
- **Fine-tuning:** proceed only with licensed/consented data, documented provenance, train/evaluation separation, measurable baseline improvement, privacy review, and rollback.
- **Pretraining:** out of initial scope until there is a compelling proprietary-data, economics, and research case.

Do not train on customer data across tenants by default. Tenant data remains isolated unless the customer explicitly opts into a clearly described, revocable training program with appropriate legal and privacy controls.

## 5. Model gateway and routing contract

The gateway should expose a stable task API rather than leaking vendor-specific APIs throughout product code. A routing decision considers:
- Task type and required modality.
- Quality threshold and structured-output validity.
- Latency and cost budgets.
- Data classification, region, retention, and provider policy.
- Model/provider health and fallback eligibility.
- Version pinning and reproducibility requirements.

Fallback must not silently change data handling, jurisdiction, model capability, or safety posture. Record model/provider/version, routing reason, policy version, latency, token/cost metrics where available, and evaluation status. Never log secrets or unnecessary raw customer content.

## 6. Agent runtime and enterprise object model

The runtime should support:
- Typed tools with input/output schemas and explicit capability declarations.
- Durable task and workflow state; bounded retries and timeouts.
- Tenant-scoped context retrieval and provenance tracking.
- Human-in-the-loop approval gates.
- Correlation IDs linking model request, agent task, authority decision, external action, and audit record.
- Sandboxed execution for untrusted code or files.
- Safe interruption, cancellation, and recovery.

Adopt an extensible business object model inspired by modern CRM platforms: objects, fields, relations, activities, permissions, workflows, and events. Do not hard-code CRM assumptions into the core agent runtime; finance, HR, support, and commerce need domain-specific object schemas.

MCP may be supported as an integration/distribution protocol, but it is not itself the security boundary or product moat. Every MCP tool must be wrapped in the same identity, schema validation, policy, audit, and idempotency controls as a native connector.

## 7. Authority integration for consequential actions

Models may propose actions; they must never grant themselves authority.

For every consequential action:
1. Resolve the authenticated human or workload principal and tenant from trusted server context.
2. Validate the tool schema and bind the action to a specific target, operation, and semantic request digest.
3. Ask the independent policy/authority service for the principal's current delegated scope and approval requirements.
4. Require human approval where policy says so; approvals must bind to the exact action details and expire according to policy.
5. Execute through the durable idempotency/outbox pattern; persist intent before external dispatch.
6. Reconcile ambiguous provider outcomes; never infer success from a model response or timeout.
7. Reauthorize before disclosing results and preserve an auditable record.

The AEGIS-PQ TLS pass-through reference design protects transport confidentiality between its defined endpoints; it does not itself implement application authorization, agent safety, or provider-side controls. Keep those controls explicit and independently reviewed.

## 8. Retrieval, memory, and data governance

- PostgreSQL/MySQL hold authoritative business records, tenant membership, permissions, workflow state, approvals, and audit metadata.
- Vector/search indexes are derived retrieval projections, updated through the transactional outbox and rebuildable from authoritative sources.
- Reauthorize every retrieved candidate against current authoritative permissions before exposing content or using it to inform a consequential action.
- Treat embeddings and retrieved content as potentially sensitive and untrusted. Apply classification, retention, deletion, encryption, access controls, and residency rules.
- Separate tenant memory from user/agent task state and from model-provider retention. Define retention and deletion semantics for each.
- Preserve source citations/provenance and freshness timestamps for retrieved facts. Do not let retrieved text alter tool permissions or system policy.

## 9. Evaluation and model lifecycle

Create a central evaluation harness before broad deployment. Per vertical and task, maintain:
- Versioned, licensed/consented datasets with documented provenance.
- Representative and adversarial test sets; tenant-boundary and prompt-injection cases.
- Accuracy/recall/precision or task-specific quality metrics; calibration and abstention behavior.
- Structured-output/schema validity and tool-selection correctness.
- Hallucination, unsupported-claim, data-leakage, and harmful-action rates.
- Latency, throughput, availability, and cost per successful task.
- Human acceptance/correction rates and drift monitoring.

Release models and prompts through staged rollout, pinned versions, canary evaluation, rollback, and audit. Model updates must not silently change action permissions or bypass policy gates.

## 10. Suggested delivery sequence

| Stage | Deliverable | Exit evidence |
|---|---|---|
| 0 | Requirements and threat model | Confirmed Croma reference, product scope, data classes, target users, high-risk actions |
| 1 | Model gateway and registry | Provider abstraction, routing policy, privacy controls, traceability, evaluation baseline |
| 2 | Agent runtime foundation | Typed tools, tenant context, durable tasks, approvals, audit correlation |
| 3 | CRM/customer-support vertical pilot | Measured task quality, permissions, retrieval provenance, safe escalation |
| 4 | Finance vertical pilot | Reconciliation accuracy, idempotent workflow, approval-bound action tests |
| 5 | Retrieval/connectors expansion | Outbox indexing, Qdrant candidate adapter, provider conformance and deletion tests |
| 6 | HR/compliance/commerce verticals | Domain-specific evaluations, governance and high-impact safeguards |
| 7 | Specialized fine-tuning | Proven data rights, measurable uplift, reproducible training/evaluation, rollback |

Do not begin by training a large custom foundation model or integrating every provider at once. Prove a narrow workflow end-to-end first.

## 11. Decisions still open

- Exact Croma product/model reference and the capabilities intended as benchmarks.
- First customer segment and first vertical pilot.
- Model providers, deployment regions, data retention, and self-hosting requirements.
- Agent framework/runtime choice and workflow durability mechanism.
- Canonical business object model and connector priorities.
- Data classification, tenant isolation, retention, deletion, and training opt-in policy.
- Evaluation dataset ownership and human-review operations.
- Whether Qdrant is the first retrieval adapter; no vector provider is selected by this document.
- Relationship between this application track and the separately governed AEGIS-PQ protocol/security implementation.

## 12. Non-goals and status

This document does not select a model vendor, agent framework, cloud provider, CRM schema, vector database, or production deployment. It does not claim any vertical model or agent has been trained, benchmarked, deployed, or security-certified.

**Status: architecture proposal for review.** The next implementation gate is to confirm the Croma reference and select one narrow pilot workflow with measurable quality, safety, and business outcomes.
