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
// ( Rust Source Hygiene, Bedrock Zero-Heap & Docstring Presence Auditor )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Rust Bedrock Path, Scope & Active-Line Extraction Helpers
// -----------------------------------------------------------------------------

/// Returns `true` when `path` enters any freestanding zero-heap layer outside
/// declared test-exempt directories.
fn is_bedrock_rust_path(path: &Path, zero_heap_layers: &[String], test_exempt: &[String]) -> bool {
    let mut saw_zero_heap = false;
    let mut saw_exempt = false;
    for comp in path.components() {
        let s = comp.as_os_str().to_string_lossy();
        if zero_heap_layers.iter().any(|l| l == s.as_ref()) {
            saw_zero_heap = true;
        }
        if test_exempt.iter().any(|t| t == s.as_ref()) {
            saw_exempt = true;
        }
    }
    saw_zero_heap && !saw_exempt
}

/// Extracts non-comment Rust code per 1-based line along with `#[cfg(test)]` scope.
fn extract_rust_code_lines(text: &str) -> Vec<(usize, String, bool)> {
    let mut out = Vec::new();
    let mut block_depth = 0usize;
    let mut pending_cfg_test = false;
    let mut test_brace_depth = 0usize;

    for (idx, raw_line) in text.lines().enumerate() {
        let line_no = idx + 1;
        let code =
            crate::auditors::opening::strip_rust_comments_on_line(raw_line, &mut block_depth);
        let trimmed = code.trim();
        let line_in_test = if test_brace_depth > 0 || pending_cfg_test {
            true
        } else {
            trimmed.contains("#[cfg(test)]")
        };

        if trimmed.contains("#[cfg(test)]") && test_brace_depth == 0 {
            pending_cfg_test = true;
        }

        if pending_cfg_test || test_brace_depth > 0 {
            let mut in_str = false;
            let bytes = code.as_bytes();
            let mut i = 0usize;
            while i < bytes.len() {
                let b = bytes[i];
                if b == b'"' && (i == 0 || bytes[i - 1] != b'\\') {
                    in_str = !in_str;
                } else if !in_str {
                    if b == b'{' {
                        test_brace_depth += 1;
                        pending_cfg_test = false;
                    } else if b == b'}' && test_brace_depth > 0 {
                        test_brace_depth -= 1;
                    } else if b == b';' && pending_cfg_test && test_brace_depth == 0 {
                        pending_cfg_test = false;
                    }
                }
                i += 1;
            }
        }

        out.push((line_no, code, line_in_test));
    }
    out
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Rust Framing, Line Ruler & Docstring Presence Pass
// -----------------------------------------------------------------------------

/// Audits Rust source files using a data-driven [`RuleSet`].
///
/// ### For Everyday Builders & Non-Programmers
/// Ensures `.rs` modules keep clean Block 1..5 section dividers, fit cleanly
/// on configured screen columns, avoid accidental `std`/heap allocations in
/// `bedrock/`, and carry docstrings so builders understand every seam.
///
/// ### For Systems Programmers & Future API Consumers
/// Increments `report.items_checked`, invokes [`audit_common_hygiene_with_rules`]
/// with strict column enforcement, enforces non-test zero-heap/`no_std` discipline
/// inside `rules.zero_heap_layers`, and emits [`Severity::Warn`] when neither
/// line (`//!`/`///`) nor block (`/*!`/`/**`) docstrings appear.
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
        let t = l.trim_start();
        rules
            .rust_doc_prefixes
            .iter()
            .any(|pfx| t.starts_with(pfx.as_str()))
    });
    if !has_docs {
        report.push_warn(
            path,
            None,
            "Rust source contains no doc comments (`//!`, `///`, `/*!`, or `/**`)",
        );
    }

    let has_vault_hull = text.lines().any(|l| {
        crate::core::is_sovereign_vault_line(l, rules.vault_cols)
            && crate::core::strip_vault_comment_prefix(l).starts_with("+===")
    });
    if has_vault_hull && rules.c_forbid_framed_line_doc {
        for (idx, raw) in text.lines().enumerate() {
            if crate::core::inspect_framed_code_line(raw, rules.vault_cols).is_none() {
                continue;
            }
            if let Some((left, _)) = raw
                .split_once("// ==| ||")
                .or_else(|| raw.split_once("// =| ||"))
                .or_else(|| raw.split_once("// | ||"))
            {
                let lane = left.trim();
                if lane.starts_with("///") || lane.starts_with("//!") {
                    report.push_warn(
                        path,
                        Some(idx + 1),
                        "Option A framed `///`/`//!` Rust docstring ingests trailing `// | ||` \
                         rail into rustdoc; close `/*! ... */` or `/** ... */` before the rail",
                    );
                }
            }
        }
    }

    let is_bedrock = is_bedrock_rust_path(path, &rules.zero_heap_layers, &rules.test_exempt_dirs);
    if is_bedrock {
        for (line_no, code, in_test) in extract_rust_code_lines(&text) {
            if in_test {
                continue;
            }
            let active = code.trim();
            if active.is_empty() {
                continue;
            }
            if crate::auditors::opening::has_rust_std_import(active) {
                report.push_error(
                    path,
                    Some(line_no),
                    "Bedrock Rust forbids hosted `std::` / `alloc::` imports outside tests",
                );
            }
            if crate::auditors::opening::has_rust_heap_alloc(active) {
                report.push_error(
                    path,
                    Some(line_no),
                    "Bedrock Rust violates ALLOC_ZERO_HEAP via heap container or alloc macro",
                );
            }
        }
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
    audit_rust_content(
        Path::new("probe.nodoc.rs"),
        no_docs.as_bytes(),
        &mut warn_report,
    );
    if warn_report.issues.len() != 1 || warn_report.issues[0].severity != Severity::Warn {
        return Err("rust_src self-audit failed: missing-docstring warning absent");
    }

    let bad_bedrock = "// BLOCK 1:\n// BLOCK 2:\nuse std::vec::Vec;\n\
                       // BLOCK 3:\n/** Probe. */\nfn f() { let _v = Vec::<u8>::new(); }\n\
                       // BLOCK 4:\n// BLOCK 5:\n";
    let mut bedrock_report = CheckReport::default();
    audit_rust_content(
        Path::new("bedrock/bad.rs"),
        bad_bedrock.as_bytes(),
        &mut bedrock_report,
    );
    if bedrock_report.verdict() != T4Verdict::Rollback {
        return Err("rust_src self-audit failed: bedrock std/heap leak escaped");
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

        let block_doc = "// BLOCK 1:\n// BLOCK 2:\n/*! Inner docs. */\n// BLOCK 3:\n\
                         /** Item docs. */\npub fn ok() {}\n\
                         #[cfg(test)]\nmod tests { use std::vec::Vec; #[test] fn t() { \
                         let _ = Vec::<u8>::new(); } }\n// BLOCK 4:\n// BLOCK 5:\n";
        let mut r2 = CheckReport::default();
        audit_rust_content(Path::new("bedrock/ok.rs"), block_doc.as_bytes(), &mut r2);
        assert_eq!(r2.verdict(), T4Verdict::Proceed, "{:?}", r2.issues);
        assert!(r2.issues.is_empty());

        let leak = "// BLOCK 1:\n// BLOCK 2:\nuse std::fs;\n// BLOCK 3:\n/// doc.\n\
                    fn f() {}\n// BLOCK 4:\n// BLOCK 5:\n";
        let mut r3 = CheckReport::default();
        audit_rust_content(Path::new("bedrock/leak.rs"), leak.as_bytes(), &mut r3);
        assert_eq!(r3.verdict(), T4Verdict::Rollback);

        let mut r4 = CheckReport::default();
        audit_rust_content(
            Path::new("tests/unit/bedrock/ok.rs"),
            leak.as_bytes(),
            &mut r4,
        );
        assert_eq!(r4.verdict(), T4Verdict::Proceed);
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
