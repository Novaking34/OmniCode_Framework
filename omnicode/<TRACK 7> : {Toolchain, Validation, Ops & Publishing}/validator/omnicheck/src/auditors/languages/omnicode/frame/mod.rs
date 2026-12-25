// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Frame Auditor: 80-Col Architectural Beams, W^X Passivity & Track Parity )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/languages/omnicode/frame/mod.rs
// @id            omnicode.track7.validator.omnicheck.auditors.frame
// @layer         Track 7: Automated Toolchain - Native .frame Context Auditor
// @archetype     operational | native_frame_validator
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck`)
// @role          Enforce 80-Col Timber Beams, `+==[ sec ]==+`, W^X & Track Lock
// @maturity      Rev 5 5-Block Hardened | State-Aware .frame Structural Gate
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) single-pass beam & section scanner per `.frame` file
// @seams         in: core + rules | out: lib + track + cli frame command
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 80-col horizontal `+===...===+` beams & `+` caps.
//                3. Enforces W^X passivity (`#!` rejected, Block 1 `wx_safe`).
//                4. Verifies `track.frame` carries `audit` & `closing` sections.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Implements the native validator for `.frame` architectural boundary files
//   (such as `<TRACK N>/track.frame`), checking structural beam geometry,
//   section timber rails, Block 1..5 order, W^X passivity, and sibling pairing.
//
//   ### For Everyday Builders & Non-Programmers:
//   Checks `.frame` architectural blueprints like a carpenter inspects a door
//   frame -- making sure the 80-column top and bottom beams meet flush, the
//   section labels stay intact, and zero Python or executable tricks sneak in.
//
//   ### For Systems Programmers & Crate Architects:
//   Validates `expected_frame_beam_cols(rules.frame_beam_cols)` geometry,
//   non-empty `+==[ section ]==+` headers, left timber `|` posts, Block 1 W^X
//   markers, and optional sibling `<stem>.toml` references in one O(N) pass.
// =============================================================================

//! Native structural and W^X passivity auditor for `.frame` architectural files.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Frame Geometry Constants & Core Hygiene Imports )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Standard Library & Core Hygiene Imports
// -----------------------------------------------------------------------------

use std::path::Path;

use crate::auditors::metadata::{MetadataFileKind, audit_metadata_scoped};
use crate::core::{
    CheckReport, LEGACY_VAULT_COLS, ScopeMode, T4Verdict, audit_common_hygiene_scoped,
    detect_audit_scope,
};
use crate::rules::RuleSet;

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Canonical Frame Beam Column Constants & Constructor
// -----------------------------------------------------------------------------

/// Canonical Rev 5 width for `.frame` horizontal structural beams (`80` cols).
pub const FRAME_BEAM_COLS: usize = 80;

/// Constructs the exact `cols`-column outer `+===...===+` beam string.
pub fn expected_frame_beam_cols(cols: usize) -> String {
    let inner = cols.saturating_sub(2);
    format!("+{}+", "=".repeat(inner))
}

/// Constructs an Option A split-pillar `.frame` outer beam (`+===...===+===+`).
pub fn expected_frame_pillar_beam_cols(cols: usize) -> String {
    let pillar_idx = crate::core::vault_pillar_idx_for_width(cols);
    if pillar_idx < 4 || cols <= pillar_idx + 2 {
        return expected_frame_beam_cols(cols);
    }
    let left_eq = pillar_idx - 1;
    let right_eq = cols - pillar_idx - 2;
    format!("+{}+{}+", "=".repeat(left_eq), "=".repeat(right_eq))
}

/// Returns `true` when `line` matches either unbroken or split-pillar outer beam at `cols`.
fn is_valid_frame_outer_beam(line: &str, cols: usize) -> bool {
    line == expected_frame_beam_cols(cols) || line == expected_frame_pillar_beam_cols(cols)
}

/// Constructs the canonical 80-column `.frame` outer beam divider string.
pub fn expected_frame_beam() -> String {
    expected_frame_beam_cols(FRAME_BEAM_COLS)
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Structural Beam Collider, Section Verifier & Sibling Pairing )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Core `.frame` Geometry & W^X Passivity Auditor
// -----------------------------------------------------------------------------

