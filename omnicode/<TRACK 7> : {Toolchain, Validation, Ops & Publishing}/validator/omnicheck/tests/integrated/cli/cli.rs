// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-3 Integrated Suite: CLI Pipeline With Custom Rules & Output )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/integrated/cli/cli.rs
// @id            omnicode.track7.validator.omnicheck.tests.integrated.cli
// @layer         Track 7: Verification Floor - Tier 3 CLI Integration
// @archetype     verification | integrated_domain_suite
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-28
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 CLI Integration (`cli` -> `rules` -> `auditors`)
// @role          Verify --strict, --format=json, --rules & Chain Parity
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(F) over isolated scratch fixture files
// @seams         tests: cli + rules + core + auditors integration
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Leaves zero files behind via TempDirGuard.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Exercises end-to-end in-process pipelines across `cli` -> `rules` ->
//   `auditors`: `--strict` promoting Rust missing-doc warnings to exit `1`,
//   `--format=json` structured telemetry, and exact `omnitool` == `omnicheck`.
//
//   ### For Everyday Builders & Non-Programmers:
//   Proves CLI flags like `--strict` and `--format json` work cleanly together
//   whether called via `omnicheck` or `omnitool --omnicheck`.
//
//   ### For Systems Programmers & Crate Architects:
//   Tests full command execution pipelines inside temp dirs with zero child
//   process overhead.
// =============================================================================

//! Tier-3 integrated pipeline tests for [`omnicheck::cli`].

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( CLI Integration Imports )
// =============================================================================

use std::process::ExitCode;

use crate::common::TempDirGuard;
use omnicheck::cli::{cli_self_audit, run_standalone_cli, run_toolchain_cli};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Helpers )
// =============================================================================

fn args(items: &[String]) -> Vec<String> {
    items.to_vec()
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Integration Tests )
// =============================================================================

fn int_cli_self_audit() -> Result<(), &'static str> {
    cli_self_audit()
}

#[test]
fn test_int_cli_sec1_always_pass_chain_and_standalone_parity() {
    let dir = TempDirGuard::new("cli_parity");
    let rs = dir.write(
        "ok.rs",
        b"// BLOCK 1:\n// BLOCK 2:\n//! Clean.\n// BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n",
    );
    let path_s = rs.display().to_string();

    let mut out_a = Vec::new();
    let mut err_a = Vec::new();
    let c_a = run_standalone_cli(
        &args(&["-f".into(), "json".into(), "rust".into(), path_s.clone()]),
        &mut out_a,
        &mut err_a,
    );

    let mut out_b = Vec::new();
    let mut err_b = Vec::new();
    let c_b = run_toolchain_cli(
        &args(&[
            "--omnicheck".into(),
            "-f=json".into(),
            "rust".into(),
            path_s,
        ]),
        &mut out_b,
        &mut err_b,
    );

    assert_eq!(c_a, ExitCode::from(0));
    assert_eq!(c_b, ExitCode::from(0));
    assert_eq!(out_a, out_b);
    let json = String::from_utf8(out_a).unwrap();
    assert!(json.contains("\"verdict\":\"+1:PROCEED\""));
    assert!(json.contains("\"errors\":0"));
}

#[test]
fn test_int_cli_sec2_never_fail_strict_promotes_warning_to_exit_one() {
    let dir = TempDirGuard::new("cli_strict");
    let undoc = dir.write(
        "nodoc.rs",
        b"// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\nfn f() {}\n// BLOCK 4:\n// BLOCK 5:\n",
    );
    let path_s = undoc.display().to_string();

    let mut out_normal = Vec::new();
    let mut err_normal = Vec::new();
    assert_eq!(
        run_standalone_cli(
            &args(&["rust".into(), path_s.clone()]),
            &mut out_normal,
            &mut err_normal,
        ),
        ExitCode::from(0)
    );

    let mut out_strict = Vec::new();
    let mut err_strict = Vec::new();
    assert_eq!(
        run_standalone_cli(
            &args(&["-s".into(), "rust".into(), path_s]),
            &mut out_strict,
            &mut err_strict,
        ),
        ExitCode::from(1)
    );
    assert!(String::from_utf8_lossy(&out_strict).contains("VERDICT: -1:ROLLBACK"));
}

#[test]
fn test_int_cli_sec3_invariants_json_escapes_messages() {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = run_standalone_cli(
        &args(&[
            "--format=json".into(),
            "toml".into(),
            "/nonexistent/quoted\"dir/x.toml".into(),
        ]),
        &mut out,
        &mut err,
    );
    assert_eq!(code, ExitCode::from(1));
    let txt = String::from_utf8(out).unwrap();
    assert!(txt.contains("\\\"dir"));
    assert!(txt.contains("\"verdict\":\"-1:ROLLBACK\""));
}

#[test]
fn test_int_cli_sec4_emergence_readiness() {
    assert!(int_cli_self_audit().is_ok());
    assert!(is_int_cli_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_int_cli_ready() -> bool {
    int_cli_self_audit().is_ok()
}
