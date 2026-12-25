// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Thin Operational Unified Chain Entrypoint Dispatching `omnicheck::cli` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/bin/omnitool.rs
// @id            omnicode.track7.validator.omnitool.bin
// @layer         Track 7: Automated Toolchain - Unified Chain Binary (`omnitool`)
// @archetype     operational | thin_cli_binary
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Automated Toolchain (`omnitool`)
// @role          Route Unified Chain Verbs (`--omnicheck`/`all`/`status`)
// @maturity      Rev 5 5-Block Thin Chain Binary Over `omnicheck::cli`
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(1) CLI entrypoint overhead atop `omnicheck::cli`
// @seams         in: CLI argv | out: stdout/stderr + ExitCode | delegates: cli
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Zero validation business logic inside binary shim.
//                3. Shares 100% identical logic with standalone `omnicheck`.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Unified Track 7 chain executable supporting `omnitool omnicheck ...`,
//   `omnitool --omnicheck ...`, `omnitool -c ...`, `omnitool all`, and
//   `omnitool status` over the exact shared library used by `omnicheck`.
//
//   ### For Everyday Builders & Non-Programmers:
//   Gives you one unified Track 7 command (`omnitool`) that chains validator
//   checks together now and grows smoothly as guide and hook steps join.
//
//   ### For Systems Programmers & Engine Architects:
//   Thin OS wrapper binding `std::env::args`, locked `stdout`/`stderr`, and
//   `ExitCode` straight into [`omnicheck::cli::run_toolchain_cli`].
// =============================================================================

//! Thin Track 7 unified toolchain CLI entrypoint dispatching [`omnicheck::cli`].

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
    BINARY_VERSION, EXIT_ROLLBACK, TOOLCHAIN_BINARY_NAME, cli_status, is_cli_ready,
    run_toolchain_cli,
};

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Binary Module Identity Constant
// -----------------------------------------------------------------------------

/// Canonical module identifier for the thin `omnitool` chain executable.
const OMNITOOL_BIN_ID: &str = "omnicode.track7.validator.omnitool.bin";

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Zero-Logic Process I/O & Exit Bridge )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Argument Vector Bridge Into Shared `omnicheck::cli`
// -----------------------------------------------------------------------------

/// Executes the unified Track 7 binary with caller-supplied arguments and streams.
fn execute_process_args(
    args: &[String],
    out: &mut impl io::Write,
    err: &mut impl io::Write,
) -> ExitCode {
    run_toolchain_cli(args, out, err)
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Thin Shim Preflight Audit & Four-Section Ontological Unit Tests )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Internal Binary Shim Preflight Audit
// -----------------------------------------------------------------------------

/// Verifies thin chain binary identity constants and library CLI readiness.
fn bin_self_audit() -> Result<(), &'static str> {
    if OMNITOOL_BIN_ID != "omnicode.track7.validator.omnitool.bin"
        || TOOLCHAIN_BINARY_NAME != "omnitool"
        || BINARY_VERSION.is_empty()
        || !is_cli_ready()
    {
        return Err("omnitool binary preflight failed");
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
    fn test_omnitool_bin_sec1_always_pass_version_and_check_flag() {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let args = vec!["--version".to_string()];
        assert_eq!(execute_process_args(&args, &mut out, &mut err), ExitCode::from(0));
        assert!(String::from_utf8_lossy(&out).contains("omnitool"));
    }

    #[test]
    fn test_omnitool_bin_sec2_never_fail_rejects_bad_flag() {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let args = vec!["--unknown-chain-flag".to_string()];
        assert_eq!(execute_process_args(&args, &mut out, &mut err), ExitCode::from(2));
        assert!(!err.is_empty());
    }

    #[test]
    fn test_omnitool_bin_sec3_invariants_identity() {
        assert_eq!(TOOLCHAIN_BINARY_NAME, "omnitool");
        assert_eq!(BINARY_VERSION, "0.2.0");
        assert_eq!(OMNITOOL_BIN_ID, "omnicode.track7.validator.omnitool.bin");
    }

    #[test]
    fn test_omnitool_bin_sec4_emergence_readiness() {
        assert!(bin_self_audit().is_ok());
        assert!(is_omnitool_bin_ready());
        assert_eq!(omnitool_bin_status(), "READY");
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe & OS Process Entrypoint )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe
// -----------------------------------------------------------------------------

/// Returns `true` when the `omnitool` binary shim and `omnicheck::cli` are ready.
fn is_omnitool_bin_ready() -> bool {
    bin_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for binary shim status probes.
fn omnitool_bin_status() -> &'static str {
    if is_omnitool_bin_ready() {
        cli_status()
    } else {
        "UNAVAILABLE"
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 5.2: Process Termination Entrypoint
// -----------------------------------------------------------------------------

/// Process entry point forwarding CLI arguments to [`omnicheck::cli`].
fn main() -> ExitCode {
    if !is_omnitool_bin_ready() {
        eprintln!(
            "[ERR ] {TOOLCHAIN_BINARY_NAME} preflight failed (status={})",
            omnitool_bin_status()
        );
        return ExitCode::from(EXIT_ROLLBACK);
    }
    let args: Vec<String> = env::args().skip(1).collect();
    let stdout = io::stdout();
    let stderr = io::stderr();
    let mut out_lock = stdout.lock();
    let mut err_lock = stderr.lock();
    execute_process_args(&args, &mut out_lock, &mut err_lock)
}
