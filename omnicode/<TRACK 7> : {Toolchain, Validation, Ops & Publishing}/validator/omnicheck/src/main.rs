// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Thin Operational Standalone Validator Binary Dispatching `omnicheck::cli` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/main.rs
// @id            omnicode.track7.validator.omnicheck.bin
// @layer         Track 7: Automated Toolchain - Standalone CLI Binary (`REEL`)
// @archetype     operational | thin_cli_binary
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-20
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Clean-Room Track 7 Validator CLI (`omnicheck`)
// @role          Thin Process Entry Delegating Straight Into `omnicheck::cli`
// @maturity      Rev 5 5-Block Thin Binary Over Shared POSIX CLI Library
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(1) binary shim overhead atop library O(A + N) dispatch
// @seams         in: CLI argv | out: stdout/stderr + ExitCode | delegates: cli
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Contains zero validation or flag-parsing logic directly.
//                3. Shares identical parser and exit semantics with `omnitool`.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Minimal standalone process frontend for `omnicheck`, routing arguments
//   straight into `omnicheck::cli::run_standalone_cli` with locked buffered I/O
//   and deterministic T4 exit codes (`0` Proceed, `1` Rollback, `2` Usage).
//
//   ### For Everyday Builders & Non-Programmers:
//   Lets you run `omnicheck` directly by itself whenever you want structural,
//   manifest, `.tablet`, C/C++, or whole-Track checks in one command.
//
//   ### For Systems Programmers & Engine Architects:
//   Mirrors thin-binary isolation cleanly: all POSIX option scanning and report
//   rendering reside inside the library (`src/cli.rs`), keeping `src/main.rs`
//   trivial and hermetic under unit and subprocess tests.
// =============================================================================

//! Thin CLI runner dispatching commands straight into [`omnicheck::cli`].

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Standard Library Process Imports & Binary Identity Constants )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Standard Library & Shared CLI Core Imports
// -----------------------------------------------------------------------------

use std::env;
use std::io;
use std::process::ExitCode;

use omnicheck::cli::{
    BINARY_NAME, BINARY_VERSION, EXIT_ROLLBACK, cli_status, is_cli_ready, run_standalone_cli,
};

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Standalone Binary Module Identifier
// -----------------------------------------------------------------------------

/// Canonical identifier for the thin standalone `omnicheck` executable shim.
const OMNICHECK_BIN_ID: &str = "omnicode.track7.validator.omnicheck.bin";

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Thin Argument Vector Bridge Into Shared `omnicheck::cli` )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Process I/O & Exit Code Delegation Bridge
// -----------------------------------------------------------------------------

/// Dispatches CLI arguments (excluding `argv[0]`) through [`run_standalone_cli`].
fn dispatch_cli_to_streams(
    args: &[String],
    out: &mut impl io::Write,
    err: &mut impl io::Write,
) -> ExitCode {
    run_standalone_cli(args, out, err)
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Internal Binary Shim Preflight Probe & Four-Section Unit Tests )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Internal Binary Shim Self-Audit Probe
// -----------------------------------------------------------------------------

/// Verifies standalone binary identity constants and library CLI readiness.
fn cli_bin_self_audit() -> Result<(), &'static str> {
    if BINARY_NAME != "omnicheck"
        || BINARY_VERSION.is_empty()
        || OMNICHECK_BIN_ID != "omnicode.track7.validator.omnicheck.bin"
        || !is_cli_ready()
    {
        return Err("CLI binary shim preflight failed");
    }
    Ok(())
}

// -----------------------------------------------------------------------------
// Sub-Assembly 4.2: Four-Section Ontological Unit Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[allow(clippy::items_after_test_module)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_sec1_always_pass_help_and_rules_dispatch() {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let help_args = vec!["--help".to_string()];
        assert_eq!(
            dispatch_cli_to_streams(&help_args, &mut out, &mut err),
            ExitCode::from(0)
        );
        assert!(String::from_utf8_lossy(&out).contains("Usage: omnicheck"));

        out.clear();
        let rules_args = vec!["rules".to_string()];
        assert_eq!(
            dispatch_cli_to_streams(&rules_args, &mut out, &mut err),
            ExitCode::from(0)
        );
        assert!(String::from_utf8_lossy(&out).contains("VERDICT: +1:PROCEED"));
    }

    #[test]
    fn test_cli_sec2_never_fail_missing_args_and_unknown_flags() {
        let mut out = Vec::new();
        let mut err = Vec::new();
        assert_eq!(
            dispatch_cli_to_streams(&[], &mut out, &mut err),
            ExitCode::from(2)
        );
        assert!(!err.is_empty());

        err.clear();
        let unknown = vec!["doc".to_string(), "--strict-bogus".to_string()];
        assert_eq!(
            dispatch_cli_to_streams(&unknown, &mut out, &mut err),
            ExitCode::from(2)
        );
    }

    #[test]
    fn test_cli_sec3_invariants_identity_and_version() {
        assert_eq!(BINARY_NAME, "omnicheck");
        assert_eq!(BINARY_VERSION, "0.1.3");
        assert_eq!(OMNICHECK_BIN_ID, "omnicode.track7.validator.omnicheck.bin");
    }

    #[test]
    fn test_cli_sec4_emergence_self_audit_and_epilogue_readiness() {
        assert!(cli_bin_self_audit().is_ok());
        assert!(is_cli_bin_ready());
        assert_eq!(cli_bin_status(), "READY");
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe & OS Process Entrypoint )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe
// -----------------------------------------------------------------------------

/// Returns `true` when the standalone binary shim and `omnicheck::cli` are ready.
fn is_cli_bin_ready() -> bool {
    cli_bin_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for lightweight shim diagnostics.
fn cli_bin_status() -> &'static str {
    if is_cli_bin_ready() {
        cli_status()
    } else {
        "UNAVAILABLE"
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 5.2: Process Termination Entrypoint
// -----------------------------------------------------------------------------

/// Operational CLI entry point routing subcommands through [`omnicheck::cli`].
fn main() -> ExitCode {
    if !is_cli_bin_ready() {
        eprintln!(
            "[ERR ] {BINARY_NAME} preflight failed (status={})",
            cli_bin_status()
        );
        return ExitCode::from(EXIT_ROLLBACK);
    }

    let args: Vec<String> = env::args().skip(1).collect();
    let stdout = io::stdout();
    let stderr = io::stderr();
    let mut out_lock = stdout.lock();
    let mut err_lock = stderr.lock();
    dispatch_cli_to_streams(&args, &mut out_lock, &mut err_lock)
}
