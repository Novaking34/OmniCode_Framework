// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-4 System Suite: Live Disk `validator/rules/` CLI Checks )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/system/rules/rules.rs
// @id            omnicode.track7.validator.omnicheck.tests.system.rules
// @layer         Track 7: Verification Floor - Tier 4 System Rules Suite
// @archetype     verification | system_domain_suite
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-28
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Live Rule Contracts
// @role          Verify Compiled Binaries Discover & Prove Exact Disk Parity
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(R) live process execution
// @seams         spawns: omnicheck & omnitool against validator/rules/
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Spawns compiled `omnicheck` and `omnitool` subprocesses to confirm live
//   disk rule discovery, `--format json`, and missing rule directory handling.
//
//   ### For Everyday Builders & Non-Programmers:
//   Verifies `omnicheck rules -v` finds `validator/rules/` automatically and
//   reports exact TOML/tablet parity cleanly.
//
//   ### For Systems Programmers & Crate Architects:
//   Checks live process stdout/exit codes against real Track 7 rule contracts.
// =============================================================================

//! Tier-4 system tests for live disk rule discovery and parity.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Common Subprocess Harness Import )
// =============================================================================

use crate::common;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Suite Constant )
// =============================================================================

const SYS_RULES_ID: &str = "omnicode.track7.validator.omnicheck.tests.system.rules";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological System Tests )
// =============================================================================

fn sys_rules_self_audit() -> Result<(), &'static str> {
    if SYS_RULES_ID.is_empty() {
        return Err("sys rules ID empty");
    }
    common::common_self_audit()
}

#[test]
fn test_sys_rules_sec1_always_pass_live_rules_and_json() {
    let (c1, o1, _) = common::run_bin("omnicheck", &["rules", "-v"]);
    assert_eq!(c1, 0);
    assert!(o1.contains("parity=exact"));
    assert!(o1.contains("VERDICT: +1:PROCEED"));

    let (c2, o2, _) = common::run_bin("omnitool", &["check", "-f=json", "rules"]);
    assert_eq!(c2, 0);
    assert!(o2.contains("\"label\":\"rules\""));
    assert!(o2.contains("\"verdict\":\"+1:PROCEED\""));
}

#[test]
fn test_sys_rules_sec2_never_fail_missing_rules_dir_exits_one() {
    let (code, out, _) = common::run_bin("omnicheck", &["rules", "/nonexistent/rules/dir"]);
    assert_eq!(code, 1);
    assert!(out.contains("VERDICT: -1:ROLLBACK"));
}

#[test]
fn test_sys_rules_sec3_invariants_rulers_printed() {
    let (code, out, _) = common::run_bin("omnicheck", &["rules"]);
    assert_eq!(code, 0);
    assert!(out.contains("banner=80 line=100 vault=100 pillar=77 spine=5"));
}

#[test]
fn test_sys_rules_sec4_emergence_readiness() {
    assert!(sys_rules_self_audit().is_ok());
    assert!(is_sys_rules_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_sys_rules_ready() -> bool {
    sys_rules_self_audit().is_ok()
}
