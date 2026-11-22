// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 0 Tier-4 System Test Runner Entrypoint )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          tests/system/main.rs
// @id            omnicode.track0.tests.system
// @layer         Track 0 Layer 5 - Tier 4 System Hardware/Compiler Suite
// @archetype     verification | system_test_runner
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 0 System Verification Floor
// @role          Drive 6-Standard C/C++ Parity & Live Playtest Binary Gates
// @maturity      Leg 0 Pass 1 4-Tier Verification Macro Runner
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(6) compiler parity matrix + O(1) playtest binary probe
// @seams         in: system/{bedrock,sentinels,registers} | out: cargo test
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Entry point for Track 0 Tier-4 System verification (`[[test]] system_tests`),
//   driving live `gcc`/`g++` 6-standard polyglot compilation and execution
//   against `include/bedrock/` plus the compiled `track0_playtest` binary.
//
//   ### For Everyday Builders & Non-Programmers:
//   Runs the full real C/C++ compilers and live playtest tool automatically as
//   part of `cargo test` so polyglot regressions are impossible to overlook.
//
//   ### For Systems Programmers & Crate Architects:
//   Combines `include/bedrock/` layout verification, `-I include` polyglot
//   parity, and C23 vs Rust trace equivalence checks.
// =============================================================================

//! Track 0 Tier-4 System verification binary entrypoint.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Shared Harness & System Submodules )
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

const SYS_HARNESS_ID: &str = "omnicode.track0.tests.system";
const SYS_TIER: u8 = 4;

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Harness Self-Audit & Four-Section Ontological Tests )
// =============================================================================

fn sys_harness_self_audit() -> Result<(), &'static str> {
    if SYS_TIER != 4 || SYS_HARNESS_ID.is_empty() || !omnicode_track0::is_bedrock_ready() {
        return Err("Track 0 system harness preflight failed");
    }
    common::common_self_audit()
}

#[test]
fn test_sys_harness_sec1_always_pass_tier_and_include_dir() {
    assert_eq!(SYS_TIER, 4);
    assert!(common::track0_include_dir().join("bedrock/tablet_reader.h").is_file());
}

#[test]
fn test_sys_harness_sec2_never_fail_tier_bounds() {
    assert_ne!(SYS_TIER, 2);
    assert_ne!(SYS_TIER, 3);
}

#[test]
fn test_sys_harness_sec3_invariants_id() {
    assert_eq!(SYS_HARNESS_ID, "omnicode.track0.tests.system");
}

#[test]
fn test_sys_harness_sec4_emergence_readiness() {
    assert!(sys_harness_self_audit().is_ok());
    assert!(is_sys_harness_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_sys_harness_ready() -> bool {
    sys_harness_self_audit().is_ok()
}
