// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Rung 6 Track Auditor Discovery Leaf: File & Layer Tree Walkers )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/track/discovery.rs
// @id            omnicode.track7.validator.omnicheck.auditors.track.discovery
// @layer         Track 7: Automated Toolchain - Rung 6 Track Discovery Leaf
// @archetype     operational | zero_dep_track_discovery
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-12-24
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Clean-Room Track 7 Validator (`omnicheck`)
// @role          Discover Clean-Room Track Files, Manifests & Layer Directories
// @maturity      Rev 5 5-Block Hardened Track Discovery Leaf
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(F) over Track filesystem tree
// @seams         parent: auditors/track/mod.rs | peers: pairing, polyglot
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Sorted deterministic recursive traversal skipping VCS/build.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Houses deterministic sorted directory walking, Track root manifest checks,
//   lexical deduplication, and safe Track item reading for `auditors::track`.
//
//   ### For Everyday Builders & Non-Programmers:
//   Finds every source file, doc, and config file inside a Track cleanly.
//
//   ### For Systems Programmers & Crate Architects:
//   Decouples filesystem traversal from `.omni`/`.tape` pairing and tool runs.
// =============================================================================

//! Rung 6 Track directory discovery leaf for `omnicheck::auditors::track`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Standard Library & Core/Rules Imports )
// =============================================================================

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::core::CheckReport;
use crate::rules::RuleSet;

/// Track discovery revision pin (`Rev 5`).
pub const TRACK_DISCOVERY_REV: u32 = 5;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Deterministic File Discovery, Root Manifest Checks & Track Reader )
// =============================================================================

/// Returns `true` when `name` is one of the canonical Track root manifest filenames.
#[must_use]
pub fn is_track_root_manifest(name: &str) -> bool {
    matches!(name, "track.toml" | "track.frame" | "TRACK.adoc")
}

/// Returns `true` when `dir` is a VCS, build-cache, or alias directory skipped during sweeps.
#[must_use]
pub fn is_skipped_scan_dir(dir: &Path) -> bool {
    matches!(
        dir.file_name().and_then(|n| n.to_str()),
        Some(".git" | "target" | ".aliases")
    )
}

/// Recursively collects files ending with `ext` (without leading `.`) sorted lexically.
///
/// Missing or unreadable directories return cleanly without panicking so optional
/// Track trees (such as empty pre-code `bedrock/`) scan deterministically.
pub fn collect_files_by_ext(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for p in paths {
        if p.is_dir() {
            if !is_skipped_scan_dir(&p) {
                collect_files_by_ext(&p, ext, out);
            }
        } else if p.extension().and_then(|e| e.to_str()) == Some(ext) {
            out.push(p);
        }
    }
}

/// Recursively collects files whose exact basename matches `target_name`.
pub fn collect_files_by_name(dir: &Path, target_name: &str, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for p in paths {
        if p.is_dir() {
            if !is_skipped_scan_dir(&p) {
                collect_files_by_name(&p, target_name, out);
            }
        } else if p.file_name().and_then(|n| n.to_str()) == Some(target_name) {
            out.push(p);
        }
    }
}

/// Reads `path` bytes and pushes `(path, bytes)` into `collected_docs` for Track-wide checks.
pub fn read_track_item_with_rules(
    path: &Path,
    rules: &RuleSet,
    collected_docs: &mut Vec<(PathBuf, Vec<u8>)>,
    report: &mut CheckReport,
    audit_fn: impl FnOnce(&Path, &[u8], &RuleSet, &mut CheckReport),
) {
    match fs::read(path) {
        Ok(bytes) => {
            audit_fn(path, &bytes, rules, report);
            collected_docs.push((path.to_path_buf(), bytes));
        }
        Err(e) => report.push_error(path, None, format!("Failed to read Track item: {e}")),
    }
}

/// Deduplicates and sorts collected paths lexically across overlapping roots.
pub fn dedup_sorted(paths: &mut Vec<PathBuf>) {
    let unique: BTreeSet<PathBuf> = paths.drain(..).collect();
    paths.extend(unique);
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Static Calipers & Non-Destructive Self-Audit )
// =============================================================================

const _: () = assert!(TRACK_DISCOVERY_REV == 5);

/// Verifies root manifest classification and lexical dedup for `auditors::track::discovery`.
///
/// # Errors
/// Returns a static diagnostic string if manifest classification or path sorting drifts.
pub fn discovery_self_audit() -> Result<(), &'static str> {
    if !is_track_root_manifest("track.toml")
        || is_track_root_manifest("random.txt")
        || !is_skipped_scan_dir(Path::new("target"))
        || is_skipped_scan_dir(Path::new("include"))
    {
        return Err("track::discovery self-audit failed: manifest or skip predicate drifted");
    }
    let mut paths = vec![
        PathBuf::from("z.rs"),
        PathBuf::from("a.rs"),
        PathBuf::from("z.rs"),
    ];
    dedup_sorted(&mut paths);
    if paths != vec![PathBuf::from("a.rs"), PathBuf::from("z.rs")] {
        return Err("track::discovery self-audit failed: dedup_sorted order drifted");
    }
    Ok(())
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Module Identity Seal )
// =============================================================================

/// Canonical dot-separated module identity for `auditors::track::discovery`.
pub const TRACK_DISCOVERY_MODULE_ID: &str =
    "omnicode.track7.validator.omnicheck.auditors.track.discovery";
