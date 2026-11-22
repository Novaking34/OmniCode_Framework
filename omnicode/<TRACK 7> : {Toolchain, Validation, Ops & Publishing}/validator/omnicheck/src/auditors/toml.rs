// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( TOML Auditor: Block 4/5 Metadata Tables, Multiline FSM & Zero-Dep Gate )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/toml.rs
// @id            omnicode.track7.validator.omnicheck.auditors.toml
// @layer         Track 7: Automated Toolchain - Native TOML Contract Auditor
// @archetype     operational | native_toml_validator
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck`)
// @role          Enforce Real Block 4/5 Tables, Zero Dependencies & Pure ASCII
// @maturity      Rev 5 5-Block Hardened | State-Aware Zero-Dep TOML Scanner
// @chassis       zero-deps | Rust 2024 std-only (zero external TOML crates)
// @scale         O(N) single-pass byte & line scanner per TOML manifest
// @seams         in: core::{audit_common_hygiene, CheckReport} | out: lib + track
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces empty `[dependencies]` & `[dev-dependencies]`.
//                3. Verifies `track.toml` and `Cargo.toml` carry Block 4/5 data.
//                4. Ignores multiline strings and arrays during header parsing.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Implements a self-contained zero-dependency TOML contract auditor checking
//   5-Block envelopes, balanced `[section]` / `[[array]]` headers, empty
//   dependency firewalls, and real machine-readable Block 4/5 tables.
//
//   ### For Everyday Builders & Non-Programmers:
//   Checks every Track and Cargo manifest like a ledger inspector -- catching
//   unclosed brackets, accidental third-party libraries, and missing audit/seal
//   tables without downloading an external TOML parser crate.
//
//   ### For Systems Programmers & Crate Architects:
//   Tracks multiline triple-quoted strings (`"""..."""`) and multiline bracket
//   arrays (`[...]`) explicitly before matching `[table]` headers, isolating
//   manifest-specific rules into [`verify_manifest_tables`].
// =============================================================================

//! Native zero-dependency auditor for OmniCode `.toml` manifests and data files.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Core Imports & Manifest Contract Flags )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Standard Library & Core Hygiene Imports
// -----------------------------------------------------------------------------

use std::path::Path;

use crate::core::{
    CheckReport, DataPairIdentity, T4Verdict, audit_common_hygiene_with_rules, strip_unquoted_hash,
};
use crate::rules::RuleSet;

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Private Manifest Table State Aggregate
// -----------------------------------------------------------------------------

/// Observed presence of mandatory Block 1/4/5 contract tables during TOML scan.
#[derive(Default)]
struct TomlManifestFlags {
    has_schema_table: bool,
    schema_kv: Vec<(String, String)>,
    seal_t4_state: Option<String>,
    has_audit_table: bool,
    has_closing_table: bool,
    has_pkg_audit: bool,
    has_pkg_closing: bool,
    saw_python_false: bool,
}

impl TomlManifestFlags {
    fn schema_val(&self, key: &str) -> Option<&str> {
        self.schema_kv
            .iter()
            .rev()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    fn into_identity(self) -> Option<DataPairIdentity> {
        if !self.has_schema_table {
            return None;
        }
        let id = self.schema_val("id").unwrap_or("").trim().to_string();
        let name = self.schema_val("name").unwrap_or("").trim().to_string();
        if id.is_empty() && name.is_empty() {
            return None;
        }
        Some(DataPairIdentity {
            id,
            name,
            pair_ref: self
                .schema_val("tablet_pair")
                .unwrap_or("")
                .trim()
                .to_string(),
            t4_state: self.seal_t4_state.unwrap_or_default(),
        })
    }
}

/// Unquotes matching `"..."` TOML scalar literals cleanly.
fn unquote_toml_scalar(raw: &str) -> String {
    let t = strip_unquoted_hash(raw).trim();
    if t.len() >= 2 && t.starts_with('"') && t.ends_with('"') {
        t[1..t.len() - 1].to_string()
    } else {
        t.to_string()
    }
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( State-Aware TOML Line Scanner & Manifest Contract Verifier )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: State-Aware TOML Line & Dependency Firewall Scanner
// -----------------------------------------------------------------------------

/// Scans TOML content into [`TomlManifestFlags`], optionally recording structural
/// errors onto `report` when `rules` and `path` are supplied.
fn scan_toml_structure(
    text: &str,
    path: Option<&Path>,
    rules: Option<&RuleSet>,
    mut report: Option<&mut CheckReport>,
) -> TomlManifestFlags {
    let mut current_section = String::new();
    let mut in_multiline_str = false;
    let mut in_array = false;
    let mut flags = TomlManifestFlags::default();

    for (idx, line) in text.lines().enumerate() {
        let line_no = idx + 1;
        let raw_trimmed = line.trim();

        if line_no == 1
            && raw_trimmed.starts_with("#!")
            && let (Some(p), Some(rl), Some(rep)) = (path, rules, report.as_deref_mut())
            && rl.forbid_shebang
        {
            rep.push_error(
                p,
                Some(1),
                "TOML contract must remain W^X passive (executable `#!` shebang forbidden)",
            );
        }

        if in_multiline_str {
            if raw_trimmed.ends_with("\"\"\"") {
                in_multiline_str = false;
            }
            continue;
        }
        let trimmed = strip_unquoted_hash(line).trim();
        if trimmed.is_empty() {
            continue;
        }
        if in_array {
            if trimmed.ends_with(']') {
                in_array = false;
            }
            continue;
        }

        if trimmed.starts_with('[') {
            let valid = if trimmed.starts_with("[[") {
                trimmed.ends_with("]]") && trimmed.len() > 4
            } else {
                trimmed.ends_with(']') && trimmed.len() > 2
            };
            if !valid {
                if let (Some(p), Some(rep)) = (path, report.as_deref_mut()) {
                    rep.push_error(
                        p,
                        Some(line_no),
                        format!("Malformed TOML table header '{trimmed}'"),
                    );
                }
                continue;
            }
            let inner = trimmed
                .trim_start_matches('[')
                .trim_end_matches(']')
                .trim();
            current_section = inner.to_string();
            if current_section == "schema" {
                flags.has_schema_table = true;
            } else if current_section.starts_with("audit.") || current_section == "audit" {
                flags.has_audit_table = true;
            } else if current_section.starts_with("closing.") || current_section == "closing" {
                flags.has_closing_table = true;
            } else if current_section == "package.metadata.audit" {
                flags.has_pkg_audit = true;
            } else if current_section == "package.metadata.closing" {
                flags.has_pkg_closing = true;
            }
            continue;
        }

        if trimmed.contains("\"\"\"") && trimmed.matches("\"\"\"").count() == 1 {
            in_multiline_str = true;
        } else if let Some((lhs, rhs)) = trimmed.split_once('=') {
            let rhs_t = rhs.trim();
            if rhs_t.starts_with('[') && !rhs_t.contains(']') {
                in_array = true;
            }
            let key = lhs.trim();
            if current_section == "schema" && !key.is_empty() {
                flags
                    .schema_kv
                    .push((key.to_string(), unquote_toml_scalar(rhs_t)));
            } else if current_section == "closing.seal" && key == "t4_state" {
                flags.seal_t4_state = Some(unquote_toml_scalar(rhs_t));
            }
        }

        if let (Some(p), Some(rl), Some(rep)) = (path, rules, report.as_deref_mut()) {
            if rl.max_external_deps == 0
                && (current_section == "dependencies" || current_section == "dev-dependencies")
            {
                rep.push_error(
                    p,
                    Some(line_no),
                    format!("Forbidden dependency entry inside [{current_section}]: {trimmed}"),
                );
            }
            if current_section == "track" && trimmed.starts_with("python_allowed") {
                if trimmed.ends_with("false") {
                    flags.saw_python_false = true;
                } else {
                    rep.push_error(
                        p,
                        Some(line_no),
                        "track.toml must keep python_allowed = false",
                    );
                }
            }
        }
    }

    flags
}

