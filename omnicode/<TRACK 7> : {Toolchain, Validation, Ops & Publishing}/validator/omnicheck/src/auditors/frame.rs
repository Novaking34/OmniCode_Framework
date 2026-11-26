// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Frame Auditor: 80-Col Architectural Beams, W^X Passivity & Track Parity )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/frame.rs
// @id            omnicode.track7.validator.omnicheck.auditors.frame
// @layer         Track 7: Automated Toolchain - Native .frame Context Auditor
// @archetype     operational | native_frame_validator
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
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

use crate::auditors::metadata::{MetadataFileKind, audit_metadata_with_rules};
use crate::core::{
    CheckReport, LEGACY_VAULT_COLS, T4Verdict, audit_common_hygiene_with_rules,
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

/// Audits a `.frame` buffer using parameters loaded into `rules`.
pub fn audit_frame_content_with_rules(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    report.items_checked += 1;
    let vault_cap = expected_frame_beam_cols(rules.vault_cols);
    let legacy_cap = expected_frame_beam_cols(LEGACY_VAULT_COLS);
    let base_beam = rules.frame_beam_cols.max(8);
    let detected_beam_cols = if raw.starts_with(vault_cap.as_bytes()) {
        rules.vault_cols
    } else if raw.starts_with(legacy_cap.as_bytes()) {
        LEGACY_VAULT_COLS
    } else {
        base_beam
    };
    let mut frame_rules = rules.clone();
    if detected_beam_cols >= LEGACY_VAULT_COLS {
        frame_rules.max_line_cols = detected_beam_cols;
    }
    let Some(text) = audit_common_hygiene_with_rules(path, raw, true, &frame_rules, report)
    else {
        return;
    };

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

    let beam_cols = if lines[0] == vault_cap {
        rules.vault_cols
    } else if lines[0] == legacy_cap {
        LEGACY_VAULT_COLS
    } else {
        base_beam
    };
    let cap_beam = expected_frame_beam_cols(beam_cols);
    if lines[0] != cap_beam {
        report.push_error(
            path,
            Some(1),
            format!("Frame missing {beam_cols}-col top timber beam (+===...===+)"),
        );
    }
    if lines[lines.len() - 1] != cap_beam {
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
            && body.trim_start().starts_with("python_allowed")
        {
            if body.contains(":= false") || body.contains(":=false") {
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

    if sections == 0 {
        report.push_error(
            path,
            None,
            "Frame contains no labeled `+==[ section ]==+` interior beams",
        );
    }

    let meta_end = text.find("BLOCK 2:").unwrap_or(text.len());
    let meta_slice = &text[..meta_end];
    if !rules.wx_markers.iter().any(|m| meta_slice.contains(m.as_str())) {
        report.push_error(
            path,
            None,
            "Frame Block 1 missing W^X passivity marker (`wx_safe` or `pure_data`)",
        );
    }

    if path.file_name().and_then(|s| s.to_str()) == Some("track.frame") {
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

    audit_metadata_with_rules(path, &text, MetadataFileKind::Frame, rules, report);
    crate::auditors::opening::audit_opening_with_rules(
        path,
        &text,
        MetadataFileKind::Frame,
        rules,
        report,
    );
    crate::auditors::body::audit_body_with_rules(
        path,
        &text,
        MetadataFileKind::Frame,
        rules,
        report,
    );
    crate::auditors::audit::audit_audit_with_rules(
        path,
        &text,
        MetadataFileKind::Frame,
        rules,
        report,
    );
    crate::auditors::closing::audit_closing_with_rules(
        path,
        &text,
        MetadataFileKind::Frame,
        rules,
        report,
    );

    report.push_trace(
        "frame",
        path,
        format!("{} lines (beam={beam_cols}, {sections} sections)", lines.len()),
    );
}

/// Audits a `.frame` file using compiled Rev 5 default rules.
pub fn audit_frame_content(path: &Path, raw: &[u8], report: &mut CheckReport) {
    let defaults = RuleSet::builtin_rev5();
    audit_frame_content_with_rules(path, raw, &defaults, report);
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Companion `.toml` 1:1 Pairing Verifier
// -----------------------------------------------------------------------------

/// Runs [`audit_frame_content_with_rules`] and checks companion `.toml` reference
/// whenever a matching `<stem>.toml` file sits beside the `.frame` on disk.
pub fn audit_frame_with_pair_with_rules(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    audit_frame_content_with_rules(path, raw, rules, report);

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
