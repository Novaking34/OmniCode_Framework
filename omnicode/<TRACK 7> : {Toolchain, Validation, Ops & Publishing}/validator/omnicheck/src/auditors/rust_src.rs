// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Rust Source Auditor: 5-Block Framing, [80, 100] Rulers & Docstrings )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/rust_src.rs
// @id            omnicode.track7.validator.omnicheck.auditors.rust_src
// @layer         Track 7: Automated Toolchain - Rust Source Hygiene Auditor
// @archetype     operational | rust_source_auditor
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck`)
// @role          Self-Check Clean-Room Rust Modules for Framing & Docstrings
// @maturity      Rev 5 5-Block Hardened | Framing & Docstring Guard
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) bytes per audited `.rs` source module
// @seams         in: core::audit_common_hygiene | out: lib self_audit + cli rust
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 7-bit printable ASCII and `<= 80` col `====` banners.
//                3. Emits advisory warning when both `//!` and `///` are absent.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Audits clean-room Rust source files (including `omnicheck`'s own modules
//   during `run_self_audit`) for monotonic 5-Block comment walls, pure 7-bit
//   ASCII, `[80, 100]` column boundaries, and visible API documentation.
//
//   ### For Everyday Builders & Non-Programmers:
//   Checks Rust source files the same way `omnicheck` checks manuals: clean
//   plain text, predictable numbered Block walls, readable line widths, and
//   helpful doc comments explaining what functions do.
//
//   ### For Systems Programmers & Crate Architects:
//   Delegates universal structural checks to [`audit_common_hygiene`] with
//   `enforce_line_limit = true` and inspects raw source lines for rustdoc
//   comments (`//!` or `///`) prior to full `cargo doc -D warnings` gates.
// =============================================================================

//! Structural and documentation hygiene auditor for clean-room Rust (`.rs`) code.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Core Imports )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Standard Library & Core Hygiene Imports
// -----------------------------------------------------------------------------

use std::path::Path;

use crate::core::{CheckReport, Severity, T4Verdict, audit_common_hygiene_with_rules};
use crate::rules::RuleSet;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Rust Source Hygiene & Documentation Presence Auditor )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Rust Framing, Line Ruler & Docstring Presence Pass
// -----------------------------------------------------------------------------

/// Audits Rust source files using a data-driven [`RuleSet`].
///
/// ### For Everyday Builders & Non-Programmers
/// Ensures `.rs` modules keep clean Block 1..5 section dividers, fit cleanly
/// on configured screen columns, and carry docstrings so builders understand every seam.
///
/// ### For Systems Programmers & Future API Consumers
/// Increments `report.items_checked`, invokes [`audit_common_hygiene_with_rules`]
/// with strict column enforcement, and emits [`Severity::Warn`] when none of
/// `rules.rust_doc_prefixes` appear in the module.
pub fn audit_rust_content_with_rules(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    report.items_checked += 1;
    let Some(text) = audit_common_hygiene_with_rules(path, raw, true, rules, report) else {
        return;
    };

    let has_docs = text.lines().any(|l| {
        rules
            .rust_doc_prefixes
            .iter()
            .any(|pfx| l.starts_with(pfx.as_str()))
    });
    if !has_docs {
        report.push_warn(
            path,
            None,
            "Rust source contains no doc comments (`//!` or `///`)",
        );
    }

    crate::auditors::metadata::audit_metadata_with_rules(
        path,
        &text,
        crate::auditors::metadata::MetadataFileKind::Rust,
        rules,
        report,
    );
    crate::auditors::opening::audit_opening_with_rules(
        path,
        &text,
        crate::auditors::metadata::MetadataFileKind::Rust,
        rules,
        report,
    );
    crate::auditors::body::audit_body_with_rules(
        path,
        &text,
        crate::auditors::metadata::MetadataFileKind::Rust,
        rules,
        report,
    );
    crate::auditors::audit::audit_audit_with_rules(
        path,
        &text,
        crate::auditors::metadata::MetadataFileKind::Rust,
        rules,
        report,
    );
    crate::auditors::closing::audit_closing_with_rules(
        path,
        &text,
        crate::auditors::metadata::MetadataFileKind::Rust,
        rules,
        report,
    );

    report.push_trace(
        "rust",
        path,
        format!(
            "{} lines; 5-Block, <={} cols, docs={has_docs}",
            text.lines().count(),
            rules.max_line_cols
        ),
    );
}

/// Audits Rust source files using compiled Rev 5 defaults.
pub fn audit_rust_content(path: &Path, raw: &[u8], report: &mut CheckReport) {
    let defaults = RuleSet::builtin_rev5();
    audit_rust_content_with_rules(path, raw, &defaults, report);
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Internal Self-Audit Probe & Four-Section Ontological Unit Suite )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Internal Rust Source Auditor Self-Audit Probe
// -----------------------------------------------------------------------------