/// Audits a `.frame` buffer using parameters loaded into `rules` and explicit [`ScopeMode`].
pub fn audit_frame_content_scoped(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    scope_mode: ScopeMode,
    report: &mut CheckReport,
) {
    report.items_checked += 1;
    let vault_cap = expected_frame_beam_cols(rules.vault_cols);
    let vault_pillar_cap = expected_frame_pillar_beam_cols(rules.vault_cols);
    let legacy_cap = expected_frame_beam_cols(LEGACY_VAULT_COLS);
    let legacy_pillar_cap = expected_frame_pillar_beam_cols(LEGACY_VAULT_COLS);
    let base_beam = rules.frame_beam_cols.max(8);
    let detected_beam_cols = if raw.starts_with(vault_cap.as_bytes())
        || raw.starts_with(vault_pillar_cap.as_bytes())
    {
        rules.vault_cols
    } else if raw.starts_with(legacy_cap.as_bytes())
        || raw.starts_with(legacy_pillar_cap.as_bytes())
    {
        LEGACY_VAULT_COLS
    } else {
        base_beam
    };
    let mut frame_rules = rules.clone();
    if detected_beam_cols >= LEGACY_VAULT_COLS {
        frame_rules.max_line_cols = detected_beam_cols;
    }
    let raw_str = std::str::from_utf8(raw).unwrap_or("");
    let scope = detect_audit_scope(path, raw_str, scope_mode);
    let Some(text) =
        audit_common_hygiene_scoped(path, raw, true, &frame_rules, scope, report)
    else {
        return;
    };
    let scope = detect_audit_scope(path, &text, scope_mode);

    let lines: Vec<&str> = text.lines().collect();
    if lines.len() < 7 {
        report.push_error(
            path,
            Some(1),
            format!("Frame envelope too short ({} lines < 7 minimum)", lines.len()),
        );
        return;
    }

    if rules.forbid_shebang && lines[0].starts_with("#!") {
        report.push_error(
            path,
            Some(1),
            "Frame envelope must remain W^X passive (`#!` shebang forbidden)",
        );
    }

    let beam_cols = if is_valid_frame_outer_beam(lines[0], rules.vault_cols) {
        rules.vault_cols
    } else if is_valid_frame_outer_beam(lines[0], LEGACY_VAULT_COLS) {
        LEGACY_VAULT_COLS
    } else {
        base_beam
    };
    if !is_valid_frame_outer_beam(lines[0], beam_cols) {
        report.push_error(
            path,
            Some(1),
            format!("Frame missing {beam_cols}-col top timber beam (+===...===+)"),
        );
    }
    if !is_valid_frame_outer_beam(lines[lines.len() - 1], beam_cols) {
        report.push_error(
            path,
            Some(lines.len()),
            format!("Frame missing {beam_cols}-col bottom timber beam (+===...===+)"),
        );
    }

    let mut sections = 0usize;
    let mut has_audit_sec = false;
    let mut has_closing_sec = false;
    let mut in_track_sec = false;
    let mut saw_python_false = false;

    for (idx, line) in lines.iter().enumerate() {
        let line_no = idx + 1;
        let trimmed = line.trim();
        if trimmed.starts_with("+==") || trimmed.starts_with("+--") {
            if line.len() != beam_cols || !line.ends_with('+') {
                let len = line.len();
                report.push_error(
                    path,
                    Some(line_no),
                    format!("Frame beam misaligned: len {len} != {beam_cols} cols or missing '+'"),
                );
            }
            if let Some(rest) = trimmed.strip_prefix("+==[") {
                match rest.find(']') {
                    Some(end) if !rest[..end].trim().is_empty() => {
                        let sec_name = rest[..end].trim();
                        sections += 1;
                        in_track_sec = sec_name == "track";
                        if sec_name == "audit" || sec_name.starts_with("audit.") {
                            has_audit_sec = true;
                        }
                        if sec_name == "closing" || sec_name.starts_with("closing.") {
                            has_closing_sec = true;
                        }
                    }
                    _ => report.push_error(
                        path,
                        Some(line_no),
                        "Malformed `.frame` section beam (`+==[ name ]===+` expected)",
                    ),
                }
            } else {
                in_track_sec = false;
            }
            continue;
        }

        if !line.starts_with('|') {
            report.push_error(
                path,
                Some(line_no),
                "Frame interior row missing left timber post '|' at col 1",
            );
        }

        if in_track_sec
            && let Some(body) = line.strip_prefix('|')
            && let Some(pos) = body.find("python_allowed")
        {
            let tail = &body[pos..];
            if tail.contains(":= false") || tail.contains(":=false") {
                saw_python_false = true;
            } else {
                report.push_error(
                    path,
                    Some(line_no),
                    "track.frame must keep `python_allowed := false`",
                );
            }
        }
    }

    if sections == 0
        && (!scope.is_block_unit()
            || scope.has_block(2)
            || scope.has_block(3)
            || scope.has_block(4)
            || scope.has_block(5))
    {
        report.push_error(
            path,
            None,
            "Frame contains no labeled `+==[ section ]==+` interior beams",
        );
    }

    if scope.has_block(1) {
        let meta_end = text.find("BLOCK 2:").unwrap_or(text.len());
        let meta_slice = &text[..meta_end];
        if !rules.wx_markers.iter().any(|m| meta_slice.contains(m.as_str())) {
            report.push_error(
                path,
                None,
                "Frame Block 1 missing W^X passivity marker (`wx_safe` or `pure_data`)",
            );
        }
    }

    if !scope.is_block_unit() && path.file_name().and_then(|s| s.to_str()) == Some("track.frame") {
        if !has_audit_sec {
            report.push_error(
                path,
                None,
                "track.frame missing `+==[ audit.* ]==+` section for Block 4",
            );
        }
        if !has_closing_sec {
            report.push_error(
                path,
                None,
                "track.frame missing `+==[ closing.* ]==+` section for Block 5",
            );
        }
        if !saw_python_false {
            report.push_error(
                path,
                None,
                "track.frame missing explicit `python_allowed := false` invariant",
            );
        }
    }

    if scope.has_block(1) {
        audit_metadata_scoped(path, &text, MetadataFileKind::Frame, rules, scope, report);
    }
    if scope.has_block(2) {
        crate::auditors::opening::audit_opening_scoped(
            path,
            &text,
            MetadataFileKind::Frame,
            rules,
            scope,
            report,
        );
    }
    if scope.has_block(3) {
        crate::auditors::body::audit_body_scoped(
            path,
            &text,
            MetadataFileKind::Frame,
            rules,
            scope,
            report,
        );
    }
    if scope.has_block(4) {
        crate::auditors::audit::audit_audit_scoped(
            path,
            &text,
            MetadataFileKind::Frame,
            rules,
            scope,
            report,
        );
    }
    if scope.has_block(5) {
        crate::auditors::closing::audit_closing_scoped(
            path,
            &text,
            MetadataFileKind::Frame,
            rules,
            scope,
            report,
        );
    }

    report.push_trace(
        "frame",
        path,
        format!(
            "{} lines (beam={beam_cols}, {sections} sections, mask=0x{:02X})",
            lines.len(),
            scope.present_mask()
        ),
    );
}

