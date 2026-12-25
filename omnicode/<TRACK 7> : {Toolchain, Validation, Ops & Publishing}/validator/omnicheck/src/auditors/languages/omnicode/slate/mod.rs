// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Slate Auditor: Double-Bracket Rosters, Zero-Dep Firewall & W^X Passivity )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/languages/omnicode/slate/mod.rs
// @id            omnicode.track7.validator.omnicheck.auditors.slate
// @layer         Track 7: Automated Toolchain - Native .slate Roster Auditor
// @archetype     operational | native_slate_validator
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck`)
// @role          Enforce Double-Slate Tables, Zero Deps, W^X & Companion Parity
// @maturity      Rev 5 5-Block Hardened | State-Aware Zero-Dep Slate Scanner
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) single-pass double-bracket roster & firewall scanner
// @seams         in: core + rules | out: lib + track + cli slate command
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces empty `[ [dependencies] ]` & `[ [dev-dependencies] ]`.
//                3. Enforces Block 4/5 audit & closing sections on `cargo.slate`.
//                4. Enforces W^X passivity (`#!` banned, Block 1 `wx_safe`).
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Implements the native validator for `.slate` working build and configuration
//   rosters (such as `cargo.slate` and `.cargo/config.slate`), checking 5-Block
//   envelopes, `[ [table] ]` / `[ [[array]] ]` framing, `:=`/`=>` bindings,
//   zero-dependency Cargo firewalls, and sibling `.toml` references.
//
//   ### For Everyday Builders & Non-Programmers:
//   Checks `.slate` project rosters like a clean chalkboard bill of materials
//   -- confirming section headers sit inside clean double brackets, bulleted
//   targets point cleanly with `=>`, and zero external dependencies slip in.
//
//   ### For Systems Programmers & Crate Architects:
//   Reuses [`audit_common_hygiene_with_rules`] for ASCII/5-Block/[80, 100]
//   geometry, tracks multi-line `[ ... ]` arrays explicitly, and enforces
//   Cargo firewall parity matching `toml.rs`.
// =============================================================================

//! Native zero-dependency auditor for `.slate` working build/config rosters.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Imports & Manifest Table Contract State )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Standard Library & Core Hygiene Imports
// -----------------------------------------------------------------------------

use std::path::{Path, PathBuf};

use crate::auditors::metadata::{MetadataFileKind, audit_metadata_scoped};
use crate::core::{
    CheckReport, ScopeMode, T4Verdict, audit_common_hygiene_scoped, banner_line_over_limit_with,
    detect_audit_scope,
};
use crate::rules::RuleSet;

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Private Slate Manifest Contract Flags
// -----------------------------------------------------------------------------

/// Canonical OmniCode spatial & binding operators valid inside `.slate` rows (no bare `=`).
const SLATE_SPATIAL_OPS: &[&str] = &[
    ":=", "=>", "=:", "-->", "<--!", "!-->", "<--", "<=>", "|!", "&!",
];

/// Computes net unquoted `[` minus `]` depth delta for one `.slate` active row.
fn slate_bracket_depth_delta(s: &str) -> isize {
    let bytes = s.as_bytes();
    let mut in_quote = false;
    let mut delta = 0isize;
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'"' && (i == 0 || bytes[i - 1] != b'\\') {
            in_quote = !in_quote;
        } else if !in_quote {
            if b == b'[' {
                delta += 1;
            } else if b == b']' {
                delta -= 1;
            }
        }
    }
    delta
}

/// Observed presence of mandatory Block 4/5 contract sections on `cargo.slate`.
#[derive(Default)]
struct SlateManifestFlags {
    has_pkg_audit: bool,
    has_pkg_closing: bool,
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Slate Line Scanner, Dependency Firewall & Sibling Pairing )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Core `.slate` Roster & Dependency Firewall Auditor
// -----------------------------------------------------------------------------

