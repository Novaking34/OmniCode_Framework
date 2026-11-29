// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-3 Integrated Test Runner Entrypoint )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/integrated/main.rs
// @id            omnicode.track7.validator.omnicheck.tests.integrated
// @layer         Track 7: Verification Floor - Tier 3 Integrated Pipelines
// @archetype     verification | integrated_test_runner
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-28
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Integrated Pipeline Suite (`cli/rules/auditors`)
// @role          Verify Cross-Module Pipelines Across Disk Fixtures & Flags
// @maturity      Rev 5 4-Tier Verification Macro Runner
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(I) across synthesized disk workspaces & policy chains
// @seams         in: integrated/{cli,rules,auditors} | out: cargo test
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Tier-3 Integrated Cargo test runner exercising cross-module pipelines:
//   custom `--rules <dir>` overrides changing auditor limits live, skewed
//   `.toml`/`.tablet` rule drift tripping `-1:ROLLBACK`, synthetic Track trees
//   with `include/bedrock/` headers, and `omnitool` <-> `omnicheck` parity.
//
//   ### For Everyday Builders & Non-Programmers:
//   Tests all parts wired together on temporary project folders so rule files,
//   CLI flags, and auditors prove they cooperate as one system.
//
//   ### For Systems Programmers & Crate Architects:
//   Bridges `rules`, `cli`, and `auditors` via isolated `TempDirGuard` trees.
// =============================================================================

//! Track 7 Tier-3 Integrated pipeline test binary entrypoint.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Shared Harness & Integrated Domain Modules )
// =============================================================================

#[path = "../common/mod.rs"]
mod common;

#[path = "auditors/auditors.rs"]
mod auditors;
#[path = "cli/cli.rs"]
mod cli;
#[path = "rules/rules.rs"]
mod rules;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Tier-3 Runner Constants )
// =============================================================================

const INTEGRATED_SUITE_ID: &str = "omnicode.track7.validator.omnicheck.tests.integrated";
const INTEGRATED_TIER: u8 = 3;

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Runner Self-Audit & Four-Section Ontological Tests )
// =============================================================================

fn integrated_runner_self_audit() -> Result<(), &'static str> {
    if INTEGRATED_TIER != 3 || INTEGRATED_SUITE_ID.is_empty() {
        return Err("integrated runner constants drifted");
    }
    common::common_self_audit()
}

#[test]
fn test_int_runner_sec1_always_pass_tier() {
    assert_eq!(INTEGRATED_TIER, 3);
}

#[test]
fn test_int_runner_sec2_never_fail_tier_bounds() {
    assert_ne!(INTEGRATED_TIER, 2);
    assert_ne!(INTEGRATED_TIER, 4);
}

#[test]
fn test_int_runner_sec3_invariants_id() {
    assert_eq!(
        INTEGRATED_SUITE_ID,
        "omnicode.track7.validator.omnicheck.tests.integrated"
    );
}

#[test]
fn test_int_runner_sec4_emergence_readiness() {
    assert!(integrated_runner_self_audit().is_ok());
    assert!(is_integrated_runner_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_integrated_runner_ready() -> bool {
    integrated_runner_self_audit().is_ok()
}