/// Audits a `.frame` buffer using parameters loaded into `rules`.
pub fn audit_frame_content_with_rules(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    audit_frame_content_scoped(path, raw, rules, ScopeMode::Auto, report);
}

/// Audits a `.frame` file using compiled Rev 5 default rules.
pub fn audit_frame_content(path: &Path, raw: &[u8], report: &mut CheckReport) {
    let defaults = RuleSet::builtin_rev5();
    audit_frame_content_with_rules(path, raw, &defaults, report);
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Companion `.toml` 1:1 Pairing Verifier
// -----------------------------------------------------------------------------

/// Runs [`audit_frame_content_scoped`] and checks companion `.toml` reference
/// whenever a matching `<stem>.toml` file sits beside a whole `.frame` on disk.
pub fn audit_frame_with_pair_scoped(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    scope_mode: ScopeMode,
    report: &mut CheckReport,
) {
    audit_frame_content_scoped(path, raw, rules, scope_mode, report);

    let raw_str = std::str::from_utf8(raw).unwrap_or("");
    if detect_audit_scope(path, raw_str, scope_mode).is_block_unit() {
        return;
    }
    let sibling_toml = path.with_extension("toml");
    if sibling_toml.exists()
        && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
        && let Ok(text) = std::str::from_utf8(raw)
    {
        let expected_pair = format!("{stem}.toml");
        if !text.contains(&expected_pair) {
            report.push_error(
                path,
                None,
                format!("Sibling '{expected_pair}' exists but is unreferenced inside .frame"),
            );
        }
    }
}

/// Runs [`audit_frame_content_with_rules`] and checks companion `.toml` reference
/// whenever a matching `<stem>.toml` file sits beside the `.frame` on disk.
pub fn audit_frame_with_pair_with_rules(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    audit_frame_with_pair_scoped(path, raw, rules, ScopeMode::Auto, report);
}

/// Runs companion `.toml` pair verification for `.frame` files using Rev 5 defaults.
pub fn audit_frame_with_pair(path: &Path, raw: &[u8], report: &mut CheckReport) {
    let defaults = RuleSet::builtin_rev5();
    audit_frame_with_pair_with_rules(path, raw, &defaults, report);
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Internal Frame Auditor Self-Audit Probe & 4-Section Ontological Tests )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Pure In-Memory Frame Self-Audit Probe
// -----------------------------------------------------------------------------

/// Executes O(1) pure in-memory verification of `.frame` beam & W^X gates.
///
/// # Errors
/// Returns a static diagnostic string if beam construction or fault rejection drifts.
pub fn frame_self_audit() -> Result<(), &'static str> {
    if expected_frame_beam().len() != FRAME_BEAM_COLS {
        return Err("frame self-audit failed: beam width != FRAME_BEAM_COLS");
    }

    let valid = sample_valid_frame();
    let mut ok_report = CheckReport::default();
    audit_frame_content(Path::new("track.frame"), valid.as_bytes(), &mut ok_report);
    if ok_report.verdict() != T4Verdict::Proceed {
        return Err("frame self-audit failed: valid 80-col track.frame rejected");
    }

    let bad_beam = valid.replacen("+==[ track ]===", "+=[ track ]===", 1);
    let mut beam_report = CheckReport::default();
    audit_frame_content(Path::new("bad.frame"), bad_beam.as_bytes(), &mut beam_report);
    if beam_report.verdict() != T4Verdict::Rollback {
        return Err("frame self-audit failed: malformed section beam escaped");
    }

    let missing_wx = valid.replacen("wx_safe", "unknown", 1);
    let mut wx_report = CheckReport::default();
    audit_frame_content(Path::new("nowx.frame"), missing_wx.as_bytes(), &mut wx_report);
    if wx_report.verdict() != T4Verdict::Rollback {
        return Err("frame self-audit failed: missing Block 1 W^X marker escaped");
    }

    Ok(())
}

