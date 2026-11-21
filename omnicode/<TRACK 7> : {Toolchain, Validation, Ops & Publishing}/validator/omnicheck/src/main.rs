// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Thin Operational CLI Entry Dispatching Modular `omnicheck` Library )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/main.rs
// @id            omnicode.track7.validator.omnicheck.cli
// @layer         Track 7: Automated Toolchain - CLI Dispatcher (`REEL`)
// @archetype     operational | thin_cli_binary
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-20
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Clean-Room Track 7 Validator CLI (`omnicheck`)
// @role          Route CLI Subcommands (status/doc/toml/tablet/rust/track)
// @maturity      Rev 5 5-Block Thin Binary Over Modular `omnicheck` Library
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(1) CLI dispatch overhead atop library O(N) format passes
// @seams         in: CLI argv | out: stdout + ExitCode | delegates: omnicheck lib
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Delegates all validation logic cleanly to library modules.
//                3. Deterministic T4 exit codes (0 Proceed, 1 Rollback, 2 Usage).
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Thin command-line frontend translating shell subcommands into calls on the
//   modular `omnicheck` library, printing machine-greppable `[ERR ]`/`[WARN]`
//   diagnostics, 60-col telemetry cards, and `VERDICT:` footers.
//
//   ### For Everyday Builders & Non-Programmers:
//   Lets anyone run `omnicheck status`, `omnicheck tablet <file>`, or
//   `omnicheck track <dir>` from a terminal or IDE extension and immediately
//   see plain pass/rollback results with exact line numbers.
//
//   ### For Systems Programmers & Engine Architects:
//   Follows clean thin-binary isolation matching `Tenebris-and-Lux`: contains
//   zero format-parsing business logic and exposes deterministic `ExitCode`
//   semantics suitable for Git hooks, CI scripts, and VS Code integration.
// =============================================================================

//! Thin CLI runner dispatching commands into the modular [`omnicheck`] crate.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Imports, Binary Identity Constants & Deterministic Exit Code Contract )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Standard Library & Modular Crate Imports
// -----------------------------------------------------------------------------

use std::env;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use omnicheck::auditors::adoc::audit_adoc_content;
use omnicheck::auditors::rust_src::audit_rust_content;
use omnicheck::auditors::tablet::audit_tablet_with_pair;
use omnicheck::auditors::toml::audit_toml_content;
use omnicheck::auditors::track::audit_track_dir;
use omnicheck::{CheckReport, Severity, T4Verdict, execute_omnicheck_dump_card, run_self_audit};

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: CLI Identity Constants & Deterministic Exit Codes
// -----------------------------------------------------------------------------

/// Canonical binary executable name verified during preflight audit.
const BINARY_NAME: &str = "omnicheck";

/// Binary package version matching workspace Cargo metadata.
const BINARY_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Deterministic exit code for clean `+1:PROCEED` verdict runs.
const EXIT_PROCEED: u8 = 0;

/// Deterministic exit code for `-1:ROLLBACK` / `0:AWAIT` / `NULL:HALT` outcomes.
const EXIT_ROLLBACK: u8 = 1;

/// Deterministic exit code for malformed invocations or unknown subcommands.
const EXIT_USAGE: u8 = 2;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( CLI Help, Deterministic Report Formatting & Subcommand Dispatch )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Usage Contract & Deterministic Report Formatting
// -----------------------------------------------------------------------------

/// Prints concise CLI subcommands and usage contracts for operators and scripts.
fn print_usage() {
    println!("{BINARY_NAME} v{BINARY_VERSION} (Track 7 Zero-Dep Rev 5 Validator)");
    println!("Usage:");
    println!("  omnicheck status                Run self-audit and render 60-col card");
    println!("  omnicheck self-audit            Run 4-section fixture & crate verification");
    println!("  omnicheck doc <file.adoc...>    Audit AsciiDoc 5-Block, ASCII, links & CLI");
    println!("  omnicheck toml <file.toml...>   Audit TOML 5-Block, Block 4/5 & zero-deps");
    println!("  omnicheck tablet <file.tablet.> Audit 100-col geometric vault & pillars");
    println!("  omnicheck rust <file.rs...>     Audit Rust 5-Block, [80, 100] & docstrings");
    println!("  omnicheck track <track_dir>     Audit Track, data/ pairing & C/C++ headers");
}

/// Formats the final verdict footer line for stdout logging and tests.
fn format_verdict_summary(label: &str, report: &CheckReport) -> String {
    format!(
        "OMNICHECK [{label}] checked={} errors={} VERDICT: {}",
        report.items_checked,
        report.error_count(),
        report.verdict().as_token()
    )
}