/// Executes O(1) pure in-memory preflight checks for the Rust source auditor.
///
/// Verifies clean documented 5-Block code passes with zero issues, 101-col
/// overflow triggers `Rollback`, and undocumented Rust emits `Severity::Warn`.
///
/// # Errors
/// Returns a static diagnostic string if ruler or docstring gates drift.
pub fn rust_self_audit() -> Result<(), &'static str> {
    let clean = "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n/// Probe.\nfn f() {}\n\
                 // BLOCK 4:\n// BLOCK 5:\n";
    let mut ok_report = CheckReport::default();
    audit_rust_content(Path::new("probe.ok.rs"), clean.as_bytes(), &mut ok_report);
    if ok_report.verdict() != T4Verdict::Proceed || !ok_report.issues.is_empty() {
        return Err("rust_src self-audit failed: valid documented module rejected");
    }

    let over_100 = format!(
        "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n/// doc\n// {}\n// BLOCK 4:\n// BLOCK 5:\n",
        "x".repeat(98)
    );
    let mut wide_report = CheckReport::default();
    audit_rust_content(
        Path::new("probe.wide.rs"),
        over_100.as_bytes(),
        &mut wide_report,
    );
    if wide_report.verdict() != T4Verdict::Rollback {
        return Err("rust_src self-audit failed: >100 col Rust line escaped");
    }

    let no_docs = "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\nfn nodoc() {}\n\
                   // BLOCK 4:\n// BLOCK 5:\n";
    let mut warn_report = CheckReport::default();
    audit_rust_content(Path::new("probe.nodoc.rs"), no_docs.as_bytes(), &mut warn_report);
    if warn_report.issues.len() != 1 || warn_report.issues[0].severity != Severity::Warn {
        return Err("rust_src self-audit failed: missing-docstring warning absent");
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
    fn test_rust_sec1_always_pass_documented_source() {
        let src = "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n/// Clean doc.\nfn f() {}\n\
                   // BLOCK 4:\n// BLOCK 5:\n";
        let mut r = CheckReport::default();
        audit_rust_content(Path::new("ok.rs"), src.as_bytes(), &mut r);
        assert_eq!(r.verdict(), T4Verdict::Proceed);
        assert!(r.issues.is_empty());
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fault Inversion & Graceful Degradation)
    // -------------------------------------------------------------------------

    #[test]
    fn test_rust_sec2_never_fail_rejects_long_line() {
        let src = format!(
            "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n/// doc\n// {}\n// BLOCK 4:\n// BLOCK 5:\n",
            "x".repeat(98)
        );
        let mut r = CheckReport::default();
        audit_rust_content(Path::new("wide.rs"), src.as_bytes(), &mut r);
        assert_eq!(r.verdict(), T4Verdict::Rollback);
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Structural Bounds & Mathematical Guards)
    // -------------------------------------------------------------------------

    #[test]
    fn test_rust_sec3_invariants_warns_when_docstrings_missing() {
        let src = "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\nfn nodoc() {}\n\
                   // BLOCK 4:\n// BLOCK 5:\n";
        let mut r = CheckReport::default();
        audit_rust_content(Path::new("nodoc.rs"), src.as_bytes(), &mut r);
        assert_eq!(r.verdict(), T4Verdict::Proceed);
        assert_eq!(r.issues.len(), 1);
        assert_eq!(r.issues[0].severity, Severity::Warn);
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (System Integration & Epilogue Readiness)
    // -------------------------------------------------------------------------

    #[test]
    fn test_rust_sec4_emergence_module_doc_only_satisfies_gate() {
        let src = "//! Crate docs.\n// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n\
                   // BLOCK 4:\n// BLOCK 5:\n";
        let mut r = CheckReport::default();
        audit_rust_content(Path::new("lib.rs"), src.as_bytes(), &mut r);
        assert!(r.issues.is_empty());
    }

    #[test]
    fn test_rust_sec4_emergence_self_audit_and_readiness() {
        assert!(rust_self_audit().is_ok());
        assert!(is_rust_auditor_ready());
        assert_eq!(rust_auditor_status(), "READY");
        assert_eq!(
            RUST_AUDITOR_ID,
            "omnicode.track7.validator.omnicheck.auditors.rust_src"
        );
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe, Status Handshake & Rust Auditor Seal )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe & Status Handshake
// -----------------------------------------------------------------------------

/// Returns `true` when the Rust source auditor passes [`rust_self_audit`].
pub fn is_rust_auditor_ready() -> bool {
    rust_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for Track 7 auditor health checks.
pub fn rust_auditor_status() -> &'static str {
    if is_rust_auditor_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 5.2: Canonical Rust Source Auditor Identity Seal
// -----------------------------------------------------------------------------

/// Canonical identifier for the Rust source structural auditor.
pub const RUST_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.rust_src";
