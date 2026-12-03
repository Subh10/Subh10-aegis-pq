# AEGIS-PQ GitHub Marketplace Preview — Product Scope

**Working product:** AEGIS-PQ Rust PQC Inventory  
**Distribution:** GitHub Marketplace Action, backed by a small dependency-free Python scanner  
**Target:** First public developer-preview release, not a cryptographic product certification.

## User problem

Rust maintainers need a quick, repeatable way to inventory post-quantum cryptography dependencies in a repository and identify where a migration assessment may be needed. Today this often requires manually inspecting Cargo manifests and lockfiles.

## v0.1.0 action behavior

The action will:
1. Read a target Rust workspace's Cargo.lock (preferred) and Cargo.toml.
2. Inventory recognized PQC-related packages, including ML-KEM, ML-DSA, SLH-DSA and known PQC provider crates.
3. Separately identify selected classical/public-key cryptography dependencies that may deserve migration review.
4. Emit a concise Markdown summary in the GitHub Actions job summary and a machine-readable JSON report whose path is exposed as an action output; consuming workflows can upload it as an artifact.
5. Support a configurable report-only mode and an opt-in failure threshold for policy enforcement.

## Explicit non-goals

- It does not inspect cryptographic correctness, runtime usage, key sizes, protocol negotiation, or cryptographic configuration.
- It does not certify that a repository is quantum-safe or vulnerable.
- A dependency's presence does not prove that the code uses it; absence does not prove that no cryptography is present.
- It does not invoke AEGIS-PQ's experimental ML-KEM evaluation feature in a user's project.
- It does not issue, store, or process keys or secrets.

## Implementation constraints

- Use Python standard library only; parse TOML with tomllib on Python 3.11+.
- Prefer lockfile inventory for resolved package versions; clearly label manifest-only findings when no lockfile exists.
- Keep package classification data explicit, versioned, and documented. Avoid claiming exhaustive detection.
- Never read or print secret material.
- Pin action dependencies by immutable commit SHA in examples and test workflows.
- Use least-privilege workflow permissions; the default scanner should need only repository contents read.
- Test positive, negative, missing-lockfile, malformed-TOML, workspace, and duplicate-package cases.

## Marketplace acceptance checklist

- [x] action.yml with clear branding, description, inputs, outputs, and supported runner.
- [x] Scanner with deterministic JSON and Markdown output.
- [x] Unit tests and fixture repositories.
- [x] End-to-end example workflow in this repository.
- [x] CI validates the action and scanner.
- [x] README includes setup, usage, limitations, and security disclosures.
- [x] Apache-2.0 license and [release notes](release-notes-v0.1.0.md).
- [x] Published v0.1.0 tag/release with immutable action reference.
- [x] Marketplace listing copy, categories/search terms, and action branding/icon metadata.
- [x] Marketplace submission and public listing visibility confirmed.
- [x] Released Action install smoke test passed for PQC-only, classical-only, mixed, and classical-policy failure scenarios.
- [ ] Separate public demo repository populated and independently tested (pending repository-creation capability).

## Relationship to the cryptographic engine

The Rust ML-KEM work remains a separate evaluation track. Its pinned NIST vector suite and OpenSSL interoperability evidence are useful engineering credibility, but the Marketplace inventory action must not imply that its scan results inherit those test claims. Production cryptographic APIs remain out of scope for this preview.
