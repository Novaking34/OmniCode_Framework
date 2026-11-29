// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-2 Unit Suite: 1:1 Mirror For `src/auditors/track.rs` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/unit/auditors/track/track_unit.rs
// @id            omnicode.track7.validator.omnicheck.tests.unit.auditors.track
// @layer         Track 7: Verification Floor - Tier 2 Track Auditor Unit
// @archetype     verification | unit_test_module
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-28
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Orchestrator Auditor (`auditors::track`)
// @role          Stress Data Pairing Set Math & File Discovery Determinism
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(F log F) pure set-diff & missing-dir safety checks
// @seams         tests_unit_of: src/auditors/track.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Isolated Tier-2 unit suite exercising `src/auditors/track.rs` pure set-diff
//   functions (`find_unpaired_data_stems`), missing-directory tolerance inside
//   `collect_files_by_ext`, and pinned `C_POLYGLOT_STDS`/`CXX_POLYGLOT_STDS`.
//
//   ### For Everyday Builders & Non-Programmers:
//   Confirms missing `.toml`/`.tablet` pairs always list alphabetically and
//   unpopulated folders don't crash directory scans.
//
//   ### For Systems Programmers & Crate Architects:
//   Covers pure combinators and error tolerance without spawning host gcc/g++.
// =============================================================================

//! Tier-2 unit tests mirroring `src/auditors/track.rs`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Track Auditor Imports )
// =============================================================================

use std::path::{Path, PathBuf};

use omnicheck::auditors::track::{
    C_POLYGLOT_STDS, CXX_POLYGLOT_STDS, TRACK_AUDITOR_ID, collect_files_by_ext,
    find_unpaired_data_stems, is_track_auditor_ready, track_self_audit,
};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Unit Anchor Constant )
// =============================================================================

const UNIT_TRACK_ID: &str = "omnicode.track7.validator.omnicheck.tests.unit.auditors.track";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Unit Tests )
// =============================================================================

fn unit_track_self_audit() -> Result<(), &'static str> {
    if UNIT_TRACK_ID.is_empty() || TRACK_AUDITOR_ID.is_empty() {
        return Err("track unit ID empty");
    }
    track_self_audit()
}

#[test]
fn test_unit_track_sec1_always_pass_balanced_pairing() {
    let a = vec!["abi/sentinels".to_string(), "abi/registers".to_string()];
    let b = vec!["abi/registers".to_string(), "abi/sentinels".to_string()];
    let (miss_t, miss_m) = find_unpaired_data_stems(&a, &b);
    assert!(miss_t.is_empty());
    assert!(miss_m.is_empty());
}

#[test]
fn test_unit_track_sec2_never_fail_missing_dir_and_orphans() {
    let mut found: Vec<PathBuf> = Vec::new();
    collect_files_by_ext(Path::new("/nonexistent/omnicode/dir"), "rs", &mut found);
    assert!(found.is_empty());

    let tomls = vec!["z_only".to_string(), "a_only".to_string()];
    let tablets = vec!["tab_only".to_string()];
    let (mt, mm) = find_unpaired_data_stems(&tomls, &tablets);
    assert_eq!(mt, vec!["a_only", "z_only"]);
    assert_eq!(mm, vec!["tab_only"]);
}

#[test]
fn test_unit_track_sec3_invariants_c_and_cpp_matrices() {
    assert_eq!(C_POLYGLOT_STDS, ["c99", "c11", "c17", "c23"]);
    assert_eq!(CXX_POLYGLOT_STDS, ["c++20", "c++23"]);
    assert!(!C_POLYGLOT_STDS.contains(&"c20"));
}

#[test]
fn test_unit_track_sec4_emergence_readiness() {
    assert!(unit_track_self_audit().is_ok());
    assert!(is_track_auditor_ready());
    assert!(is_unit_track_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_unit_track_ready() -> bool {
    unit_track_self_audit().is_ok()
}