/// Validates TOML table framing, dependency firewall, `[schema]` standard,
/// and Block 4/5 sections using rules loaded into `rules`.
pub fn audit_toml_content_with_rules(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    report.items_checked += 1;
    let Some(text) = audit_common_hygiene_with_rules(path, raw, true, rules, report) else {
        return;
    };

    let flags = scan_toml_structure(&text, Some(path), Some(rules), Some(report));
    verify_manifest_tables(path, &flags, rules, report);
    crate::auditors::metadata::audit_metadata_with_rules(
        path,
        &text,
        crate::auditors::metadata::MetadataFileKind::Toml,
        rules,
        report,
    );
    crate::auditors::opening::audit_opening_with_rules(
        path,
        &text,
        crate::auditors::metadata::MetadataFileKind::Toml,
        rules,
        report,
    );
    crate::auditors::body::audit_body_with_rules(
        path,
        &text,
        crate::auditors::metadata::MetadataFileKind::Toml,
        rules,
        report,
    );
    crate::auditors::audit::audit_audit_with_rules(
        path,
        &text,
        crate::auditors::metadata::MetadataFileKind::Toml,
        rules,
        report,
    );
    crate::auditors::closing::audit_closing_with_rules(
        path,
        &text,
        crate::auditors::metadata::MetadataFileKind::Toml,
        rules,
        report,
    );

    let kind = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("toml");
    report.push_trace(
        "toml",
        path,
        format!(
            "{} lines; 5-Block + [tables] + zero-deps ({kind})",
            text.lines().count()
        ),
    );
}

