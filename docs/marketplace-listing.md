# GitHub Marketplace Listing — AEGIS-PQ Rust PQC Inventory

This file contains the proposed public listing copy for the v0.1.0 developer preview.

## Listing identity

- **Action name:** AEGIS-PQ Rust PQC Inventory
- **Short description:** Inventory recognized post-quantum and selected classical cryptography dependencies in Rust workspaces.
- **Suggested category:** Code quality
- **Suggested secondary category (if available):** Security
- **Repository:** https://github.com/Subh10/Subh10-aegis-pq
- **License:** Apache-2.0
- **Runtime:** Composite GitHub Action; Ubuntu runner with Python 3.11+
- **Branding:** Shield icon, blue (already declared in action.yml)

## Marketplace description

### Find post-quantum cryptography dependencies in your Rust workspace

AEGIS-PQ Rust PQC Inventory scans a Rust Cargo workspace and reports recognized post-quantum cryptography packages alongside a deliberately limited set of classical public-key cryptography dependencies that may warrant migration review.

It prefers resolved package entries from Cargo.lock and falls back to workspace Cargo.toml manifests when a lockfile is unavailable. The action writes a Markdown summary to the GitHub Actions job summary and generates a machine-readable JSON report.

Use it as a lightweight inventory step in a post-quantum migration workflow—not as a cryptographic security scanner or compliance verdict.

### Features

- Recognizes selected PQC package names, including ML-KEM, ML-DSA, SLH-DSA and the pqcrypto-* family.
- Separately reports a limited, documented set of classical public-key dependency names.
- Supports Cargo.lock-first scanning and workspace-manifest fallback.
- Emits Markdown and JSON inventory reports.
- Exposes report path and package counts as action outputs.
- Offers an opt-in fail-on-classical policy gate.
- Uses Python's standard library; no third-party Python packages are installed.

### Quick start

```yaml
name: PQC dependency inventory

on:
  pull_request:
  push:
    branches: [main]

permissions:
  contents: read

jobs:
  pqc-inventory:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Inventory cryptography dependencies
        id: inventory
        uses: Subh10/Subh10-aegis-pq@v0.1.0
        with:
          path: .
          fail-on-classical: "false"
      - name: Upload JSON inventory
        uses: actions/upload-artifact@v4
        with:
          name: aegis-pq-inventory
          path: ${{ steps.inventory.outputs.report }}
```

For stricter supply-chain pinning, replace the version tag with the full immutable commit SHA for the release.

### Inputs

| Input | Required | Default | Description |
|---|---:|---|---|
| `path` | No | `.` | Rust workspace root relative to the repository |
| `fail-on-classical` | No | `false` | Fail when selected classical public-key dependency names are detected |

### Outputs

| Output | Description |
|---|---|
| `report` | Path to the generated JSON report |
| `pqc-count` | Number of recognized PQC dependency entries |
| `classical-count` | Number of selected classical public-key dependency entries |

### Important limitations

This is a package-name inventory heuristic. It does not inspect runtime code paths, prove that a dependency is used, evaluate cryptographic configuration or protocol negotiation, detect every cryptographic library, or determine whether a repository is quantum-safe or vulnerable. Presence is not proof of use; absence is not proof of absence.

The Action does not provide cryptographic certification, compliance attestation, vulnerability assessment, or a production security verdict. Review findings in the context of your application and maintainers' migration plans.

## Suggested Marketplace search terms

- post-quantum cryptography
- PQC
- Rust
- Cargo
- ML-KEM
- ML-DSA
- SLH-DSA
- cryptography inventory
- quantum migration

## Submission checklist

- [x] Public repository and Apache-2.0 license
- [x] action.yml metadata, inputs, outputs and branding
- [x] README setup and usage documentation
- [x] Automated tests and Marketplace smoke workflow
- [x] v0.1.0 release notes drafted
- [ ] Create and publish the `v0.1.0` Git tag and GitHub Release
- [ ] Confirm release tag points to the final validated commit
- [ ] Submit/enable the Action in GitHub Marketplace
- [ ] Review listing preview, category and search terms in GitHub's submission UI
- [ ] Confirm Marketplace listing is publicly visible after approval

Do not submit until the release tag has been created and the release target has passed the repository's required workflows.
