// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Rung 7 CLI Report Rendering Leaf: Human Text, Structured Logs & JSON )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/cli/render.rs
// @id            omnicode.track7.validator.omnicheck.cli.render
// @layer         Track 7: Automated Toolchain - Rung 7 CLI Output Renderer
// @archetype     operational | zero_dep_cli_renderer
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-12-24
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Clean-Room Track 7 Validator (`omnicheck`)
// @role          Render CheckReports Into Human Text, Structured DAR Logs & JSON
// @maturity      Rev 5 5-Block Hardened CLI Renderer Leaf
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(I) over report issues I
// @seams         parent: cli/mod.rs | below: crate::error, crate::core
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Pure 7-bit ASCII JSON escaping and deterministic exit maps.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Centralizes CLI help writers, verdict algebra (`effective_verdict`,
//   `verdict_to_exit_code`), `CheckIssue` -> `StructuredLogRecord` conversion,
//   and text/compact/JSON `CheckReport` rendering cleanly.
//
//   ### For Everyday Builders & Non-Programmers:
//   Formats clean terminal summaries, usage guides, and JSON reports.
//
//   ### For Systems Programmers & Crate Architects:
//   Wires Rung 0A `error::log_msg` emitters directly into CLI output streams.
// =============================================================================

//! Rung 7 CLI human-text and JSON report rendering leaf for `omnicheck::cli`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Standard Library, Error & Core Imports )
// =============================================================================

use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

use super::args::{
    BINARY_NAME, BINARY_VERSION, EXIT_PROCEED, EXIT_ROLLBACK, GlobalOpts, OutputFormat,
    TOOLCHAIN_BINARY_NAME,
};
use crate::core::{CheckIssue, CheckReport, Severity, T4Verdict};
use crate::error::{DiagLevel, StructuredLogRecord};

/// CLI renderer revision pin (`Rev 5`).
pub const CLI_RENDER_REV: u32 = 5;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Verdict Algebra, Structured Log Adapter, Help Writers & Report Renderer )
// =============================================================================

/// Converts a [`CheckIssue`] into a Rung 0A [`StructuredLogRecord`] cleanly.
#[must_use]
pub fn issue_to_log_record(issue: &CheckIssue) -> StructuredLogRecord {
    let level = match issue.severity {
        Severity::Error => DiagLevel::Error,
        Severity::Warn => DiagLevel::Warn,
    };
    StructuredLogRecord {
        level,
        target: issue.file.display().to_string(),
        line: issue.line,
        message: issue.message.clone(),
        code: issue.diag_code,
        dar_ticket: issue.dar_ticket.clone(),
    }
}

/// Computes effective verdict promoting warnings to `-1:ROLLBACK` under `--strict`.
pub fn effective_verdict(report: &CheckReport, strict: bool) -> T4Verdict {
    let v = report.verdict();
    if v == T4Verdict::Proceed && strict && report.warning_count() > 0 {
        T4Verdict::Rollback
    } else {
        v
    }
}

/// Formats the canonical summary footer line for text diagnostics.
pub fn format_verdict_summary(label: &str, report: &CheckReport) -> String {
    format_verdict_summary_with_strict(label, report, false)
}

/// Formats the summary footer accounting for optional `--strict` warning promotion.
pub fn format_verdict_summary_with_strict(
    label: &str,
    report: &CheckReport,
    strict: bool,
) -> String {
    format!(
        "OMNICHECK [{label}] checked={} errors={} VERDICT: {}",
        report.items_checked,
        report.error_count(),
        effective_verdict(report, strict).as_token()
    )
}

/// Maps any [`T4Verdict`] and strict warning state cleanly onto [`ExitCode`].
pub fn verdict_to_exit_code(verdict: T4Verdict, strict: bool, warn_count: usize) -> ExitCode {
    if verdict != T4Verdict::Proceed || (strict && warn_count > 0) {
        ExitCode::from(EXIT_ROLLBACK)
    } else {
        ExitCode::from(EXIT_PROCEED)
    }
}