/// Audits a `.slate` roster buffer using rules loaded into `rules` and explicit [`ScopeMode`].
pub fn audit_slate_content_scoped(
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

    let lines: Vec<&str> = text.lines().collect();
    if let Some(first) = lines.first()
        && rules.forbid_shebang
        && first.starts_with("#!")
    {
        report.push_error(
            path,
            Some(1),
            "Slate roster must remain W^X passive (`#!` shebang forbidden)",
        );
    }

    let mut current_section = String::new();
    let mut array_depth = 0isize;
    let mut sections = 0usize;
    let mut flags = SlateManifestFlags::default();

    for (idx, line) in lines.iter().enumerate() {
        let line_no = idx + 1;
        if let Some(len) = banner_line_over_limit_with(line, rules.slate_trim_cols) {
            report.push_error(
                path,
                Some(line_no),
                format!(
                    "Slate trim divider {len} cols exceeds {} cols",
                    rules.slate_trim_cols
                ),
            );
        }

        let trimmed = strip_slate_comment(line).trim();
        if trimmed.is_empty() {
            continue;
        }
        if array_depth > 0 {
            array_depth = (array_depth + slate_bracket_depth_delta(trimmed)).max(0);
            continue;
        }

        let has_spatial_op = rules
            .config_binding_ops
            .iter()
            .any(|op| trimmed.contains(op.as_str()))
            || SLATE_SPATIAL_OPS.iter().any(|op| trimmed.contains(op));

        if trimmed.starts_with('[') && !has_spatial_op {
            let parsed_sec = parse_slate_section_header(trimmed);
            let Some(sec_name) = parsed_sec else {
                report.push_error(
                    path,
                    Some(line_no),
                    format!("Malformed slate double-bracket section header '{trimmed}'"),
                );
                continue;
            };
            current_section = sec_name;
            sections += 1;
            if current_section == "package.metadata.audit" {
                flags.has_pkg_audit = true;
            }
            if current_section == "package.metadata.closing" {
                flags.has_pkg_closing = true;
            }
            continue;
        }

        if rules.max_external_deps == 0
            && (current_section == "dependencies" || current_section == "dev-dependencies")
        {
            report.push_error(
                path,
                Some(line_no),
                format!("Forbidden dependency entry inside [ [{current_section}] ]: {trimmed}"),
            );
        }

        if has_bare_slate_equals(trimmed) {
            report.push_error(
                path,
                Some(line_no),
                format!(
                    "Slate entry uses bare '=' instead of canonical binding ops ({:?}): {trimmed}",
                    rules.config_binding_ops
                ),
            );
            continue;
        }

        if !has_spatial_op {
            report.push_error(
                path,
                Some(line_no),
                format!(
                    "Slate entry missing canonical binding operator ({:?}): {trimmed}",
                    rules.config_binding_ops
                ),
            );
            continue;
        }

        let delta = slate_bracket_depth_delta(trimmed);
        if delta > 0 {
            array_depth = delta;
        }
    }

    if sections == 0
        && (!scope.is_block_unit() || scope.has_block(2) || scope.has_block(3))
    {
        report.push_error(
            path,
            None,
            "Slate file contains no `[ [section] ]` or `[ [[roster]] ]` headers",
        );
    }

    if scope.has_block(1) {
        let meta_end = text.find("BLOCK 2:").unwrap_or(text.len());
        let meta_slice = &text[..meta_end];
        if !rules.wx_markers.iter().any(|m| meta_slice.contains(m.as_str())) {
            report.push_error(
                path,
                None,
                "Slate Block 1 missing W^X passivity marker (`wx_safe` or `pure_data`)",
            );
        }
    }

    if !scope.is_block_unit() && path.file_name().and_then(|s| s.to_str()) == Some("cargo.slate") {
        if !flags.has_pkg_audit {
            report.push_error(
                path,
                None,
                "cargo.slate missing structured [ [package.metadata.audit] ] for Block 4",
            );
        }
        if !flags.has_pkg_closing {
            report.push_error(
                path,
                None,
                "cargo.slate missing structured [ [package.metadata.closing] ] for Block 5",
            );
        }
    }

    if scope.has_block(1) {
        audit_metadata_scoped(path, &text, MetadataFileKind::Slate, rules, scope, report);
    }
    if scope.has_block(2) {
        crate::auditors::opening::audit_opening_scoped(
            path,
            &text,
            MetadataFileKind::Slate,
            rules,
            scope,
            report,
        );
    }
    if scope.has_block(3) {
        crate::auditors::body::audit_body_scoped(
            path,
            &text,
            MetadataFileKind::Slate,
            rules,
            scope,
            report,
        );
    }
    if scope.has_block(4) {
        crate::auditors::audit::audit_audit_scoped(
            path,
            &text,
            MetadataFileKind::Slate,
            rules,
            scope,
            report,
        );
    }
    if scope.has_block(5) {
        crate::auditors::closing::audit_closing_scoped(
            path,
            &text,
            MetadataFileKind::Slate,
            rules,
            scope,
            report,
        );
    }

    report.push_trace(
        "slate",
        path,
        format!(
            "{} lines ({sections} sections, mask=0x{:02X})",
            lines.len(),
            scope.present_mask()
        ),
    );
}

