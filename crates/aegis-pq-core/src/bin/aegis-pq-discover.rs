//! Local, read-only Cargo dependency evidence scanner.
//!
//! This CLI does not execute Cargo or repository code. It emits evidence, not
//! runtime-use, vulnerability, compliance, or quantum-safety conclusions.

use aegis_pq_core::cargo::{lockfile_findings, manifest_findings};
use aegis_pq_core::classification_registry::{apply_registry, REGISTRY_VERSION};
use aegis_pq_core::inventory::InventoryFinding;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

const MAX_INPUT_BYTES: u64 = 64 * 1024 * 1024;

fn main() -> ExitCode {
    match run(env::args_os().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("aegis-pq-discover: {message}");
            ExitCode::from(2)
        }
    }
}

fn run(args: Vec<std::ffi::OsString>) -> Result<(), String> {
    if args.is_empty() || args[0] == "--help" || args[0] == "-h" {
        print_help();
        return Ok(());
    }
    if args.len() != 2 || args[0] != "scan" {
        return Err("expected: aegis-pq-discover scan <workspace-directory> (or --help)".into());
    }

    let requested_root = PathBuf::from(&args[1]);
    let root = requested_root
        .canonicalize()
        .map_err(|error| format!("cannot resolve scan directory: {error}"))?;
    if !root.is_dir() {
        return Err("scan target must be a directory".into());
    }

    // Cargo.lock is preferred because it records resolved package versions.
    // If it is absent, report declarations from the root Cargo.toml instead.
    let lockfile = root.join("Cargo.lock");
    let manifest = root.join("Cargo.toml");
    let (input_path, use_lockfile) = if lockfile.exists() {
        (lockfile, true)
    } else if manifest.exists() {
        (manifest, false)
    } else {
        return Err("no Cargo.lock or Cargo.toml found at the scan root".into());
    };

    let canonical_input = input_path
        .canonicalize()
        .map_err(|error| format!("cannot resolve {}: {error}", input_path.display()))?;
    if !canonical_input.starts_with(&root) {
        return Err(
            "Cargo input resolves outside the scan directory; refusing symlink escape".into(),
        );
    }

    let metadata = fs::metadata(&canonical_input)
        .map_err(|error| format!("cannot inspect Cargo input: {error}"))?;
    if metadata.len() > MAX_INPUT_BYTES {
        return Err("Cargo input exceeds the 64 MiB CLI limit".into());
    }
    let input = fs::read_to_string(&canonical_input)
        .map_err(|error| format!("cannot read Cargo input as UTF-8: {error}"))?;

    let relative_path = canonical_input
        .strip_prefix(&root)
        .map_err(|_| "Cargo input is outside scan directory".to_owned())?
        .to_string_lossy()
        .replace('\\', "/");

    let mut findings: Vec<InventoryFinding> = if use_lockfile {
        lockfile_findings(&input, &relative_path).map_err(|error| error.to_string())?
    } else {
        manifest_findings(&input, &relative_path).map_err(|error| error.to_string())?
    };
    apply_registry(&mut findings);
    let json = InventoryFinding::report(&findings)
        .map_err(|error| format!("cannot serialize inventory report: {error}"))?;

    println!("{json}");
    eprintln!(
        "Scanned {}: {} evidence finding(s) using registry {}; unknown package names remain unclassified.",
        relative_path,
        findings.len(),
        REGISTRY_VERSION
    );
    Ok(())
}

fn print_help() {
    println!(
        "AEGIS-PQ Discover — local Cargo evidence inventory

USAGE:
    aegis-pq-discover scan <workspace-directory>

BEHAVIOR:
    Reads Cargo.lock when present; otherwise reads the root Cargo.toml.
    Emits a versioned JSON evidence report to stdout.
    Writes no files and does not execute Cargo, build scripts, or project code.

LIMITATIONS:
    Exact package-name matches use the bundled, provenance-backed registry.\n    Unknown package names remain unclassified.
    Workspace member resolution, dependency graph edges, source analysis,
    CBOM, SARIF, and runtime observation are not yet implemented."
    );
}
