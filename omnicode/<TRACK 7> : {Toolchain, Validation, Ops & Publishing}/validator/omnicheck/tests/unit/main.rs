// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-2 Unit Test Runner: Nested 1:1 Mirror of `src/` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/unit/main.rs
// @id            omnicode.track7.validator.omnicheck.tests.unit
// @layer         Track 7: Verification Floor - Tier 2 Isolated Unit Mesh
// @archetype     verification | unit_test_runner
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Isolated 1:1 Unit Verification Mesh
// @role          Drive External 1:1 Module Isolation Tests Mirroring `src/`
// @maturity      Rev 5 4-Tier Verification Macro Runner
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(M) over 1:1 mirrored `cli/`, `core/`, `rules/`, `auditors/`
// @seams         in: unit/{cli,core,rules,auditors} | out: cargo test
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Strictly isolated: external API contracts without live disk.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   External Tier-2 Unit test binary mirroring `src/` 1:1 (`cli/`, `core/`,
//   `rules/`, and `auditors/*_unit.rs`), testing every public module API from
//   the outside cleanly without touching full-repo integration state.
//
//   ### For Everyday Builders & Non-Programmers:
//   Gives each source file inside `omnicheck/src/` its own dedicated test room
//   so every cog can be stressed independently without breaking unrelated tests.
//
//   ### For Systems Programmers & Crate Architects:
//   Follows the Big House `tools/tests/unit/` nested mirror topology cleanly.
// =============================================================================

//! Track 7 Tier-2 Unit test binary mirroring `src/` 1:1.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Shared Harness & Nested 1:1 Source Mirror Submodules )
// =============================================================================

#[path = "../common/mod.rs"]
mod common;

mod auditors;
mod cli;
#[path = "common/mod.rs"]
mod common_unit;
mod core;
mod error;
mod fmt;
mod rules;
mod scripture;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Unit Suite Metadata Constants )
// =============================================================================

/// Canonical identifier for the Tier-2 unit runner.
const UNIT_SUITE_ID: &str = "omnicode.track7.validator.omnicheck.tests.unit";

/// Macro altitude tier (Tier 2 = Isolated Module Unit Mesh).
const UNIT_TIER: u8 = 2;

/// Nested 1:1 unit domain directories mirroring `src/`.
const UNIT_MODULES: [&str; 8] = [
    "auditors",
    "cli",
    "common",
    "core",
    "error",
    "fmt",
    "rules",
    "scripture",
];

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Runner Self-Audit & Four-Section Ontological Tests )
// =============================================================================

fn unit_runner_self_audit() -> Result<(), &'static str> {
    if UNIT_TIER != 2 || UNIT_MODULES.len() != 8 || UNIT_SUITE_ID.is_empty() {
        return Err("unit runner invariants drifted");
    }
    common::common_self_audit()
}

#[test]
fn test_unit_runner_sec1_always_pass_tier_and_modules() {
    assert_eq!(UNIT_TIER, 2);
    assert!(UNIT_MODULES.contains(&"cli"));
    assert!(UNIT_MODULES.contains(&"auditors"));
    assert!(UNIT_MODULES.contains(&"error"));
    assert!(UNIT_MODULES.contains(&"common"));
    assert!(UNIT_MODULES.contains(&"fmt"));
    assert!(UNIT_MODULES.contains(&"scripture"));
}

#[test]
fn test_unit_runner_sec2_never_fail_tier_bounds() {
    assert_ne!(UNIT_TIER, 1);
    assert_ne!(UNIT_TIER, 4);
}

#[test]
fn test_unit_runner_sec3_invariants_module_count() {
    assert_eq!(UNIT_MODULES.len(), 8);
    assert_eq!(UNIT_SUITE_ID, "omnicode.track7.validator.omnicheck.tests.unit");
}

#[test]
fn test_unit_runner_sec4_emergence_readiness() {
    assert!(unit_runner_self_audit().is_ok());
    assert!(is_unit_runner_ready());
    assert_eq!(unit_runner_status(), "READY");
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_unit_runner_ready() -> bool {
    unit_runner_self_audit().is_ok()
}

fn unit_runner_status() -> &'static str {
    if is_unit_runner_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}
