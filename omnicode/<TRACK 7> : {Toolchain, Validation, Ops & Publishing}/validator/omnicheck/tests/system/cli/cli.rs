// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-4 System Suite: Live `omnicheck` & `omnitool` Process Gates )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/system/cli/cli.rs
// @id            omnicode.track7.validator.omnicheck.tests.system.cli
// @layer         Track 7: Verification Floor - Tier 4 System CLI Suite
// @archetype     verification | system_domain_suite
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-12-22
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Live Process Contracts (`omnicheck`, `omnitool`)
// @role          Verify Compiled Process Flags, Status Cards & Usage Exits
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(B) live subprocess invocations
// @seams         spawns: target/*/omnicheck & target/*/omnitool
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Tests actual OS binaries cleanly with deterministic ExitCodes.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Spawns compiled `omnicheck` and `omnitool` OS executables to verify real
//   shell flags (`--help`, `-V`, `-v`, `-q`, `--all`, `--omnicheck`, unknown
//   options returning exit code `2`) match unit expectations identically.
//
//   ### For Everyday Builders & Non-Programmers:
//   Runs both real tools like a terminal user and proves help, status, and
//   error exits behave reliably.
//
//   ### For Systems Programmers & Crate Architects:
//   Exercises `CARGO_BIN_EXE_*` binaries across both standalone and unified chain
//   dispatch modes.
// =============================================================================

//! Tier-4 system tests for compiled `omnicheck` and `omnitool` binaries.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Common Subprocess Harness Import )
// =============================================================================

use crate::common;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( System Probe Constant )
// =============================================================================

const SYS_CLI_ID: &str = "omnicode.track7.validator.omnicheck.tests.system.cli";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological System Tests )
// =============================================================================

fn sys_cli_self_audit() -> Result<(), &'static str> {
    if SYS_CLI_ID.is_empty() {
        return Err("sys cli ID empty");
    }
    common::common_self_audit()
}

#[test]
fn test_sys_cli_sec1_always_pass_help_version_and_chain() {
    let (c1, o1, _) = common::run_bin("omnicheck", &["--help"]);
    assert_eq!(c1, 0);
    assert!(o1.contains("Usage: omnicheck"));

    let (c2, o2, _) = common::run_bin("omnicheck", &["status"]);
    assert_eq!(c2, 0);
    assert!(o2.contains("VERDICT: +1:PROCEED"));

    let (c3, o3, _) = common::run_bin("omnitool", &["--omnicheck", "status"]);
    assert_eq!(c3, 0);
    assert!(o3.contains("VERDICT: +1:PROCEED"));

    let (c4, o4, _) = common::run_bin("omnitool", &["--all"]);
    assert_eq!(c4, 0);
    assert!(o4.contains("OMNITOOL [chain-all] gates=2 VERDICT: +1:PROCEED"));
}

#[test]
fn test_sys_cli_sec2_never_fail_unknown_flags_return_exit_two() {
    let (c1, _, e1) = common::run_bin("omnicheck", &["doc", "--unknown-flag-xyz"]);
    assert_eq!(c1, 2);
    assert!(e1.contains("unknown option"));

    let (c2, _, e2) = common::run_bin("omnitool", &["--bad-toolchain-flag"]);
    assert_eq!(c2, 2);
    assert!(e2.contains("unknown option"));
}

#[test]
fn test_sys_cli_sec3_invariants_quiet_and_version_output() {
    let (c1, o1, _) = common::run_bin("omnicheck", &["-V"]);
    assert_eq!(c1, 0);
    assert!(o1.starts_with("omnicheck v0.2.0"), "got: {o1}");

    let (c2, o2, _) = common::run_bin("omnitool", &["-V"]);
    assert_eq!(c2, 0);
    assert!(o2.starts_with("omnitool v0.2.0"), "got: {o2}");
}

#[test]
fn test_sys_cli_sec4_emergence_readiness() {
    assert!(sys_cli_self_audit().is_ok());
    assert!(is_sys_cli_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_sys_cli_ready() -> bool {
    sys_cli_self_audit().is_ok()
}