/// Escapes printable and control characters for valid 7-bit JSON strings.
pub(crate) fn escape_json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_ascii_control() => {
                let code = c as u32;
                out.push_str(&format!("\\u{code:04x}"));
            }
            c => out.push(c),
        }
    }
    out
}

/// Writes general or topic-scoped `omnicheck` help cleanly to `out`.
pub fn write_check_help(topic: Option<&str>, out: &mut impl Write) {
    if let Some(sub) = topic {
        let desc = match sub {
            "status" => concat!(
                "omnicheck status: Run self-audit, rule parity check, ",
                "and print 60-col card",
            ),
            "self-audit" => "omnicheck self-audit: Run 4-section fixture, rule, and crate checks",
            "rules" => "omnicheck rules [dir]: Verify .toml == .tablet == builtin rule parity",
            "doc" => "omnicheck doc <file|dir...>: Audit AsciiDoc 5-Block, ASCII, links & CLI",
            "md" => "omnicheck md <file|dir...>: Audit Markdown 5-Block, fences & links",
            "toml" => "omnicheck toml <file|dir...>: Audit TOML 5-Block, Block 4/5 & zero-deps",
            "cmake" => "omnicheck cmake <file|dir...>: Audit CMake 5-Block, parens & live T4",
            "make" | "makefile" => concat!(
                "omnicheck make <file|dir...>: Audit GNU Makefiles (zero-tab, zero-Python, ",
                "Hub/Forwarder & block-unit prefabs)",
            ),
            "tablet" => "omnicheck tablet <file|dir...>: Audit 100-col vault & pillars",
            "frame" => "omnicheck frame <file|dir...>: Audit 80-col beam frame & W^X",
            "slate" => "omnicheck slate <file|dir...>: Audit .slate roster & zero-deps",
            "rust" => "omnicheck rust <file|dir...>: Audit Rust 5-Block, [80, 100] & docstrings",
            "c" => "omnicheck c <file|dir...>: Audit C/C++ 5-Block, guards & bedrock rules",
            "go" => "omnicheck go <file|dir...>: Audit Go 5-Block, 0-dep & pure-Go",
            "omni" => "omnicheck omni <file|dir...>: Audit .omni/.tape W^X & 5-Block spine",
            "fmt" => concat!(
                "omnicheck fmt [--check|--diff|--write] [--tolerance N] ",
                "[--templates DIR] <file|dir...>: Template-driven 143-col Option A fmt",
            ),
            "track" => "omnicheck track <track_dir>: Audit whole Track via track.toml policy",
            "seal" => concat!(
                "omnicheck seal (--study <q> [--ground] [--unclaimed|--for-kjv|--for-web] ",
                "[--with-kjv R] [--book B] [--testament OT|NT] [--cube A.P] ",
                "[--for-content S] [--group G] | --mint [--open|--close|--cross-lock [S]] ",
                "[--third R] [--bootstrap] ... | --remint <file|dir...> | ",
                "--verify <file|dir...>)",
            ),
            "version" => "omnicheck version: Print version and Rev 5 platform identity",
            "help" => "omnicheck help [subcommand]: Display CLI usage help",
            other => {
                let _ = writeln!(
                    out,
                    "No detailed help topic for '{other}'; showing full usage:\n"
                );
                ""
            }
        };
        if !desc.is_empty() {
            let _ = writeln!(out, "{desc}");
            let _ = writeln!(
                out,
                "Flags: [-v|--verbose] [-q|--quiet] [-s|--strict] [--no-tools] \
                 [-r|--rules <dir>] [-f|--format text|compact|json]"
            );
            return;
        }
    }

    let _ = writeln!(
        out,
        "{BINARY_NAME} v{BINARY_VERSION} (Track 7 Zero-Dep Rev 5 Validator)"
    );
    let _ = writeln!(
        out,
        "Usage: omnicheck [flags] <command> [paths...] [-- [literal_paths...]]"
    );
    let _ = writeln!(out, "Flags:");
    let _ = writeln!(out, "  -v, --verbose         Emit per-file [TRACE] provenance");
    let _ = writeln!(out, "  -q, --quiet           Suppress cards, [INFO], and [WARN]");
    let _ = writeln!(out, "  -s, --strict          Promote warnings to -1:ROLLBACK");
    let _ = writeln!(out, "      --no-tools        Skip asciidoctor and gcc/g++ subprocesses");
    let _ = writeln!(out, "      --block           Grade individual 1-block prefabs or WIP slices");
    let _ = writeln!(out, "      --scope <mode>    Audit scope: auto (default), whole, or block");
    let _ = writeln!(out, "  -r, --rules <dir>     Load rule pair from explicit directory");
    let _ = writeln!(out, "  -f, --format <fmt>    Render output as text, compact, or json");
    let _ = writeln!(out, "  -V, --version         Print validator version and exit");
    let _ = writeln!(out, "  -h, --help            Print usage (or subcommand help)");
    let _ = writeln!(out, "Commands:");
    let _ = writeln!(out, "  status                Self-audit, rule parity, and 60-col card");
    let _ = writeln!(out, "  self-audit            Self-audit without telemetry card");
    let _ = writeln!(out, "  rules [dir]           Verify .toml == .tablet == builtin rules");
    let _ = writeln!(out, "  doc <file|dir...>     Audit AsciiDoc docs & local links");
    let _ = writeln!(out, "  md <file|dir...>      Audit Markdown 5-Block, fences & links");
    let _ = writeln!(out, "  toml <file|dir...>    Audit TOML 5-Block & zero-deps");
    let _ = writeln!(out, "  cmake <file|dir...>   Audit CMake orchestrators & modules");
    let _ = writeln!(out, "  make <file|dir...>    Audit GNU Makefiles (Hub/Forwarder & *.mk)");
    let _ = writeln!(out, "  tablet <file|dir...>  Audit 100-col vault & pillars");
    let _ = writeln!(out, "  frame <file|dir...>   Audit 80-col beam frames & Track parity");
    let _ = writeln!(out, "  slate <file|dir...>   Audit .slate rosters & zero-deps");
    let _ = writeln!(out, "  rust <file|dir...>    Audit Rust 5-Block & docstrings");
    let _ = writeln!(out, "  c <file|dir...>       Audit C/C++ headers, sources & bedrock");
    let _ = writeln!(out, "  go <file|dir...>      Audit Go 5-Block, zero-deps & pure Go");
    let _ = writeln!(out, "  omni <file|dir...>    Audit .omni/.tape W^X & 5-Block spine");
    let _ = writeln!(out, "  fmt [mode] <file|dir> Safely format/check 143-col Option A");
    let _ = writeln!(out, "  track <track_dir>     Audit Track via track.toml policy");
    let _ = writeln!(out, "  seal <mode> [opts]    Study Scripture, mint or verify ALGO-02 seals");
}

