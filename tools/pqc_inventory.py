#!/usr/bin/env python3
"""Heuristic inventory of selected cryptography dependencies in Rust projects.

This tool inventories package names from Cargo.lock. It does not inspect runtime
usage or prove that a project is or is not quantum-safe.
"""
from __future__ import annotations

import json
import os
import re
import sys
import tomllib
from pathlib import Path
from typing import Any

PQC_EXACT = {
    "ml-kem": "ML-KEM",
    "ml-dsa": "ML-DSA",
    "slh-dsa": "SLH-DSA",
    "fips203": "ML-KEM (FIPS 203 implementation)",
    "libcrux-ml-kem": "ML-KEM",
    "libcrux-ml-dsa": "ML-DSA",
}
CLASSICAL_EXACT = {
    "rsa": "RSA",
    "ed25519-dalek": "Ed25519",
    "x25519-dalek": "X25519",
    "p256": "NIST P-256",
    "p384": "NIST P-384",
    "p521": "NIST P-521",
    "k256": "secp256k1",
    "curve25519-dalek": "Curve25519",
}
PQC_PREFIX = ("pqcrypto-",)
LOCKFILE = "Cargo.lock"


def classify(name: str) -> tuple[str, str] | None:
    normalized = name.lower()
    if normalized in PQC_EXACT:
        return ("post-quantum", PQC_EXACT[normalized])
    if normalized.startswith(PQC_PREFIX):
        return ("post-quantum", "PQClean-derived algorithm package")
    if normalized in CLASSICAL_EXACT:
        return ("classical-public-key", CLASSICAL_EXACT[normalized])
    return None


def load_packages(root: Path) -> tuple[list[dict[str, str]], str]:
    lock_path = root / LOCKFILE
    if lock_path.is_file():
        with lock_path.open("rb") as handle:
            data = tomllib.load(handle)
        packages = data.get("package", [])
        if not isinstance(packages, list):
            raise ValueError("Cargo.lock has an invalid package table")
        source = "Cargo.lock"
    else:
        manifest_path = root / "Cargo.toml"
        if not manifest_path.is_file():
            raise FileNotFoundError("Neither Cargo.lock nor Cargo.toml exists at the selected path")
        with manifest_path.open("rb") as handle:
            manifest = tomllib.load(handle)
        packages = []
        manifests = [manifest]
        workspace = manifest.get("workspace", {})
        if isinstance(workspace, dict):
            members = workspace.get("members", [])
            if isinstance(members, list):
                for pattern in members:
                    if isinstance(pattern, str):
                        for member_dir in root.glob(pattern):
                            member_manifest = member_dir / "Cargo.toml"
                            if member_manifest.is_file():
                                with member_manifest.open("rb") as handle:
                                    manifests.append(tomllib.load(handle))
            shared = workspace.get("dependencies", {})
            if isinstance(shared, dict):
                for name, spec in shared.items():
                    version = spec if isinstance(spec, str) else (
                        spec.get("version", "unspecified") if isinstance(spec, dict) else "unspecified"
                    )
                    packages.append({"name": name, "version": str(version)})
        for current_manifest in manifests:
            for section_name in ("dependencies", "dev-dependencies", "build-dependencies"):
                section = current_manifest.get(section_name, {})
                if isinstance(section, dict):
                    for name, spec in section.items():
                        version = spec if isinstance(spec, str) else (
                            spec.get("version", "unspecified") if isinstance(spec, dict) else "unspecified"
                        )
                        packages.append({"name": name, "version": str(version)})
        source = "Cargo.toml workspace manifests (unresolved declarations)"
    findings: list[dict[str, str]] = []
    seen: set[tuple[str, str, str]] = set()
    for package in packages:
        if not isinstance(package, dict):
            continue
        name = package.get("name")
        if not isinstance(name, str):
            continue
        match = classify(name)
        if not match:
            continue
        category, algorithm = match
        version = str(package.get("version", "unspecified"))
        key = (category, name, version)
        if key in seen:
            continue
        seen.add(key)
        findings.append({
            "category": category,
            "package": name,
            "version": version,
            "algorithm_family": algorithm,
        })
    findings.sort(key=lambda item: (item["category"], item["package"], item["version"]))
    return findings, source


def render_markdown(findings: list[dict[str, str]], source: str, root: str) -> str:
    pqc = [item for item in findings if item["category"] == "post-quantum"]
    classical = [item for item in findings if item["category"] == "classical-public-key"]
    lines = [
        "## AEGIS-PQ Rust cryptography dependency inventory",
        "",
        f"- **Workspace:** `{root}`",
        f"- **Inventory source:** `{source}`",
        f"- **Recognized PQC entries:** {len(pqc)}",
        f"- **Selected classical public-key entries:** {len(classical)}",
        "",
        "> This is a package-name inventory, not a cryptographic audit. Dependency presence does not prove runtime use; absence does not prove absence of cryptography or quantum risk.",
        "",
    ]
    if findings:
        lines += ["| Category | Package | Version | Family |", "|---|---|---:|---|"]
        for item in findings:
            lines.append(
                f"| {item['category']} | `{item['package']}` | `{item['version']}` | {item['algorithm_family']} |"
            )
    else:
        lines.append("No packages in the current classification list were found.")
    lines.append("")
    return "\n".join(lines)


def main() -> int:
    root_arg = os.environ.get("AEGIS_PQ_SCAN_PATH", ".")
    root = (Path.cwd() / root_arg).resolve()
    if not root.is_dir():
        print(f"error: scan path is not a directory: {root}", file=sys.stderr)
        return 2
    try:
        findings, source = load_packages(root)
    except (OSError, tomllib.TOMLDecodeError, ValueError) as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 2

    pqc_count = sum(item["category"] == "post-quantum" for item in findings)
    classical_count = sum(item["category"] == "classical-public-key" for item in findings)
    report = {
        "schema_version": 1,
        "scanner": "aegis-pq-rust-inventory",
        "scan_path": str(Path(root_arg)),
        "inventory_source": source,
        "limitations": [
            "Package-name matching only; runtime usage is not inspected.",
            "Classification is intentionally limited and is not exhaustive.",
            "No finding is a certification of quantum safety or vulnerability.",
        ],
        "counts": {
            "post_quantum": pqc_count,
            "selected_classical_public_key": classical_count,
        },
        "findings": findings,
    }
    report_path = Path(os.environ.get("AEGIS_PQ_REPORT", "aegis-pq-inventory.json"))
    summary_path = Path(os.environ.get("AEGIS_PQ_SUMMARY", "aegis-pq-inventory.md"))
    report_path.parent.mkdir(parents=True, exist_ok=True)
    summary_path.parent.mkdir(parents=True, exist_ok=True)
    report_path.write_text(json.dumps(report, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    markdown = render_markdown(findings, source, str(Path(root_arg)))
    summary_path.write_text(markdown, encoding="utf-8")
    summary_file = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary_file:
        with open(summary_file, "a", encoding="utf-8") as handle:
            handle.write(markdown)
    output_file = os.environ.get("GITHUB_OUTPUT")
    if output_file:
        with open(output_file, "a", encoding="utf-8") as handle:
            handle.write(f"report={report_path}\n")
            handle.write(f"pqc-count={pqc_count}\n")
            handle.write(f"classical-count={classical_count}\n")
    print(f"AEGIS-PQ inventory: {pqc_count} PQC, {classical_count} selected classical entries")
    if os.environ.get("AEGIS_PQ_FAIL_ON_CLASSICAL", "false").lower() == "true" and classical_count:
        print("error: selected classical public-key dependencies detected (inventory is heuristic)", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