/// Formats a labeled `+==[ label ]===+` horizontal beam padded to `cols`.
fn section_beam(cols: usize, label: &str) -> String {
    let prefix = format!("+==[ {label} ]");
    let fill = cols.saturating_sub(prefix.len() + 1);
    format!("{prefix}{}+", "=".repeat(fill))
}

/// Builds a canonical 80-column in-memory `track.frame` fixture for self-audits and tests.
fn sample_valid_frame() -> String {
    let beam = expected_frame_beam();
    let sec_track = section_beam(FRAME_BEAM_COLS, "track");
    let sec_audit = section_beam(FRAME_BEAM_COLS, "audit.invariants");
    let sec_close = section_beam(FRAME_BEAM_COLS, "closing.seal");
    format!(
        "{beam}\n\
         | BLOCK 1: METADATA | Synthetic Track Frame [wx_safe]\n\
         {sec_track}\n\
         |   id             := \"sample\"\n\
         |   python_allowed := false\n\
         | BLOCK 2: OPENING | Bounds\n\
         | BLOCK 3: BODY | Seams\n\
         | BLOCK 4: AUDIT | Invariants\n\
         {sec_audit}\n\
         |   ascii_only     := true\n\
         | BLOCK 5: CLOSING | Seal\n\
         {sec_close}\n\
         |   status         := \"OK\"\n\
         {beam}\n"
    )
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
    fn test_frame_sec1_always_pass_80col_track_frame() {
        let doc = sample_valid_frame();
        let mut r = CheckReport::default();
        audit_frame_content(Path::new("track.frame"), doc.as_bytes(), &mut r);
        assert_eq!(r.verdict(), T4Verdict::Proceed, "issues: {:?}", r.issues);
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fault Inversion & Graceful Degradation)
    // -------------------------------------------------------------------------

    #[test]
    fn test_frame_sec2_never_fail_rejects_broken_beam_and_shebang() {
        let doc = sample_valid_frame();
        let shebang = format!("#!/bin/sh\n{doc}");
        let mut r = CheckReport::default();
        audit_frame_content(Path::new("exec.frame"), shebang.as_bytes(), &mut r);
        assert_eq!(r.verdict(), T4Verdict::Rollback);

        let short_beam = doc.replacen(&expected_frame_beam(), "+==+", 1);
        let mut r2 = CheckReport::default();
        audit_frame_content(Path::new("short.frame"), short_beam.as_bytes(), &mut r2);
        assert_eq!(r2.verdict(), T4Verdict::Rollback);
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Timber Post, Python Flag & W^X Guards)
    // -------------------------------------------------------------------------

    #[test]
    fn test_frame_sec3_invariants_python_and_left_post() {
        let doc = sample_valid_frame().replacen(
            "python_allowed := false",
            "python_allowed := true",
            1,
        );
        let mut r = CheckReport::default();
        audit_frame_content(Path::new("track.frame"), doc.as_bytes(), &mut r);
        assert_eq!(r.verdict(), T4Verdict::Rollback);

        let no_post = sample_valid_frame().replacen("|   id", "    id", 1);
        let mut r2 = CheckReport::default();
        audit_frame_content(Path::new("nopost.frame"), no_post.as_bytes(), &mut r2);
        assert_eq!(r2.verdict(), T4Verdict::Rollback);
    }

    #[test]
    fn test_frame_sec3_option_a_templates_and_legacy_outdated() {
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let tpl_dir = manifest_dir.join("../templates/frame");
        let mut shaped = String::new();
        for name in [
            "metadata_block.frame",
            "opening_block.frame",
            "body_block.frame",
            "audit_block.frame",
            "closing_block.frame",
        ] {
            if !shaped.is_empty() && !shaped.ends_with('\n') {
                shaped.push('\n');
            }
            let part = std::fs::read_to_string(tpl_dir.join(name)).expect("read frame tpl");
            shaped.push_str(&part);
        }
        let old_seal = concat!(
            "OMNI-SEAL-V2:<O|C>:<24-HEX-HMAC96>:<48-HEX-CAPSULE>",
            "                                       ",
        );
        let new_seal = concat!(
            "OMNI-SEAL-V2:O:0123456789abcdef01234567:",
            "0123456789abcdef0123456789abcdef0123456789abcdef  ",
        );
        let filled = shaped
            .replacen("\"<YYYY-MM-DD>\"", "\"2026-12-22\"  ", 1)
            .replacen("\"<Book Chapter:Verse>\"", "\"Ezekiel 40:3\"        ", 1)
            .replacen("\"<Book Chapter:Verse>\"", "\"Ephesians 2:21\"      ", 1)
            .replacen(old_seal, new_seal, 1);
        let mut r_tpl = CheckReport::default();
        audit_frame_content(Path::new("track.frame"), filled.as_bytes(), &mut r_tpl);
        let non_crypto_errs: Vec<_> = r_tpl
            .issues
            .iter()
            .filter(|i| {
                i.severity == crate::core::Severity::Error && !i.message.contains("HMAC-96")
            })
            .collect();
        assert!(non_crypto_errs.is_empty(), "issues: {non_crypto_errs:?}");
        assert_eq!(r_tpl.opening_standard, 1);
        assert_eq!(r_tpl.body_standard, 1);
        assert_eq!(r_tpl.audit_standard, 1);
        assert_eq!(r_tpl.closing_standard, 1);

        let t7_frame_path = manifest_dir.join("../../track.frame");
        let t7_raw = std::fs::read(&t7_frame_path).expect("read Track 7 track.frame");
        let mut r_t7 = CheckReport::default();
        audit_frame_content(&t7_frame_path, &t7_raw, &mut r_t7);
        assert_eq!(r_t7.error_count(), 0, "issues: {:?}", r_t7.issues);
        assert_eq!(r_t7.metadata_standard, 1);
        assert_eq!(r_t7.opening_standard, 1);
        assert_eq!(r_t7.body_standard, 1);
        assert_eq!(r_t7.audit_standard, 1);
        assert_eq!(r_t7.closing_standard, 1);

        let legacy_frame = sample_valid_frame().replacen(
            "| BLOCK 1: METADATA | Synthetic Track Frame [wx_safe]\n",
            "| BLOCK 1: METADATA | Synthetic Track Frame [wx_safe]\n\
             | @project OmniCode\n\
             | @date 2026-11-21\n",
            1,
        );
        let mut r_leg = CheckReport::default();
        audit_frame_content(Path::new("track.frame"), legacy_frame.as_bytes(), &mut r_leg);
        assert_eq!(r_leg.error_count(), 0, "issues: {:?}", r_leg.issues);
        assert_eq!(r_leg.metadata_outdated, 1);
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (System Integration & Epilogue Readiness)
    // -------------------------------------------------------------------------

    #[test]
    fn test_frame_sec4_emergence_self_audit_and_readiness() {
        assert!(frame_self_audit().is_ok());
        assert!(is_frame_auditor_ready());
        assert_eq!(frame_auditor_status(), "READY");
        assert_eq!(FRAME_AUDITOR_ID, "omnicode.track7.validator.omnicheck.auditors.frame");
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe, Status Handshake & Frame Auditor Seal )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe & Status Handshake
// -----------------------------------------------------------------------------

/// Returns `true` when the `.frame` auditor passes [`frame_self_audit`].
pub fn is_frame_auditor_ready() -> bool {
    frame_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for Track 7 `.frame` telemetry cards.
pub fn frame_auditor_status() -> &'static str {
    if is_frame_auditor_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 5.2: Canonical Frame Auditor Identity Seal
// -----------------------------------------------------------------------------

/// Canonical identifier for the native `.frame` architectural auditor.
pub const FRAME_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.frame";
