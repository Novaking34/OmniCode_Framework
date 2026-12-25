// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-2 Unit Suite: Nested 1:1 Submodules For `src/auditors/` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/unit/auditors/mod.rs
// @id            omnicode.track7.validator.omnicheck.tests.unit.auditors
// @layer         Track 7: Verification Floor - Tier 2 Auditors Umbrella
// @archetype     verification | unit_test_umbrella
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Format Auditors (`omnicheck::auditors`)
// @role          Mount 9 Per-Auditor *_unit.rs Modules & Verify Suite Registry
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(1) registry invariant verification
// @seams         tests_unit_of: src/auditors/mod.rs + 9 submodule auditors
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Exact 1:1 submodule pairing for all 9 format auditors.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Mirrors `src/auditors/mod.rs` by mounting dedicated `*_unit.rs` files for
//   `adoc`, `toml`, `tablet`, `frame`, `slate`, `rust_src`, `c_src`,
//   `omni_tape`, and `track`, verifying `ACTIVE_AUDITORS` cascades cleanly.
//
//   ### For Everyday Builders & Non-Programmers:
//   Keeps tests organized one-for-one with each format auditor so every
//   inspector module gets its own focused test bench.
//
//   ### For Systems Programmers & Crate Architects:
//   Checks portal ID uniqueness and readiness propagation from sub-auditors.
// =============================================================================

//! Tier-2 unit submodule mesh mirroring `src/auditors/`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Fourteen 1:1 Per-Auditor Unit Modules & Portal Imports )
// =============================================================================

#[path = "adoc/adoc_unit.rs"]
mod adoc_unit;
#[path = "audit/audit_unit.rs"]
mod audit_unit;
#[path = "body/body_unit.rs"]
mod body_unit;
#[path = "c_src/c_src_unit.rs"]
mod c_src_unit;
#[path = "closing/closing_unit.rs"]
mod closing_unit;
#[path = "cmake/cmake_unit.rs"]
mod cmake_unit;
#[path = "frame/frame_unit.rs"]
mod frame_unit;
#[path = "go_src/go_src_unit.rs"]
mod go_src_unit;
#[path = "makefile/makefile_unit.rs"]
mod makefile_unit;
#[path = "md/md_unit.rs"]
mod md_unit;
#[path = "metadata/metadata_unit.rs"]
mod metadata_unit;
#[path = "omni_tape/omni_tape_unit.rs"]
mod omni_tape_unit;
#[path = "opening/opening_unit.rs"]
mod opening_unit;
#[path = "rust_src/rust_src_unit.rs"]
mod rust_src_unit;
#[path = "slate/slate_unit.rs"]
mod slate_unit;
#[path = "tablet/tablet_unit.rs"]
mod tablet_unit;
#[path = "toml/toml_unit.rs"]
mod toml_unit;
#[path = "track/track_unit.rs"]
mod track_unit;

use omnicheck::auditors::{
    ACTIVE_AUDITORS, AUDITORS_MODULE_ID, auditors_self_audit, auditors_suite_status,
    is_auditors_suite_ready,
};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Suite Umbrella Identity )
// =============================================================================

const UNIT_AUDITORS_ID: &str = "omnicode.track7.validator.omnicheck.tests.unit.auditors";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Unit Tests )
// =============================================================================

fn unit_auditors_self_audit() -> Result<(), &'static str> {
    if ACTIVE_AUDITORS.len() != 18 || UNIT_AUDITORS_ID.is_empty() {
        return Err("unit auditors umbrella drifted");
    }
    auditors_self_audit()
}

#[test]
fn test_unit_auditors_sec1_always_pass_registry_entries() {
    assert_eq!(ACTIVE_AUDITORS.len(), 18);
    assert!(ACTIVE_AUDITORS.contains(&omnicheck::auditors::cmake::CMAKE_AUDITOR_ID));
    assert!(ACTIVE_AUDITORS.contains(&omnicheck::auditors::md::MD_AUDITOR_ID));
    assert!(ACTIVE_AUDITORS.contains(&omnicheck::auditors::makefile::MAKEFILE_AUDITOR_ID));
    assert!(ACTIVE_AUDITORS.contains(&omnicheck::auditors::go_src::GO_AUDITOR_ID));
    assert!(ACTIVE_AUDITORS.contains(&omnicheck::auditors::adoc::ADOC_AUDITOR_ID));
    assert!(ACTIVE_AUDITORS.contains(&omnicheck::auditors::frame::FRAME_AUDITOR_ID));
    assert!(ACTIVE_AUDITORS.contains(&omnicheck::auditors::slate::SLATE_AUDITOR_ID));
    assert!(ACTIVE_AUDITORS.contains(&omnicheck::auditors::c_src::C_AUDITOR_ID));
    assert!(ACTIVE_AUDITORS.contains(&omnicheck::auditors::omni_tape::OMNI_TAPE_AUDITOR_ID));
    assert!(ACTIVE_AUDITORS.contains(&omnicheck::auditors::metadata::METADATA_AUDITOR_ID));
    assert!(ACTIVE_AUDITORS.contains(&omnicheck::auditors::opening::OPENING_AUDITOR_ID));
    assert!(ACTIVE_AUDITORS.contains(&omnicheck::auditors::body::BODY_AUDITOR_ID));
    assert!(ACTIVE_AUDITORS.contains(&omnicheck::auditors::audit::AUDIT_AUDITOR_ID));
    assert!(ACTIVE_AUDITORS.contains(&omnicheck::auditors::closing::CLOSING_AUDITOR_ID));
}

#[test]
fn test_unit_auditors_sec2_never_fail_rejects_unknown_name() {
    assert!(!ACTIVE_AUDITORS.contains(&"python"));
    assert!(!ACTIVE_AUDITORS.contains(&"json_legacy"));
}

#[test]
fn test_unit_auditors_sec3_invariants_module_id_and_count() {
    assert_eq!(
        AUDITORS_MODULE_ID,
        "omnicode.track7.validator.omnicheck.auditors"
    );
    assert_eq!(ACTIVE_AUDITORS.len(), 18);
}

#[test]
fn test_unit_auditors_sec4_emergence_readiness() {
    assert!(unit_auditors_self_audit().is_ok());
    assert!(is_auditors_suite_ready());
    assert_eq!(auditors_suite_status(), "READY");
    assert!(is_unit_auditors_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_unit_auditors_ready() -> bool {
    unit_auditors_self_audit().is_ok()
}
