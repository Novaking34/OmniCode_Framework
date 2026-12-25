// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Go Source Auditor: 5-Block Framing, [80, 100] Rulers, 0-Deps & No CGO )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/languages/traditional/go/mod.rs
// @id            omnicode.track7.validator.omnicheck.auditors.go_src
// @layer         Track 7: Automated Toolchain - Go Source & Module Hygiene Auditor
// @archetype     operational | go_source_auditor
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-27
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck`)
// @role          Audit Pure Zero-Dep Go 1.26 Modules & 5-Block Option A Sources
// @maturity      Rev 5 5-Block Hardened | Zero-Dep & Pure-Go Discipline Gate
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) bytes per audited `.go` or `go.mod` file
// @seams         in: core::audit_common_hygiene | out: track + cli go subcommand
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 7-bit printable ASCII and `<= 80` col `====` banners.
//                3. Enforces pure Go (`import "C"` forbidden when policy sets
//                   `go_forbid_cgo = true`) and zero third-party imports (`0`).
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Audits clean-room Go (`go.mod` and `.go`) files across Track seams for
//   Rev 5 5-Block framing, column ceilings, pure Go stdlib-only imports
//   (rejecting CGO and dotted external package domains), GoDoc advisory
//   comments, and `go.mod` version + zero-`require` enforcement.
//
//   ### For Everyday Builders & Non-Programmers:
//   Inspects Go files the same way `omnicheck` inspects Rust and C: plain
//   ASCII text, clean numbered 5-Block walls, comfortable line lengths,
//   clear explanatory comments, and zero hidden third-party downloads.
//
//   ### For Systems Programmers & Toolchain Architects:
//   Reuses `opening::strip_c_comments_on_line` and `opening::scan_go_import_line`
//   to isolate real Go `import` statements outside `//` and `/*...*/` comments,
//   paired with strict `go.mod` token validation against `RuleSet` Go rules.
// =============================================================================

//! Structural, pure-Go, and zero-dependency auditor for `.go` and `go.mod` files.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Core Hygiene, Opening Scanner & RuleSet Imports )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Standard Library & Crate Imports
// -----------------------------------------------------------------------------

use std::path::Path;

use crate::auditors::audit::audit_audit_scoped;
use crate::auditors::body::audit_body_scoped;
use crate::auditors::closing::audit_closing_scoped;
use crate::auditors::metadata::{MetadataFileKind, audit_metadata_scoped};
use crate::auditors::opening::audit_opening_scoped;
use crate::common::lex::{scan_go_import_line, strip_c_comments_on_line};
use crate::core::{
    AuditScope, CheckReport, ScopeMode, T4Verdict, audit_common_hygiene_scoped, detect_audit_scope,
};
use crate::rules::RuleSet;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Pure-Go Helpers, `go.mod` Validator & Primary `.go` Audit Pass )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Go Version, External Import & Doc Comment Helpers
// -----------------------------------------------------------------------------

/// Parses `"major.minor"` (or `"major.minor.patch"`) into `(major, minor)`.
pub fn parse_go_major_minor(ver: &str) -> Option<(u32, u32)> {
    let mut parts = ver.trim().split('.');
    let major = parts.next()?.parse::<u32>().ok()?;
    let minor = parts.next()?.parse::<u32>().ok()?;
    Some((major, minor))
}

/// Returns `true` when `import_path` designates an external third-party domain.
///
/// Standard-library and repository-local packages (`"fmt"`, `"os/exec"`,
/// `"omnicode/track7/infra/omni/..."`) contain no `.` in their first path
/// segment. Relative `"."`/`".."` paths are excluded from domain matching.
pub fn is_go_external_import(import_path: &str) -> bool {
    let first_seg = import_path.split('/').next().unwrap_or("");
    !first_seg.is_empty()
        && first_seg != "."
        && first_seg != ".."
        && first_seg.contains('.')
}

