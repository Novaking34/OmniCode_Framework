// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Go Source Auditor: 5-Block Framing, [80, 100] Rulers, 0-Deps & No CGO )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/go_src.rs
// @id            omnicode.track7.validator.omnicheck.auditors.go_src
// @layer         Track 7: Automated Toolchain - Go Source & Module Hygiene Auditor
// @archetype     operational | go_source_auditor
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-27
// @updated       2026-11-27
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

use crate::auditors::audit::audit_audit_with_rules;
use crate::auditors::body::audit_body_with_rules;
use crate::auditors::closing::audit_closing_with_rules;
use crate::auditors::metadata::{MetadataFileKind, audit_metadata_with_rules};
use crate::auditors::opening::{
    audit_opening_with_rules, scan_go_import_line, strip_c_comments_on_line,
};
use crate::core::{CheckReport, T4Verdict, audit_common_hygiene_with_rules};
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

/// Audits a `go.mod` manifest against 5-Block framing, `go_min_version`, and caps.
///
/// Enforces Rev 5 5-Block framing (`BLOCK 1..5`), Option A `[80, 100]` / `143`
/// bounds, printable ASCII, zero hard tabs, `module` + `go <ver>` declarations,
/// minimum Go version compliance, and zero `require`/`replace` directives when
/// `rules.go_max_external_deps == 0`.
pub fn audit_go_mod_content_with_rules(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    report.items_checked += 1;
    let Some(text) = audit_common_hygiene_with_rules(path, raw, true, rules, report) else {
        return;
    };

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

    if !has_go_doc_comment(&text, &rules.go_doc_prefixes) {
        report.push_warn(
            path,
            None,
            "go.mod contains no explanatory Go comments (`// ...`)",
        );
    }

    audit_metadata_with_rules(path, &text, MetadataFileKind::Go, rules, report);
    audit_opening_with_rules(path, &text, MetadataFileKind::Go, rules, report);
    audit_body_with_rules(path, &text, MetadataFileKind::Go, rules, report);
    audit_audit_with_rules(path, &text, MetadataFileKind::Go, rules, report);
    audit_closing_with_rules(path, &text, MetadataFileKind::Go, rules, report);

    report.push_trace(
        "go-src",
        path,
        format!(
            "{} lines; 5-Block go.mod, min_go={}, zero_deps={}",
            text.lines().count(),
            rules.go_min_version,
            rules.go_max_external_deps == 0
        ),
    );
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.3: Primary Go Source Hygiene, Pure-Go & 5-Block Pass
// -----------------------------------------------------------------------------

/// Audits Go `.go` source files (and `go.mod` manifests) using [`RuleSet`].
///
/// ### For Everyday Builders & Non-Programmers
/// Checks Go files for plain ASCII, Option A 5-Block walls, safe line widths,
/// GoDoc explanations, zero third-party dependencies, and zero CGO calls.
///
/// ### For Systems Programmers & Future API Consumers
/// Delegates `go.mod` paths to [`audit_go_mod_content_with_rules`]; for `.go`
/// files runs [`audit_common_hygiene_with_rules`], scans `import` forms outside
/// comments, verifies `go_doc_prefixes`, and invokes Block `1..5` auditors.
pub fn audit_go_content_with_rules(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    if path.file_name().and_then(|n| n.to_str()) == Some("go.mod") {
        audit_go_mod_content_with_rules(path, raw, rules, report);
        return;
    }

    report.items_checked += 1;
    let Some(text) = audit_common_hygiene_with_rules(path, raw, true, rules, report) else {
        return;
    };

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

    audit_metadata_with_rules(path, &text, MetadataFileKind::Go, rules, report);
    audit_opening_with_rules(path, &text, MetadataFileKind::Go, rules, report);
    audit_body_with_rules(path, &text, MetadataFileKind::Go, rules, report);
    audit_audit_with_rules(path, &text, MetadataFileKind::Go, rules, report);
    audit_closing_with_rules(path, &text, MetadataFileKind::Go, rules, report);

    report.push_trace(
        "go-src",
        path,
        format!(
            "{} lines; 5-Block, <={} cols, pure_go={}, zero_deps={}",
            text.lines().count(),
            rules.max_line_cols,
            rules.go_forbid_cgo,
            rules.go_max_external_deps == 0
        ),
    );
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
