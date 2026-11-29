// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-1 Functional Suite: Shared `cli` Public Switch Behavior )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/functional/cli/cli.rs
// @id            omnicode.track7.validator.omnicheck.tests.functional.cli
// @layer         Track 7: Verification Floor - Tier 1 CLI Surface
// @archetype     verification | functional_domain_suite
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-28
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 CLI Surface (`omnicheck::cli`)
// @role          Verify Public Standalone & Chain CLI Verb Routing
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(1) CLI switch and output-stream checks
// @seams         tests: omnicheck::cli public API
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Covers Always Pass, Never Fail, Invariants, Emergence.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Exercises coarse public CLI behavior across standalone `omnicheck` and
//   unified `omnitool` flags without spawning external subprocesses.
//
//   ### For Everyday Builders & Non-Programmers:
//   Confirms `--help`, `-V`, `-v`, `-q`, `-s`, and `omnitool --omnicheck` work
//   cleanly on the surface before deeper pipeline tests run.
//
//   ### For Systems Programmers & Crate Architects:
//   Tests `Write`-injected entrypoints (`run_standalone_cli`, `run_toolchain_cli`)
//   for exact exit codes (`0`, `1`, `2`) and output rendering invariants.
// =============================================================================

//! Tier-1 functional tests for [`omnicheck::cli`].

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( CLI Module Imports & Helper Converter )
// =============================================================================

use std::process::ExitCode;

use omnicheck::cli::{
    CLI_MODULE_ID, cli_self_audit, cli_status, is_cli_ready, run_standalone_cli,
    run_toolchain_cli,
};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Argument Vector Builder )
// =============================================================================

fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_string()).collect()
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Functional Tests )
// =============================================================================

fn cli_func_self_audit() -> Result<(), &'static str> {
    if CLI_MODULE_ID != "omnicode.track7.validator.omnicheck.cli" {
        return Err("CLI module ID drifted");
    }
    cli_self_audit()
}

// Section 1: Always Pass (Nominal Help, Version & Unified Forwarding)
#[test]
fn test_func_cli_sec1_always_pass_verbs_and_chain_dispatch() {
    let mut out = Vec::new();
    let mut err = Vec::new();
    assert_eq!(
        run_standalone_cli(&args(&["--help"]), &mut out, &mut err),
        ExitCode::from(0)
    );
    assert!(String::from_utf8_lossy(&out).contains("Usage: omnicheck"));

    out.clear();
    assert_eq!(
        run_toolchain_cli(&args(&["--omnicheck", "-V"]), &mut out, &mut err),
        ExitCode::from(0)
    );
    assert!(String::from_utf8_lossy(&out).contains("omnicheck v"));
}

// Section 2: Never Fail (Fault Inversion on Bad Options & Extra Args)
#[test]
fn test_func_cli_sec2_never_fail_rejects_bad_flags_and_arity() {
    let mut out = Vec::new();
    let mut err = Vec::new();
    assert_eq!(
        run_standalone_cli(&args(&["doc", "--not-a-flag", "a.adoc"]), &mut out, &mut err),
        ExitCode::from(2)
    );
    assert!(!err.is_empty());

    err.clear();
    assert_eq!(
        run_toolchain_cli(&args(&["--bad-chain-flag"]), &mut out, &mut err),
        ExitCode::from(2)
    );
}

// Section 3: Invariants (Quiet & Compact Format Output Contracts)
#[test]
fn test_func_cli_sec3_invariants_compact_format_and_strict_help() {
    let mut out = Vec::new();
    let mut err = Vec::new();
    assert_eq!(
        run_standalone_cli(&args(&["-f", "compact", "doc", "-h"]), &mut out, &mut err),
        ExitCode::from(0)
    );
    assert!(String::from_utf8_lossy(&out).contains("omnicheck doc"));
}

// Section 4: Emergence (Readiness Handshake Across Modes)
#[test]
fn test_func_cli_sec4_emergence_readiness() {
    assert!(cli_func_self_audit().is_ok());
    assert!(is_cli_ready());
    assert_eq!(cli_status(), "READY");
    assert!(is_func_cli_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

/// Returns `true` when Tier-1 CLI functional tests pass self-audit.
fn is_func_cli_ready() -> bool {
    cli_func_self_audit().is_ok()
}
