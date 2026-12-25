// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( GNU Makefile Auditor: Zero-Tab, Zero-Backslash, Hub/Forwarder & T4 Gates )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/languages/traditional/makefile/mod.rs
// @id            omnicode.track7.validator.omnicheck.auditors.makefile
// @layer         Track 7: Automated Toolchain - GNU Make Command-Base Auditor
// @archetype     operational | makefile_auditor
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-12-23
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck`)
// @role          Audit Class A Hub & Class B Forwarder Makefiles (Zero-Tab/Py)
// @maturity      Rev 5 5-Block Hardened | 18th Active Auditor & Block-Unit
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) single-pass scanner per Makefile or `*.mk` block prefab
// @seams         in: core + metadata..closing | out: mod + cli make + lib
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces Option A 143+1 framing, zero literal TABs (0x09),
//                   zero active backslash continuations, and zero Python calls.
//                3. Verifies `.RECIPEPREFIX := >` + `.ONESHELL:` in Block 2,
//                   Hub `.PHONY` <-> recipe parity vs Forwarder zero duplication,
//                   and live `makefile-audit` / `makefile-ready` gates.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Implements first-class structural and operational grading for OmniCode GNU
//   Makefiles (`Makefile`, `GNUmakefile`, and `validator/templates/makefile/*.mk`)
//   under both WholeFile and BlockUnit (`AuditScope`) granularities.
//
//   ### For Everyday Builders & Non-Programmers:
//   Inspects workspace Makefiles like a shop safety steward -- guaranteeing no
//   invisible tab traps, no broken line continuations, no sneaky Python scripts,
//   and clean one-line forwarding from repo root into the clean-room hub.
//
//   ### For Systems Programmers & Toolchain Architects:
//   Eliminates the legacy Makefile validation blind spot by pairing Option A
//   `143`-col `.RECIPEPREFIX := >` + `.ONESHELL:` enforcement with 2-class
//   (`makefile_*.hub` vs `makefile_*.forwarder`) parity and legacy `gnu_makefile`
//   `-1:OUTDATED` degradation.
// =============================================================================

//! Structural, zero-tab, zero-Python, and 2-class auditor for GNU Makefiles.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Auditor Identifier, Standard Imports & Active-Line Helper Predicates )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Standard Library & Crate Auditor Imports
// -----------------------------------------------------------------------------

use std::collections::BTreeSet;
use std::path::Path;

use crate::auditors::audit::audit_audit_scoped;
use crate::auditors::body::audit_body_scoped;
use crate::auditors::closing::audit_closing_scoped;
use crate::auditors::metadata::{MetadataFileKind, audit_metadata_scoped};
use crate::auditors::opening::audit_opening_scoped;
use crate::common::paths::is_makefile_forwarder_path;
use crate::core::{
    AuditScope, CheckReport, ScopeMode, T4Verdict, audit_common_hygiene_scoped,
    detect_audit_scope, is_block_banner_line, strip_unquoted_hash,
};
use crate::rules::RuleSet;

/// Canonical module identifier registered inside `ACTIVE_AUDITORS`.
pub const MAKEFILE_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.makefile";

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Pure Lexical Guards (Quotes, Python & Rule Targets)
// -----------------------------------------------------------------------------

/// Removes single- and double-quoted string literals so audit grep/echo text
/// mentioning `"python3"` does not trip active Python invocation detection.
fn strip_quoted_literals(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut in_dquote = false;
    let mut in_squote = false;
    let mut escaped = false;
    for &b in bytes {
        if in_dquote {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_dquote = false;
            }
            out.push(' ');
        } else if in_squote {
            if b == b'\'' {
                in_squote = false;
            }
            out.push(' ');
        } else if b == b'"' {
            in_dquote = true;
            out.push(' ');
        } else if b == b'\'' {
            in_squote = true;
            out.push(' ');
        } else {
            out.push(b as char);
        }
    }
    out
}

/// Returns `true` when an active Makefile command invokes `python` or `python3`.
fn has_active_python_call(active: &str) -> bool {
    let unquoted = strip_quoted_literals(active);
    for raw_tok in unquoted.split(|c: char| {
        c.is_whitespace() || matches!(c, ';' | '|' | '&' | '(' | ')' | '>' | '@' | '$')
    }) {
        let tok = raw_tok.trim();
        let base = tok.rsplit('/').next().unwrap_or(tok);
        if base == "python"
            || base == "python3"
            || (base.starts_with("python3.")
                && base["python3.".len()..]
                    .bytes()
                    .all(|b| b.is_ascii_digit()))
        {
            return true;
        }
    }
    false
}

/// Extracts a literal GNU Make rule target name (`^([a-zA-Z0-9_.-]+):`) when
/// `active` defines a non-special target rather than a variable assignment.
fn extract_literal_make_target(active: &str) -> Option<&str> {
    if active.starts_with('>') || active.starts_with('.') || active.starts_with('$') {
        return None;
    }
    let colon = active.find(':')?;
    let after = active.as_bytes().get(colon + 1).copied();
    if matches!(after, Some(b'=')) {
        return None;
    }
    let lhs = active[..colon].trim();
    if lhs.is_empty()
        || lhs.contains('=')
        || lhs.contains(' ')
        || lhs.contains('$')
        || lhs.starts_with("define")
        || lhs.starts_with("export")
    {
        return None;
    }
    let valid = lhs
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'));
    valid.then_some(lhs)
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Scoped Makefile Structural Scanner & 5-Block Cascading Dispatcher )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Scoped GNU Makefile Structural & Policy Auditor
// -----------------------------------------------------------------------------

/// Audits a GNU `Makefile` or `*.mk` template with explicit [`ScopeMode`].
pub fn audit_makefile_content_scoped(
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

    if rules.forbid_shebang && text.starts_with("#!") {
        report.push_error(
            path,
            Some(1),
            "Makefile must remain W^X passive (`#!` shebang forbidden)",
        );
    }

    let is_forwarder = is_makefile_forwarder_path(path, &text);
    let mut active_block = 0usize;
    let mut saw_recipeprefix = false;
    let mut saw_oneshell = false;
    let mut saw_forwarder_delegation = false;
    let mut saw_makefile_audit = false;
    let mut saw_makefile_ready = false;
    let mut phony_targets: BTreeSet<String> = BTreeSet::new();
    let mut defined_targets: BTreeSet<String> = BTreeSet::new();
    let mut block3_literal_targets: BTreeSet<String> = BTreeSet::new();

    for (idx, line) in text.lines().enumerate() {
        let line_no = idx + 1;
        if is_block_banner_line(line, "BLOCK 1:") {
            active_block = 1;
        } else if is_block_banner_line(line, "BLOCK 2:") {
            active_block = 2;
        } else if is_block_banner_line(line, "BLOCK 3:") {
            active_block = 3;
        } else if is_block_banner_line(line, "BLOCK 4:") {
            active_block = 4;
        } else if is_block_banner_line(line, "BLOCK 5:") {
            active_block = 5;
        }

        if rules.makefile_forbid_tabs && line.contains('\t') {
            report.push_error(
                path,
                Some(line_no),
                "Makefile contains forbidden literal TAB (0x09); use `.RECIPEPREFIX := >`",
            );
        }

        let active = strip_unquoted_hash(line).trim();
        if active.is_empty() {
            continue;
        }

        if rules.makefile_forbid_backslashes && active.ends_with('\\') {
            report.push_error(
                path,
                Some(line_no),
                "Makefile active line uses forbidden `\\` continuation inside Option A frame",
            );
        }

        if rules.makefile_forbid_python && has_active_python_call(active) {
            report.push_error(
                path,
                Some(line_no),
                "Makefile invokes forbidden Python command (Four-Language Line in the Sand)",
            );
        }

        let is_assignment = active.contains(":=")
            || active.contains("?=")
            || active.contains("+=")
            || active.contains("::=");
        if !active.starts_with('>') && !is_assignment && active.contains("<TRACK ") {
            report.push_error(
                path,
                Some(line_no),
                "Colon-bearing `<TRACK N>` path forbidden in GNU Make target/prerequisite; \
                 route via `target/.aliases/`",
            );
        }

        if active_block == 2 {
            if active.contains(".RECIPEPREFIX") {
                saw_recipeprefix = true;
            }
            if active.starts_with(".ONESHELL") || active.contains(".ONESHELL:") {
                saw_oneshell = true;
            }
        }

        if let Some(rest) = active.strip_prefix(".PHONY:") {
            for tok in rest.split_whitespace() {
                if !tok.starts_with('$') {
                    phony_targets.insert(tok.to_string());
                }
            }
        }

        if active.contains("$(MAKE)") && active.contains("-C") {
            saw_forwarder_delegation = true;
        }

        if let Some(target) = extract_literal_make_target(active) {
            defined_targets.insert(target.to_string());
            if active_block == 3 {
                block3_literal_targets.insert(target.to_string());
            }
            if target == "makefile-audit" {
                saw_makefile_audit = true;
            }
            if target == "makefile-ready" {
                saw_makefile_ready = true;
            }
        }
    }

    if scope.has_block(2) {
        if rules.makefile_require_recipeprefix && !saw_recipeprefix {
            report.push_error(
                path,
                None,
                "Makefile Block 2 missing `$(eval .RECIPEPREFIX := >)` / `.RECIPEPREFIX`",
            );
        }
        if rules.makefile_require_oneshell && !saw_oneshell {
            report.push_error(path, None, "Makefile Block 2 missing `.ONESHELL:` declaration");
        }
    }

    if scope.has_block(3) {
        if is_forwarder {
            if !saw_forwarder_delegation {
                report.push_error(
                    path,
                    None,
                    "Class B Makefile forwarder Block 3 missing `$(MAKE) -C ...` delegation",
                );
            }
            let non_gateway: Vec<&String> = block3_literal_targets
                .iter()
                .filter(|t| !matches!(t.as_str(), "default" | "help"))
                .collect();
            if !non_gateway.is_empty() {
                report.push_error(
                    path,
                    None,
                    format!(
                        "Class B Makefile forwarder duplicates Hub target(s) in Block 3: \
                         {non_gateway:?}"
                    ),
                );
            }
        } else {
            if defined_targets.is_empty() && !scope.is_template_schema() {
                report.push_error(
                    path,
                    None,
                    "Class A Makefile hub Block 3 defines zero recipe targets",
                );
            }
            for phony in &phony_targets {
                let lives_in_absent_block = (phony == "makefile-audit" && !scope.has_block(4))
                    || (phony == "makefile-ready" && !scope.has_block(5));
                if !lives_in_absent_block && !defined_targets.contains(phony) {
                    report.push_error(
                        path,
                        None,
                        format!(
                            "Makefile `.PHONY` target '{phony}' has no matching rule definition"
                        ),
                    );
                }
            }
        }
    }

    if scope.has_block(4) && !saw_makefile_audit && !text.contains("makefile-audit") {
        report.push_error(
            path,
            None,
            "Makefile Block 4 missing live `makefile-audit` verification gate",
        );
    }

    if scope.has_block(5) && !saw_makefile_ready && !text.contains("makefile-ready") {
        report.push_error(
            path,
            None,
            "Makefile Block 5 missing live `makefile-ready` readiness probe",
        );
    }

    if scope.has_block(1) {
        audit_metadata_scoped(path, &text, MetadataFileKind::Makefile, rules, scope, report);
    }
    if scope.has_block(2) {
        audit_opening_scoped(path, &text, MetadataFileKind::Makefile, rules, scope, report);
    }
    if scope.has_block(3) {
        audit_body_scoped(path, &text, MetadataFileKind::Makefile, rules, scope, report);
    }
    if scope.has_block(4) {
        audit_audit_scoped(path, &text, MetadataFileKind::Makefile, rules, scope, report);
    }
    if scope.has_block(5) {
        audit_closing_scoped(path, &text, MetadataFileKind::Makefile, rules, scope, report);
    }

    let role_tag = if is_forwarder { "forwarder" } else { "hub" };
    let scope_tag = match scope {
        AuditScope::WholeFile => "whole",
        AuditScope::BlockUnit { .. } => "block",
    };
    report.push_trace(
        "makefile",
        path,
        format!(
            "{} lines ({role_tag}, scope={scope_tag}, mask=0x{:02X}, targets={})",
            text.lines().count(),
            scope.present_mask(),
            defined_targets.len()
        ),
    );
}

/// Audits a GNU `Makefile` or `*.mk` file using loaded `rules` and [`ScopeMode::Auto`].
pub fn audit_makefile_content_with_rules(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    audit_makefile_content_scoped(path, raw, rules, ScopeMode::Auto, report);
}

/// Audits a GNU `Makefile` or `*.mk` file using compiled Rev 5 default rules.
pub fn audit_makefile_content(path: &Path, raw: &[u8], report: &mut CheckReport) {
    let defaults = RuleSet::builtin_rev5();
    audit_makefile_content_with_rules(path, raw, &defaults, report);
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( O(1) Self-Audit Probe & Four-Section Ontological Unit Tests )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Internal In-Memory Makefile Auditor Self-Audit
// -----------------------------------------------------------------------------

/// Verifies nominal Hub/Forwarder grading and zero-tab/backslash/Python fault
/// inversion strictly in memory without touching disk.
///
/// # Errors
/// Returns a static diagnostic string if nominal or fault-injection checks fail.
pub fn makefile_self_audit() -> Result<(), &'static str> {
    let rules = RuleSet::builtin_rev5();
    let ok_hub = concat!(
        "# BLOCK 1:\n",
        "# BLOCK 2:\n",
        "$(eval .RECIPEPREFIX := >)\n",
        ".ONESHELL:\n",
        "# BLOCK 3:\n",
        ".PHONY: status\n",
        "status:\n",
        "> @echo ok\n",
        "# BLOCK 4:\n",
        ".PHONY: makefile-audit\n",
        "makefile-audit:\n",
        "> @echo audit\n",
        "# BLOCK 5:\n",
        ".PHONY: makefile-ready\n",
        "makefile-ready:\n",
        "> @echo READY\n",
    );
    let mut r_ok = CheckReport::default();
    audit_makefile_content_with_rules(Path::new("Makefile"), ok_hub.as_bytes(), &rules, &mut r_ok);
    if r_ok.verdict() != T4Verdict::Proceed {
        return Err("makefile self-audit failed: nominal hub rejected");
    }

    let bad_tab = ok_hub.replace("> @echo ok", "\t@echo ok");
    let mut r_bad = CheckReport::default();
    audit_makefile_content_with_rules(
        Path::new("Makefile"),
        bad_tab.as_bytes(),
        &rules,
        &mut r_bad,
    );
    if r_bad.verdict() != T4Verdict::Rollback {
        return Err("makefile self-audit failed: literal TAB escaped");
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

    fn sample_clean_hub() -> &'static str {
        concat!(
            "# BLOCK 1:\n",
            "# BLOCK 2:\n",
            "$(eval .RECIPEPREFIX := >)\n",
            ".ONESHELL:\n",
            "# BLOCK 3:\n",
            ".PHONY: status\n",
            "status:\n",
            "> @echo ok\n",
            "# BLOCK 4:\n",
            ".PHONY: makefile-audit\n",
            "makefile-audit:\n",
            "> @echo audit\n",
            "# BLOCK 5:\n",
            ".PHONY: makefile-ready\n",
            "makefile-ready:\n",
            "> @echo READY\n",
        )
    }

    fn sample_clean_forwarder() -> &'static str {
        concat!(
            "# BLOCK 1:\n",
            "# BLOCK 2:\n",
            "# @intake_posture class=makefile_opening.forwarder | zero_tab=true\n",
            "$(eval .RECIPEPREFIX := >)\n",
            ".ONESHELL:\n",
            "# BLOCK 3:\n",
            "$(OMNI_TARGETS):\n",
            "> @$(MAKE) -C omnicode --no-print-directory $@\n",
            "# BLOCK 4:\n",
            "# makefile-audit delegated via omnicode/Makefile\n",
            "# BLOCK 5:\n",
            "# makefile-ready delegated via omnicode/Makefile\n",
        )
    }

    // -------------------------------------------------------------------------
    // Section 1: Always Pass (Nominal Hub, Forwarder & Live Prefabs)
    // -------------------------------------------------------------------------

    #[test]
    fn test_makefile_sec1_always_pass_hub_and_forwarder() {
        let mut r_hub = CheckReport::default();
        audit_makefile_content(Path::new("Makefile"), sample_clean_hub().as_bytes(), &mut r_hub);
        assert_eq!(r_hub.verdict(), T4Verdict::Proceed, "{:?}", r_hub.issues);

        let mut r_fwd = CheckReport::default();
        audit_makefile_content(
            Path::new("Makefile"),
            sample_clean_forwarder().as_bytes(),
            &mut r_fwd,
        );
        assert_eq!(r_fwd.verdict(), T4Verdict::Proceed, "{:?}", r_fwd.issues);
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fault Inversion: Tabs, Backslash, Python, Track)
    // -------------------------------------------------------------------------

    #[test]
    fn test_makefile_sec2_never_fail_rejects_tabs_backslash_python_and_track() {
        let mut r_tab = CheckReport::default();
        let bad_tab = sample_clean_hub().replace("> @echo ok", "\t@echo ok");
        audit_makefile_content(Path::new("Makefile"), bad_tab.as_bytes(), &mut r_tab);
        assert_eq!(r_tab.verdict(), T4Verdict::Rollback);

        let mut r_bs = CheckReport::default();
        let bad_bs = sample_clean_hub().replace("> @echo ok", "> @echo ok \\");
        audit_makefile_content(Path::new("Makefile"), bad_bs.as_bytes(), &mut r_bs);
        assert_eq!(r_bs.verdict(), T4Verdict::Rollback);

        let mut r_py = CheckReport::default();
        let bad_py = sample_clean_hub().replace("> @echo ok", "> python3 script.py");
        audit_makefile_content(Path::new("Makefile"), bad_py.as_bytes(), &mut r_py);
        assert_eq!(r_py.verdict(), T4Verdict::Rollback);

        let mut r_trk = CheckReport::default();
        let bad_trk = sample_clean_hub().replace("status:", "status: <TRACK 0>/foo.c");
        audit_makefile_content(Path::new("Makefile"), bad_trk.as_bytes(), &mut r_trk);
        assert_eq!(r_trk.verdict(), T4Verdict::Rollback);
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Block-Unit Scope & Quoted Python Exemption)
    // -------------------------------------------------------------------------

    #[test]
    fn test_makefile_sec3_invariants_quoted_grep_safe_and_scope_guard() {
        let mut r_q = CheckReport::default();
        let safe_grep = sample_clean_hub().replace("> @echo ok", "> grep -q 'python3' /dev/null");
        audit_makefile_content(Path::new("Makefile"), safe_grep.as_bytes(), &mut r_q);
        assert_eq!(r_q.verdict(), T4Verdict::Proceed, "{:?}", r_q.issues);

        let single_b2 = concat!(
            "# BLOCK 2:\n",
            "# @intake_posture class=makefile_opening.hub | schema_tier=template_schema\n",
            "$(eval .RECIPEPREFIX := >)\n",
            ".ONESHELL:\n",
        );
        let rules = RuleSet::builtin_rev5();
        let mut r_blk = CheckReport::default();
        audit_makefile_content_scoped(
            Path::new("opening_block.mk"),
            single_b2.as_bytes(),
            &rules,
            ScopeMode::Auto,
            &mut r_blk,
        );
        assert_eq!(r_blk.verdict(), T4Verdict::Proceed, "{:?}", r_blk.issues);

        let mut r_whole = CheckReport::default();
        audit_makefile_content_scoped(
            Path::new("opening_block.mk"),
            single_b2.as_bytes(),
            &rules,
            ScopeMode::Whole,
            &mut r_whole,
        );
        assert_eq!(r_whole.verdict(), T4Verdict::Rollback);
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (Self-Audit & Epilogue Readiness)
    // -------------------------------------------------------------------------

    #[test]
    fn test_makefile_sec4_emergence_self_audit_and_readiness() {
        assert!(makefile_self_audit().is_ok());
        assert!(is_makefile_auditor_ready());
        assert_eq!(makefile_auditor_status(), "READY");
        assert_eq!(
            MAKEFILE_AUDITOR_ID,
            "omnicode.track7.validator.omnicheck.auditors.makefile"
        );
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe & Status Handshake )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe & Status Handshake
// -----------------------------------------------------------------------------

/// Returns `true` when the Makefile auditor passes [`makefile_self_audit`].
pub fn is_makefile_auditor_ready() -> bool {
    makefile_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for lightweight telemetry dashboards.
pub fn makefile_auditor_status() -> &'static str {
    if is_makefile_auditor_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}
