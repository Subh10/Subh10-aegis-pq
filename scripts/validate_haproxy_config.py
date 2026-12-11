#!/usr/bin/env python3
"""Fail-closed policy checks for the AEGIS-PQ opaque TCP gateway sample."""
from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

FORBIDDEN = re.compile(
    r"\b(?:ssl|crt|ca-file|verify|accept-proxy|send-proxy(?:-v2)?|"
    r"mode\s+http|http-request|http-response|tcp-request\s+inspect|"
    r"reqadd|rspadd|set-header|http-after-response)\b",
    re.IGNORECASE,
)
REQUIRED = {
    "global": {"maxconn 4096"},
    "defaults": {
        "mode tcp", "timeout connect 5s",
        "timeout client 1m", "timeout server 1m",
    },
    "frontend aegis_tls_passthrough": {
        "bind :443", "mode tcp", "default_backend aegis_destination",
    },
    "backend aegis_destination": {
        "mode tcp", "server destination 10.0.0.20:443 check",
    },
}
ALLOWED_SECTIONS = set(REQUIRED)


def validate(text: str) -> list[str]:
    errors: list[str] = []
    section: str | None = None
    seen: dict[str, set[str]] = {name: set() for name in REQUIRED}

    for number, raw in enumerate(text.splitlines(), start=1):
        line = raw.split("#", 1)[0].strip()
        if not line:
            continue
        if FORBIDDEN.search(line):
            errors.append(f"line {number}: prohibited TLS/HTTP/PROXY directive")
            continue
        if line in ALLOWED_SECTIONS:
            if section is not None and not REQUIRED[section].issubset(seen[section]):
                errors.append(f"section {section!r} is missing required directives")
            if line in seen and seen[line]:
                errors.append(f"line {number}: duplicate section {line!r}")
            section = line
            continue
        if section is None:
            errors.append(f"line {number}: directive outside a known section")
            continue
        if line not in REQUIRED[section]:
            errors.append(f"line {number}: unapproved directive in {section!r}: {line}")
            continue
        if line in seen[section]:
            errors.append(f"line {number}: duplicate directive {line!r}")
        seen[section].add(line)

    for name, required in REQUIRED.items():
        if not seen[name]:
            errors.append(f"missing section {name!r}")
        elif not required.issubset(seen[name]):
            missing = sorted(required - seen[name])
            errors.append(f"section {name!r} missing: {', '.join(missing)}")
    return errors


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("config", type=Path)
    args = parser.parse_args()
    try:
        content = args.config.read_text(encoding="utf-8")
    except OSError as exc:
        print(f"cannot read config: {exc}", file=sys.stderr)
        return 2
    errors = validate(content)
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print(f"PASS: {args.config} matches the strict AEGIS-PQ TCP-only reference policy")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