/// Audits a `.slate` roster buffer using rules loaded into `rules`.
pub fn audit_slate_content_with_rules(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    audit_slate_content_scoped(path, raw, rules, ScopeMode::Auto, report);
}

/// Audits a `.slate` roster file using compiled Rev 5 default rules.
pub fn audit_slate_content(path: &Path, raw: &[u8], report: &mut CheckReport) {
    let defaults = RuleSet::builtin_rev5();
    audit_slate_content_with_rules(path, raw, &defaults, report);
}

/// Returns `true` when `line` contains an unquoted bare `=` (not `:=`, `=>`, `=:`,
/// `<=>`, `==`, `!=`, `<=`, or `>=`).
fn has_bare_slate_equals(line: &str) -> bool {
    let b = line.as_bytes();
    let mut in_quote = false;
    let mut i = 0usize;
    while i < b.len() {
        if b[i] == b'"' && (i == 0 || b[i - 1] != b'\\') {
            in_quote = !in_quote;
        } else if !in_quote && b[i] == b'=' {
            let prev = if i > 0 { b[i - 1] } else { 0 };
            let next = if i + 1 < b.len() { b[i + 1] } else { 0 };
            let multi = matches!(prev, b':' | b'!' | b'<' | b'>' | b'=')
                || matches!(next, b':' | b'>' | b'=');
            if !multi {
                return true;
            }
        }
        i += 1;
    }
    false
}

/// Strips unquoted trailing `# ...` comments while leaving `"..."` intact.
fn strip_slate_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut in_quote = false;
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'"' && (i == 0 || bytes[i - 1] != b'\\') {
            in_quote = !in_quote;
        } else if bytes[i] == b'#' && !in_quote {
            return &line[..i];
        }
        i += 1;
    }
    line
}