/// Extracts `[schema]` and `[closing.seal]` identity metadata from a `.toml`
/// data contract buffer for cross-pair `.toml` <-> `.tablet` parity checks.
pub fn extract_toml_data_identity(raw: &[u8]) -> Option<DataPairIdentity> {
    let text = std::str::from_utf8(raw).ok()?;
    scan_toml_structure(text, None, None, None).into_identity()
}

/// Validates TOML content against compiled Rev 5 default rules.
pub fn audit_toml_content(path: &Path, raw: &[u8], report: &mut CheckReport) {
    let defaults = RuleSet::builtin_rev5();
    audit_toml_content_with_rules(path, raw, &defaults, report);
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Manifest-Specific & Passive Data Contract Gates
// -----------------------------------------------------------------------------

/// Enforces real Block 4/5 sections on manifests and `[schema]` data contracts.
fn verify_manifest_tables(
    path: &Path,
    flags: &TomlManifestFlags,
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    let file_name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
    if file_name == "track.toml" {
        if !flags.has_audit_table {
            report.push_error(
                path,
                None,
                "track.toml missing structured [audit.*] tables for Block 4",
            );
        }
        if !flags.has_closing_table {
            report.push_error(
                path,
                None,
                "track.toml missing structured [closing.*] tables for Block 5",
            );
        }
        if !flags.saw_python_false {
            report.push_error(path, None, "track.toml missing explicit python_allowed = false");
        }
    } else if file_name == "Cargo.toml" {
        if !flags.has_pkg_audit {
            report.push_error(
                path,
                None,
                "Cargo.toml missing structured [package.metadata.audit] for Block 4",
            );
        }
        if !flags.has_pkg_closing {
            report.push_error(
                path,
                None,
                "Cargo.toml missing structured [package.metadata.closing] for Block 5",
            );
        }
    }

    if flags.has_schema_table {
        for req_key in &rules.data_schema_keys {
            if flags
                .schema_val(req_key)
                .is_none_or(|v| v.trim().is_empty())
            {
                report.push_error(
                    path,
                    None,
                    format!("Passive data contract [schema] missing non-empty '{req_key}'"),
                );
            }
        }
        if let Some(pass) = flags.schema_val("passivity")
            && !rules.wx_markers.iter().any(|m| pass.contains(m.as_str()))
        {
            report.push_error(
                path,
                None,
                "Data contract [schema].passivity missing W^X token ('wx_safe' or 'pure_data')",
            );
        }
        if rules.require_data_audit_closing {
            if !flags.has_audit_table {
                report.push_error(
                    path,
                    None,
                    "Passive data contract missing Block 4 [audit.*] verification table",
                );
            }
            if !flags.has_closing_table {
                report.push_error(
                    path,
                    None,
                    "Passive data contract missing Block 5 [closing.*] handoff/seal table",
                );
            }
        }
        if let Some(t4) = &flags.seal_t4_state {
            let valid = [
                rules.verdict_proceed.as_str(),
                rules.verdict_await.as_str(),
                rules.verdict_rollback.as_str(),
                rules.verdict_halt.as_str(),
            ];
            if !valid.contains(&t4.as_str()) {
                report.push_error(
                    path,
                    None,
                    format!("Data contract [closing.seal].t4_state '{t4}' is not a T4 verdict"),
                );
            }
        }
    }
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Internal Self-Audit Probe & Four-Section Ontological Unit Suite )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Internal TOML Auditor Self-Audit Probe
// -----------------------------------------------------------------------------

/// Executes O(1) pure in-memory preflight checks over the TOML auditor.
///
/// Confirms clean `track.toml` approval and verifies that forbidden Cargo
/// `[dependencies]` entries and `python_allowed = true` trigger `Rollback`.
///
/// # Errors
/// Returns a static reason if nominal fixtures fail or fault injections escape.
pub fn toml_self_audit() -> Result<(), &'static str> {
    let valid_track = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n",
        "[track]\npython_allowed = false\n[audit.gate]\n[closing.seal]\n",
        "# BLOCK 4:\n# BLOCK 5:\n"
    );
    let mut ok_report = CheckReport::default();
    audit_toml_content(Path::new("track.toml"), valid_track.as_bytes(), &mut ok_report);
    if ok_report.verdict() != T4Verdict::Proceed {
        return Err("toml self-audit failed: valid track.toml rejected");
    }

    let bad_cargo = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n[dependencies]\nanyhow = \"1\"\n",
        "# BLOCK 3:\n# BLOCK 4:\n[package.metadata.audit]\n",
        "# BLOCK 5:\n[package.metadata.closing]\n"
    );
    let mut dep_report = CheckReport::default();
    audit_toml_content(Path::new("Cargo.toml"), bad_cargo.as_bytes(), &mut dep_report);
    if dep_report.verdict() != T4Verdict::Rollback {
        return Err("toml self-audit failed: Cargo dependency firewall breached");
    }

    let bad_py = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n",
        "[track]\npython_allowed = true\n[audit.gate]\n[closing.seal]\n",
        "# BLOCK 4:\n# BLOCK 5:\n"
    );
    let mut py_report = CheckReport::default();
    audit_toml_content(Path::new("track.toml"), bad_py.as_bytes(), &mut py_report);
    if py_report.verdict() != T4Verdict::Rollback {
        return Err("toml self-audit failed: python_allowed = true escaped");
    }

    let valid_schema = concat!(
        "# BLOCK 1:\n[schema]\nid = \"omnicode.demo\"\nname = \"demo\"\n",
        "version = \"0.1.3-dev\"\ninterface_rev = \"Rev 5\"\n",
        "passivity = \"wx_safe\"\ntablet_pair = \"demo.tablet\"\n",
        "# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n[audit.invariants]\n",
        "# BLOCK 5:\n[closing.seal]\nt4_state = \"+1:PROCEED\"\n"
    );
    let mut sch_ok = CheckReport::default();
    audit_toml_content(Path::new("demo.toml"), valid_schema.as_bytes(), &mut sch_ok);
    if sch_ok.verdict() != T4Verdict::Proceed {
        return Err("toml self-audit failed: valid [schema] contract rejected");
    }

    let bad_schema = valid_schema.replacen("tablet_pair = \"demo.tablet\"\n", "", 1);
    let mut sch_err = CheckReport::default();
    audit_toml_content(Path::new("demo.toml"), bad_schema.as_bytes(), &mut sch_err);
    if sch_err.verdict() != T4Verdict::Rollback {
        return Err("toml self-audit failed: missing [schema].tablet_pair escaped");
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

    fn sample_toml(body: &str) -> String {
        format!("# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n{body}\n# BLOCK 4:\n# BLOCK 5:\n")
    }

    // -------------------------------------------------------------------------
    // Section 1: Always Pass (Nominal Golden Surface Path)
    // -------------------------------------------------------------------------

    #[test]
    fn test_toml_sec1_always_pass_valid_track_manifest() {
        let mut r = CheckReport::default();
        let good = sample_toml(
            "[track]\npython_allowed = false\n[audit.invariants]\n[closing.seal]\nstatus=\"OK\"",
        );
        audit_toml_content(Path::new("track.toml"), good.as_bytes(), &mut r);
        assert_eq!(r.verdict(), T4Verdict::Proceed);
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fault Inversion & Graceful Degradation)
    // -------------------------------------------------------------------------

    #[test]
    fn test_toml_sec2_never_fail_rejects_malformed_headers_and_deps() {
        let mut r = CheckReport::default();
        let bad = sample_toml("[broken\n[dependencies]\nserde = \"1\"");
        audit_toml_content(Path::new("Cargo.toml"), bad.as_bytes(), &mut r);
        assert!(r.error_count() >= 4);
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Structural Bounds & Mathematical Guards)
    // -------------------------------------------------------------------------

    #[test]
    fn test_toml_sec3_invariants_multiline_string_does_not_leak_deps() {
        let mut r = CheckReport::default();
        let ok = sample_toml(
            "[package]\ndesc = \"\"\"\\\n[dependencies]\nline2\"\"\"\n\
             [dependencies]\n[package.metadata.audit]\n[package.metadata.closing]",
        );
        audit_toml_content(Path::new("Cargo.toml"), ok.as_bytes(), &mut r);
        assert_eq!(r.verdict(), T4Verdict::Proceed);
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (System Integration & Epilogue Readiness)
    // -------------------------------------------------------------------------

    #[test]
    fn test_toml_sec4_emergence_python_allowed_true_halts() {
        let mut r = CheckReport::default();
        let bad = sample_toml(
            "[track]\npython_allowed = true\n[audit.invariants]\n[closing.seal]",
        );
        audit_toml_content(Path::new("track.toml"), bad.as_bytes(), &mut r);
        assert_eq!(r.verdict(), T4Verdict::Rollback);
    }

    #[test]
    fn test_toml_sec4_emergence_self_audit_and_readiness() {
        let pad = " ".repeat(70);
        let ok_framed = format!(
            "# BLOCK 1:\n# BLOCK 2:\n\
             [package]{pad}# | || [O.1] PKG        ||\n\
             [dependencies]{pad}# | || [O.2] ZERO_DEPS  ||\n\
             # BLOCK 3:\n# BLOCK 4:\n[package.metadata.audit]\n\
             # BLOCK 5:\n[package.metadata.closing]\n",
        );
        let mut r_framed = CheckReport::default();
        let f_flags = scan_toml_structure(
            &ok_framed,
            Some(Path::new("Cargo.toml")),
            None,
            Some(&mut r_framed),
        );
        assert_eq!(r_framed.error_count(), 0);
        assert!(f_flags.has_pkg_audit);
        assert!(f_flags.has_pkg_closing);

        assert!(toml_self_audit().is_ok());
        assert!(is_toml_auditor_ready());
        assert_eq!(toml_auditor_status(), "READY");
        assert_eq!(TOML_AUDITOR_ID, "omnicode.track7.validator.omnicheck.auditors.toml");
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe, Status Handshake & TOML Auditor Seal )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe & Status Handshake
// -----------------------------------------------------------------------------

/// Returns `true` when the native TOML auditor passes [`toml_self_audit`].
pub fn is_toml_auditor_ready() -> bool {
    toml_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for Track 7 auditor health dashboards.
pub fn toml_auditor_status() -> &'static str {
    if is_toml_auditor_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 5.2: Canonical TOML Auditor Identity Seal
// -----------------------------------------------------------------------------

/// Canonical identifier for the native TOML auditor.
pub const TOML_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.toml";
