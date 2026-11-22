// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( C/C++ Source Auditor: 5-Block Framing, [80, 100] Rulers & Freestanding ABI )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/c_src.rs
// @id            omnicode.track7.validator.omnicheck.auditors.c_src
// @layer         Track 7: Automated Toolchain - C/C++ Source Hygiene Auditor
// @archetype     operational | c_cpp_source_auditor
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck`)
// @role          Audit Polyglot C99..C23 / C++20..23 Headers & Source Modules
// @maturity      Rev 5 5-Block Hardened | Polyglot Guard & Freestanding Gate
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) bytes per audited `.h` or `.c` source file
// @seams         in: core::audit_common_hygiene | out: track + cli c subcommand
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 7-bit printable ASCII and `<= 80` col `====` banners.
//                3. Requires include guards on `.h` and zero hosted libc/heap
//                   calls (`<stdio.h>`, `<stdlib.h>`, `malloc`) inside `bedrock/`.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Audits clean-room C and polyglot C/C++ header/implementation files across
//   Track seams for Rev 5 5-Block framing, column ceilings, include guards,
//   `extern "C"` linkage guards, and freestanding zero-heap discipline under
//   `bedrock/`.
//
//   ### For Everyday Builders & Non-Programmers:
//   Inspects `.h` and `.c` files the same way `omnicheck` inspects Rust: clean
//   plain text, predictable numbered Block walls, readable line widths, proper
//   header safety guards, and zero accidental heap allocation in core bedrock.
//
//   ### For Systems Programmers & ABI Architects:
//   Strips C/C++ comments outside string literals before scanning preprocessor
//   `#include` directives and allocator symbols so documentation prose (e.g.
//   "Zero <stdio.h> or malloc") never triggers false-positive diagnostics.
// =============================================================================

//! Structural and freestanding-discipline auditor for `.h` and `.c` sources.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Core Imports & Freestanding C Token Tables )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Standard Library & Core Hygiene Imports
// -----------------------------------------------------------------------------

use std::path::Path;

use crate::core::{CheckReport, T4Verdict, audit_common_hygiene_with_rules};
use crate::rules::RuleSet;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Comment-Safe Preprocessor Extraction, Header Guards & Bedrock Gates )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Comment Stripper & Freestanding Boundary Helpers
// -----------------------------------------------------------------------------

/// Returns `true` when `path` enters any freestanding zero-heap layer outside
/// declared test-exempt directories.
fn is_bedrock_path_with(path: &Path, zero_heap_layers: &[String], test_exempt: &[String]) -> bool {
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

/// Extracts non-comment C code slices per 1-based line without collapsing lines.
fn extract_code_lines(text: &str) -> Vec<(usize, String)> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut current = String::new();
    let mut line_no = 1usize;
    let mut in_block_comment = false;
    let mut in_line_comment = false;
    let mut in_string = false;
    let mut i = 0usize;

    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\n' {
            out.push((line_no, std::mem::take(&mut current)));
            line_no += 1;
            in_line_comment = false;
            in_string = false;
            i += 1;
            continue;
        }

        if in_line_comment {
            i += 1;
            continue;
        }
        if in_block_comment {
            if b == b'*' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
                in_block_comment = false;
                i += 2;
            } else {
                i += 1;
            }
            continue;
        }

        if !in_string && b == b'/' && i + 1 < bytes.len() {
            if bytes[i + 1] == b'/' {
                in_line_comment = true;
                i += 2;
                continue;
            }
            if bytes[i + 1] == b'*' {
                in_block_comment = true;
                i += 2;
                continue;
            }
        }

        if b == b'"' {
            let escaped = i > 0 && bytes[i - 1] == b'\\';
            if !escaped {
                in_string = !in_string;
            }
        }
        current.push(b as char);
        i += 1;
    }

    if !current.is_empty() || out.is_empty() {
        out.push((line_no, current));
    }
    out
}