/// Extracts inner section name from `[ [name] ]` or `[ [[name]] ]` double brackets.
fn parse_slate_section_header(trimmed: &str) -> Option<String> {
    if let Some(inner) = trimmed
        .strip_prefix("[ [[")
        .and_then(|s| s.strip_suffix("]] ]"))
    {
        let clean = inner.trim();
        return (!clean.is_empty()).then(|| clean.to_string());
    }
    if let Some(inner) = trimmed
        .strip_prefix("[ [")
        .and_then(|s| s.strip_suffix("] ]"))
    {
        let clean = inner.trim();
        return (!clean.is_empty()).then(|| clean.to_string());
    }
    None
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Companion `.toml` 1:1 Pairing Verifier
// -----------------------------------------------------------------------------

/// Resolves an accompanying companion manifest on disk for `cargo.slate` (`Cargo.toml`),
/// `cmake.slate` (`CMakeLists.txt`), or generic `<stem>.slate` (`<stem>.toml`).
fn find_sibling_toml(path: &Path) -> Option<(PathBuf, String)> {
    let direct = path.with_extension("toml");
    if direct.exists()
        && let Some(name) = direct.file_name().and_then(|s| s.to_str())
    {
        let owned_name = name.to_string();
        return Some((direct, owned_name));
    }
    if let Some(parent) = path.parent() {
        match path.file_name().and_then(|s| s.to_str()) {
            Some("cargo.slate") => {
                let cargo = parent.join("Cargo.toml");
                if cargo.exists() {
                    return Some((cargo, "Cargo.toml".to_string()));
                }
            }
            Some("cmake.slate") => {
                let cmake = parent.join("CMakeLists.txt");
                if cmake.exists() {
                    return Some((cmake, "CMakeLists.txt".to_string()));
                }
            }
            _ => {}
        }
    }
    None
}

/// Runs [`audit_slate_content_scoped`] and checks companion `.toml` reference
/// whenever a matching `.toml` twin sits beside a whole `.slate` on disk.
pub fn audit_slate_with_pair_scoped(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    scope_mode: ScopeMode,
    report: &mut CheckReport,
) {
    audit_slate_content_scoped(path, raw, rules, scope_mode, report);

    let raw_str = std::str::from_utf8(raw).unwrap_or("");
    if detect_audit_scope(path, raw_str, scope_mode).is_block_unit() {
        return;
    }
    if let Some((_, expected_name)) = find_sibling_toml(path)
        && let Ok(text) = std::str::from_utf8(raw)
        && !text.contains(&expected_name)
    {
        report.push_error(
            path,
            None,
            format!("Sibling '{expected_name}' exists but is unreferenced inside .slate"),
        );
    }
}

/// Runs [`audit_slate_content_with_rules`] and checks companion `.toml` reference
/// whenever a matching `.toml` twin sits beside the `.slate` on disk.
pub fn audit_slate_with_pair_with_rules(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    audit_slate_with_pair_scoped(path, raw, rules, ScopeMode::Auto, report);
}

/// Runs companion `.toml` pair verification for `.slate` files using Rev 5 defaults.
pub fn audit_slate_with_pair(path: &Path, raw: &[u8], report: &mut CheckReport) {
    let defaults = RuleSet::builtin_rev5();
    audit_slate_with_pair_with_rules(path, raw, &defaults, report);
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Internal Slate Auditor Self-Audit Probe & 4-Section Ontological Tests )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Pure In-Memory Slate Self-Audit Probe
// -----------------------------------------------------------------------------

/// Executes O(1) pure in-memory verification of `.slate` syntax & dep firewall.
///
/// # Errors
/// Returns a static diagnostic string if nominal parsing or fault guards drift.
pub fn slate_self_audit() -> Result<(), &'static str> {
    let valid = sample_valid_cargo_slate();
    let mut ok_report = CheckReport::default();
    audit_slate_content(Path::new("cargo.slate"), valid.as_bytes(), &mut ok_report);
    if ok_report.verdict() != T4Verdict::Proceed {
        return Err("slate self-audit failed: valid cargo.slate rejected");
    }

    let bad_dep = valid.replacen(
        "[ [dependencies] ]",
        "[ [dependencies] ]\n  serde := \"1.0\"",
        1,
    );
    let mut dep_report = CheckReport::default();
    audit_slate_content(Path::new("cargo.slate"), bad_dep.as_bytes(), &mut dep_report);
    if dep_report.verdict() != T4Verdict::Rollback {
        return Err("slate self-audit failed: dependency firewall breached inside cargo.slate");
    }

    let bad_hdr = valid.replacen("[ [package] ]", "[package]", 1);
    let mut hdr_report = CheckReport::default();
    audit_slate_content(Path::new("cargo.slate"), bad_hdr.as_bytes(), &mut hdr_report);
    if hdr_report.verdict() != T4Verdict::Rollback {
        return Err("slate self-audit failed: bare TOML header escaped slate check");
    }

    let no_wx = valid.replacen("wx_safe", "unknown", 1);
    let mut wx_report = CheckReport::default();
    audit_slate_content(Path::new("cargo.slate"), no_wx.as_bytes(), &mut wx_report);
    if wx_report.verdict() != T4Verdict::Rollback {
        return Err("slate self-audit failed: missing Block 1 wx_safe escaped");
    }

    Ok(())
}

