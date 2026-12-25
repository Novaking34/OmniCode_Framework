// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Rung 6 Track Auditor Pairing Leaf: 1:1 Twin, Identity & Seal Uniqueness )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/track/pairing.rs
// @id            omnicode.track7.validator.omnicheck.auditors.track.pairing
// @layer         Track 7: Automated Toolchain - Rung 6 Track Pairing Leaf
// @archetype     operational | zero_dep_track_pairing
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-12-24
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Clean-Room Track 7 Validator (`omnicheck`)
// @role          Verify 1:1 `.omni`/`.tape`, `.toml`/`.tablet` & Seal Uniqueness
// @maturity      Rev 5 5-Block Hardened Track Pairing Leaf
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N log N) deterministic set difference & identity checks
// @seams         parent: auditors/track/mod.rs | peers: discovery, polyglot
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 1:1 `.toml` <-> `.tablet` pairing & unique seals.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Houses deterministic 1:1 orphan detection across `.omni`/`.tape` and
//   `.toml`/`.tablet` stems, cross-pair schema identity parity, and Track-wide
//   Scripture witness uniqueness checks.
//
//   ### For Everyday Builders & Non-Programmers:
//   Catches unpaired twin files, mismatched names, and duplicate seals cleanly.
//
//   ### For Systems Programmers & Crate Architects:
//   Isolates pure set-difference and parity math from disk traversal.
// =============================================================================

//! Rung 6 Track 1:1 twin pairing leaf for `omnicheck::auditors::track`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Standard Library & Sibling Auditor Imports )
// =============================================================================

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::auditors::tablet::extract_tablet_data_identity;
use crate::auditors::toml::extract_toml_data_identity;
use crate::core::CheckReport;
use crate::rules::RuleSet;

/// Track pairing revision pin (`Rev 5`).
pub const TRACK_PAIRING_REV: u32 = 5;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Pure Symmetric Stem Diff, Identity Parity & Track Seal Uniqueness )
// =============================================================================

/// Computes `(left_only, right_only)` orphan stem lists deterministically.
#[must_use]
pub fn diff_paired_stems(
    left: &BTreeSet<String>,
    right: &BTreeSet<String>,
) -> (Vec<String>, Vec<String>) {
    let left_only = left.difference(right).cloned().collect();
    let right_only = right.difference(left).cloned().collect();
    (left_only, right_only)
}

/// Computes unpaired stems between `.toml` and `.tablet` sets inside `data/`.
///
/// # Returns
/// Tuple `(tomls_missing_tablet, tablets_missing_toml)` sorted lexically so
/// diagnostics stay deterministic across filesystems and OS directory orderings.
pub fn find_unpaired_data_stems(
    toml_stems: &[String],
    tablet_stems: &[String],
) -> (Vec<String>, Vec<String>) {
    let mut missing_tablets: Vec<String> = toml_stems
        .iter()
        .filter(|s| !tablet_stems.contains(s))
        .cloned()
        .collect();
    let mut missing_tomls: Vec<String> = tablet_stems
        .iter()
        .filter(|s| !toml_stems.contains(s))
        .cloned()
        .collect();
    missing_tablets.sort();
    missing_tomls.sort();
    (missing_tablets, missing_tomls)
}

/// Verifies every Track file claiming `(KJV, WEB)` Scripture witnesses uses a unique triad.
pub fn verify_unique_track_scripture_pairs(
    docs: &[(PathBuf, Vec<u8>)],
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    let mut seen: BTreeMap<(String, String, String, String), PathBuf> = BTreeMap::new();
    for (path, raw) in docs {
        let Ok(text) = std::str::from_utf8(raw) else {
            continue;
        };
        let meta = crate::auditors::metadata::extract_metadata_with_rules(
            text,
            crate::auditors::metadata::MetadataFileKind::from_path(path),
            rules,
        );
        if let (Some(kjv), Some(web)) = (
            meta.tags.get("scripture_kjv"),
            meta.tags.get("scripture_web"),
        ) {
            let seal_val = meta
                .tags
                .get("scripture_seal")
                .map_or("", String::as_str)
                .trim();
            let (mode_tag, third_key) = if seal_val.starts_with("OMNI-SEAL-V2:")
                && meta.has_block5_third_key
            {
                let m = seal_val.split(':').nth(1).unwrap_or("O").to_string();
                let t = crate::scripture::extract_declared_third_ref(&meta.block5_third_key_line)
                    .unwrap_or_else(|| meta.block5_third_key_line.trim().to_string())
                    .to_ascii_lowercase();
                (m, t)
            } else {
                ("V1".to_string(), String::new())
            };
            let key = (
                kjv.trim().to_ascii_lowercase(),
                web.trim().to_ascii_lowercase(),
                mode_tag,
                third_key,
            );
            if let Some(prev) = seen.get(&key) {
                report.push_error(
                    path,
                    None,
                    format!(
                        "Duplicate triadic Scripture seal (KJV={}, WEB={}, mode={}, third={}) \
                         already used by {}",
                        kjv,
                        web,
                        key.2,
                        key.3,
                        prev.display()
                    ),
                );
            } else {
                seen.insert(key, path.clone());
            }
        }
    }
}

