// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 0 Tier-1 Functional Test Suite Runner Entrypoint )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          tests/functional/main.rs
// @id            omnicode.track0.tests.functional
// @layer         Track 0 Layer 5 - Tier 1 Functional Surface Suite
// @archetype     verification | functional_test_runner
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 0 Verification Floor
// @role          Drive Tier 1 Surface Verification Across Bedrock/Sentinels/Regs
// @maturity      Leg 0 Pass 1 4-Tier Verification Macro Runner
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(F) over 3 domain functional modules
// @seams         in: functional/{bedrock,sentinels,registers} | out: cargo test
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Entry point for Track 0 Tier-1 functional verification (`[[test]]
//   functional_tests`), checking coarse public API surfaces across `bedrock`,
//   `sentinels`, and `registers`.
//
//   ### For Everyday Builders & Non-Programmers:
//   Runs quick top-level checks over Track 0's public building blocks before
//   diving into deep per-module unit or system tests.
//
//   ### For Systems Programmers & Crate Architects:
//   Mirrors the Big House 4-Tier Macro standard cleanly alongside `unit/`,
//   `integrated/`, and `system/`.
// =============================================================================

//! Track 0 Tier-1 Functional surface test binary entrypoint.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Shared Harness & Functional Submodules )
// =============================================================================

#[path = "../common/mod.rs"]
mod common;

mod bedrock;
mod registers;
mod sentinels;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Suite Tier Identity )
// =============================================================================

const FUNC_HARNESS_ID: &str = "omnicode.track0.tests.functional";
const FUNC_TIER: u8 = 1;

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Runner Self-Audit & Four-Section Ontological Tests )
// =============================================================================

fn func_harness_self_audit() -> Result<(), &'static str> {
    if FUNC_TIER != 1 || FUNC_HARNESS_ID.is_empty() || !omnicode_track0::is_bedrock_ready() {
        return Err("Track 0 functional harness preflight failed");
    }
    common::common_self_audit()
}

#[test]
fn test_func_harness_sec1_always_pass_identity() {
    assert_eq!(FUNC_TIER, 1);
    assert_eq!(FUNC_HARNESS_ID, "omnicode.track0.tests.functional");
}

#[test]
fn test_func_harness_sec2_never_fail_tier_bounds() {
    assert_ne!(FUNC_TIER, 2);
    assert_ne!(FUNC_TIER, 4);
}

#[test]
fn test_func_harness_sec3_invariants_crate_version() {
    assert_eq!(omnicode_track0::TRACK0_CRATE_VERSION, "0.1.3");
}

#[test]
fn test_func_harness_sec4_emergence_readiness() {
    assert!(func_harness_self_audit().is_ok());
    assert!(is_func_harness_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_func_harness_ready() -> bool {
    func_harness_self_audit().is_ok()
}