/// Maps any [`T4Verdict`] cleanly onto the process [`ExitCode`] contract.
fn verdict_to_exit_code(verdict: T4Verdict) -> ExitCode {
    match verdict {
        T4Verdict::Proceed => ExitCode::from(EXIT_PROCEED),
        T4Verdict::Await | T4Verdict::Rollback | T4Verdict::Halt => ExitCode::from(EXIT_ROLLBACK),
    }
}

/// Prints structured notes, errors/warnings, and maps [`T4Verdict`] to an exit code.
fn finish_report(label: &str, report: &CheckReport) -> ExitCode {
    for note in &report.notes {
        println!("[INFO] {note}");
    }
    for issue in &report.issues {
        let tag = match issue.severity {
            Severity::Warn => "WARN",
            Severity::Error => "ERR ",
        };
        let loc = match issue.line {
            Some(n) => format!("{}:{n}", issue.file.display()),
            None => issue.file.display().to_string(),
        };
        println!("[{tag}] {loc}: {}", issue.message);
    }
    println!("{}", format_verdict_summary(label, report));
    verdict_to_exit_code(report.verdict())
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Safe File Reader & Subcommand Dispatcher
// -----------------------------------------------------------------------------

/// Reads `path` bytes and invokes `audit_fn`, recording any I/O failure on `report`.
fn read_and_audit(
    path: &Path,
    report: &mut CheckReport,
    audit_fn: impl FnOnce(&Path, &[u8], &mut CheckReport),
) {
    match fs::read(path) {
        Ok(bytes) => audit_fn(path, &bytes, report),
        Err(e) => report.push_error(path, None, format!("Failed to read file: {e}")),
    }
}

/// Routes CLI arguments (excluding argv[0]) into library auditors and returns exit status.
fn dispatch_cli_args(args: &[String]) -> ExitCode {
    let Some(cmd) = args.first().map(String::as_str) else {
        print_usage();
        return ExitCode::from(EXIT_USAGE);
    };

    let mut report = CheckReport::default();
    match cmd {
        "status" => {
            report = run_self_audit();
            println!("{}", execute_omnicheck_dump_card(&report));
            finish_report("status", &report)
        }
        "self-audit" => {
            report = run_self_audit();
            finish_report("self-audit", &report)
        }
        "doc" if args.len() > 1 => {
            for p in &args[1..] {
                read_and_audit(Path::new(p), &mut report, |path, raw, r| {
                    audit_adoc_content(path, raw, true, r);
                });
            }
            finish_report("doc", &report)
        }
        "toml" if args.len() > 1 => {
            for p in &args[1..] {
                read_and_audit(Path::new(p), &mut report, audit_toml_content);
            }
            finish_report("toml", &report)
        }
        "tablet" if args.len() > 1 => {
            for p in &args[1..] {
                read_and_audit(Path::new(p), &mut report, audit_tablet_with_pair);
            }
            finish_report("tablet", &report)
        }
        "rust" if args.len() > 1 => {
            for p in &args[1..] {
                read_and_audit(Path::new(p), &mut report, audit_rust_content);
            }
            finish_report("rust", &report)
        }
        "track" if args.len() == 2 => {
            audit_track_dir(Path::new(&args[1]), &mut report);
            finish_report("track", &report)
        }
        "--help" | "-h" | "help" => {
            print_usage();
            ExitCode::from(EXIT_PROCEED)
        }
        _ => {
            print_usage();
            ExitCode::from(EXIT_USAGE)
        }
    }
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Internal CLI Self-Audit Probe & Four-Section Ontological Unit Tests )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Internal CLI Self-Audit Probe
// -----------------------------------------------------------------------------

/// Verifies CLI identity constants, verdict formatting, and exit code mapping in memory.
fn cli_self_audit() -> Result<(), &'static str> {
    if BINARY_NAME != "omnicheck" || BINARY_VERSION.is_empty() {
        return Err("CLI self-audit failed: binary identity drift");
    }

    let mut report = CheckReport {
        items_checked: 2,
        ..Default::default()
    };
    if format_verdict_summary("tablet", &report)
        != "OMNICHECK [tablet] checked=2 errors=0 VERDICT: +1:PROCEED"
    {
        return Err("CLI self-audit failed: nominal verdict formatting drift");
    }

    report.push_error(Path::new("probe.tablet"), Some(7), "synthetic fracture");
    if format_verdict_summary("tablet", &report)
        != "OMNICHECK [tablet] checked=2 errors=1 VERDICT: -1:ROLLBACK"
    {
        return Err("CLI self-audit failed: rollback verdict formatting drift");
    }

    if verdict_to_exit_code(T4Verdict::Proceed) != ExitCode::from(EXIT_PROCEED)
        || verdict_to_exit_code(T4Verdict::Rollback) != ExitCode::from(EXIT_ROLLBACK)
        || verdict_to_exit_code(T4Verdict::Await) != ExitCode::from(EXIT_ROLLBACK)
        || verdict_to_exit_code(T4Verdict::Halt) != ExitCode::from(EXIT_ROLLBACK)
    {
        return Err("CLI self-audit failed: T4Verdict exit code mapping drift");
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

    // -------------------------------------------------------------------------
    // Section 1: Always Pass (Nominal Golden Surface Path)
    // -------------------------------------------------------------------------

    #[test]
    fn test_cli_sec1_always_pass_verdict_summary_and_help() {
        let mut r = CheckReport {
            items_checked: 4,
            ..Default::default()
        };
        assert_eq!(
            format_verdict_summary("tablet", &r),
            "OMNICHECK [tablet] checked=4 errors=0 VERDICT: +1:PROCEED"
        );
        r.push_error(Path::new("bad.tablet"), Some(12), "collider fracture");
        assert_eq!(
            format_verdict_summary("tablet", &r),
            "OMNICHECK [tablet] checked=4 errors=1 VERDICT: -1:ROLLBACK"
        );

        let help_args = vec!["--help".to_string()];
        assert_eq!(dispatch_cli_args(&help_args), ExitCode::from(EXIT_PROCEED));
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fault Inversion & Graceful Degradation)
    // -------------------------------------------------------------------------

    #[test]
    fn test_cli_sec2_never_fail_missing_args_and_unreadable_file() {
        assert_eq!(dispatch_cli_args(&[]), ExitCode::from(EXIT_USAGE));
        let unknown = vec!["unknown-subcmd".to_string()];
        assert_eq!(dispatch_cli_args(&unknown), ExitCode::from(EXIT_USAGE));

        let mut report = CheckReport::default();
        read_and_audit(
            Path::new("/nonexistent/omnicheck/missing.tablet"),
            &mut report,
            audit_tablet_with_pair,
        );
        assert_eq!(report.error_count(), 1);
        assert_eq!(finish_report("tablet", &report), ExitCode::from(EXIT_ROLLBACK));
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Exit Code Mapping & T4 Bounds)
    // -------------------------------------------------------------------------

    #[test]
    fn test_cli_sec3_invariants_t4_verdict_exit_codes_and_identity() {
        assert_eq!(BINARY_NAME, "omnicheck");
        assert_eq!(BINARY_VERSION, "0.1.3");
        assert_eq!(EXIT_PROCEED, 0);
        assert_eq!(EXIT_ROLLBACK, 1);
        assert_eq!(EXIT_USAGE, 2);

        assert_eq!(verdict_to_exit_code(T4Verdict::Proceed), ExitCode::from(0));
        assert_eq!(verdict_to_exit_code(T4Verdict::Await), ExitCode::from(1));
        assert_eq!(verdict_to_exit_code(T4Verdict::Rollback), ExitCode::from(1));
        assert_eq!(verdict_to_exit_code(T4Verdict::Halt), ExitCode::from(1));
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (Preflight Self-Audit & Epilogue Readiness)
    // -------------------------------------------------------------------------

    #[test]
    fn test_cli_sec4_emergence_self_audit_and_epilogue_readiness() {
        assert!(cli_self_audit().is_ok());
        assert!(is_cli_ready());
        assert_eq!(cli_status(), "READY");
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe, Operational Dispatch & Process Termination )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe & Status Handshake
// -----------------------------------------------------------------------------

/// Returns `true` when internal CLI formatting and exit mappings pass preflight.
fn is_cli_ready() -> bool {
    cli_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for lightweight CLI readiness diagnostics.
fn cli_status() -> &'static str {
    if is_cli_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 5.2: Process Termination Entrypoint
// -----------------------------------------------------------------------------

/// Operational CLI entry point routing subcommands through the modular crate.
fn main() -> ExitCode {
    if !is_cli_ready() {
        eprintln!("[ERR ] {BINARY_NAME} preflight failed (status={})", cli_status());
        return ExitCode::from(EXIT_ROLLBACK);
    }

    let args: Vec<String> = env::args().skip(1).collect();
    dispatch_cli_args(&args)
}
