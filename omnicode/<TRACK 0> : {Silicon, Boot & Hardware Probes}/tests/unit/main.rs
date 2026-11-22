// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 0 Tier-2 Unit Test Runner Entrypoint: Nested `bedrock/` Mirror )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          tests/unit/main.rs
// @id            omnicode.track0.tests.unit
// @layer         Track 0 Layer 5 - Tier 2 Isolated 1:1 Unit Verification Mesh
// @archetype     verification | unit_test_runner
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 0 Verification Floor
// @role          Drive Nested 1:1 Unit Modules Inside `bedrock/`
// @maturity      Leg 0 Pass 1 4-Tier Verification Macro Runner
// @chassis       zero-deps | Rust 2024 std-only (strictly standalone)
// @scale         O(M) over nested 1:1 `bedrock/` unit modules
// @seams         in: unit/bedrock/* | out: cargo test
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Zero external test crates and zero cross-repo assumptions.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Entry point for Track 0 Tier-2 isolated unit verification (`[[test]]
//   unit_tests`), mounting `common` alongside the nested 1:1 `bedrock/` mirror
//   (`scan_unit`, `sentinels/{mod,reader_unit}`, `registers/{mod,reader_unit}`).
//
//   ### For Everyday Builders & Non-Programmers:
//   Keeps Track 0 unit tests organized 1-for-1 alongside the source tree so
//   every module in `bedrock/` owns a dedicated unit bench.
//
//   ### For Systems Programmers & Crate Architects:
//   Strictly standalone Tier-2 harness with cross-repo checks relocated cleanly
//   into Tier-3 (`tests/integrated/`).
// =============================================================================

//! Track 0 Tier-2 Unit test suite entrypoint.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Shared Harness & Nested Bedrock Unit Mesh )
// =============================================================================

#[path = "../common/mod.rs"]
mod common;

mod bedrock;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Harness Identity Constants )
// =============================================================================

const UNIT_HARNESS_ID: &str = "omnicode.track0.tests.unit";
const UNIT_TIER: u8 = 2;

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Harness Self-Audit & Four-Section Ontological Tests )
// =============================================================================

fn unit_harness_self_audit() -> Result<(), &'static str> {
    if UNIT_TIER != 2
        || UNIT_HARNESS_ID != "omnicode.track0.tests.unit"
        || !omnicode_track0::is_bedrock_ready()
    {
        return Err("unit harness self-audit failed");
    }
    common::common_self_audit()
}

#[test]
fn test_harness_sec1_always_pass_identity() {
    assert_eq!(UNIT_HARNESS_ID, "omnicode.track0.tests.unit");
    assert_eq!(UNIT_TIER, 2);
}

#[test]
fn test_harness_sec2_never_fail_rejects_blank_inputs() {
    assert!(omnicode_track0::sentinels::reader::parse_sentinels_tablet(b"").is_err());
    assert!(omnicode_track0::registers::reader::parse_registers_tablet(b"").is_err());
}

#[test]
fn test_harness_sec3_invariants_size_and_version() {
    assert_eq!(omnicode_track0::TRACK0_CRATE_VERSION, "0.1.3");
    assert_eq!(core::mem::size_of::<omnicode_track0::RegBank>(), 208);
}

#[test]
fn test_harness_sec4_emergence_readiness() {
    assert!(unit_harness_self_audit().is_ok());
    assert!(is_unit_harness_ready());
    assert_eq!(unit_harness_status(), "READY");
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Harness Readiness Probe )
// =============================================================================

fn is_unit_harness_ready() -> bool {
    unit_harness_self_audit().is_ok()
}

fn unit_harness_status() -> &'static str {
    if is_unit_harness_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}