/// Writes unified `omnitool` Track 7 toolchain usage guide to `out`.
pub fn write_toolchain_help(out: &mut impl Write) {
    let _ = writeln!(
        out,
        "{TOOLCHAIN_BINARY_NAME} v{BINARY_VERSION} (Track 7 Unified Toolchain Dispatcher)"
    );
    let _ = writeln!(out, "Usage: omnitool [flags] <command> [args...]");
    let _ = writeln!(out, "Chain Commands:");
    let _ = writeln!(
        out,
        "  omnicheck | check | --omnicheck | -c [args...]  Delegate to validator suite"
    );
    let _ = writeln!(
        out,
        "  fmt [--check|--diff|--write] <paths...>         Format/check 143-col Option A"
    );
    let _ = writeln!(
        out,
        "  status                                          Print Track 7 readiness card"
    );
    let _ = writeln!(
        out,
        "  all | --all                                     Run status + rule-parity chain"
    );
    let _ = writeln!(
        out,
        "  version | -V | --version                        Print Track 7 version info"
    );
    let _ = writeln!(
        out,
        "  help | -h | --help                              Print this usage manual"
    );
}

/// Renders `report` into `out` according to `opts.format`, `opts.verbose`, and `opts.quiet`.
pub(crate) fn render_report(
    label: &str,
    report: &CheckReport,
    opts: &GlobalOpts,
    out: &mut impl Write,
) {
    let verdict = effective_verdict(report, opts.strict);
    match opts.format {
        OutputFormat::Json => {
            let mut s = format!(
                "{{\"tool\":\"{BINARY_NAME}\",\"label\":\"{}\",\
                 \"checked\":{},\"warnings\":{},\"errors\":{},\
                 \"meta_standard\":{},\"meta_minimal\":{},\"meta_outdated\":{},\
                 \"meta_misaligned\":{},\"open_standard\":{},\"open_minimal\":{},\
                 \"open_outdated\":{},\"open_misaligned\":{},\
                 \"body_standard\":{},\"body_minimal\":{},\"body_outdated\":{},\
                 \"body_misaligned\":{},\"audit_standard\":{},\"audit_minimal\":{},\
                 \"audit_outdated\":{},\"audit_misaligned\":{},\
                 \"closing_standard\":{},\"closing_minimal\":{},\"closing_outdated\":{},\
                 \"closing_misaligned\":{},\"verdict\":\"{}\",\"issues\":[",
                escape_json_str(label),
                report.items_checked,
                report.warning_count(),
                report.error_count(),
                report.metadata_standard,
                report.metadata_minimal,
                report.metadata_outdated,
                report.metadata_misaligned,
                report.opening_standard,
                report.opening_minimal,
                report.opening_outdated,
                report.opening_misaligned,
                report.body_standard,
                report.body_minimal,
                report.body_outdated,
                report.body_misaligned,
                report.audit_standard,
                report.audit_minimal,
                report.audit_outdated,
                report.audit_misaligned,
                report.closing_standard,
                report.closing_minimal,
                report.closing_outdated,
                report.closing_misaligned,
                escape_json_str(verdict.as_token())
            );
            for (idx, issue) in report.issues.iter().enumerate() {
                if idx > 0 {
                    s.push(',');
                }
                let sev = match issue.severity {
                    Severity::Warn => "WARN",
                    Severity::Error => "ERR",
                };
                let line_str = issue
                    .line
                    .map_or_else(|| "null".to_string(), |n| n.to_string());
                s.push_str(&format!(
                    "{{\"severity\":\"{sev}\",\"file\":\"{}\",\
                     \"line\":{line_str},\"message\":\"{}\"}}",
                    escape_json_str(&issue.file.display().to_string()),
                    escape_json_str(&issue.message),
                ));
            }
            s.push(']');
            if opts.verbose {
                s.push_str(",\"traces\":[");
                for (idx, tr) in report.traces.iter().enumerate() {
                    if idx > 0 {
                        s.push(',');
                    }
                    s.push_str(&format!("\"{}\"", escape_json_str(tr)));
                }
                s.push(']');
            }
            s.push('}');
            let _ = writeln!(out, "{s}");
        }
        OutputFormat::Compact => {
            for issue in &report.issues {
                if opts.quiet && issue.severity == Severity::Warn && !opts.strict {
                    continue;
                }
                let tag = match issue.severity {
                    Severity::Warn => "WARN",
                    Severity::Error => "ERR ",
                };
                let loc = match issue.line {
                    Some(n) => format!("{}:{n}", issue.file.display()),
                    None => issue.file.display().to_string(),
                };
                let _ = writeln!(out, "[{tag}] {loc}: {}", issue.message);
            }
            let _ = writeln!(
                out,
                "[{label}] checked={} warn={} err={} verdict={}",
                report.items_checked,
                report.warning_count(),
                report.error_count(),
                verdict.as_token()
            );
        }
        OutputFormat::Text => {
            if !opts.quiet {
                for note in &report.notes {
                    let _ = writeln!(out, "[INFO] {note}");
                }
                if opts.verbose {
                    for trace in &report.traces {
                        let _ = writeln!(out, "{trace}");
                    }
                }
            }
            for issue in &report.issues {
                if opts.quiet && issue.severity == Severity::Warn && !opts.strict {
                    continue;
                }
                let tag = match issue.severity {
                    Severity::Warn => "WARN",
                    Severity::Error => "ERR ",
                };
                let loc = match issue.line {
                    Some(n) => format!("{}:{n}", issue.file.display()),
                    None => issue.file.display().to_string(),
                };
                let _ = writeln!(out, "[{tag}] {loc}: {}", issue.message);
            }
            if opts.strict && report.warning_count() > 0 && !opts.quiet {
                let _ = writeln!(
                    out,
                    "[INFO] strict mode promoted {} warning(s) to -1:ROLLBACK",
                    report.warning_count()
                );
            }
            if !opts.quiet
                && (report.metadata_standard
                    + report.metadata_minimal
                    + report.metadata_outdated
                    + report.metadata_misaligned)
                    > 0
            {
                let _ = writeln!(
                    out,
                    "[META] standard={} minimal={} outdated={} misaligned={}",
                    report.metadata_standard,
                    report.metadata_minimal,
                    report.metadata_outdated,
                    report.metadata_misaligned
                );
            }
            if !opts.quiet
                && (report.opening_standard
                    + report.opening_minimal
                    + report.opening_outdated
                    + report.opening_misaligned)
                    > 0
            {
                let _ = writeln!(
                    out,
                    "[OPEN] standard={} minimal={} outdated={} misaligned={}",
                    report.opening_standard,
                    report.opening_minimal,
                    report.opening_outdated,
                    report.opening_misaligned
                );
            }
            if !opts.quiet
                && (report.body_standard
                    + report.body_minimal
                    + report.body_outdated
                    + report.body_misaligned)
                    > 0
            {
                let _ = writeln!(
                    out,
                    "[BODY] standard={} minimal={} outdated={} misaligned={}",
                    report.body_standard,
                    report.body_minimal,
                    report.body_outdated,
                    report.body_misaligned
                );
            }
            if !opts.quiet
                && (report.audit_standard
                    + report.audit_minimal
                    + report.audit_outdated
                    + report.audit_misaligned)
                    > 0
            {
                let _ = writeln!(
                    out,
                    "[AUDIT] standard={} minimal={} outdated={} misaligned={}",
                    report.audit_standard,
                    report.audit_minimal,
                    report.audit_outdated,
                    report.audit_misaligned
                );
            }
            if !opts.quiet
                && (report.closing_standard
                    + report.closing_minimal
                    + report.closing_outdated
                    + report.closing_misaligned)
                    > 0
            {
                let _ = writeln!(
                    out,
                    "[CLOSING] standard={} minimal={} outdated={} misaligned={}",
                    report.closing_standard,
                    report.closing_minimal,
                    report.closing_outdated,
                    report.closing_misaligned
                );
            }
            let _ = writeln!(
                out,
                "{}",
                format_verdict_summary_with_strict(label, report, opts.strict)
            );
        }
    }
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Static Calipers & Non-Destructive Self-Audit )
// =============================================================================