/// Checks schema ID, schema name, bidirectional companion filenames, and Block 5
/// closing verdict parity across a paired `<stem>.{toml,tablet}` contract.
pub fn verify_data_pair_identity(
    data_dir: &Path,
    stem: &str,
    toml_bytes: &[u8],
    tab_bytes: &[u8],
    report: &mut CheckReport,
) {
    let toml_id = extract_toml_data_identity(toml_bytes);
    let tab_id = extract_tablet_data_identity(tab_bytes);
    match (toml_id, tab_id) {
        (Some(tl), Some(tb)) => {
            let base = Path::new(stem)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(stem);
            let exp_tablet = format!("{base}.tablet");
            let exp_toml = format!("{base}.toml");
            let pair_path = data_dir.join(&exp_toml);

            if tl.id != tb.id || tl.id.is_empty() {
                report.push_error(
                    &pair_path,
                    None,
                    format!(
                        "Data pair id mismatch ({stem}): .toml '{}' != .tablet '{}'",
                        tl.id, tb.id
                    ),
                );
            }
            if tl.name != tb.name || tl.name.is_empty() {
                report.push_error(
                    &pair_path,
                    None,
                    format!(
                        "Data pair name mismatch ({stem}): .toml '{}' != .tablet '{}'",
                        tl.name, tb.name
                    ),
                );
            }
            if tl.pair_ref != exp_tablet {
                report.push_error(
                    &pair_path,
                    None,
                    format!(
                        "Data contract '{stem}.toml' tablet_pair '{}' != '{exp_tablet}'",
                        tl.pair_ref
                    ),
                );
            }
            if !tb.pair_ref.is_empty() && tb.pair_ref != exp_toml {
                report.push_error(
                    &data_dir.join(format!("{stem}.tablet")),
                    None,
                    format!(
                        "Data tablet '{stem}.tablet' toml_pair '{}' != '{exp_toml}'",
                        tb.pair_ref
                    ),
                );
            }
            if !tl.t4_state.is_empty() && !tb.t4_state.is_empty() && tl.t4_state != tb.t4_state {
                report.push_error(
                    &pair_path,
                    None,
                    format!(
                        "Data pair t4_state mismatch ({stem}): .toml '{}' != .tablet '{}'",
                        tl.t4_state, tb.t4_state
                    ),
                );
            }
            report.push_trace(
                "data-pair",
                &data_dir.join(stem),
                format!("{stem}.toml == {stem}.tablet (id={})", tl.id),
            );
        }
        (Some(_), None) => report.push_error(
            &data_dir.join(format!("{stem}.tablet")),
            None,
            format!("Data tablet '{stem}.tablet' missing Block 1 id/name for paired [schema]"),
        ),
        (None, Some(_)) => report.push_error(
            &data_dir.join(format!("{stem}.toml")),
            None,
            format!("Data contract '{stem}.toml' missing [schema] table for paired .tablet"),
        ),
        (None, None) => {}
    }
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Static Calipers & Non-Destructive Self-Audit )
// =============================================================================

const _: () = assert!(TRACK_PAIRING_REV == 5);

/// Verifies symmetric stem-diff math for `auditors::track::pairing`.
///
/// # Errors
/// Returns a static diagnostic string if stem pairing math drifts.
pub fn pairing_self_audit() -> Result<(), &'static str> {
    let a: BTreeSet<String> = ["x".to_string(), "y".to_string()].into_iter().collect();
    let b: BTreeSet<String> = ["y".to_string(), "z".to_string()].into_iter().collect();
    let (lo, ro) = diff_paired_stems(&a, &b);
    if lo != vec!["x"] || ro != vec!["z"] {
        return Err("track::pairing self-audit failed: set difference drifted");
    }
    let left = vec!["z_extra".to_string(), "a_extra".to_string()];
    let right = vec!["tablet_only".to_string()];
    let (lt, rm) = find_unpaired_data_stems(&left, &right);
    if lt != vec!["a_extra", "z_extra"] || rm != vec!["tablet_only"] {
        return Err("track::pairing self-audit failed: orphaned stem sorting drifted");
    }
    Ok(())
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Module Identity Seal )
// =============================================================================

/// Canonical dot-separated module identity for `auditors::track::pairing`.
pub const TRACK_PAIRING_MODULE_ID: &str =
    "omnicode.track7.validator.omnicheck.auditors.track.pairing";
