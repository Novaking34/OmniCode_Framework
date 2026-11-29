// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-4 System Test Runner Entrypoint )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/system/main.rs
// @id            omnicode.track7.validator.omnicheck.tests.system
// @layer         Track 7: Verification Floor - Tier 4 System E2E Suite
// @archetype     verification | system_test_runner
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-28
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 System Suite (`omnicheck` + `omnitool` live)
// @role          Drive Real Compiled Binaries Over Clean-Room Repo Artifacts
// @maturity      Rev 5 4-Tier Verification Macro Runner
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(Repo) live subprocess workspace verification
// @seams         in: system/{cli,rules,auditors} | out: cargo test
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Tests real compiled binaries without mutating workspace.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Tier-4 System Cargo test runner spawning the compiled `omnicheck` and
//   `omnitool` binaries against the genuine live `omnicode/` workspace (Track 7,
//   Track 0, `validator/rules/`, and live `.adoc` manuals).
//
//   ### For Everyday Builders & Non-Programmers:
//   Runs the exact real commands an operator types from the shell so you know
//   the compiled tools actually work across the live codebase.
//
//   ### For Systems Programmers & Crate Architects:
//   Confirms process boundaries, POSIX exit codes, and full Track E2E sweeps.
// =============================================================================

//! Track 7 Tier-4 System live binary test entrypoint.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Shared Harness & System Domain Modules )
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
// ( Tier-4 Runner Constants )
// =============================================================================

const SYSTEM_SUITE_ID: &str = "omnicode.track7.validator.omnicheck.tests.system";
const SYSTEM_TIER: u8 = 4;

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Runner Self-Audit & Four-Section Ontological Tests )
// =============================================================================

fn system_runner_self_audit() -> Result<(), &'static str> {
    if SYSTEM_TIER != 4 || SYSTEM_SUITE_ID.is_empty() {
        return Err("system runner constants drifted");
    }
    common::common_self_audit()
}

#[test]
fn test_sys_runner_sec1_always_pass_tier_and_bins_present() {
    assert_eq!(SYSTEM_TIER, 4);
    assert!(common::resolve_bin("omnicheck").is_file());
    assert!(common::resolve_bin("omnitool").is_file());
}

#[test]
fn test_sys_runner_sec2_never_fail_tier_bounds() {
    assert_ne!(SYSTEM_TIER, 1);
    assert_ne!(SYSTEM_TIER, 3);
}

#[test]
fn test_sys_runner_sec3_invariants_id() {
    assert_eq!(
        SYSTEM_SUITE_ID,
        "omnicode.track7.validator.omnicheck.tests.system"
    );
}

#[test]
fn test_sys_runner_sec4_emergence_readiness() {
    assert!(system_runner_self_audit().is_ok());
    assert!(is_system_runner_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_system_runner_ready() -> bool {
    system_runner_self_audit().is_ok()
}
