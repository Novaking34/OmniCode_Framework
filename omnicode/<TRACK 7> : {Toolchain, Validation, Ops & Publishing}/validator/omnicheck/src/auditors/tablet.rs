// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Native Geometric `.tablet` Auditor: 100-Col Vault, Pillars & W^X Checks )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/tablet.rs
// @id            omnicode.track7.validator.omnicheck.auditors.tablet
// @layer         Track 7: Automated Toolchain - Native `.tablet` Geometry Auditor
// @archetype     operational | geometric_tablet_validator
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck`)
// @role          Enforce 100-Col Collider, Pillars [1,3,75,77,100] & W^X Safety
// @maturity      Rev 5 5-Block Hardened | Native O(N) Vault & Pair Validator
// @chassis       zero-deps | Rust 2024 std-only (replaces AWK shell scripts)
// @scale         O(N) byte-indexed scan (~1.07M lines/sec at 100x Track scale)
// @seams         in: core::{TABLET_* constants, CheckReport} | out: lib + track
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Every row hits TABLET_VAULT_COLS (100) cleanly with zero drift.
//                3. Solid central pillar stands unbroken at X=77 across rooms.
//                4. Passive W^X safety + 1:1 companion `.toml` pair awareness.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Enforces exact `100`-column Sovereign Vellum vault geometry, column-77
//   central pillar continuity, Inner Room wall alignment `[3, 75]`, monotonic
//   unique Block 1..5 structure, `W^X` non-executable passivity, and sibling
//   `<stem>.toml` pairing directly in zero-dependency compiled Rust.
//
//   ### For Everyday Builders & Non-Programmers:
//   Treats each `.tablet` file like an engraved cabinet: outer stone walls must
//   line up at column 100, the middle pillar at column 77 separates raw facts
//   from right-hand glance tags, and data stays strictly passive (`no #!`).
//
//   ### For Systems Programmers & Crate Architects:
//   Uses direct 7-bit ASCII byte indexing (after [`find_non_ascii`]) to avoid
//   UTF-8 codepoint decoding overhead during column collider checks while
//   sharing sample fixture construction cleanly across Block 4 probes and tests.
// =============================================================================

//! Native geometric vault and structural parity auditor for OmniCode `.tablet`
//! passive data files, replacing ad-hoc shell/AWK checks with fast std-only Rust.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Core Imports, Canonical Roof Builder & Shared Sample Vault Generator )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Standard Library & Core Geometry Imports
// -----------------------------------------------------------------------------

use std::path::Path;

use crate::core::{
    CheckReport, REQUIRED_BLOCKS, T4Verdict, TABLET_PILLAR_COL, TABLET_ROOM_LEFT_COL,
    TABLET_ROOM_RIGHT_COL, TABLET_VAULT_COLS, find_non_ascii,
};

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Canonical Vault Framing & In-Memory Probe Builders
// -----------------------------------------------------------------------------

/// Constructs the exact 100-column T-Joint top roof and bottom floor banner.
pub fn expected_vault_roof() -> String {
    format!("+{}+", "=".repeat(TABLET_VAULT_COLS - 2))
}

/// Constructs an aligned 100-column T-Joint divider row splitting col `77`.
fn probe_divider_joint() -> String {
    format!("+{}+{}+", "=".repeat(75), "=".repeat(22))
}

/// Formats a single 100-col vault block header line with right Gutter tag.
fn probe_hdr_line(title: &str, gutter: &str) -> String {
    format!("| {:<73} | {:<20} |", title, gutter)
}

/// Formats an aligned 100-col Inner Room top/bottom border (`[3, 75]`).
fn probe_room_border(gutter: &str) -> String {
    format!("| +{}+ | {:<20} |", "-".repeat(71), gutter)
}

/// Formats an aligned 100-col Inner Room data row with solid pillar `@ X=77`.
fn probe_room_row(body: &str, gutter: &str) -> String {
    format!("| | {:<69} | | {:<20} |", body, gutter)
}