/// Returns `true` when `trimmed` is purely structural 5-Block scaffolding.
fn is_go_scaffold_comment(trimmed: &str) -> bool {
    let body = trimmed.trim_start_matches('/').trim();
    body.is_empty()
        || body.starts_with("====")
        || body.starts_with("----")
        || body.starts_with("BLOCK ")
        || body.starts_with("Sub-Assembly ")
        || body.starts_with('@')
        || body.starts_with('|')
        || (body.starts_with('(') && body.ends_with(')'))
}

/// Returns `true` when Go source contains explanatory prose or GoDoc comments.
fn has_go_doc_comment(text: &str, prefixes: &[String]) -> bool {
    for line in text.lines() {
        let trimmed = line.trim();
        if !prefixes.iter().any(|p| trimmed.starts_with(p.as_str())) {
            continue;
        }
        if !is_go_scaffold_comment(trimmed) {
            return true;
        }
    }
    false
}

/// Strips inline `//` comments from a single `go.mod` line.
fn strip_line_comment(line: &str) -> &str {
    match line.find("//") {
        Some(idx) => &line[..idx],
        None => line,
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Go Module (`go.mod`) Zero-Dependency Gate
// -----------------------------------------------------------------------------

/// Returns `true` when `path` is a `go.mod` manifest or a `*_gomod.go` template prefab.
pub fn is_go_mod_target(path: &Path) -> bool {
    let fname = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    if fname == "go.mod" {
        return true;
    }
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    stem.ends_with("_gomod")
}

/// Audits a `go.mod` manifest (or `*_gomod.go` template block) with explicit [`ScopeMode`].
pub fn audit_go_mod_content_scoped(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    scope_mode: ScopeMode,
    report: &mut CheckReport,
) {
    report.items_checked += 1;
    let raw_str = std::str::from_utf8(raw).unwrap_or("");
    let scope = detect_audit_scope(path, raw_str, scope_mode);
    let Some(text) = audit_common_hygiene_scoped(path, raw, true, rules, scope, report) else {
        return;
    };
    let scope = detect_audit_scope(path, &text, scope_mode);

    let mut saw_module = false;
    let mut go_ver_str: Option<String> = None;
    for (idx, line) in text.lines().enumerate() {
        let line_no = idx + 1;
        if line.contains('\t') {
            report.push_error(
                path,
                Some(line_no),
                "Hard tab character forbidden under 4-space Option A go.mod framing",
            );
        }
        let active = strip_line_comment(line).trim();
        if active.is_empty() {
            continue;
        }
        let mut tokens = active.split_whitespace();
        let Some(head) = tokens.next() else {
            continue;
        };
        if head == "module" && tokens.next().is_some() {
            saw_module = true;
        } else if head == "go" {
            if let Some(ver) = tokens.next() {
                go_ver_str = Some(ver.to_string());
            }
        } else if (head == "require"
            || head.starts_with("require(")
            || head == "replace"
            || head.starts_with("replace("))
            && rules.go_max_external_deps == 0
        {
            report.push_error(
                path,
                Some(line_no),
                format!("go.mod violates zero-external-dep law: '{head}' forbidden"),
            );
        }
    }

    if scope.has_block(2) {
        if !saw_module {
            report.push_error(path, None, "go.mod missing mandatory 'module <path>' line");
        }
        match go_ver_str.as_deref() {
            None => report.push_error(path, None, "go.mod missing mandatory 'go <ver>' directive"),
            Some(ver) => {
                let parsed = parse_go_major_minor(ver);
                let min_parsed = parse_go_major_minor(&rules.go_min_version);
                match (parsed, min_parsed) {
                    (Some(actual), Some(min_req)) if actual < min_req => report.push_error(
                        path,
                        None,
                        format!(
                            "go.mod Go version '{}' below policy minimum '{}'",
                            ver, rules.go_min_version
                        ),
                    ),
                    (None, _) => report.push_error(
                        path,
                        None,
                        format!("go.mod invalid Go version '{ver}'"),
                    ),
                    _ => {}
                }
            }
        }
    }

    if !has_go_doc_comment(&text, &rules.go_doc_prefixes) {
        report.push_warn(
            path,
            None,
            "go.mod contains no explanatory Go comments (`// ...`)",
        );
    }

    if scope.has_block(1) {
        audit_metadata_scoped(path, &text, MetadataFileKind::Go, rules, scope, report);
    }
    if scope.has_block(2) {
        audit_opening_scoped(path, &text, MetadataFileKind::Go, rules, scope, report);
    }
    if scope.has_block(3) {
        audit_body_scoped(path, &text, MetadataFileKind::Go, rules, scope, report);
    }
    if scope.has_block(4) {
        audit_audit_scoped(path, &text, MetadataFileKind::Go, rules, scope, report);
    }
    if scope.has_block(5) {
        audit_closing_scoped(path, &text, MetadataFileKind::Go, rules, scope, report);
    }
    if matches!(scope, AuditScope::WholeFile) {
        audit_go_cross_block_subclass_coherence(path, &text, report);
    }

    let scope_tag = match scope {
        AuditScope::WholeFile => "whole",
        AuditScope::BlockUnit { .. } => "block",
    };
    report.push_trace(
        "go-src",
        path,
        format!(
            "{} lines; 5-Block go.mod, min_go={}, zero_deps={}, scope={scope_tag}, mask=0x{:02X}",
            text.lines().count(),
            rules.go_min_version,
            rules.go_max_external_deps == 0,
            scope.present_mask()
        ),
    );
}

/// Audits a `go.mod` manifest against 5-Block framing, `go_min_version`, and caps.
pub fn audit_go_mod_content_with_rules(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    audit_go_mod_content_scoped(path, raw, rules, ScopeMode::Auto, report);
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.3: Primary Go Source Hygiene, Pure-Go & 5-Block Pass
// -----------------------------------------------------------------------------

/// Audits Go `.go` source files (and `go.mod` manifests) with explicit [`ScopeMode`].
pub fn audit_go_content_scoped(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    scope_mode: ScopeMode,
    report: &mut CheckReport,
) {
    if is_go_mod_target(path) {
        audit_go_mod_content_scoped(path, raw, rules, scope_mode, report);
        return;
    }

    report.items_checked += 1;
    let raw_str = std::str::from_utf8(raw).unwrap_or("");
    let scope = detect_audit_scope(path, raw_str, scope_mode);
    let Some(text) = audit_common_hygiene_scoped(path, raw, true, rules, scope, report) else {
        return;
    };
    let scope = detect_audit_scope(path, &text, scope_mode);

    let mut in_block_comment = false;
    let mut in_import_block = false;
    for (idx, line) in text.lines().enumerate() {
        let line_no = idx + 1;
        if line.contains('\t') {
            report.push_error(
                path,
                Some(line_no),
                "Hard tab character forbidden under 4-space Option A Go framing",
            );
        }
        let active = strip_c_comments_on_line(line, &mut in_block_comment);
        let (saw_cgo, saw_ext) = scan_go_import_line(&active, &mut in_import_block);
        if saw_cgo && rules.go_forbid_cgo {
            report.push_error(
                path,
                Some(line_no),
                "Go source forbids CGO ('import \"C\"') under pure-Go policy",
            );
        }
        if saw_ext && rules.go_max_external_deps == 0 {
            report.push_error(
                path,
                Some(line_no),
                "Go source violates zero-external-dep law (non-stdlib dotted import)",
            );
        }
    }

    if !has_go_doc_comment(&text, &rules.go_doc_prefixes) {
        report.push_warn(
            path,
            None,
            "Go source contains no explanatory GoDoc comments (`// ...`)",
        );
    }

    if scope.has_block(1) {
        audit_metadata_scoped(path, &text, MetadataFileKind::Go, rules, scope, report);
    }
    if scope.has_block(2) {
        audit_opening_scoped(path, &text, MetadataFileKind::Go, rules, scope, report);
    }
    if scope.has_block(3) {
        audit_body_scoped(path, &text, MetadataFileKind::Go, rules, scope, report);
    }
    if scope.has_block(4) {
        audit_audit_scoped(path, &text, MetadataFileKind::Go, rules, scope, report);
    }
    if scope.has_block(5) {
        audit_closing_scoped(path, &text, MetadataFileKind::Go, rules, scope, report);
    }
    if matches!(scope, AuditScope::WholeFile) {
        audit_go_cross_block_subclass_coherence(path, &text, report);
    }

    let scope_tag = match scope {
        AuditScope::WholeFile => "whole",
        AuditScope::BlockUnit { .. } => "block",
    };
    report.push_trace(
        "go-src",
        path,
        format!(
            "{} lines; 5-Block, <={} cols, pure_go={}, zero_deps={}, scope={scope_tag}, \
             mask=0x{:02X}",
            text.lines().count(),
            rules.max_line_cols,
            rules.go_forbid_cgo,
            rules.go_max_external_deps == 0,
            scope.present_mask()
        ),
    );
}

/// Audits Go `.go` source files (and `go.mod` manifests) using [`RuleSet`] and [`ScopeMode::Auto`].
pub fn audit_go_content_with_rules(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    audit_go_content_scoped(path, raw, rules, ScopeMode::Auto, report);
}

/// Verifies that dotted Go subclasses agree across Blocks 1..5 in whole-file audits.
fn audit_go_cross_block_subclass_coherence(path: &Path, text: &str, report: &mut CheckReport) {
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
                "go_metadata" | "go_opening" | "go_body" | "go_audit" | "go_closing"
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
                        "Cross-block Go subclass mismatch: Block {first_blk} declares \
                         '.{first_sub}' while Block {blk} declares '.{sub}'"
                    ),
                );
                break;
            }
        }
    }
}

