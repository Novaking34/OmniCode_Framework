// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-2 Unit Suite: 1:1 Mirror For `src/cli.rs` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/unit/cli/mod.rs
// @id            omnicode.track7.validator.omnicheck.tests.unit.cli
// @layer         Track 7: Verification Floor - Tier 2 CLI Unit Isolation
// @archetype     verification | unit_test_module
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Dual-Mode POSIX CLI (`omnicheck::cli`)
// @role          Stress Short-Flag Clusters, --key=val, -- & Stream Separation
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(A) pure memory flag scanner verification
// @seams         tests_unit_of: src/cli.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Zero disk I/O or subprocess spawning inside unit tests.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Isolated Tier-2 unit suite covering `src/cli.rs` flag scanning rules:
//   trailing/leading global flags, `--rules=dir`, `-r dir`, short clusters
//   (`-vqs`), `--` end-of-options literal filenames, and `omnitool` inheritance.
//
//   ### For Everyday Builders & Non-Programmers:
//   Checks every way someone can type `-v`, `--strict`, `-r`, `--format`, or
//   `-h` so flags work consistently anywhere on the command line.
//
//   ### For Systems Programmers & Crate Architects:
//   Verifies `parse_check_args` and `parse_toolchain_args` state machines
//   across edge cases without touching disk.
// =============================================================================

//! Tier-2 unit tests mirroring `src/cli.rs`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Public CLI Types & Parser Imports )
// =============================================================================

use std::path::PathBuf;

use omnicheck::cli::{
    CLI_MODULE_ID, CheckCmd, FmtMode, OutputFormat, ToolchainCmd, cli_self_audit, cli_status,
    is_cli_ready, parse_check_args, parse_toolchain_args,
};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Pure Vector Arg Builder )
// =============================================================================

fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_string()).collect()
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Unit Tests )
// =============================================================================

fn unit_cli_self_audit() -> Result<(), &'static str> {
    if CLI_MODULE_ID.is_empty() {
        return Err("CLI ID empty");
    }
    cli_self_audit()
}

#[test]
fn test_unit_cli_sec1_always_pass_flag_variants_and_chain_inheritance() {
    let inv = parse_check_args(&args(&[
        "rust",
        "a.rs",
        "-vqs",
        "--rules=/tmp/rules",
        "--format=json",
    ]))
    .unwrap();
    assert!(inv.opts.verbose && inv.opts.quiet && inv.opts.strict);
    assert_eq!(inv.opts.rules_dir, Some(PathBuf::from("/tmp/rules")));
    assert_eq!(inv.opts.format, OutputFormat::Json);
    assert_eq!(
        inv.cmd,
        CheckCmd::Rust {
            paths: vec![PathBuf::from("a.rs")]
        }
    );

    match parse_toolchain_args(&args(&["-sv", "-r=/tmp/r", "-c", "rules"])).unwrap() {
        ToolchainCmd::Check(inner) => {
            assert!(inner.opts.strict && inner.opts.verbose);
            assert_eq!(inner.opts.rules_dir, Some(PathBuf::from("/tmp/r")));
            assert_eq!(inner.cmd, CheckCmd::Rules { dir: None });
        }
        other => panic!("unexpected chain cmd: {other:?}"),
    }

    match parse_toolchain_args(&args(&[
        "fmt",
        "--diff",
        "--tolerance=6",
        "--templates=/tmp/t",
        "chassis.rs",
    ]))
    .unwrap()
    {
        ToolchainCmd::Check(inner) => match inner.cmd {
            CheckCmd::Fmt(fcmd) => {
                assert_eq!(fcmd.mode, FmtMode::Diff);
                assert_eq!(fcmd.tolerance, 6);
                assert_eq!(fcmd.templates_dir, Some(PathBuf::from("/tmp/t")));
                assert_eq!(fcmd.paths, vec![PathBuf::from("chassis.rs")]);
            }
            other => panic!("unexpected inner cmd: {other:?}"),
        },
        other => panic!("unexpected fmt chain cmd: {other:?}"),
    }
}

#[test]
fn test_unit_cli_sec2_never_fail_rejects_missing_values_and_bad_clusters() {
    assert!(parse_check_args(&args(&["--rules"])).is_err());
    assert!(parse_check_args(&args(&["--rules="])).is_err());
    assert!(parse_check_args(&args(&["--format", "yaml", "status"])).is_err());
    assert!(parse_check_args(&args(&["-rs", "/tmp/r", "status"])).is_err());
    assert!(parse_check_args(&args(&["track"])).is_err());
    assert!(parse_check_args(&args(&["track", "a", "b"])).is_err());
    assert!(parse_check_args(&args(&["fmt", "--check", "--write", "a.rs"])).is_err());
    assert!(parse_check_args(&args(&["fmt", "--tolerance", "0", "a.rs"])).is_err());
    assert!(parse_check_args(&args(&["fmt", "--tolerance=25", "a.rs"])).is_err());
    assert!(parse_check_args(&args(&["fmt", "--templates=", "a.rs"])).is_err());
    assert!(parse_check_args(&args(&["fmt"])).is_err());
    assert!(parse_toolchain_args(&args(&["all", "unexpected"])).is_err());
}

#[test]
fn test_unit_cli_sec3_invariants_double_dash_literal_files() {
    let inv = parse_check_args(&args(&["toml", "--", "--not-a-flag.toml", "-x.toml"])).unwrap();
    assert_eq!(
        inv.cmd,
        CheckCmd::Toml {
            paths: vec![
                PathBuf::from("--not-a-flag.toml"),
                PathBuf::from("-x.toml")
            ]
        }
    );
}

#[test]
fn test_unit_cli_sec4_emergence_readiness() {
    assert!(unit_cli_self_audit().is_ok());
    assert!(is_cli_ready());
    assert_eq!(cli_status(), "READY");
    assert!(is_unit_cli_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_unit_cli_ready() -> bool {
    unit_cli_self_audit().is_ok()
}
