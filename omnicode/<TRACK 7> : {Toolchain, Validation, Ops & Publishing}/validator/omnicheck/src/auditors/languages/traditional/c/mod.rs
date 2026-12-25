// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( C/C++ Source Auditor: 5-Block Framing, [80, 100] Rulers & Freestanding ABI )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/languages/traditional/c/mod.rs
// @id            omnicode.track7.validator.omnicheck.auditors.c_src
// @layer         Track 7: Automated Toolchain - C/C++ Source Hygiene Auditor
// @archetype     operational | c_cpp_source_auditor
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-12-24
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

use crate::common::lex::is_multiline_doc_window_open;
use crate::core::{
    AuditScope, CheckReport, ScopeMode, T4Verdict, audit_common_hygiene_scoped, detect_audit_scope,
};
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
/// Runs [`audit_common_hygiene_scoped`] with strict column enforcement, checks
/// include guards on `.h`, verifies `__cplusplus` and doc advisories from `rules`,
/// and enforces `rules.forbidden_includes` + `rules.forbidden_allocs` inside
/// `rules.zero_heap_layers` outside `rules.test_exempt_dirs`.
/// Audits C/C++ `.h`, `.hpp`, `.c`, and `.cpp` files with explicit [`ScopeMode`].
///
/// Under [`ScopeMode::Auto`], living `v0.2.0` single-block template schemas run in
/// [`AuditScope::BlockUnit`] while normal source/header files enforce full 5-block
/// whole-file discipline.
pub fn audit_c_content_scoped(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    scope_mode: ScopeMode,
    report: &mut CheckReport,
) {
    report.items_checked += 1;
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
    let is_c_header = ext.eq_ignore_ascii_case("h");
    let is_cpp_header = ext.eq_ignore_ascii_case("hpp") || ext.eq_ignore_ascii_case("hh");
    let is_any_header = is_c_header || is_cpp_header;
    if raw.is_empty() && is_any_header {
        report.push_trace(
            "c-stub",
            path,
            "0:AWAIT staged 0-byte placeholder header skipped",
        );
        return;
    }
    let raw_str = std::str::from_utf8(raw).unwrap_or("");
    let scope = detect_audit_scope(path, raw_str, scope_mode);
    let Some(text) = audit_common_hygiene_scoped(path, raw, true, rules, scope, report) else {
        return;
    };
    let scope = detect_audit_scope(path, &text, scope_mode);

    let is_bedrock = is_bedrock_path_with(path, &rules.zero_heap_layers, &rules.test_exempt_dirs);
    let has_docs = rules
        .c_doc_markers
        .iter()
        .any(|m| text.contains(m.as_str()));

    let mut saw_ifndef = false;
    let mut saw_define = false;
    let mut saw_pragma_once = false;
    let mut saw_cpp_guard = false;
    let mut using_ns_line: Option<usize> = None;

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
        if is_any_header && using_ns_line.is_none() && trimmed.starts_with("using namespace ") {
            using_ns_line = Some(line_no);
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

    if is_any_header && scope.has_block(2) && !((saw_ifndef && saw_define) || saw_pragma_once) {
        report.push_error(
            path,
            None,
            "Header missing include guard (#ifndef/#define or #pragma once)",
        );
    }
    if is_c_header && (scope.has_block(2) || scope.has_block(5)) && !saw_cpp_guard {
        report.push_warn(
            path,
            None,
            "Header missing #ifdef __cplusplus extern \"C\" polyglot guard",
        );
    }
    if let Some(line_no) = using_ns_line {
        report.push_warn(
            path,
            Some(line_no),
            "C/C++ header pollutes consumer namespace via `using namespace`; use qualified names",
        );
    }
    if !has_docs {
        report.push_warn(
            path,
            None,
            "C/C++ source contains no doc markers (`/**`, `///`, or `@role`)",
        );
    }

    audit_c_option_a_docstrings(path, &text, rules, report);

    if scope.has_block(1) {
        crate::auditors::metadata::audit_metadata_scoped(
            path,
            &text,
            crate::auditors::metadata::MetadataFileKind::C,
            rules,
            scope,
            report,
        );
    }
    if scope.has_block(2) {
        crate::auditors::opening::audit_opening_scoped(
            path,
            &text,
            crate::auditors::metadata::MetadataFileKind::C,
            rules,
            scope,
            report,
        );
    }
    if scope.has_block(3) {
        crate::auditors::body::audit_body_scoped(
            path,
            &text,
            crate::auditors::metadata::MetadataFileKind::C,
            rules,
            scope,
            report,
        );
    }
    if scope.has_block(4) {
        crate::auditors::audit::audit_audit_scoped(
            path,
            &text,
            crate::auditors::metadata::MetadataFileKind::C,
            rules,
            scope,
            report,
        );
    }
    if scope.has_block(5) {
        crate::auditors::closing::audit_closing_scoped(
            path,
            &text,
            crate::auditors::metadata::MetadataFileKind::C,
            rules,
            scope,
            report,
        );
    }
    if matches!(scope, AuditScope::WholeFile) {
        audit_c_cross_block_subclass_coherence(path, &text, report);
    }

    let scope_tag = match scope {
        AuditScope::WholeFile => "whole",
        AuditScope::BlockUnit { .. } => "block",
    };
    report.push_trace(
        "c-src",
        path,
        format!(
            "{} lines; 5-Block, <={} cols, kind=.{ext}, scope={scope_tag}, \
             mask=0x{:02X}, bedrock={is_bedrock}",
            text.lines().count(),
            rules.max_line_cols,
            scope.present_mask()
        ),
    );
}

/// Audits C/C++ `.h` and `.c` files using a data-driven [`RuleSet`] and [`ScopeMode::Auto`].
///
/// ### For Everyday Builders & Non-Programmers
/// Verifies `.h` headers carry double-include safety guards, `.c`/`.h` files keep
/// readable 5-Block structure within column bounds, and zero-heap C layers
/// avoid dynamic heap allocation.
///
/// ### For Systems Programmers & Future API Consumers
/// Delegates to [`audit_c_content_scoped`] with [`ScopeMode::Auto`], keeping
/// whole-file enforcement strict on production sources while scoring standalone
/// `v0.2.0` C/C++ template blocks cleanly in `BlockUnit` mode.
pub fn audit_c_content_with_rules(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    audit_c_content_scoped(path, raw, rules, ScopeMode::Auto, report);
}

/// Verifies that dotted C/C++ subclasses agree across Blocks 1..5 in whole-file audits.
fn audit_c_cross_block_subclass_coherence(path: &Path, text: &str, report: &mut CheckReport) {
    let mut observed: Vec<(u8, String)> = Vec::new();
    for line in text.lines() {
        let blk = if line.contains("@metadata_contract") {
            1
        } else if line.contains("@intake_posture") {
            2
        } else if line.contains("@body_contract") {
            3
        } else if line.contains("@audit_contract") {
            4
        } else if line.contains("@closing_contract") {
            5
        } else {
            continue;
        };
        let payload = line.split(": ||").next().unwrap_or(line);
        for tok in payload.split(|c: char| c.is_whitespace() || c == '|' || c == ':') {
            let Some((k, v)) = tok.split_once('=') else {
                continue;
            };
            if k != "class" && !(blk == 1 && k == "archetype") {
                continue;
            }
            let Some((root, sub)) = v.split_once('.') else {
                continue;
            };
            if matches!(
                root,
                "c_metadata"
                    | "cpp_metadata"
                    | "c_opening"
                    | "cpp_opening"
                    | "c_body"
                    | "cpp_body"
                    | "c_audit"
                    | "cpp_audit"
                    | "c_closing"
                    | "cpp_closing"
            ) && !sub.is_empty()
            {
                observed.push((blk, sub.to_string()));
            }
        }
    }
    if let Some((first_blk, first_sub)) = observed.first() {
        for (blk, sub) in observed.iter().skip(1) {
            if sub != first_sub {
                report.push_error(
                    path,
                    None,
                    format!(
                        "Cross-block C/C++ subclass mismatch: Block {first_blk} declares \
                         '.{first_sub}' while Block {blk} declares '.{sub}'"
                    ),
                );
                break;
            }
        }
    }
}

/// Strips trailing Option A framed C/C++ rail markers (`// | ||`, `// =| ||`, `// ==| ||`).
fn strip_c_framed_rail(line: &str) -> Option<&str> {
    line.split_once("// ==| ||")
        .or_else(|| line.split_once("// =| ||"))
        .or_else(|| line.split_once("// | ||"))
        .map(|(left, _)| left)
}

/// Checks Option A (`143`-col) C/C++ files for clean, compiler-hoverable AST docstrings:
/// warns on rail-polluted `///`/`//!`, consecutive `/** ... */` split by `// | ||` rails,
/// `#ifndef`-detached macro docstrings, and Option A code lacking real AST doc markers.
fn audit_c_option_a_docstrings(
    path: &Path,
    text: &str,
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    let has_vault_hull = text.lines().any(|l| {
        crate::core::is_sovereign_vault_line(l, rules.vault_cols)
            && crate::core::strip_vault_comment_prefix(l).starts_with("+===")
    });
    if !has_vault_hull {
        return;
    }

    let lines: Vec<&str> = text.lines().collect();
    let mut prev_framed_javadoc = false;
    let mut in_multiline_doc = false;
    let mut multiline_is_file_doc = false;
    for (idx, &raw) in lines.iter().enumerate() {
        let line_no = idx + 1;
        if !in_multiline_doc && is_multiline_doc_window_open(raw) {
            if prev_framed_javadoc {
                report.push_warn(
                    path,
                    Some(line_no),
                    "Consecutive Option A `/** ... */` blocks separated by `// | ||` rails drop \
                     earlier lines in Clang/clangd hover; merge into one multi-line `/** ... */` \
                     window per declaration",
                );
            }
            in_multiline_doc = true;
            multiline_is_file_doc = raw.contains("@file") || raw.contains("@defgroup");
            prev_framed_javadoc = false;
            continue;
        }
        if in_multiline_doc {
            if raw.contains("@file") || raw.contains("@defgroup") {
                multiline_is_file_doc = true;
            }
            if raw.contains("*/") {
                in_multiline_doc = false;
                if !multiline_is_file_doc
                    && let (Some(&next1), Some(&next2)) = (lines.get(idx + 1), lines.get(idx + 2))
                {
                    let n1 = strip_c_framed_rail(next1).unwrap_or(next1).trim();
                    let n2 = strip_c_framed_rail(next2).unwrap_or(next2).trim();
                    if n1.starts_with("#ifndef ") && n2.starts_with("#define ") {
                        report.push_warn(
                            path,
                            Some(line_no),
                            "Docstring placed outside `#ifndef` detaches from `#define` in \
                             Doxygen/clangd; place `/** ... */` inside `#ifndef` directly above \
                             `#define`",
                        );
                    }
                }
                prev_framed_javadoc = true;
            }
            continue;
        }
        if crate::core::inspect_framed_code_line(raw, rules.vault_cols).is_none() {
            prev_framed_javadoc = false;
            continue;
        }
        let Some(left) = strip_c_framed_rail(raw) else {
            prev_framed_javadoc = false;
            continue;
        };
        let code_lane = left.trim();
        if rules.c_forbid_framed_line_doc
            && (code_lane.starts_with("///") || code_lane.starts_with("//!"))
        {
            report.push_warn(
                path,
                Some(line_no),
                "Option A framed `///`/`//!` docstring ingests trailing `// | ||` rail into \
                 Doxygen/clangd hover; close with `/** ... */` before the rail",
            );
            prev_framed_javadoc = false;
            continue;
        }
        let is_leading_javadoc = code_lane.starts_with("/**")
            && !code_lane.starts_with("/**<")
            && code_lane.ends_with("*/");
        if is_leading_javadoc {
            if prev_framed_javadoc {
                report.push_warn(
                    path,
                    Some(line_no),
                    "Consecutive Option A `/** ... */` lines separated by `// | ||` rails drop \
                     earlier lines in Clang/clangd hover; use room `DOC:` comments plus a single \
                     closed `/** ... */` per declaration",
                );
            }
            if !code_lane.contains("@file")
                && !code_lane.contains("@defgroup")
                && let (Some(&next1), Some(&next2)) = (lines.get(idx + 1), lines.get(idx + 2))
            {
                let n1 = strip_c_framed_rail(next1).unwrap_or(next1).trim();
                let n2 = strip_c_framed_rail(next2).unwrap_or(next2).trim();
                if n1.starts_with("#ifndef ") && n2.starts_with("#define ") {
                    report.push_warn(
                        path,
                        Some(line_no),
                        "Docstring placed outside `#ifndef` detaches from `#define` in \
                         Doxygen/clangd; place `/** ... */` inside `#ifndef` directly above \
                         `#define`",
                    );
                }
            }
            prev_framed_javadoc = true;
        } else {
            prev_framed_javadoc = false;
        }
    }

    let has_substantive_code = extract_code_lines(text).into_iter().any(|(_, code)| {
        let t = code.trim();
        !t.is_empty()
            && !t.starts_with("#ifndef")
            && !t.starts_with("#ifdef")
            && !t.starts_with("#endif")
            && !t.starts_with("#else")
            && !t.starts_with("#elif")
            && !t.starts_with("#include")
            && !t.starts_with("#pragma")
            && !t.starts_with("extern \"C\"")
            && t != "{"
            && t != "}"
    });
    let has_real_ast_doc = rules
        .c_ast_doc_markers
        .iter()
        .any(|m| text.contains(m.as_str()));
    if has_substantive_code && !has_real_ast_doc {
        report.push_warn(
            path,
            None,
            "Option A C/C++ file has code declarations but no real AST docstrings (`/**`, `/*!`, \
             or `/**<`); Block 1 `@role` is not hoverable code documentation",
        );
    }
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

    #[test]
    fn test_c_src_sec2_skips_zero_byte_placeholder_headers_only() {
        let rules = RuleSet::builtin_rev5();
        for stub in ["bedrock/prelude/bits.h", "bedrock/prelude/order.hpp"] {
            let mut r = CheckReport::default();
            audit_c_content_with_rules(Path::new(stub), b"", &rules, &mut r);
            assert_eq!(r.verdict(), T4Verdict::Proceed, "{stub}: {:?}", r.issues);
            assert!(r.issues.is_empty(), "{stub}: {:?}", r.issues);
            assert!(
                r.traces
                    .iter()
                    .any(|t| t.contains("0:AWAIT staged 0-byte placeholder header skipped")),
                "{stub}: expected c-stub trace, got {:?}",
                r.traces
            );
        }
        let mut r_c = CheckReport::default();
        audit_c_content_with_rules(Path::new("bedrock/empty.c"), b"", &rules, &mut r_c);
        assert_eq!(r_c.verdict(), T4Verdict::Rollback);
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

    #[test]
    fn test_c_src_sec3_invariants_option_a_docstring_advisories_and_clean_template() {
        let rules = RuleSet::builtin_rev5();
        let cap = format!("// +{}+{}+", "=".repeat(118), "=".repeat(19));
        let framed = |src: &str, tag: &str| -> String {
            format!("{src:<117}// | || {tag:<16}||")
        };

        for (fname, src) in [
            ("opening_block.h", include_str!("../../../../../../templates/c/opening_block.h")),
            ("opening_block.c", include_str!("../../../../../../templates/c/opening_block.c")),
            ("opening_block.hpp", include_str!("../../../../../../templates/c/opening_block.hpp")),
            ("opening_block.cpp", include_str!("../../../../../../templates/c/opening_block.cpp")),
            ("body_block.h", include_str!("../../../../../../templates/c/body_block.h")),
            ("body_block.c", include_str!("../../../../../../templates/c/body_block.c")),
            ("body_block.hpp", include_str!("../../../../../../templates/c/body_block.hpp")),
            ("body_block.cpp", include_str!("../../../../../../templates/c/body_block.cpp")),
            ("audit_block.h", include_str!("../../../../../../templates/c/audit_block.h")),
            ("audit_block.c", include_str!("../../../../../../templates/c/audit_block.c")),
            ("audit_block.hpp", include_str!("../../../../../../templates/c/audit_block.hpp")),
            ("audit_block.cpp", include_str!("../../../../../../templates/c/audit_block.cpp")),
            ("closing_block.h", include_str!("../../../../../../templates/c/closing_block.h")),
            ("closing_block.c", include_str!("../../../../../../templates/c/closing_block.c")),
            ("closing_block.hpp", include_str!("../../../../../../templates/c/closing_block.hpp")),
            ("closing_block.cpp", include_str!("../../../../../../templates/c/closing_block.cpp")),
        ] {
            let mut r_tmpl = CheckReport::default();
            audit_c_option_a_docstrings(Path::new(fname), src, &rules, &mut r_tmpl);
            assert_eq!(
                r_tmpl.warning_count(),
                0,
                "c/{fname} must emit 0 docstring advisories: {:?}",
                r_tmpl.issues
            );
        }

        let valid_hpp = "/*\nBLOCK 1:\n@role Native C++ Header\nBLOCK 2:\n*/\n\
                         #ifndef NATIVE_PROBE_HPP\n#define NATIVE_PROBE_HPP\n\
                         namespace omnicode::probe {\n/** @brief Probe rev. */\n\
                         inline constexpr unsigned kRev = 5U;\n/* BLOCK 3: */\n\
                         /* BLOCK 4:\nBLOCK 5: */\n}\n#endif\n";
        let mut r_hpp = CheckReport::default();
        audit_c_content_with_rules(
            Path::new("bedrock/probe.hpp"),
            valid_hpp.as_bytes(),
            &rules,
            &mut r_hpp,
        );
        assert_eq!(r_hpp.verdict(), T4Verdict::Proceed, "{:?}", r_hpp.issues);
        assert_eq!(
            r_hpp.warning_count(),
            0,
            "native .hpp must not require extern C: {:?}",
            r_hpp.issues
        );

        let bad_hpp = "/* BLOCK 1:\n@role Unguarded C++\nBLOCK 2:\n*/\n\
                       using namespace std;\n/* BLOCK 3:\nBLOCK 4:\nBLOCK 5: */\n";
        let mut r_bhpp = CheckReport::default();
        audit_c_content_with_rules(
            Path::new("noguard.hpp"),
            bad_hpp.as_bytes(),
            &rules,
            &mut r_bhpp,
        );
        assert_eq!(r_bhpp.verdict(), T4Verdict::Rollback);
        assert!(r_bhpp.issues.iter().any(|i| i.message.contains("using namespace")));

        let polluted = format!(
            "{cap}\n{}\n{}\n{cap}\n",
            framed("/// @brief Polluted line doc.", "[O.4] DOC_1"),
            framed("int x = 1;", "[O.4] X")
        );
        let mut r_poll = CheckReport::default();
        audit_c_option_a_docstrings(Path::new("polluted.h"), &polluted, &rules, &mut r_poll);
        assert!(
            r_poll
                .issues
                .iter()
                .any(|i| i.severity == Severity::Warn && i.message.contains("ingests trailing")),
            "expected rail-pollution warning, got {:?}",
            r_poll.issues
        );

        let stacked = format!(
            "{cap}\n{}\n{}\n{}\n{cap}\n",
            framed("/** @brief First line. */", "[B.1] DOC_1"),
            framed("/** @param x Second line. */", "[B.1] DOC_2"),
            framed("int f(int x);", "[B.1] FN")
        );
        let mut r_stack = CheckReport::default();
        audit_c_option_a_docstrings(Path::new("stacked.h"), &stacked, &rules, &mut r_stack);
        assert!(
            r_stack.issues.iter().any(|i| {
                i.severity == Severity::Warn && i.message.contains("Consecutive Option A")
            }),
            "expected consecutive-javadoc warning, got {:?}",
            r_stack.issues
        );

        let detached = format!(
            "{cap}\n{}\n{}\n{}\n{}\n{cap}\n",
            framed("/** @brief Detached cap doc. */", "[O.4] DOC_CAP"),
            framed("#ifndef DEMO_CAP", "[O.4] IF_CAP"),
            framed("#define DEMO_CAP 64", "[O.4] DEF_CAP"),
            framed("#endif", "[O.4] END_CAP")
        );
        let mut r_det = CheckReport::default();
        audit_c_option_a_docstrings(Path::new("detached.h"), &detached, &rules, &mut r_det);
        assert!(
            r_det
                .issues
                .iter()
                .any(|i| i.severity == Severity::Warn && i.message.contains("outside `#ifndef`")),
            "expected detached-macro warning, got {:?}",
            r_det.issues
        );

        let no_ast = format!(
            "{cap}\n// || | @role Metadata only | || [M.4] ROLE        ||\n{}\n{cap}\n",
            framed("#define DEMO_ONLY 1", "[O.3] DEF")
        );
        let mut r_noast = CheckReport::default();
        audit_c_option_a_docstrings(Path::new("no_ast.h"), &no_ast, &rules, &mut r_noast);
        assert!(
            r_noast.issues.iter().any(|i| {
                i.severity == Severity::Warn && i.message.contains("no real AST docstrings")
            }),
            "expected missing AST docstring warning, got {:?}",
            r_noast.issues
        );
    }

    #[test]
    fn test_c_src_sec3_full_5block_templates_multiline_doc_span_zero_errors() {
        let rules = RuleSet::builtin_rev5();
        let placeholder_seal = concat!(
            "OMNI-SEAL-V2:<O|C>:<24-HEX-HMAC96>:<48-HEX-CAPSULE>",
            "                                     "
        );
        let synth_seal = concat!(
            "OMNI-SEAL-V2:O:0123456789abcdef01234567:",
            "0123456789abcdef0123456789abcdef0123456789abcdef"
        );
        assert_eq!(placeholder_seal.len(), synth_seal.len());

        let families: [(&str, [&str; 5]); 5] = [
            (
                "bedrock/omni_template.h",
                [
                    include_str!("../../../../../../templates/c/metadata_block.h"),
                    include_str!("../../../../../../templates/c/opening_block.h"),
                    include_str!("../../../../../../templates/c/body_block.h"),
                    include_str!("../../../../../../templates/c/audit_block.h"),
                    include_str!("../../../../../../templates/c/closing_block.h"),
                ],
            ),
            (
                "bedrock/omni_sub_orch.h",
                [
                    include_str!("../../../../../../templates/c/metadata_block.h"),
                    include_str!("../../../../../../templates/c/opening_block_sub_orchestrator.h"),
                    include_str!("../../../../../../templates/c/body_block_sub_orchestrator.h"),
                    include_str!("../../../../../../templates/c/audit_block_sub_orchestrator.h"),
                    include_str!("../../../../../../templates/c/closing_block_sub_orchestrator.h"),
                ],
            ),
            (
                "bedrock/omni_template.c",
                [
                    include_str!("../../../../../../templates/c/metadata_block.c"),
                    include_str!("../../../../../../templates/c/opening_block.c"),
                    include_str!("../../../../../../templates/c/body_block.c"),
                    include_str!("../../../../../../templates/c/audit_block.c"),
                    include_str!("../../../../../../templates/c/closing_block.c"),
                ],
            ),
            (
                "bedrock/omni_template.hpp",
                [
                    include_str!("../../../../../../templates/c/metadata_block.hpp"),
                    include_str!("../../../../../../templates/c/opening_block.hpp"),
                    include_str!("../../../../../../templates/c/body_block.hpp"),
                    include_str!("../../../../../../templates/c/audit_block.hpp"),
                    include_str!("../../../../../../templates/c/closing_block.hpp"),
                ],
            ),
            (
                "bedrock/omni_template.cpp",
                [
                    include_str!("../../../../../../templates/c/metadata_block.cpp"),
                    include_str!("../../../../../../templates/c/opening_block.cpp"),
                    include_str!("../../../../../../templates/c/body_block.cpp"),
                    include_str!("../../../../../../templates/c/audit_block.cpp"),
                    include_str!("../../../../../../templates/c/closing_block.cpp"),
                ],
            ),
        ];

        for (fname, blocks) in families {
            let full = blocks
                .concat()
                .replace("<YYYY-MM-DD>", "2026-12-05  ")
                .replace(
                    "@scripture_kjv <Book Chapter:Verse>",
                    "@scripture_kjv Proverbs 22:28      ",
                )
                .replace(
                    "@scripture_web <Book Chapter:Verse>",
                    "@scripture_web Proverbs 24:3       ",
                )
                .replace(
                    "<Book Chapter:Verse> (<open:WEB|close:KJV>) [<THIRD_COORD>]",
                    "Matthew 20:13 (open:WEB) [C97.242]                         ",
                )
                .replace(placeholder_seal, synth_seal);
            let mut rep = CheckReport::default();
            audit_c_content_with_rules(Path::new(fname), full.as_bytes(), &rules, &mut rep);
            let non_crypto_errs: Vec<_> = rep
                .issues
                .iter()
                .filter(|i| {
                    i.severity == Severity::Error && !i.message.contains("OMNI-SEAL-V2 HMAC-96")
                })
                .collect();
            assert!(
                non_crypto_errs.is_empty(),
                "{fname} must emit 0 structural/geometry errors across all 5 blocks: {:?}",
                non_crypto_errs
            );
            assert_eq!(
                rep.warning_count(),
                0,
                "{fname} must emit 0 warnings across all 5 Option A blocks: {:?}",
                rep.issues
            );
            assert_eq!(rep.opening_standard, 1, "{fname} Block 2 standard");
            assert_eq!(rep.body_standard, 1, "{fname} Block 3 standard");
            assert_eq!(rep.audit_standard, 1, "{fname} Block 4 v0.2.0 living template standard");
            assert_eq!(rep.closing_standard, 1, "{fname} Block 5 v0.2.0 living template standard");
        }
    }

    #[test]
    fn test_c_src_sec3_block_unit_all_24_templates_and_v013_outdated() {
        let rules = RuleSet::builtin_rev5();
        let tmpls: [(&str, &str); 24] = [
            (
                "validator/templates/c/metadata_block.h",
                include_str!("../../../../../../templates/c/metadata_block.h"),
            ),
            (
                "validator/templates/c/opening_block.h",
                include_str!("../../../../../../templates/c/opening_block.h"),
            ),
            (
                "validator/templates/c/body_block.h",
                include_str!("../../../../../../templates/c/body_block.h"),
            ),
            (
                "validator/templates/c/audit_block.h",
                include_str!("../../../../../../templates/c/audit_block.h"),
            ),
            (
                "validator/templates/c/closing_block.h",
                include_str!("../../../../../../templates/c/closing_block.h"),
            ),
            (
                "validator/templates/c/opening_block_sub_orchestrator.h",
                include_str!("../../../../../../templates/c/opening_block_sub_orchestrator.h"),
            ),
            (
                "validator/templates/c/body_block_sub_orchestrator.h",
                include_str!("../../../../../../templates/c/body_block_sub_orchestrator.h"),
            ),
            (
                "validator/templates/c/audit_block_sub_orchestrator.h",
                include_str!("../../../../../../templates/c/audit_block_sub_orchestrator.h"),
            ),
            (
                "validator/templates/c/closing_block_sub_orchestrator.h",
                include_str!("../../../../../../templates/c/closing_block_sub_orchestrator.h"),
            ),
            (
                "validator/templates/c/metadata_block.c",
                include_str!("../../../../../../templates/c/metadata_block.c"),
            ),
            (
                "validator/templates/c/opening_block.c",
                include_str!("../../../../../../templates/c/opening_block.c"),
            ),
            (
                "validator/templates/c/body_block.c",
                include_str!("../../../../../../templates/c/body_block.c"),
            ),
            (
                "validator/templates/c/audit_block.c",
                include_str!("../../../../../../templates/c/audit_block.c"),
            ),
            (
                "validator/templates/c/closing_block.c",
                include_str!("../../../../../../templates/c/closing_block.c"),
            ),
            (
                "validator/templates/c/metadata_block.hpp",
                include_str!("../../../../../../templates/c/metadata_block.hpp"),
            ),
            (
                "validator/templates/c/opening_block.hpp",
                include_str!("../../../../../../templates/c/opening_block.hpp"),
            ),
            (
                "validator/templates/c/body_block.hpp",
                include_str!("../../../../../../templates/c/body_block.hpp"),
            ),
            (
                "validator/templates/c/audit_block.hpp",
                include_str!("../../../../../../templates/c/audit_block.hpp"),
            ),
            (
                "validator/templates/c/closing_block.hpp",
                include_str!("../../../../../../templates/c/closing_block.hpp"),
            ),
            (
                "validator/templates/c/metadata_block.cpp",
                include_str!("../../../../../../templates/c/metadata_block.cpp"),
            ),
            (
                "validator/templates/c/opening_block.cpp",
                include_str!("../../../../../../templates/c/opening_block.cpp"),
            ),
            (
                "validator/templates/c/body_block.cpp",
                include_str!("../../../../../../templates/c/body_block.cpp"),
            ),
            (
                "validator/templates/c/audit_block.cpp",
                include_str!("../../../../../../templates/c/audit_block.cpp"),
            ),
            (
                "validator/templates/c/closing_block.cpp",
                include_str!("../../../../../../templates/c/closing_block.cpp"),
            ),
        ];
        for (rel, src) in tmpls {
            let mut rep = CheckReport::default();
            audit_c_content_scoped(
                Path::new(rel),
                src.as_bytes(),
                &rules,
                ScopeMode::Auto,
                &mut rep,
            );
            assert_eq!(rep.error_count(), 0, "{rel} BlockUnit errors: {:?}", rep.issues);
            assert_eq!(rep.warning_count(), 0, "{rel} BlockUnit warnings: {:?}", rep.issues);
            let total_std = rep.metadata_standard
                + rep.opening_standard
                + rep.body_standard
                + rep.audit_standard
                + rep.closing_standard;
            assert_eq!(total_std, 1, "{rel} must grade +1:STANDARD in BlockUnit mode");
        }

        // Legacy v0.1.3 C header degrades cleanly to -1:OUTDATED with 0 errors (+1:PROCEED).
        let legacy_h = [
            "/* BLOCK 1:",
            "@project OmniCode",
            "@file include/bedrock/legacy.h",
            "@id omnicode.track0.legacy",
            "@role Legacy v0.1.3 Header",
            "@created 2026-11-21",
            "@updated 2026-11-21",
            "BLOCK 2: */",
            "#ifndef OMNI_LEGACY_H",
            "#define OMNI_LEGACY_H",
            "#ifdef __cplusplus",
            "extern \"C\" {",
            "#endif",
            "/* @intake_posture class=c_header | zero_heap=true",
            "BLOCK 3:",
            "@body_contract class=c_header | archetype=operational",
            "BLOCK 4:",
            "@audit_contract class=c_header | archetype=c_header_abi",
            "BLOCK 5:",
            "@closing_contract class=c_header | archetype=operational | role=atomic_trit_leaf_2 */",
            "#ifdef __cplusplus",
            "}",
            "#endif",
            "#endif",
        ]
        .join("\n");
        let mut r_leg = CheckReport::default();
        audit_c_content_scoped(
            Path::new("include/bedrock/legacy.h"),
            legacy_h.as_bytes(),
            &rules,
            ScopeMode::Auto,
            &mut r_leg,
        );
        assert_eq!(r_leg.verdict(), T4Verdict::Proceed, "{:?}", r_leg.issues);
        assert_eq!(r_leg.error_count(), 0, "{:?}", r_leg.issues);
        assert!(
            r_leg.opening_outdated >= 1 || r_leg.metadata_outdated >= 1,
            "v0.1.3 C header must classify -1:OUTDATED"
        );

        // Cross-block dotted subclass mismatch & unbounded v0.2.0 M.2/Block-5 tags must fail.
        let bad_cat = [
            "/* BLOCK 1:",
            "@project OmniCode",
            "@file include/bedrock/prelude/base.h",
            "@id omnicode.track0.prelude.base",
            "@role Common Base",
            "@archetype bedrock_base | atomic_trit_leaf_2",
            "@metadata_contract archetype=c_metadata.base | no_leak=true | schema_tier=standard",
            "BLOCK 2: */",
            "#ifndef OMNI_BASE_BAD_H",
            "#define OMNI_BASE_BAD_H",
            "#ifdef __cplusplus",
            "extern \"C\" {",
            "#endif",
            "/* @intake_posture class=c_opening.base | zero_heap=true",
            "BLOCK 3:",
            "@body_contract class=c_body.header | archetype=common_foundation",
            "BLOCK 4:",
            "@audit_contract class=c_audit.base | archetype=c_base_abi",
            "BLOCK 5:",
            "@closing_contract class=c_closing.base | archetype=c_closing_port | \
             role=atomic_trit_leaf_2 */",
            "#ifdef __cplusplus",
            "}",
            "#endif",
            "#endif",
        ]
        .join("\n");
        let mut r_bad = CheckReport::default();
        audit_c_content_scoped(
            Path::new("include/bedrock/prelude/base.h"),
            bad_cat.as_bytes(),
            &rules,
            ScopeMode::Auto,
            &mut r_bad,
        );
        assert_eq!(r_bad.verdict(), T4Verdict::Rollback);
        assert!(r_bad.issues.iter().any(|i| i.message.contains("unbounded C/C++ token")));
        assert!(r_bad.issues.iter().any(|i| i.message.contains("unknown v0.2.0 C/C++ role")));
        assert!(r_bad.issues.iter().any(|i| i.message.contains("Cross-block C/C++ subclass")));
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