/// Detects an exact identifier `sym(...)` call token on `code` line.
fn has_call_token(code: &str, sym: &str) -> bool {
    let bytes = code.as_bytes();
    let mut offset = 0usize;
    while let Some(pos) = code[offset..].find(sym) {
        let start = offset + pos;
        let end = start + sym.len();
        let left_ok = start == 0
            || !(bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_');
        let rest = code[end..].trim_start();
        if left_ok && rest.starts_with('(') {
            return true;
        }
        offset = end;
    }
    false
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Primary C/C++ Source Hygiene & ABI Guard Pass
// -----------------------------------------------------------------------------

/// Audits C/C++ `.h` and `.c` files using a data-driven [`RuleSet`].
///
/// ### For Everyday Builders & Non-Programmers
/// Verifies `.h` headers carry double-include safety guards, `.c`/`.h` files keep
/// readable 5-Block structure within column bounds, and zero-heap C layers
/// avoid dynamic heap allocation.
///
/// ### For Systems Programmers & Future API Consumers
/// Runs [`audit_common_hygiene_with_rules`] with strict column enforcement, checks
/// include guards on `.h`, verifies `__cplusplus` and doc advisories from `rules`,
/// and enforces `rules.forbidden_includes` + `rules.forbidden_allocs` inside
/// `rules.zero_heap_layers` outside `rules.test_exempt_dirs`.
pub fn audit_c_content_with_rules(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    report.items_checked += 1;
    let Some(text) = audit_common_hygiene_with_rules(path, raw, true, rules, report) else {
        return;
    };

    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
    let is_header = ext == "h";
    let is_bedrock = is_bedrock_path_with(path, &rules.zero_heap_layers, &rules.test_exempt_dirs);
    let has_docs = rules
        .c_doc_markers
        .iter()
        .any(|m| text.contains(m.as_str()));

    let mut saw_ifndef = false;
    let mut saw_define = false;
    let mut saw_pragma_once = false;
    let mut saw_cpp_guard = false;

    for (line_no, code) in extract_code_lines(&text) {
        let trimmed = code.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with("#ifndef ") {
            saw_ifndef = true;
        } else if trimmed.starts_with("#define ") {
            saw_define = true;
        } else if trimmed == "#pragma once" {
            saw_pragma_once = true;
        }
        if trimmed.contains("__cplusplus") {
            saw_cpp_guard = true;
        }

        if is_bedrock {
            if trimmed.starts_with("#include") {
                for forbidden in &rules.forbidden_includes {
                    if trimmed.contains(forbidden.as_str()) {
                        report.push_error(
                            path,
                            Some(line_no),
                            format!("Bedrock C forbids hosted header '{forbidden}'"),
                        );
                    }
                }
            }
            for alloc in &rules.forbidden_allocs {
                if has_call_token(trimmed, alloc) {
                    report.push_error(
                        path,
                        Some(line_no),
                        format!("Bedrock C violates ALLOC_ZERO_HEAP via '{alloc}(...)'"),
                    );
                }
            }
        }
    }

    if is_header && !((saw_ifndef && saw_define) || saw_pragma_once) {
        report.push_error(
            path,
            None,
            "Header missing include guard (#ifndef/#define or #pragma once)",
        );
    }
    if is_header && !saw_cpp_guard {
        report.push_warn(
            path,
            None,
            "Header missing #ifdef __cplusplus extern \"C\" polyglot guard",
        );
    }
    if !has_docs {
        report.push_warn(
            path,
            None,
            "C/C++ source contains no doc markers (`/**`, `///`, or `@role`)",
        );
    }

    crate::auditors::metadata::audit_metadata_with_rules(
        path,
        &text,
        crate::auditors::metadata::MetadataFileKind::C,
        rules,
        report,
    );
    crate::auditors::opening::audit_opening_with_rules(
        path,
        &text,
        crate::auditors::metadata::MetadataFileKind::C,
        rules,
        report,
    );
    crate::auditors::body::audit_body_with_rules(
        path,
        &text,
        crate::auditors::metadata::MetadataFileKind::C,
        rules,
        report,
    );
    crate::auditors::audit::audit_audit_with_rules(
        path,
        &text,
        crate::auditors::metadata::MetadataFileKind::C,
        rules,
        report,
    );
    crate::auditors::closing::audit_closing_with_rules(
        path,
        &text,
        crate::auditors::metadata::MetadataFileKind::C,
        rules,
        report,
    );

    report.push_trace(
        "c-src",
        path,
        format!(
            "{} lines; 5-Block, <={} cols, kind=.{ext}, bedrock={is_bedrock}",
            text.lines().count(),
            rules.max_line_cols
        ),
    );
}

/// Audits C/C++ files using compiled Rev 5 defaults.
pub fn audit_c_content(path: &Path, raw: &[u8], report: &mut CheckReport) {
    let defaults = RuleSet::builtin_rev5();
    audit_c_content_with_rules(path, raw, &defaults, report);
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Internal Self-Audit Probe & Four-Section Ontological Unit Suite )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Internal C/C++ Source Auditor Self-Audit Probe
// -----------------------------------------------------------------------------

/// Executes O(1) pure in-memory preflight checks for the C/C++ source auditor.
///
/// Verifies clean guarded polyglot `.h` passes with zero issues and a trace,
/// missing header guards trigger `Rollback`, and bedrock `<stdlib.h>` fails.
///
/// # Errors
/// Returns a static diagnostic string if C/C++ header or bedrock gates drift.
pub fn c_src_self_audit() -> Result<(), &'static str> {
    let valid_h = "/*\nBLOCK 1:\n@role Probe\nBLOCK 2:\n*/\n\
                   #ifndef PROBE_H\n#define PROBE_H\n\
                   #ifdef __cplusplus\nextern \"C\" {\n#endif\n\
                   /* BLOCK 3: */\nint probe_fn(void);\n\
                   #ifdef __cplusplus\n}\n#endif\n\
                   /* BLOCK 4:\nBLOCK 5: */\n#endif\n";
    let mut ok = CheckReport::default();
    audit_c_content(Path::new("bedrock/probe.h"), valid_h.as_bytes(), &mut ok);
    if ok.verdict() != T4Verdict::Proceed || !ok.issues.is_empty() || ok.traces.len() != 1 {
        return Err("c_src self-audit failed: valid polyglot header rejected");
    }

    let unguarded = "/* BLOCK 1:\n@role Bad\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5: */\n";
    let mut bad_h = CheckReport::default();
    audit_c_content(Path::new("noguard.h"), unguarded.as_bytes(), &mut bad_h);
    if bad_h.verdict() != T4Verdict::Rollback {
        return Err("c_src self-audit failed: unguarded .h escaped");
    }

    let leak = "/* BLOCK 1:\n@role Leak\nBLOCK 2:\n*/\n\
                #include <stdlib.h>\n\
                /* BLOCK 3:\nBLOCK 4:\nBLOCK 5: */\n";
    let mut bad_bedrock = CheckReport::default();
    audit_c_content(Path::new("bedrock/leak.c"), leak.as_bytes(), &mut bad_bedrock);
    if bad_bedrock.verdict() != T4Verdict::Rollback {
        return Err("c_src self-audit failed: bedrock hosted header escaped");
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
    use crate::core::Severity;

    // -------------------------------------------------------------------------
    // Section 1: Always Pass (Nominal Golden Surface Path)
    // -------------------------------------------------------------------------

    #[test]
    fn test_c_src_sec1_always_pass_polyglot_header_and_trace() {
        let h = "/*\nBLOCK 1:\n@role Test ABI\nBLOCK 2:\n*/\n\
                 #ifndef TEST_H\n#define TEST_H\n\
                 #ifdef __cplusplus\nextern \"C\" {\n#endif\n\
                 /* BLOCK 3: */\nint test_ok(void);\n\
                 #ifdef __cplusplus\n}\n#endif\n\
                 /* BLOCK 4:\nBLOCK 5: */\n#endif\n";
        let mut r = CheckReport::default();
        audit_c_content(Path::new("bedrock/test.h"), h.as_bytes(), &mut r);
        assert_eq!(r.verdict(), T4Verdict::Proceed);
        assert!(r.issues.is_empty());
        assert_eq!(r.traces.len(), 1);
        assert!(r.traces[0].contains("[TRACE] [c-src] bedrock/test.h:"));
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fault Inversion & Graceful Degradation)
    // -------------------------------------------------------------------------

    #[test]
    fn test_c_src_sec2_never_fail_rejects_unguarded_h_and_bedrock_malloc() {
        let no_guard = "/* BLOCK 1:\n@role X\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5: */\n";
        let mut r1 = CheckReport::default();
        audit_c_content(Path::new("bad.h"), no_guard.as_bytes(), &mut r1);
        assert_eq!(r1.verdict(), T4Verdict::Rollback);

        let heap_c = "/* BLOCK 1:\n@role X\nBLOCK 2:\nBLOCK 3: */\n\
                      void *p = malloc(16);\n/* BLOCK 4:\nBLOCK 5: */\n";
        let mut r2 = CheckReport::default();
        audit_c_content(Path::new("bedrock/bad.c"), heap_c.as_bytes(), &mut r2);
        assert_eq!(r2.verdict(), T4Verdict::Rollback);
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Comment Immunity & Missing-Doc Advisory)
    // -------------------------------------------------------------------------

    #[test]
    fn test_c_src_sec3_invariants_ignores_comments_and_warns_nodocs() {
        let src = "/* BLOCK 1:\nZero malloc or <stdio.h>.\nBLOCK 2:\nBLOCK 3: */\n\
                   int clean_fn(void) { return 0; }\n/* BLOCK 4:\nBLOCK 5: */\n";
        let mut r = CheckReport::default();
        audit_c_content(Path::new("bedrock/clean.c"), src.as_bytes(), &mut r);
        assert_eq!(r.verdict(), T4Verdict::Proceed);
        assert_eq!(r.issues.len(), 1);
        assert_eq!(r.issues[0].severity, Severity::Warn);
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (System Integration & Epilogue Readiness)
    // -------------------------------------------------------------------------

    #[test]
    fn test_c_src_sec4_emergence_self_audit_and_readiness() {
        assert!(c_src_self_audit().is_ok());
        assert!(is_c_auditor_ready());
        assert_eq!(c_auditor_status(), "READY");
        assert_eq!(
            C_AUDITOR_ID,
            "omnicode.track7.validator.omnicheck.auditors.c_src"
        );
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe, Status Handshake & C/C++ Auditor Seal )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe & Status Handshake
// -----------------------------------------------------------------------------

/// Returns `true` when the C/C++ source auditor passes [`c_src_self_audit`].
pub fn is_c_auditor_ready() -> bool {
    c_src_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for Track 7 auditor health checks.
pub fn c_auditor_status() -> &'static str {
    if is_c_auditor_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 5.2: Canonical C/C++ Source Auditor Identity Seal
// -----------------------------------------------------------------------------

/// Canonical identifier for the C/C++ source structural auditor.
pub const C_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.c_src";
