// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( TOML Auditor: Block 4/5 Metadata Tables, Multiline FSM & Zero-Dep Gate )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/languages/traditional/toml/mod.rs
// @id            omnicode.track7.validator.omnicheck.auditors.toml
// @layer         Track 7: Automated Toolchain - Native TOML Contract Auditor
// @archetype     operational | native_toml_validator
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-12-24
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
    AuditScope, CheckReport, DataPairIdentity, ScopeMode, T4Verdict,
    audit_common_hygiene_scoped, detect_audit_scope, is_block_banner_line, strip_unquoted_hash,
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
    has_track_table: bool,
    track_kv: Vec<(String, String)>,
    has_package_table: bool,
    pkg_kv: Vec<(String, String)>,
    block1_toml_line: Option<usize>,
    seal_t4_state: Option<String>,
    has_audit_table: bool,
    has_closing_table: bool,
    has_pkg_audit: bool,
    has_pkg_closing: bool,
    saw_python_false: bool,
    #[allow(dead_code)]
    explicit_zero_deps_false: bool,
}

impl TomlManifestFlags {
    fn kv_val<'a>(kvs: &'a [(String, String)], key: &str) -> Option<&'a str> {
        kvs.iter()
            .rev()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    fn schema_val(&self, key: &str) -> Option<&str> {
        Self::kv_val(&self.schema_kv, key)
    }

    fn track_val(&self, key: &str) -> Option<&str> {
        Self::kv_val(&self.track_kv, key)
    }

    fn pkg_val(&self, key: &str) -> Option<&str> {
        Self::kv_val(&self.pkg_kv, key)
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

/// Unquotes matching `"..."`, `'...'`, `"""..."""`, or `'''...'''` TOML scalars.
fn unquote_toml_scalar(raw: &str) -> String {
    let t = strip_unquoted_hash(raw).trim();
    for delim in ["\"\"\"", "'''", "\"", "'"] {
        if t.len() >= delim.len() * 2 && t.starts_with(delim) && t.ends_with(delim) {
            return t[delim.len()..t.len() - delim.len()].to_string();
        }
    }
    t.to_string()
}

/// Detects whether `line` leaves an unclosed triple-quoted TOML multiline string open.
fn detect_unclosed_triple_delim(line: &str) -> Option<&'static str> {
    let bytes = line.as_bytes();
    let mut active: Option<&'static str> = None;
    let mut in_double = false;
    let mut in_single = false;
    let mut escaped = false;
    let mut i = 0usize;
    while i < bytes.len() {
        if let Some(delim) = active {
            if delim == "\"\"\"" && escaped {
                escaped = false;
                i += 1;
                continue;
            }
            if delim == "\"\"\"" && bytes[i] == b'\\' {
                escaped = true;
                i += 1;
                continue;
            }
            if line[i..].starts_with(delim) {
                active = None;
                i += 3;
                continue;
            }
            i += 1;
            continue;
        }
        if in_double {
            if escaped {
                escaped = false;
            } else if bytes[i] == b'\\' {
                escaped = true;
            } else if bytes[i] == b'"' {
                in_double = false;
            }
            i += 1;
        } else if in_single {
            if bytes[i] == b'\'' {
                in_single = false;
            }
            i += 1;
        } else if line[i..].starts_with("\"\"\"") {
            active = Some("\"\"\"");
            i += 3;
        } else if line[i..].starts_with("'''") {
            active = Some("'''");
            i += 3;
        } else if bytes[i] == b'"' {
            in_double = true;
            i += 1;
        } else if bytes[i] == b'\'' {
            in_single = true;
            i += 1;
        } else {
            i += 1;
        }
    }
    active
}

