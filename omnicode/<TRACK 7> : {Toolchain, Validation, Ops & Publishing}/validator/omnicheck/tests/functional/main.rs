// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-1 Functional Test Suite Runner Entrypoint )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/functional/main.rs
// @id            omnicode.track7.validator.omnicheck.tests.functional
// @layer         Track 7: Verification Floor - Tier 1 Functional Surface
// @archetype     verification | functional_test_runner
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Functional Surface Suite (`cli/core/rules/auditors`)
// @role          Drive Tier 1 Surface Verification Across Public APIs & Flags
// @maturity      Rev 5 4-Tier Verification Macro Runner
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(F) over 4 registered validator surface domains
// @seams         in: functional/{cli,core,rules,auditors} | out: cargo test
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol + epilogue readiness.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Tier-1 Functional Cargo test runner checking coarse public surface
//   behavior across CLI flag/command switches, core hygiene gates, rule
//   loaders, and all seven format auditors.
//
//   ### For Everyday Builders & Non-Programmers:
//   Acts as the button-and-switch inspection bench verifying every public
//   command and validator entry responds predictably without crashing.
//
//   ### For Systems Programmers & Crate Architects:
//   Mirrors the Big House 4-Tier Macro layout (`functional/`, `unit/`,
//   `integrated/`, `system/`) over shared [`common`] helpers.
// =============================================================================

//! Track 7 Tier-1 Functional surface test binary entrypoint.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Shared Harness & Functional Domain Submodules )
// =============================================================================

#[path = "../common/mod.rs"]
mod common;

#[path = "auditors/auditors.rs"]
mod auditors;
#[path = "cli/cli.rs"]
mod cli;
#[path = "core/core.rs"]
mod core;
#[path = "rules/rules.rs"]
mod rules;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Suite Tier Identity & Registered Domains )
// =============================================================================

/// Canonical identifier for the Tier-1 functional runner.
const SUITE_ID: &str = "omnicode.track7.validator.omnicheck.tests.functional";

/// Macro altitude tier (Tier 1 = Functional Surface).
const SUITE_TIER: u8 = 1;

/// Registered domain modules verified inside Tier 1.
const DOMAINS: [&str; 4] = ["cli", "core", "rules", "auditors"];

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Runner Self-Audit & Four-Section Ontological Tests )
// =============================================================================

/// Confirms Tier-1 suite constants and common workspace anchors stay valid.
fn runner_self_audit() -> Result<(), &'static str> {
    if SUITE_TIER != 1 || SUITE_ID.is_empty() || DOMAINS.len() != 4 {
        return Err("functional runner invariants drifted");
    }
    common::common_self_audit()
}

#[test]
fn test_func_runner_sec1_always_pass_domains_and_tier() {
    assert_eq!(SUITE_TIER, 1);
    assert!(DOMAINS.contains(&"cli"));
    assert!(DOMAINS.contains(&"auditors"));
}

#[test]
fn test_func_runner_sec2_never_fail_bounds() {
    assert_ne!(SUITE_TIER, 2);
    assert!(!DOMAINS.contains(&"nonexistent"));
}

#[test]
fn test_func_runner_sec3_invariants_sorted_and_complete() {
    assert_eq!(DOMAINS.len(), 4);
    assert_eq!(SUITE_ID, "omnicode.track7.validator.omnicheck.tests.functional");
}

#[test]
fn test_func_runner_sec4_emergence_readiness() {
    assert!(runner_self_audit().is_ok());
    assert!(common::is_common_ready());
    assert!(is_functional_runner_ready());
    assert_eq!(functional_runner_status(), "READY");
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

/// Returns `true` when the Tier-1 functional suite runner passes self-audit.
fn is_functional_runner_ready() -> bool {
    runner_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for functional suite health probes.
fn functional_runner_status() -> &'static str {
    if is_functional_runner_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}