/// Builds a canonical in-memory `cargo.slate` fixture for self-audits and tests.
fn sample_valid_cargo_slate() -> String {
    concat!(
        "# ==============================================================================\n",
        "# BLOCK 1: METADATA | [wx_safe]\n",
        "[ [package] ]\n",
        "  name := \"sample\"\n",
        "# BLOCK 2: OPENING\n",
        "[ [dependencies] ]\n",
        "# BLOCK 3: BODY\n",
        "[ [[bin]] ]\n",
        "  . omnicheck => \"src/main.rs\"\n",
        "# BLOCK 4: AUDIT\n",
        "[ [dev-dependencies] ]\n",
        "[ [package.metadata.audit] ]\n",
        "  max_external_deps := 0\n",
        "# BLOCK 5: CLOSING\n",
        "[ [package.metadata.closing] ]\n",
        "  status := \"OK\"\n",
    )
    .to_string()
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
    fn test_slate_sec1_always_pass_clean_cargo_and_config_slate() {
        let doc = sample_valid_cargo_slate();
        let mut r = CheckReport::default();
        audit_slate_content(Path::new("cargo.slate"), doc.as_bytes(), &mut r);
        assert_eq!(r.verdict(), T4Verdict::Proceed, "issues: {:?}", r.issues);
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fault Inversion & Graceful Degradation)
    // -------------------------------------------------------------------------

    #[test]
    fn test_slate_sec2_never_fail_blocks_deps_and_bare_toml_headers() {
        let doc = sample_valid_cargo_slate().replacen(
            "[ [dev-dependencies] ]",
            "[ [dev-dependencies] ]\n  anyhow := \"1\"",
            1,
        );
        let mut r = CheckReport::default();
        audit_slate_content(Path::new("cargo.slate"), doc.as_bytes(), &mut r);
        assert_eq!(r.verdict(), T4Verdict::Rollback);

        let no_audit = sample_valid_cargo_slate().replacen(
            "[ [package.metadata.audit] ]",
            "[ [package.extra] ]",
            1,
        );
        let mut r2 = CheckReport::default();
        audit_slate_content(Path::new("cargo.slate"), no_audit.as_bytes(), &mut r2);
        assert_eq!(r2.verdict(), T4Verdict::Rollback);
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (W^X, Binding Operators & Double-Bracket Bounds)
    // -------------------------------------------------------------------------

    #[test]
    fn test_slate_sec3_invariants_binding_ops_and_wx_required() {
        let bad_op =
            sample_valid_cargo_slate().replacen("name := \"sample\"", "name = \"sample\"", 1);
        let mut r = CheckReport::default();
        audit_slate_content(Path::new("config.slate"), bad_op.as_bytes(), &mut r);
        assert_eq!(r.verdict(), T4Verdict::Rollback);

        let no_wx = sample_valid_cargo_slate().replacen("wx_safe", "unknown", 1);
        let mut r2 = CheckReport::default();
        audit_slate_content(Path::new("config.slate"), no_wx.as_bytes(), &mut r2);
        assert_eq!(r2.verdict(), T4Verdict::Rollback);
    }

    #[test]
    fn test_slate_sec3_shaped_composite_operators_and_bare_rejection() {
        let shaped = concat!(
            "# ==============================================================================\n",
            "# BLOCK 1: METADATA | [wx_safe]\n",
            "[ [package] ]\n",
            "  [ name := \"sample\" :: version := \"0.2.0\" ]\n",
            "# BLOCK 2: OPENING\n",
            "[ [dependencies] ]\n",
            "[ [features] ]\n",
            "  { mode_dial } =: [ std ] |! [ bare_metal ]\n",
            "# BLOCK 3: BODY\n",
            "[ [[bin]] ]\n",
            "  . bin => \"src/main.rs\" --> { std }\n",
            "# BLOCK 4: AUDIT\n",
            "[ [dev-dependencies] ]\n",
            "[ [package.metadata.audit] ]\n",
            "  max_external_deps := 0\n",
            "# BLOCK 5: CLOSING\n",
            "[ [package.metadata.closing] ]\n",
            "  status := \"OK\"\n",
        );
        let mut r_ok = CheckReport::default();
        audit_slate_content(Path::new("cargo.slate"), shaped.as_bytes(), &mut r_ok);
        assert_eq!(r_ok.verdict(), T4Verdict::Proceed, "issues: {:?}", r_ok.issues);

        let bare_hdr = shaped.replacen("[ [package] ]", "[package]", 1);
        let mut r_hdr = CheckReport::default();
        audit_slate_content(Path::new("cargo.slate"), bare_hdr.as_bytes(), &mut r_hdr);
        assert_eq!(r_hdr.verdict(), T4Verdict::Rollback);

        let bare_eq = shaped.replacen("name := \"sample\"", "name = \"sample\"", 1);
        let mut r_eq = CheckReport::default();
        audit_slate_content(Path::new("cargo.slate"), bare_eq.as_bytes(), &mut r_eq);
        assert_eq!(r_eq.verdict(), T4Verdict::Rollback);
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (System Integration & Epilogue Readiness)
    // -------------------------------------------------------------------------

    #[test]
    fn test_slate_sec4_emergence_self_audit_and_readiness() {
        assert!(slate_self_audit().is_ok());
        assert!(is_slate_auditor_ready());
        assert_eq!(slate_auditor_status(), "READY");
        assert_eq!(SLATE_AUDITOR_ID, "omnicode.track7.validator.omnicheck.auditors.slate");

        let tmp = std::env::temp_dir()
            .join(format!("omnicheck_cmake_slate_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&tmp);
        let cmake_txt = tmp.join("CMakeLists.txt");
        let cmake_slate = tmp.join("cmake.slate");
        let _ = std::fs::write(&cmake_txt, "cmake_minimum_required(VERSION 3.20)\n");
        let bad = sample_valid_cargo_slate();
        let mut r_miss = CheckReport::default();
        audit_slate_with_pair(&cmake_slate, bad.as_bytes(), &mut r_miss);
        assert_eq!(r_miss.verdict(), T4Verdict::Rollback);

        let good = format!("{bad}\n# companion: CMakeLists.txt\n");
        let mut r_ok = CheckReport::default();
        audit_slate_with_pair(&cmake_slate, good.as_bytes(), &mut r_ok);
        let _ = std::fs::remove_dir_all(&tmp);
        assert_eq!(r_ok.verdict(), T4Verdict::Proceed);
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe, Status Handshake & Slate Auditor Seal )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe & Status Handshake
// -----------------------------------------------------------------------------

/// Returns `true` when the `.slate` auditor passes [`slate_self_audit`].
pub fn is_slate_auditor_ready() -> bool {
    slate_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for Track 7 `.slate` telemetry cards.
pub fn slate_auditor_status() -> &'static str {
    if is_slate_auditor_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 5.2: Canonical Slate Auditor Identity Seal
// -----------------------------------------------------------------------------

/// Canonical identifier for the native `.slate` roster auditor.
pub const SLATE_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.slate";