const _: () = assert!(CLI_RENDER_REV == 5);

/// Verifies structured log conversion and verdict formatting for `cli::render`.
///
/// # Errors
/// Returns a static diagnostic string if log conversion or verdict summary drifts.
pub fn render_self_audit() -> Result<(), &'static str> {
    let sample = CheckIssue {
        file: std::path::PathBuf::from("sample.rs"),
        line: Some(7),
        severity: Severity::Warn,
        message: "check".to_string(),
        diag_code: None,
        dar_ticket: None,
    };
    if issue_to_log_record(&sample).format_ascii() != "[WARN] sample.rs:7: check" {
        return Err("cli::render self-audit failed: log adapter drifted");
    }
    let mut report = CheckReport {
        items_checked: 2,
        ..Default::default()
    };
    if format_verdict_summary("tablet", &report)
        != "OMNICHECK [tablet] checked=2 errors=0 VERDICT: +1:PROCEED"
    {
        return Err("cli::render self-audit failed: nominal verdict formatting drifted");
    }
    report.push_warn(Path::new("warn.rs"), Some(1), "missing doc");
    if effective_verdict(&report, true) != T4Verdict::Rollback
        || effective_verdict(&report, false) != T4Verdict::Proceed
    {
        return Err("cli::render self-audit failed: strict warning promotion drifted");
    }
    Ok(())
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Module Identity Seal )
// =============================================================================

/// Canonical dot-separated module identity for `cli::render`.
pub const CLI_RENDER_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.cli.render";