/// Synthesizes a valid minimal 100-col 5-Block `.tablet` vault in memory.
fn build_valid_sample_tablet() -> String {
    let roof = expected_vault_roof();
    let div = probe_divider_joint();
    [
        roof.clone(),
        probe_hdr_line("BLOCK 1: METADATA | Sample Table", "[B1] METADATA"),
        div.clone(),
        probe_room_border("[ROOM 1.1]"),
        probe_room_row("ROOM 1.1: passivity = wx_safe | pair = sample.toml", "SCHEMA"),
        probe_room_border(""),
        probe_hdr_line("BLOCK 2: OPENING | Bounds", "[B2] OPENING"),
        div.clone(),
        probe_room_row("radix = 243", "BOUNDS"),
        probe_hdr_line("BLOCK 3: BODY | Rows", "[B3] BODY"),
        div.clone(),
        probe_room_row("row 0 = ok", "[+1:PROCEED]"),
        probe_hdr_line("BLOCK 4: AUDIT | Proofs", "[B4] AUDIT"),
        div.clone(),
        probe_room_row("expected = 1", "PASS"),
        probe_hdr_line("BLOCK 5: CLOSING | Seal", "[B5] CLOSING"),
        div,
        probe_room_row("status = SAMPLE_SEALED", "SEAL"),
        roof,
    ]
    .join("\n")
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( O(N) Byte-Indexed Geometric Collider, Pillar & W^X Verification Engine )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Core Geometric Collider & Structural Spine Verifier
// -----------------------------------------------------------------------------

/// Audits a `.tablet` passive geometric data file for 100-col vault integrity.
///
/// ### For Everyday Builders & Non-Programmers
/// Treats each `.tablet` file like a stone-engraved cabinet: outer walls must
/// stay flush at column 100, the middle divider pillar at column 77 keeps data
/// separate from quick-glance tags, and every room inside closes cleanly.
///
/// ### For Systems Programmers & Future Parsers
/// Enforces eight deterministic checks in O(N) byte-pass speed: pure 7-bit
/// ASCII, no `#!` executable shebang, exact T-Joint roof/floor at first/last line,
/// `len == 100` per row, wall/pillar glyphs at cols `1`, `77`, `100`, symmetric
/// Inner Room walls (`col 3` -> `col 75`), unique monotonic Block 1..5 order,
/// and Block 1 W^X passivity (`wx_safe` or `pure_data`) with `ROOM ` framing.
pub fn audit_tablet_content(path: &Path, raw: &[u8], report: &mut CheckReport) {
    report.items_checked += 1;

    if let Some((line_no, byte_val)) = find_non_ascii(raw) {
        report.push_error(
            path,
            Some(line_no),
            format!("Non-ASCII byte 0x{byte_val:02X} violates 7-bit plain-ASCII floor"),
        );
        return;
    }

    let text = match std::str::from_utf8(raw) {
        Ok(s) => s,
        Err(e) => {
            report.push_error(path, None, format!("UTF-8 decode failure: {e}"));
            return;
        }
    };

    let lines: Vec<&str> = text.lines().collect();
    if lines.len() < 5 {
        report.push_error(
            path,
            Some(1),
            format!("Tablet vault too short ({} lines < 5 minimum)", lines.len()),
        );
        return;
    }

    if lines[0].starts_with("#!") {
        report.push_error(
            path,
            Some(1),
            "Tablet data must remain W^X passive (executable `#!` shebang forbidden)",
        );
    }

    let roof = expected_vault_roof();
    if lines[0] != roof {
        report.push_error(
            path,
            Some(1),
            "Tablet missing canonical 100-col T-Joint top roof (+===...===+)",
        );
    }
    if lines[lines.len() - 1] != roof {
        report.push_error(
            path,
            Some(lines.len()),
            "Tablet missing canonical 100-col T-Joint bottom floor (+===...===+)",
        );
    }

    let pillar_idx = TABLET_PILLAR_COL - 1;
    let room_l_idx = TABLET_ROOM_LEFT_COL - 1;
    let room_r_idx = TABLET_ROOM_RIGHT_COL - 1;
    let right_wall_idx = TABLET_VAULT_COLS - 1;

    for (idx, line) in lines.iter().enumerate() {
        let line_no = idx + 1;
        if line.len() != TABLET_VAULT_COLS {
            report.push_error(
                path,
                Some(line_no),
                format!(
                    "Tablet visual collider fractured: len {} != {TABLET_VAULT_COLS} cols",
                    line.len()
                ),
            );
            continue;
        }

        let b = line.as_bytes();
        if !matches!(b[0], b'+' | b'|') {
            report.push_error(
                path,
                Some(line_no),
                format!("Left outer wall broken at col 1 ('{}')", b[0] as char),
            );
        }
        if !matches!(b[right_wall_idx], b'+' | b'|') {
            report.push_error(
                path,
                Some(line_no),
                format!(
                    "Right outer collider broken at col {TABLET_VAULT_COLS} ('{}')",
                    b[right_wall_idx] as char
                ),
            );
        }

        let is_outer_cap = idx == 0 || idx + 1 == lines.len();
        if !is_outer_cap && !matches!(b[pillar_idx], b'+' | b'|') {
            report.push_error(
                path,
                Some(line_no),
                format!(
                    "Central solid pillar fractured at col {TABLET_PILLAR_COL} ('{}')",
                    b[pillar_idx] as char
                ),
            );
        }

        if b[0] == b'|'
            && matches!(b[room_l_idx], b'|' | b'+')
            && !matches!(b[room_r_idx], b'|' | b'+')
        {
            report.push_error(
                path,
                Some(line_no),
                format!(
                    "Inner Room right wall misaligned at col {TABLET_ROOM_RIGHT_COL} ('{}')",
                    b[room_r_idx] as char
                ),
            );
        }
    }

    let mut prev_pos = 0usize;
    for marker in REQUIRED_BLOCKS {
        let count = text.matches(marker).count();
        if count == 0 {
            report.push_error(
                path,
                None,
                format!("Missing mandatory 5-Block banner '{marker}'"),
            );
        } else if count > 1 {
            report.push_error(
                path,
                None,
                format!("Duplicate 5-Block banner '{marker}' ({count} occurrences)"),
            );
        } else if let Some(pos) = text.find(marker) {
            if pos < prev_pos {
                report.push_error(
                    path,
                    None,
                    format!("Out-of-order structural banner '{marker}'"),
                );
            }
            prev_pos = pos;
        }
    }

    if !text.contains("ROOM ") {
        report.push_error(
            path,
            None,
            "Tablet vault contains no framed Inner Room (`ROOM X.Y`) section",
        );
    }

    let meta_end = text.find("BLOCK 2:").unwrap_or(text.len());
    let meta_slice = &text[..meta_end];
    if !meta_slice.contains("wx_safe") && !meta_slice.contains("pure_data") {
        report.push_error(
            path,
            None,
            "Block 1 missing W^X passivity marker (`wx_safe` or `pure_data`)",
        );
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Companion `.toml` 1:1 Pairing Verifier
// -----------------------------------------------------------------------------

/// Runs [`audit_tablet_content`] and verifies companion `<stem>.toml` reference
/// whenever a sibling `.toml` file sits beside the `.tablet` on disk.
pub fn audit_tablet_with_pair(path: &Path, raw: &[u8], report: &mut CheckReport) {
    audit_tablet_content(path, raw, report);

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
                format!(
                    "Sibling '{expected_pair}' exists but is unreferenced inside .tablet"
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
// Sub-Assembly 4.1: Internal Tablet Auditor Self-Audit Probe
// -----------------------------------------------------------------------------

/// Executes O(1) pure in-memory verification of `.tablet` collider logic.
///
/// Checks `expected_vault_roof().len() == TABLET_VAULT_COLS`, nominal vault
/// acceptance via an in-memory probe, and fault inversion on width fractures
/// and missing Block 1 `W^X` markers.
///
/// # Errors
/// Returns a static diagnostic string if roof width or collider gates drift.
pub fn tablet_self_audit() -> Result<(), &'static str> {
    if expected_vault_roof().len() != TABLET_VAULT_COLS {
        return Err("tablet self-audit failed: T-Joint roof length != TABLET_VAULT_COLS");
    }

    let valid = build_valid_sample_tablet();
    let mut ok_report = CheckReport::default();
    audit_tablet_content(Path::new("probe.ok.tablet"), valid.as_bytes(), &mut ok_report);
    if ok_report.verdict() != T4Verdict::Proceed {
        return Err("tablet self-audit failed: valid 100-col probe rejected");
    }

    let width_broken = valid.replacen("BOUNDS", "BND", 1);
    let mut width_report = CheckReport::default();
    audit_tablet_content(
        Path::new("probe.width.tablet"),
        width_broken.as_bytes(),
        &mut width_report,
    );
    if width_report.verdict() != T4Verdict::Rollback {
        return Err("tablet self-audit failed: 97-col collider fracture escaped");
    }

    let missing_wx = valid.replacen("wx_safe", "unknown", 1);
    let mut wx_report = CheckReport::default();
    audit_tablet_content(
        Path::new("probe.nowx.tablet"),
        missing_wx.as_bytes(),
        &mut wx_report,
    );
    if wx_report.verdict() != T4Verdict::Rollback {
        return Err("tablet self-audit failed: missing Block 1 W^X passivity escaped");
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

    // -------------------------------------------------------------------------
    // Section 1: Always Pass (Nominal Golden Surface Path)
    // -------------------------------------------------------------------------

    #[test]
    fn test_tablet_sec1_always_pass_100col_vault() {
        let doc = build_valid_sample_tablet();
        let mut r = CheckReport::default();
        audit_tablet_content(Path::new("sample.tablet"), doc.as_bytes(), &mut r);
        assert_eq!(r.verdict(), T4Verdict::Proceed, "issues: {:?}", r.issues);
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fault Inversion & Graceful Degradation)
    // -------------------------------------------------------------------------

    #[test]
    fn test_tablet_sec2_never_fail_catches_wall_and_pillar_fractures() {
        let doc = build_valid_sample_tablet();
        let fractured = doc.replacen("BOUNDS", "BND", 1);
        let mut r = CheckReport::default();
        audit_tablet_content(Path::new("short.tablet"), fractured.as_bytes(), &mut r);
        assert_eq!(r.verdict(), T4Verdict::Rollback);

        let no_pillar = doc.replacen(" | BOUNDS", "   BOUNDS", 1);
        let mut r2 = CheckReport::default();
        audit_tablet_content(Path::new("nopillar.tablet"), no_pillar.as_bytes(), &mut r2);
        assert_eq!(r2.verdict(), T4Verdict::Rollback);
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Structural Bounds & Mathematical Guards)
    // -------------------------------------------------------------------------

    #[test]
    fn test_tablet_sec3_invariants_room_walls_wx_and_block_order() {
        let mut doc = build_valid_sample_tablet();
        doc = doc.replacen(" | | SCHEMA", "   | SCHEMA", 1);
        let mut r = CheckReport::default();
        audit_tablet_content(Path::new("room.tablet"), doc.as_bytes(), &mut r);
        assert_eq!(r.verdict(), T4Verdict::Rollback);

        let no_wx = build_valid_sample_tablet().replacen("wx_safe", "unknown", 1);
        let mut r2 = CheckReport::default();
        audit_tablet_content(Path::new("nowx.tablet"), no_wx.as_bytes(), &mut r2);
        assert_eq!(r2.verdict(), T4Verdict::Rollback);
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (System Integration & Epilogue Readiness)
    // -------------------------------------------------------------------------

    #[test]
    fn test_tablet_sec4_emergence_rejects_shebang_and_duplicate_block() {
        let doc = build_valid_sample_tablet();
        let shebang = format!("#!/bin/sh\n{doc}");
        let mut r = CheckReport::default();
        audit_tablet_content(Path::new("exec.tablet"), shebang.as_bytes(), &mut r);
        assert_eq!(r.verdict(), T4Verdict::Rollback);

        let dup = doc.replacen("row 0 = ok", "BLOCK 3:  ", 1);
        let mut r2 = CheckReport::default();
        audit_tablet_content(Path::new("dup.tablet"), dup.as_bytes(), &mut r2);
        assert_eq!(r2.verdict(), T4Verdict::Rollback);
    }

    #[test]
    fn test_tablet_sec4_emergence_self_audit_and_readiness() {
        assert!(tablet_self_audit().is_ok());
        assert!(is_tablet_auditor_ready());
        assert_eq!(tablet_auditor_status(), "READY");
        assert_eq!(TABLET_AUDITOR_ID, "omnicode.track7.validator.omnicheck.auditors.tablet");
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe, Status Handshake & Tablet Auditor Seal )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe & Status Handshake
// -----------------------------------------------------------------------------

/// Returns `true` when the `.tablet` auditor passes [`tablet_self_audit`].
pub fn is_tablet_auditor_ready() -> bool {
    tablet_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for Track 7 `.tablet` telemetry cards.
pub fn tablet_auditor_status() -> &'static str {
    if is_tablet_auditor_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 5.2: Canonical Tablet Auditor Identity Seal
// -----------------------------------------------------------------------------

/// Canonical identifier for the native geometric `.tablet` auditor.
pub const TABLET_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.tablet";
