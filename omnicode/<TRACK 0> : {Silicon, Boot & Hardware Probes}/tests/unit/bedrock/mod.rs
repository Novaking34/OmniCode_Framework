// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 0 Tier-2 Unit Mesh Umbrella: 1:1 Mirror For `bedrock/` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          tests/unit/bedrock/mod.rs
// @id            omnicode.track0.tests.unit.bedrock
// @layer         Track 0 Layer 5 - Tier 2 Bedrock Unit Umbrella
// @archetype     verification | unit_test_umbrella
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 0 Silicon ABI (`omnicode_track0`)
// @role          Mount 1:1 Unit Mesh (`scan_unit`, `sentinels/`, `registers/`)
// @maturity      Leg 0 Pass 1 Verification Suite (4-Section Protocol)
// @chassis       zero-deps | Rust 2024 std-only (100% movable unit mesh)
// @scale         O(N) local fixture checks
// @seams         tests_unit_of: bedrock/{lib.rs, scan.rs, sentinels/, registers/}
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Zero cross-repo dependencies inside Tier-2 unit tests.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Mirrors `bedrock/lib.rs` cleanly inside `tests/unit/bedrock/`, mounting
//   `scan_unit`, `sentinels/` (`mod.rs` + `reader_unit.rs`), and `registers/`
//   (`mod.rs` + `reader_unit.rs`), while verifying `bedrock` crate invariants
//   and `.omni`/`.tape` structural envelopes locally.
//
//   ### For Everyday Builders & Non-Programmers:
//   Connects every low-level unit room under `tests/unit/bedrock/` so each
//   module is tested independently without fragile external coupling.
//
//   ### For Systems Programmers & Crate Architects:
//   Follows the nested Big House unit mesh (`bedrock/{scan_unit,sentinels/,registers/}`).
// =============================================================================

//! Nested 1:1 Tier-2 unit verification mesh mirroring `bedrock/`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Nested Bedrock Unit Submodules )
// =============================================================================

mod registers;
mod scan_unit;
mod sentinels;

use crate::common;
use omnicode_track0::{
    BEDROCK_MODULE_ID, TRACK0_COORDINATE, TRACK0_CRATE_VERSION, bedrock_self_audit, bedrock_status,
    is_bedrock_ready,
};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Unit Mesh Anchor Constant )
// =============================================================================

const BEDROCK_UNIT_MODULE_ID: &str = "omnicode.track0.tests.unit.bedrock";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Unit Tests )
// =============================================================================

fn bedrock_unit_self_audit() -> Result<(), &'static str> {
    if BEDROCK_UNIT_MODULE_ID != "omnicode.track0.tests.unit.bedrock"
        || BEDROCK_MODULE_ID != "omnicode.track0.bedrock"
    {
        return Err("bedrock unit umbrella ID drifted");
    }
    bedrock_self_audit()
}

#[test]
fn test_bedrock_unit_sec1_always_pass_version_and_omni_tape_envelopes() {
    assert_eq!(TRACK0_CRATE_VERSION, "0.1.3");
    assert!(TRACK0_COORDINATE.contains("v0.1.3-dev"));

    for rel in [
        "bedrock/tablet_reader.tape",
        "bedrock/tablet_reader.omni",
        "bedrock/bedrock.tape",
        "bedrock/bedrock.omni",
        "bedrock/scan.tape",
        "bedrock/scan.omni",
    ] {
        let raw = common::track0_file(rel);
        common::verify_five_block_code_envelope(&raw, rel);
    }
}

#[test]
fn test_bedrock_unit_sec2_never_fail_envelope_check_requires_five_blocks() {
    let raw = b"# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n";
    common::verify_five_block_code_envelope(raw, "synthetic");
    assert_ne!(TRACK0_CRATE_VERSION, "");
}

#[test]
fn test_bedrock_unit_sec3_invariants_headers_moved_cleanly_out_of_bedrock() {
    let bedrock_dir = common::track0_root().join("bedrock");
    assert!(!bedrock_dir.join("tablet_reader.h").exists());
    assert!(!bedrock_dir.join("scan.h").exists());
    assert!(
        common::track0_include_dir()
            .join("bedrock/tablet_reader.h")
            .is_file()
    );
}

#[test]
fn test_bedrock_unit_sec4_emergence_readiness() {
    assert!(bedrock_unit_self_audit().is_ok());
    assert!(is_bedrock_ready());
    assert_eq!(bedrock_status(), "READY");
    assert!(is_bedrock_unit_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_bedrock_unit_ready() -> bool {
    bedrock_unit_self_audit().is_ok()
}