/// Scans unquoted `[`/`]` array and `{`/`}` inline-table depth deltas on one active TOML line.
fn scan_toml_delims(line: &str) -> (i32, i32, bool) {
    let bytes = line.as_bytes();
    let mut in_double = false;
    let mut in_single = false;
    let mut escaped = false;
    let mut bracket_delta = 0i32;
    let mut brace_delta = 0i32;
    let mut brace_underflow = false;
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if in_double {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_double = false;
            }
        } else if in_single {
            if b == b'\'' {
                in_single = false;
            }
        } else {
            match b {
                b'"' => in_double = true,
                b'\'' => in_single = true,
                b'[' => bracket_delta += 1,
                b']' => bracket_delta -= 1,
                b'{' => brace_delta += 1,
                b'}' => {
                    brace_delta -= 1;
                    if brace_delta < 0 {
                        brace_underflow = true;
                    }
                }
                _ => {}
            }
        }
        i += 1;
    }
    (bracket_delta, brace_delta, brace_underflow)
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
    let mut multiline_delim: Option<&'static str> = None;
    let mut array_depth = 0i32;
    let mut saw_block1 = false;
    let mut saw_block2 = false;
    let mut seen_blocks: [Option<usize>; 5] = [None; 5];
    let declared_zero_deps_false = text
        .lines()
        .any(|l| l.contains("@intake_posture") && l.contains("zero_deps=false"));
    let mut flags = TomlManifestFlags {
        explicit_zero_deps_false: declared_zero_deps_false,
        ..Default::default()
    };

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

        if let Some(delim) = multiline_delim {
            let active_seg = strip_unquoted_hash(line).trim();
            if active_seg.contains(delim) || raw_trimmed.ends_with(delim) {
                multiline_delim = None;
            }
            continue;
        }
        if raw_trimmed.starts_with('#') {
            if raw_trimmed.contains("BLOCK 1:") {
                saw_block1 = true;
            }
            if raw_trimmed.contains("BLOCK 2:") {
                saw_block2 = true;
            }
            if let (Some(p), Some(rl), Some(rep)) = (path, rules, report.as_deref_mut())
                && rl.require_5block
            {
                for (b_idx, marker) in rl.required_blocks.iter().enumerate() {
                    if b_idx < seen_blocks.len() && is_block_banner_line(line, marker) {
                        if let Some(first_line) = seen_blocks[b_idx] {
                            rep.push_error(
                                p,
                                Some(line_no),
                                format!(
                                    "Duplicate structural banner '{marker}' \
                                     (first seen at line {first_line})"
                                ),
                            );
                        } else {
                            seen_blocks[b_idx] = Some(line_no);
                        }
                    }
                }
            }
        }
        let trimmed = strip_unquoted_hash(line).trim();
        if trimmed.is_empty() {
            continue;
        }
        if array_depth > 0 {
            let (b_delta, br_delta, br_under) = scan_toml_delims(trimmed);
            array_depth = (array_depth + b_delta).max(0);
            if (br_delta != 0 || br_under)
                && let (Some(p), Some(rep)) = (path, report.as_deref_mut())
            {
                rep.push_error(
                    p,
                    Some(line_no),
                    format!("Malformed inline table braces inside array: '{trimmed}'"),
                );
            }
            continue;
        }
        if saw_block1 && !saw_block2 && flags.block1_toml_line.is_none() {
            flags.block1_toml_line = Some(line_no);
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
            } else if current_section == "track" {
                flags.has_track_table = true;
            } else if current_section == "package" {
                flags.has_package_table = true;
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

        if let Some(delim) = detect_unclosed_triple_delim(trimmed) {
            multiline_delim = Some(delim);
        } else if let Some((lhs, rhs)) = trimmed.split_once('=') {
            let rhs_t = rhs.trim();
            let (b_delta, br_delta, br_under) = scan_toml_delims(rhs_t);
            if b_delta > 0 {
                array_depth += b_delta;
            }
            if (br_delta != 0 || br_under)
                && let (Some(p), Some(rep)) = (path, report.as_deref_mut())
            {
                rep.push_error(
                    p,
                    Some(line_no),
                    format!("Unbalanced TOML inline table braces on '{trimmed}'"),
                );
            }
            let key = lhs.trim();
            if current_section == "schema" && !key.is_empty() {
                flags
                    .schema_kv
                    .push((key.to_string(), unquote_toml_scalar(rhs_t)));
            } else if current_section == "track" && !key.is_empty() {
                flags
                    .track_kv
                    .push((key.to_string(), unquote_toml_scalar(rhs_t)));
            } else if current_section == "package" && !key.is_empty() {
                flags
                    .pkg_kv
                    .push((key.to_string(), unquote_toml_scalar(rhs_t)));
            } else if current_section == "closing.seal" && key == "t4_state" {
                flags.seal_t4_state = Some(unquote_toml_scalar(rhs_t));
            }
        }

        if let (Some(p), Some(rl), Some(rep)) = (path, rules, report.as_deref_mut()) {
            let allow_declared_root_deps = declared_zero_deps_false
                && current_section == "dependencies"
                && p.to_str().is_none_or(|s| !s.contains("<TRACK "));
            if rl.max_external_deps == 0
                && !allow_declared_root_deps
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
/// and Block 4/5 sections using rules loaded into `rules` and explicit [`ScopeMode`].
pub fn audit_toml_content_scoped(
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

    let flags = scan_toml_structure(&text, Some(path), Some(rules), Some(report));
    verify_manifest_tables_scoped(path, &flags, rules, scope, report);
    if scope.has_block(1) {
        let assessment = crate::auditors::metadata::audit_metadata_scoped(
            path,
            &text,
            crate::auditors::metadata::MetadataFileKind::Toml,
            rules,
            scope,
            report,
        );
        if scope.has_block(2) {
            verify_x_hemisphere_parity(path, &assessment.extracted, &flags, rules, report);
        } else if rules.toml_block1_comment_only
            && let Some(bad_line) = flags.block1_toml_line
        {
            report.push_error(
                path,
                Some(bad_line),
                "TOML Block 1 must stay strictly comment-only (Option 1)",
            );
        }
    }
    if scope.has_block(2) {
        crate::auditors::opening::audit_opening_scoped(
            path,
            &text,
            crate::auditors::metadata::MetadataFileKind::Toml,
            rules,
            scope,
            report,
        );
    }
    if scope.has_block(3) {
        crate::auditors::body::audit_body_scoped(
            path,
            &text,
            crate::auditors::metadata::MetadataFileKind::Toml,
            rules,
            scope,
            report,
        );
    }
    if scope.has_block(4) {
        crate::auditors::audit::audit_audit_scoped(
            path,
            &text,
            crate::auditors::metadata::MetadataFileKind::Toml,
            rules,
            scope,
            report,
        );
    }
    if scope.has_block(5) {
        crate::auditors::closing::audit_closing_scoped(
            path,
            &text,
            crate::auditors::metadata::MetadataFileKind::Toml,
            rules,
            scope,
            report,
        );
    }

    let kind = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("toml");
    report.push_trace(
        "toml",
        path,
        format!(
            "{} lines; 5-Block + [tables] + zero-deps ({kind}, mask=0x{:02X})",
            text.lines().count(),
            scope.present_mask()
        ),
    );
}

/// Validates TOML table framing, dependency firewall, `[schema]` standard,
/// and Block 4/5 sections using rules loaded into `rules`.
pub fn audit_toml_content_with_rules(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    audit_toml_content_scoped(path, raw, rules, ScopeMode::Auto, report);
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

/// Enforces real Block 4/5 sections on manifests and `[schema]` data contracts,
/// respecting block presence under [`AuditScope::BlockUnit`].
fn verify_manifest_tables_scoped(
    path: &Path,
    flags: &TomlManifestFlags,
    rules: &RuleSet,
    scope: AuditScope,
    report: &mut CheckReport,
) {
    let file_name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
    if file_name == "track.toml" {
        if scope.has_block(4) && !flags.has_audit_table {
            report.push_error(
                path,
                None,
                "track.toml missing structured [audit.*] tables for Block 4",
            );
        }
        if scope.has_block(5) && !flags.has_closing_table {
            report.push_error(
                path,
                None,
                "track.toml missing structured [closing.*] tables for Block 5",
            );
        }
        if scope.has_block(2) && !flags.saw_python_false {
            report.push_error(path, None, "track.toml missing explicit python_allowed = false");
        }
    } else if file_name == "Cargo.toml" {
        if scope.has_block(4) && !flags.has_pkg_audit {
            report.push_error(
                path,
                None,
                "Cargo.toml missing structured [package.metadata.audit] for Block 4",
            );
        }
        if scope.has_block(5) && !flags.has_pkg_closing {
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
            if scope.has_block(4) && !flags.has_audit_table {
                report.push_error(
                    path,
                    None,
                    "Passive data contract missing Block 4 [audit.*] verification table",
                );
            }
            if scope.has_block(5) && !flags.has_closing_table {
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

fn semver_base_xyz(raw: &str) -> &str {
    let t = raw.trim();
    let no_pre = t.split('-').next().unwrap_or(t);
    no_pre.split('+').next().unwrap_or(no_pre).trim()
}

fn check_kv_parity<'a>(
    path: &Path,
    table_name: &str,
    keys: &[String],
    meta: &crate::auditors::metadata::ExtractedMetadata,
    report: &mut CheckReport,
    lookup: impl Fn(&str) -> Option<&'a str>,
) {
    for key in keys {
        if let (Some(b1), Some(b2)) = (meta.tags.get(key.as_str()), lookup(key.as_str())) {
            let t1 = b1.trim();
            let t2 = b2.trim();
            if !t1.is_empty() && !t2.is_empty() && t1 != t2 {
                report.push_error(
                    path,
                    None,
                    format!(
                        concat!(
                            "TOML X-Hemisphere parity drift: ",
                            "Block 1 @{k} ('{v1}') != [{t}].{k} ('{v2}')"
                        ),
                        k = key,
                        t = table_name,
                        v1 = t1,
                        v2 = t2,
                    ),
                );
            }
        }
    }
}

/// Enforces Option 1 comment-only Block 1 Vault and Static Hemisphere `X` parity
/// between Block 1 `@tags` and Block 2 TOML tables (`[schema]`, `[track]`, `[package]`).
fn verify_x_hemisphere_parity(
    path: &Path,
    meta: &crate::auditors::metadata::ExtractedMetadata,
    flags: &TomlManifestFlags,
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    if rules.toml_block1_comment_only
        && let Some(bad_line) = flags.block1_toml_line
    {
        report.push_error(
            path,
            Some(bad_line),
            concat!(
                "Option 1 TOML Block 1 must contain pure `#` comments only ",
                "(move active TOML below BLOCK 2:)"
            ),
        );
    }
    if !rules.toml_enforce_x_hemisphere_parity {
        return;
    }
    if flags.has_schema_table {
        check_kv_parity(
            path,
            "schema",
            &rules.toml_schema_parity_keys,
            meta,
            report,
            |k| flags.schema_val(k),
        );
    }
    if flags.has_track_table {
        check_kv_parity(
            path,
            "track",
            &rules.toml_track_parity_keys,
            meta,
            report,
            |k| flags.track_val(k),
        );
    }
    if rules.toml_cargo_version_prefix_match
        && flags.has_package_table
        && let (Some(b1), Some(b2)) = (meta.tags.get("version"), flags.pkg_val("version"))
    {
        let base1 = semver_base_xyz(b1);
        let base2 = semver_base_xyz(b2);
        if !base1.is_empty() && !base2.is_empty() && base1 != base2 {
            report.push_error(
                path,
                None,
                format!(
                    concat!(
                        "TOML X-Hemisphere parity drift: ",
                        "Block 1 @version '{v1}' (base '{x1}') != ",
                        "[package].version '{v2}' (base '{x2}')"
                    ),
                    v1 = b1,
                    v2 = b2,
                    x1 = base1,
                    x2 = base2,
                ),
            );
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
        "# BLOCK 1:\n# BLOCK 2:\n[schema]\nid = \"omnicode.demo\"\nname = \"demo\"\n",
        "version = \"0.1.3-dev\"\ninterface_rev = \"Rev 5\"\n",
        "passivity = \"wx_safe\"\ntablet_pair = \"demo.tablet\"\n",
        "# BLOCK 3:\n# BLOCK 4:\n[audit.invariants]\n",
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
    fn test_toml_sec3_invariants_full_native_toml_constructs_and_bad_inline_table() {
        let rich = sample_toml(concat!(
            "[schema]\n",
            "id = 'omnicode.v020.rich'\n",
            "name = 'rich_native_#0'\n",
            "version = '0.2.0-dev'\n",
            "interface_rev = 'Rev 5'\n",
            "passivity = 'wx_safe'\n",
            "tablet_pair = 'rich.tablet'\n",
            "notes = '''\n",
            "[dependencies]\n",
            "serde = \"1\"\n",
            "'''\n",
            "[opening.envelope]\n",
            "budget_bytes = 1_048_576\n",
            "limb_mask = 0x0000_FFFF\n",
            "flag_bits = 0b0000_1111\n",
            "corridor = { min = 16, ideal = 64, max = 256, fallback = 'min' }\n",
            "matrix = [\n",
            "  [1, 2],\n",
            "  [3, 4],\n",
            "]\n",
            "inline_rows = [\n",
            "  { tier = 'min', cap = 16 },\n",
            "  { tier = 'max', cap = 256 },\n",
            "]\n",
            "[audit.invariants]\n",
            "[closing.seal]\n",
            "t4_state = '+1:PROCEED'",
        ));
        let mut r_ok = CheckReport::default();
        audit_toml_content(Path::new("rich.toml"), rich.as_bytes(), &mut r_ok);
        assert_eq!(r_ok.verdict(), T4Verdict::Proceed, "{:?}", r_ok.issues);

        let bad_inline = sample_toml("[opening.envelope]\ncorridor = { min = 16, max = 256");
        let mut r_bad = CheckReport::default();
        audit_toml_content(Path::new("bad_inline.toml"), bad_inline.as_bytes(), &mut r_bad);
        assert_eq!(r_bad.verdict(), T4Verdict::Rollback);
        assert!(
            r_bad
                .issues
                .iter()
                .any(|i| i.message.contains("inline table braces")),
            "expected inline table brace error, got {:?}",
            r_bad.issues
        );
    }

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

    #[test]
    fn test_toml_sec1_x_hemisphere_parity_schema_track_and_cargo_pass() {
        let ok_schema = concat!(
            "# BLOCK 1:\n",
            "# @id            omnicode.demo.contract\n",
            "# @version       0.1.3-dev\n",
            "# @coordinate    13% of Cycle 0 toward 1.0.0\n",
            "# @interface_rev Rev 5\n",
            "# BLOCK 2:\n",
            "[schema]\n",
            "id = \"omnicode.demo.contract\"\n",
            "name = \"demo\"\n",
            "version = \"0.1.3-dev\"\n",
            "coordinate = \"13% of Cycle 0 toward 1.0.0\"\n",
            "interface_rev = \"Rev 5\"\n",
            "passivity = \"wx_safe\"\n",
            "tablet_pair = \"demo.tablet\"\n",
            "# BLOCK 3:\n# BLOCK 4:\n[audit.invariants]\n",
            "# BLOCK 5:\n[closing.seal]\nt4_state = \"+1:PROCEED\"\n",
        );
        let mut r_schema = CheckReport::default();
        audit_toml_content(Path::new("demo.toml"), ok_schema.as_bytes(), &mut r_schema);
        assert_eq!(r_schema.verdict(), T4Verdict::Proceed, "{:?}", r_schema.issues);

        let ok_track = concat!(
            "# BLOCK 1:\n",
            "# @id            omnicode.track7.manifest\n",
            "# @version       0.1.3-dev\n",
            "# @coordinate    13% of Cycle 0 toward 1.0.0\n",
            "# @interface_rev Rev 5\n",
            "# BLOCK 2:\n",
            "[track]\n",
            "id = \"track_7\"\n",
            "version = \"0.1.3-dev\"\n",
            "coordinate = \"13% of Cycle 0 toward 1.0.0\"\n",
            "interface_rev = \"Rev 5\"\n",
            "python_allowed = false\n",
            "# BLOCK 3:\n# BLOCK 4:\n[audit.invariants]\n",
            "# BLOCK 5:\n[closing.seal]\n",
        );
        let mut r_track = CheckReport::default();
        audit_toml_content(Path::new("track.toml"), ok_track.as_bytes(), &mut r_track);
        assert_eq!(r_track.verdict(), T4Verdict::Proceed, "{:?}", r_track.issues);

        let ok_cargo = concat!(
            "# BLOCK 1:\n",
            "# @id            omnicode.track7.validator.omnicheck\n",
            "# @version       0.1.3-dev\n",
            "# BLOCK 2:\n",
            "[package]\n",
            "name = \"omnicheck\"\n",
            "version = \"0.1.3\"\n",
            "# BLOCK 3:\n# BLOCK 4:\n[package.metadata.audit]\n",
            "# BLOCK 5:\n[package.metadata.closing]\n",
        );
        let mut r_cargo = CheckReport::default();
        audit_toml_content(Path::new("Cargo.toml"), ok_cargo.as_bytes(), &mut r_cargo);
        assert_eq!(r_cargo.verdict(), T4Verdict::Proceed, "{:?}", r_cargo.issues);
    }

    #[test]
    fn test_toml_sec2_never_fail_rejects_x_hemisphere_drift_and_block1_toml() {
        let bad_schema = concat!(
            "# BLOCK 1:\n",
            "# @id            omnicode.demo.contract\n",
            "# @version       0.1.3-dev\n",
            "# BLOCK 2:\n",
            "[schema]\n",
            "id = \"omnicode.demo.drifted\"\n",
            "name = \"demo\"\n",
            "version = \"0.1.9-dev\"\n",
            "interface_rev = \"Rev 5\"\n",
            "passivity = \"wx_safe\"\n",
            "tablet_pair = \"demo.tablet\"\n",
            "# BLOCK 3:\n# BLOCK 4:\n[audit.invariants]\n",
            "# BLOCK 5:\n[closing.seal]\nt4_state = \"+1:PROCEED\"\n",
        );
        let mut r_schema = CheckReport::default();
        audit_toml_content(Path::new("bad_schema.toml"), bad_schema.as_bytes(), &mut r_schema);
        assert_eq!(r_schema.verdict(), T4Verdict::Rollback);
        assert!(
            r_schema
                .issues
                .iter()
                .any(|i| i.message.contains("X-Hemisphere parity drift")),
            "expected schema parity drift error, got {:?}",
            r_schema.issues
        );

        let bad_track = concat!(
            "# BLOCK 1:\n",
            "# @version       0.1.3-dev\n",
            "# BLOCK 2:\n",
            "[track]\n",
            "id = \"track_7\"\n",
            "version = \"0.9.9-dev\"\n",
            "python_allowed = false\n",
            "# BLOCK 3:\n# BLOCK 4:\n[audit.invariants]\n",
            "# BLOCK 5:\n[closing.seal]\n",
        );
        let mut r_track = CheckReport::default();
        audit_toml_content(Path::new("track.toml"), bad_track.as_bytes(), &mut r_track);
        assert_eq!(r_track.verdict(), T4Verdict::Rollback);

        let bad_cargo = concat!(
            "# BLOCK 1:\n",
            "# @version       0.2.0-dev\n",
            "# BLOCK 2:\n",
            "[package]\n",
            "name = \"omnicheck\"\n",
            "version = \"0.1.3\"\n",
            "# BLOCK 3:\n# BLOCK 4:\n[package.metadata.audit]\n",
            "# BLOCK 5:\n[package.metadata.closing]\n",
        );
        let mut r_cargo = CheckReport::default();
        audit_toml_content(Path::new("Cargo.toml"), bad_cargo.as_bytes(), &mut r_cargo);
        assert_eq!(r_cargo.verdict(), T4Verdict::Rollback);

        let bad_block1_toml = concat!(
            "# BLOCK 1:\n",
            "[schema]\n",
            "id = \"omnicode.demo\"\n",
            "name = \"demo\"\n",
            "version = \"0.1.3-dev\"\n",
            "interface_rev = \"Rev 5\"\n",
            "passivity = \"wx_safe\"\n",
            "tablet_pair = \"demo.tablet\"\n",
            "# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n[audit.invariants]\n",
            "# BLOCK 5:\n[closing.seal]\n",
        );
        let mut r_b1 = CheckReport::default();
        audit_toml_content(Path::new("b1_leak.toml"), bad_block1_toml.as_bytes(), &mut r_b1);
        assert_eq!(r_b1.verdict(), T4Verdict::Rollback);
        assert!(
            r_b1.issues
                .iter()
                .any(|i| i.message.contains("pure `#` comments only")),
            "expected comment-only Block 1 error, got {:?}",
            r_b1.issues
        );

        let root_deps_declared = concat!(
            "# BLOCK 1:\n",
            "# @version       0.1.3-dev\n",
            "# BLOCK 2:\n",
            "# @intake_posture deps=Workspace+Crate(rustyline@18.0.1) | zero_deps=false\n",
            "[package]\n",
            "name = \"omnicode_workspace\"\n",
            "version = \"0.1.3\"\n",
            "[dependencies]\n",
            "rustyline = \"18.0.1\"\n",
            "# BLOCK 3:\n# BLOCK 4:\n[package.metadata.audit]\n",
            "# BLOCK 5:\n[package.metadata.closing]\n",
        );
        let mut r_root_ok = CheckReport::default();
        audit_toml_content(
            Path::new("Cargo.toml"),
            root_deps_declared.as_bytes(),
            &mut r_root_ok,
        );
        assert!(
            !r_root_ok
                .issues
                .iter()
                .any(|i| i.message.contains("Forbidden dependency entry")),
            "expected zero_deps=false outside <TRACK N> to allow [dependencies], got {:?}",
            r_root_ok.issues
        );

        let mut r_track_deps = CheckReport::default();
        audit_toml_content(
            Path::new("omnicode/<TRACK 0> : {Substrate}/Cargo.toml"),
            root_deps_declared.as_bytes(),
            &mut r_track_deps,
        );
        assert!(
            r_track_deps
                .issues
                .iter()
                .any(|i| i.message.contains("Forbidden dependency entry")),
            "expected zero_deps=false inside <TRACK N> to still fail, got {:?}",
            r_track_deps.issues
        );

        let undeclared_deps = root_deps_declared.replace("zero_deps=false", "zero_deps=true");
        let mut r_undeclared = CheckReport::default();
        audit_toml_content(
            Path::new("Cargo.toml"),
            undeclared_deps.as_bytes(),
            &mut r_undeclared,
        );
        assert!(
            r_undeclared
                .issues
                .iter()
                .any(|i| i.message.contains("Forbidden dependency entry")),
            "expected zero_deps=true in [dependencies] to fail, got {:?}",
            r_undeclared.issues
        );

        let dev_deps_declared =
            format!("{root_deps_declared}\n[dev-dependencies]\nfoo = \"1.0\"\n");
        let mut r_dev = CheckReport::default();
        audit_toml_content(
            Path::new("Cargo.toml"),
            dev_deps_declared.as_bytes(),
            &mut r_dev,
        );
        assert!(
            r_dev.issues.iter().any(|i| {
                i.message
                    .contains("Forbidden dependency entry inside [dev-dependencies]")
            }),
            "expected [dev-dependencies] to remain forbidden even with zero_deps=false, got {:?}",
            r_dev.issues
        );
    }

    #[test]
    fn test_toml_sec2_rejects_duplicate_block_banners_outside_multiline() {
        let dup_b3 = "# BLOCK 1:\n\
                      # @project OmniCode\n\
                      # @author CreativeWorkzStudio\n\
                      # @version 0.1.3-dev\n\
                      # @interface_rev Rev 5\n\
                      # BLOCK 2:\n\
                      [schema]\n\
                      id = \"omnicode.test.dup\"\n\
                      name = \"dup\"\n\
                      layer = \"data\"\n\
                      rank = 0\n\
                      version = \"0.1.3-dev\"\n\
                      interface_rev = \"Rev 5\"\n\
                      # BLOCK 3:\n\
                      # BLOCK 3:\n\
                      note = \"\"\"\n\
                      # BLOCK 3:\n\
                      \"\"\"\n\
                      # BLOCK 4:\n\
                      [audit.invariants]\n\
                      zero_deps = true\n\
                      # BLOCK 5:\n\
                      [closing.seal]\n\
                      t4_state = \"+1:PROCEED\"\n";
        let mut r_dup = CheckReport::default();
        audit_toml_content(Path::new("dup.toml"), dup_b3.as_bytes(), &mut r_dup);
        assert!(
            r_dup
                .issues
                .iter()
                .any(|i| i.message.contains("Duplicate structural banner 'BLOCK 3:'")),
            "expected duplicate BLOCK 3 error, got {:?}",
            r_dup.issues
        );

        let clean = dup_b3.replacen("# BLOCK 3:\n# BLOCK 3:\n", "# BLOCK 3:\n", 1);
        let mut r_ok = CheckReport::default();
        audit_toml_content(Path::new("ok.toml"), clean.as_bytes(), &mut r_ok);
        assert!(
            !r_ok
                .issues
                .iter()
                .any(|i| i.message.contains("Duplicate structural banner")),
            "did not expect duplicate banner error inside multiline string: {:?}",
            r_ok.issues
        );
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