/// Audits Go source or `go.mod` files using compiled Rev 5 defaults.
pub fn audit_go_content(path: &Path, raw: &[u8], report: &mut CheckReport) {
    let defaults = RuleSet::builtin_rev5();
    audit_go_content_with_rules(path, raw, &defaults, report);
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Internal Self-Audit Probe & Four-Section Ontological Unit Suite )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Internal Go Source Auditor Self-Audit Probe
// -----------------------------------------------------------------------------

/// Executes O(1) pure in-memory preflight checks for the Go source auditor.
///
/// Verifies clean 5-Block pure-Go code + clean `go.mod` proceed cleanly,
/// while CGO `import "C"`, dotted external imports, and `go.mod` `require`
/// return `Rollback`.
///
/// # Errors
/// Returns a static diagnostic string if Go auditor gates drift.
pub fn go_self_audit() -> Result<(), &'static str> {
    let valid_go = "// BLOCK 1:\n// @role Probe\n// BLOCK 2:\n\
                    // Package main probes omnicheck Go rules.\n\
                    package main\nimport \"fmt\"\n\
                    // BLOCK 3:\nfunc run() { fmt.Println(\"ok\") }\n\
                    // BLOCK 4:\n// BLOCK 5:\n";
    let mut ok = CheckReport::default();
    audit_go_content(Path::new("probe.go"), valid_go.as_bytes(), &mut ok);
    if ok.verdict() != T4Verdict::Proceed || !ok.issues.is_empty() || ok.traces.len() != 1 {
        return Err("go_src self-audit failed: valid pure Go rejected");
    }

    let cgo_go = "// BLOCK 1:\n// @role BadCgo\n// BLOCK 2:\n\
                  // Package bad uses CGO.\npackage main\nimport \"C\"\n\
                  // BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n";
    let mut bad_cgo = CheckReport::default();
    audit_go_content(Path::new("cgo.go"), cgo_go.as_bytes(), &mut bad_cgo);
    if bad_cgo.verdict() != T4Verdict::Rollback {
        return Err("go_src self-audit failed: import \"C\" escaped");
    }

    let ext_go = "// BLOCK 1:\n// @role BadExt\n// BLOCK 2:\n\
                  // Package bad uses external dep.\npackage main\n\
                  import \"github.com/pkg/errors\"\n\
                  // BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n";
    let mut bad_ext = CheckReport::default();
    audit_go_content(Path::new("ext.go"), ext_go.as_bytes(), &mut bad_ext);
    if bad_ext.verdict() != T4Verdict::Rollback {
        return Err("go_src self-audit failed: external dotted import escaped");
    }

    let valid_mod = "// BLOCK 1:\n// @role ModuleManifest\n// BLOCK 2:\n\
                     // Module omnicode/track7/infra/omni pins zero deps.\n\
                     module omnicode/track7/infra/omni\ngo 1.26.0\n\
                     // BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n";
    let mut mod_ok = CheckReport::default();
    audit_go_content(Path::new("go.mod"), valid_mod.as_bytes(), &mut mod_ok);
    if mod_ok.verdict() != T4Verdict::Proceed || !mod_ok.issues.is_empty() {
        return Err("go_src self-audit failed: clean 5-block go.mod rejected");
    }

    let mut bare_mod = CheckReport::default();
    audit_go_content(
        Path::new("go.mod"),
        b"module omnicode/track7/infra/omni\n\ngo 1.26.0\n",
        &mut bare_mod,
    );
    if bare_mod.verdict() != T4Verdict::Rollback {
        return Err("go_src self-audit failed: bare unframed go.mod escaped");
    }

    let req_mod = "// BLOCK 1:\n// BLOCK 2:\n// Doc.\n\
                   module x\ngo 1.26.0\nrequire github.com/foo/bar v1.0.0\n\
                   // BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n";
    let mut mod_bad = CheckReport::default();
    audit_go_content(Path::new("go.mod"), req_mod.as_bytes(), &mut mod_bad);
    if mod_bad.verdict() != T4Verdict::Rollback {
        return Err("go_src self-audit failed: go.mod require escaped");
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
    fn test_go_src_sec1_always_pass_pure_go_and_gomod() {
        let src = "// BLOCK 1:\n// @role Conductor\n// BLOCK 2:\n\
                   // Package main runs pure stdlib commands.\n\
                   package main\nimport (\n    \"fmt\"\n    \"os\"\n)\n\
                   // BLOCK 3:\nfunc main() { _, _ = fmt.Println(len(os.Args)) }\n\
                   // BLOCK 4:\n// BLOCK 5:\n";
        let mut r = CheckReport::default();
        audit_go_content(Path::new("cmd/omni/main.go"), src.as_bytes(), &mut r);
        assert_eq!(r.verdict(), T4Verdict::Proceed, "{:?}", r.issues);
        assert!(r.issues.is_empty());
        assert_eq!(r.traces.len(), 1);
        assert!(r.traces[0].contains("[TRACE] [go-src] cmd/omni/main.go:"));
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fault Inversion & Graceful Degradation)
    // -------------------------------------------------------------------------

    #[test]
    fn test_go_src_sec2_never_fail_rejects_cgo_external_tabs_and_old_gomod() {
        let cgo_src = "// BLOCK 1:\n// BLOCK 2:\n// Doc.\npackage p\n\
                       import \"C\"\n// BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n";
        let mut r1 = CheckReport::default();
        audit_go_content(Path::new("bad_cgo.go"), cgo_src.as_bytes(), &mut r1);
        assert_eq!(r1.verdict(), T4Verdict::Rollback);

        let ext_src = "// BLOCK 1:\n// BLOCK 2:\n// Doc.\npackage p\n\
                       import \"golang.org/x/sys\"\n\
                       // BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n";
        let mut r2 = CheckReport::default();
        audit_go_content(Path::new("bad_ext.go"), ext_src.as_bytes(), &mut r2);
        assert_eq!(r2.verdict(), T4Verdict::Rollback);

        let tab_src = "// BLOCK 1:\n// BLOCK 2:\n// Doc.\npackage p\n\
                       // BLOCK 3:\n\tfunc x() {}\n// BLOCK 4:\n// BLOCK 5:\n";
        let mut r3 = CheckReport::default();
        audit_go_content(Path::new("tab.go"), tab_src.as_bytes(), &mut r3);
        assert_eq!(r3.verdict(), T4Verdict::Rollback);

        let bare_mod = b"module x\n\ngo 1.26.0\n";
        let mut r4 = CheckReport::default();
        audit_go_content(Path::new("go.mod"), bare_mod, &mut r4);
        assert_eq!(r4.verdict(), T4Verdict::Rollback);

        let old_mod = b"// BLOCK 1:\n// BLOCK 2:\n// Doc.\nmodule x\ngo 1.21\n\
                        // BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n";
        let mut r5 = CheckReport::default();
        audit_go_content(Path::new("go.mod"), old_mod, &mut r5);
        assert_eq!(r5.verdict(), T4Verdict::Rollback);
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Comment Immunity & Missing-Doc Advisory)
    // -------------------------------------------------------------------------

    #[test]
    fn test_go_src_sec3_invariants_comment_immunity_and_godoc_warn() {
        let prose_mentions_cgo = "// BLOCK 1:\n// import \"C\" or github.com/x forbidden.\n\
                                  // BLOCK 2:\n// Package p is pure.\npackage p\n\
                                  // BLOCK 3:\nfunc f() {}\n// BLOCK 4:\n// BLOCK 5:\n";
        let mut r_clean = CheckReport::default();
        audit_go_content(
            Path::new("clean.go"),
            prose_mentions_cgo.as_bytes(),
            &mut r_clean,
        );
        assert_eq!(r_clean.verdict(), T4Verdict::Proceed, "{:?}", r_clean.issues);
        assert!(r_clean.issues.is_empty());

        let nodoc = "// BLOCK 1:\n// BLOCK 2:\npackage p\n\
                     // BLOCK 3:\nfunc f() {}\n// BLOCK 4:\n// BLOCK 5:\n";
        let mut r_warn = CheckReport::default();
        audit_go_content(Path::new("nodoc.go"), nodoc.as_bytes(), &mut r_warn);
        assert_eq!(r_warn.verdict(), T4Verdict::Proceed);
        assert_eq!(r_warn.issues.len(), 1);
        assert_eq!(r_warn.issues[0].severity, Severity::Warn);
    }

    #[test]
    fn test_go_src_sec3_v020_templates_whole_file_and_subclass_coherence() {
        let rules = RuleSet::builtin_rev5();
        let meta = include_str!("../../../../../../templates/go/metadata_block.go");
        let suites: [(&str, &str, [&str; 4]); 3] = [
            (
                "pkg_block.go",
                "pkg",
                [
                    include_str!("../../../../../../templates/go/opening_block.go"),
                    include_str!("../../../../../../templates/go/body_block.go"),
                    include_str!("../../../../../../templates/go/audit_block.go"),
                    include_str!("../../../../../../templates/go/closing_block.go"),
                ],
            ),
            (
                "block_gomod.go",
                "gomod",
                [
                    include_str!("../../../../../../templates/go/opening_block_gomod.go"),
                    include_str!("../../../../../../templates/go/body_block_gomod.go"),
                    include_str!("../../../../../../templates/go/audit_block_gomod.go"),
                    include_str!("../../../../../../templates/go/closing_block_gomod.go"),
                ],
            ),
            (
                "block_cmd.go",
                "cmd",
                [
                    include_str!("../../../../../../templates/go/opening_block_cmd.go"),
                    include_str!("../../../../../../templates/go/body_block_cmd.go"),
                    include_str!("../../../../../../templates/go/audit_block_cmd.go"),
                    include_str!("../../../../../../templates/go/closing_block_cmd.go"),
                ],
            ),
        ];
        let placeholder_seal = concat!(
            "OMNI-SEAL-V2:<O|C>:<24-HEX-HMAC96>:<48-HEX-CAPSULE>",
            "                                     "
        );
        let synth_seal = concat!(
            "OMNI-SEAL-V2:O:0123456789abcdef01234567:",
            "0123456789abcdef0123456789abcdef0123456789abcdef"
        );
        for (name, sub, rest) in suites {
            let mut full = meta
                .replace("<YYYY-MM-DD>", "2026-12-24  ")
                .replace(
                    "@scripture_kjv <Book Chapter:Verse>",
                    "@scripture_kjv Proverbs 22:28      ",
                )
                .replace(
                    "@scripture_web <Book Chapter:Verse>",
                    "@scripture_web Proverbs 24:3       ",
                )
                .replace(placeholder_seal, synth_seal);
            let dom = match sub {
                "gomod" => "workspace",
                "cmd" => "cli",
                _ => "toolchain",
            };
            if sub != "pkg" {
                let target_a = format!(
                    "archetype=go_metadata.{sub} | modules=10 | tags=24 | seal=V2 | no_leak=true"
                );
                let old_a = concat!(
                    "archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true",
                    "                  :",
                );
                let pad_a = old_a.len() - 1 - target_a.len();
                full = full.replace(old_a, &format!("{target_a}{}:", " ".repeat(pad_a)));
                let target_t = format!(
                    "domain:{dom} class:go_metadata.{sub} schema_tier:template_schema"
                );
                let old_t = concat!(
                    "domain:toolchain class:go_metadata.pkg schema_tier:template_schema",
                    "                               |",
                );
                let pad_t = old_t.len() - 1 - target_t.len();
                full = full.replace(old_t, &format!("{target_t}{}|", " ".repeat(pad_t)));
            }
            for blk in rest {
                full.push('\n');
                full.push_str(&blk.replace(
                    "<Book Chapter:Verse> (<open:WEB|close:KJV>) [<THIRD_COORD>]",
                    "Matthew 20:13 (open:WEB) [C97.242]                         ",
                ));
            }
            let tpl_path = format!("validator/templates/go/{name}");
            let mut r = CheckReport::default();
            audit_go_content_scoped(
                Path::new(&tpl_path),
                full.as_bytes(),
                &rules,
                ScopeMode::Whole,
                &mut r,
            );
            let non_crypto_errs: Vec<_> = r
                .issues
                .iter()
                .filter(|i| {
                    i.severity == Severity::Error && !i.message.contains("OMNI-SEAL-V2 HMAC-96")
                })
                .collect();
            assert!(
                non_crypto_errs.is_empty(),
                "{name} WholeFile errors: {non_crypto_errs:?}"
            );
        }

        let mismatched = format!(
            "{}\n{}\n{}\n{}\n{}",
            meta,
            include_str!("../../../../../../templates/go/opening_block_cmd.go"),
            include_str!("../../../../../../templates/go/body_block.go"),
            include_str!("../../../../../../templates/go/audit_block.go"),
            include_str!("../../../../../../templates/go/closing_block.go"),
        );
        let mut r_bad = CheckReport::default();
        audit_go_content_scoped(
            Path::new("mismatch.go"),
            mismatched.as_bytes(),
            &rules,
            ScopeMode::Whole,
            &mut r_bad,
        );
        assert!(
            r_bad.error_count() > 0,
            "mixed go subclasses (pkg vs cmd) must fail cross-block coherence"
        );
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (System Integration & Epilogue Readiness)
    // -------------------------------------------------------------------------

    #[test]
    fn test_go_src_sec4_emergence_self_audit_and_readiness() {
        assert!(go_self_audit().is_ok());
        assert!(is_go_auditor_ready());
        assert_eq!(go_auditor_status(), "READY");
        assert_eq!(
            GO_AUDITOR_ID,
            "omnicode.track7.validator.omnicheck.auditors.go_src"
        );
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe, Status Handshake & Go Auditor Seal )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe & Status Handshake
// -----------------------------------------------------------------------------

/// Returns `true` when the Go source auditor passes [`go_self_audit`].
pub fn is_go_auditor_ready() -> bool {
    go_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for Track 7 auditor health checks.
pub fn go_auditor_status() -> &'static str {
    if is_go_auditor_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 5.2: Canonical Go Source Auditor Identity Seal
// -----------------------------------------------------------------------------

/// Canonical identifier for the Go source and module structural auditor.
pub const GO_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.go_src";
