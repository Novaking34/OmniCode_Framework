// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Native Geometric `.tablet` Auditor: 100-Col Vault, Pillars & W^X Checks )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/languages/omnicode/tablet/mod.rs
// @id            omnicode.track7.validator.omnicheck.auditors.tablet
// @layer         Track 7: Automated Toolchain - Native `.tablet` Geometry Auditor
// @archetype     operational | geometric_tablet_validator
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-12-24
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
    AuditScope, CheckReport, DataPairIdentity, LEGACY_VAULT_COLS, SOVEREIGN_VAULT_COLS, ScopeMode,
    T4Verdict, TABLET_VAULT_COLS, detect_audit_scope, find_carriage_return, find_non_ascii,
    is_block_banner_line, is_supported_vault_width, vault_pillar_idx_for_width,
    vault_room_right_idx_for_width,
};
use crate::rules::RuleSet;

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Canonical Vault Framing & In-Memory Probe Builders
// -----------------------------------------------------------------------------

/// Constructs a `cols`-column T-Joint top roof / bottom floor banner.
pub fn expected_vault_roof_cols(cols: usize) -> String {
    format!("+{}+", "=".repeat(cols.saturating_sub(2)))
}

/// Constructs the exact 100-column T-Joint top roof and bottom floor banner.
pub fn expected_vault_roof() -> String {
    expected_vault_roof_cols(TABLET_VAULT_COLS)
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

/// Parses outer `BLOCK N:` header number (`1..=5`) when `line` sits outside Inner Rooms.
fn parse_outer_block_num(line: &str, room_l_idx: usize) -> Option<usize> {
    let b = line.as_bytes();
    if b.first().copied() != Some(b'|') || room_l_idx >= b.len() || b[room_l_idx] == b'|' {
        return None;
    }
    let after = line[1..].trim_start_matches(['|', ' ']).strip_prefix("BLOCK ")?;
    let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
    let num: usize = digits.parse().ok()?;
    after[digits.len()..].starts_with(':').then_some(num)
}

/// Parses `ROOM X.Y:` major/minor numbers from an Inner Room title line.
fn parse_inner_room_coords(inner: &str) -> Option<(usize, usize)> {
    let after = inner.trim_start().strip_prefix("ROOM ")?;
    let head = after.split(':').next()?.trim();
    let (maj_s, min_s) = head.split_once('.')?;
    let maj: usize = maj_s.trim().parse().ok()?;
    let min_tok: String = min_s.trim().chars().take_while(char::is_ascii_digit).collect();
    let min: usize = min_tok.parse().ok()?;
    Some((maj, min))
}

/// Extracts shared schema identity (Block 2 `ROOM 2.1` or legacy Block 1) and closing `t4_state`.
pub fn extract_tablet_data_identity(raw: &[u8]) -> Option<DataPairIdentity> {
    let text = std::str::from_utf8(raw).ok()?;
    let mut b1_ident = DataPairIdentity::default();
    let mut b2_ident = DataPairIdentity::default();
    let mut t4_state = String::new();
    let mut active_block = 0usize;

    for line in text.lines() {
        let room_l_idx = if line.starts_with("||") { 3 } else { 2 };
        if let Some(b) = parse_outer_block_num(line, room_l_idx) {
            active_block = b;
            continue;
        }
        let court = if line.starts_with("|| | ")
            && is_supported_vault_width(line.len(), SOVEREIGN_VAULT_COLS)
        {
            let p = vault_pillar_idx_for_width(line.len());
            let r = vault_room_right_idx_for_width(line.len());
            if line.get(p..p + 2) != Some("||") {
                continue;
            }
            let Some(c) = line.get(4..r) else {
                continue;
            };
            c
        } else if line.starts_with("| | ") && line.len() >= 76 {
            let Some(c) = line.get(4..74) else {
                continue;
            };
            c
        } else {
            continue;
        };
        for seg in court.split('|') {
            let Some((mut lhs, mut rhs)) = seg.split_once(':') else {
                continue;
            };
            let mut k = lhs.trim();
            if k.len() == 3
                && matches!(k.as_bytes()[0], b'M' | b'O' | b'B' | b'S' | b'C')
                && k.as_bytes()[1] == b'.'
                && k.as_bytes()[2].is_ascii_digit()
                && let Some((inner_lhs, inner_rhs)) = rhs.split_once(':')
            {
                lhs = inner_lhs;
                let _ = lhs;
                rhs = inner_rhs;
                k = inner_lhs.trim();
            }
            let val = rhs
                .split(['(', '['])
                .next()
                .unwrap_or(rhs)
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_matches('"');
            let target = if active_block == 1 {
                Some(&mut b1_ident)
            } else if active_block == 2 {
                Some(&mut b2_ident)
            } else {
                None
            };
            if let Some(id_dst) = target {
                match k {
                    "id" => id_dst.id = val.to_string(),
                    "name" => id_dst.name = val.to_string(),
                    "toml_pair" => id_dst.pair_ref = val.to_string(),
                    _ => {}
                }
            } else if active_block == 5 && k == "t4_state" {
                t4_state = val.to_string();
            }
        }
    }

    let ident = if !b2_ident.id.is_empty() || !b2_ident.name.is_empty() {
        DataPairIdentity {
            id: if b2_ident.id.is_empty() { b1_ident.id } else { b2_ident.id },
            name: if b2_ident.name.is_empty() { b1_ident.name } else { b2_ident.name },
            pair_ref: if b2_ident.pair_ref.is_empty() {
                b1_ident.pair_ref
            } else {
                b2_ident.pair_ref
            },
            t4_state,
        }
    } else {
        b1_ident.t4_state = t4_state;
        b1_ident
    };
    if ident.id.is_empty() && ident.name.is_empty() {
        None
    } else {
        Some(ident)
    }
}

/// Audits a `.tablet` passive geometric data file using the given [`RuleSet`].
///
/// ### For Everyday Builders & Non-Programmers
/// Treats each `.tablet` file like a stone-engraved cabinet: outer walls must
/// stay flush at the configured column ceiling, the middle divider pillar keeps
/// data separate from quick-glance tags, and every room inside closes cleanly.
///
/// ### For Systems Programmers & Future Parsers
/// Enforces eight deterministic checks in O(N) byte-pass speed using configurable
/// vault geometry, monotonic line-aware `BLOCK 1..5` headers, room alignment,
/// inner room box closure, and W^X passivity.
/// Audits a `.tablet` passive geometric data file with explicit [`ScopeMode`].
pub fn audit_tablet_content_scoped(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    scope_mode: ScopeMode,
    report: &mut CheckReport,
) {
    report.items_checked += 1;

    if rules.ascii_only
        && let Some((line_no, byte_val)) = find_non_ascii(raw)
    {
        report.push_error(
            path,
            Some(line_no),
            format!("Non-ASCII byte 0x{byte_val:02X} violates 7-bit plain-ASCII floor"),
        );
        return;
    }

    if let Some(cr_line) = find_carriage_return(raw) {
        report.push_error(
            path,
            Some(cr_line),
            "Carriage return byte 0x0D (CRLF) violates Option A 143+1 LF = 144 B Unix line ending",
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
    let scope = detect_audit_scope(path, text, scope_mode);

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

    let is_option_a = lines[0].len() == rules.vault_cols && rules.vault_cols >= 123;
    let is_legacy_wide = !is_option_a && lines[0].len() == LEGACY_VAULT_COLS;
    let is_standard_140 = is_option_a || is_legacy_wide;
    let vault_cols = if is_option_a {
        rules.vault_cols
    } else if is_legacy_wide {
        LEGACY_VAULT_COLS
    } else {
        rules.tablet_vault_cols.max(4)
    };
    let pillar_col = if is_standard_140 {
        vault_pillar_idx_for_width(vault_cols) + 1
    } else {
        rules.tablet_pillar_col
    };
    let room_left_col = if is_standard_140 {
        4
    } else {
        rules.tablet_room_left_col
    };
    let room_right_col = if is_standard_140 {
        vault_room_right_idx_for_width(vault_cols) + 1
    } else {
        rules.tablet_room_right_col
    };

    let roof = expected_vault_roof_cols(vault_cols);
    if scope.has_block(1) && lines[0] != roof {
        report.push_error(
            path,
            Some(1),
            format!("Tablet missing canonical {vault_cols}-col T-Joint top roof (+===...===+)"),
        );
    }
    if scope.has_block(5) && lines[lines.len() - 1] != roof {
        report.push_error(
            path,
            Some(lines.len()),
            format!("Tablet missing canonical {vault_cols}-col T-Joint bottom floor (+===...===+)"),
        );
    }

    let pillar_idx = pillar_col.saturating_sub(1);
    let room_l_idx = room_left_col.saturating_sub(1);
    let room_r_idx = room_right_col.saturating_sub(1);
    let right_wall_idx = vault_cols.saturating_sub(1);

    let mut active_block = 0usize;
    let mut last_room_minor: Option<usize> = None;
    let mut room_open_line: Option<usize> = None;
    let mut last_room_row_was_border = false;

    for (idx, line) in lines.iter().enumerate() {
        let line_no = idx + 1;
        if line.len() != vault_cols {
            report.push_error(
                path,
                Some(line_no),
                format!(
                    "Tablet visual collider fractured: len {} != {vault_cols} cols",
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
        if is_standard_140 && b[0] == b'|' && b.get(1).copied() != Some(b'|') {
            report.push_error(
                path,
                Some(line_no),
                "Left Sovereign Vellum double wall broken at col 2",
            );
        }
        if right_wall_idx < b.len() && !matches!(b[right_wall_idx], b'+' | b'|') {
            report.push_error(
                path,
                Some(line_no),
                format!(
                    "Right outer collider broken at col {vault_cols} ('{}')",
                    b[right_wall_idx] as char
                ),
            );
        }
        if is_standard_140
            && right_wall_idx >= 2
            && b[right_wall_idx] == b'|'
            && b[right_wall_idx - 1] != b'|'
        {
            report.push_error(
                path,
                Some(line_no),
                format!(
                    "Right Sovereign Vellum double wall broken at col {}",
                    vault_cols - 1
                ),
            );
        }

        let is_outer_cap = idx == 0 || idx + 1 == lines.len();
        if !is_outer_cap && pillar_idx < b.len() && !matches!(b[pillar_idx], b'+' | b'|') {
            report.push_error(
                path,
                Some(line_no),
                format!(
                    "Central solid pillar fractured at col {pillar_col} ('{}')",
                    b[pillar_idx] as char
                ),
            );
        }
        if is_standard_140
            && !is_outer_cap
            && b[0] == b'|'
            && pillar_idx + 1 < b.len()
            && (b[pillar_idx] != b'|' || b[pillar_idx + 1] != b'|')
        {
            report.push_error(
                path,
                Some(line_no),
                format!(
                    "Sovereign Vellum central pillar broken at cols {pillar_col}..{}",
                    pillar_col + 1
                ),
            );
        }

        if b[0] == b'|'
            && room_l_idx < b.len()
            && room_r_idx < b.len()
            && matches!(b[room_l_idx], b'|' | b'+')
            && !matches!(b[room_r_idx], b'|' | b'+')
        {
            report.push_error(
                path,
                Some(line_no),
                format!(
                    "Inner Room right wall misaligned at col {room_right_col} ('{}')",
                    b[room_r_idx] as char
                ),
            );
        }

        if rules.enforce_room_block_alignment {
            if let Some(blk_num) = parse_outer_block_num(line, room_l_idx) {
                if let Some(open_ln) = room_open_line
                    && !last_room_row_was_border
                {
                    report.push_error(
                        path,
                        Some(open_ln),
                        format!(
                            "Unclosed room box opened at line {open_ln} before BLOCK {blk_num}"
                        ),
                    );
                }
                room_open_line = None;
                last_room_row_was_border = false;
                active_block = blk_num;
                last_room_minor = None;
            } else if idx + 1 == lines.len()
                && let Some(open_ln) = room_open_line
                && !last_room_row_was_border
            {
                report.push_error(
                    path,
                    Some(open_ln),
                    format!("Unclosed Inner Room box opened at line {open_ln} before vault floor"),
                );
            } else if b[0] == b'|' && room_l_idx + 1 < b.len() {
                if b[room_l_idx] == b'+' && b[room_l_idx + 1] == b'-' {
                    if room_open_line.is_none() {
                        room_open_line = Some(line_no);
                    }
                    let inner_border = b.get(room_l_idx + 1..room_r_idx).unwrap_or(&[]);
                    last_room_row_was_border = !inner_border.is_empty()
                        && inner_border.iter().all(|&c| c == b'-' || c == b'+');
                } else if b[room_l_idx] == b'|' {
                    if room_open_line.is_some() {
                        last_room_row_was_border = false;
                    }
                    let inner_end = room_r_idx.min(line.len());
                    if room_l_idx + 1 < inner_end
                        && let Some((maj, min)) =
                            parse_inner_room_coords(&line[room_l_idx + 1..inner_end])
                    {
                        if active_block == 0 || maj != active_block {
                            report.push_error(
                                path,
                                Some(line_no),
                                format!("Room 'ROOM {maj}.{min}' placed in BLOCK {active_block}"),
                            );
                        } else if last_room_minor.is_some_and(|prev| min <= prev) {
                            report.push_error(
                                path,
                                Some(line_no),
                                format!(
                                    "Room 'ROOM {maj}.{min}' out of order in BLOCK {active_block}"
                                ),
                            );
                        }
                        last_room_minor = Some(min);
                    }
                }
            }
        }
    }

    match scope {
        AuditScope::WholeFile => {
            let mut prev_line = 0usize;
            for marker in &rules.required_blocks {
                let banner_lines: Vec<usize> = lines
                    .iter()
                    .enumerate()
                    .filter_map(|(i, l)| is_block_banner_line(l, marker).then_some(i + 1))
                    .collect();
                if banner_lines.is_empty() {
                    report.push_error(
                        path,
                        None,
                        format!("Missing mandatory 5-Block banner '{marker}'"),
                    );
                } else if banner_lines.len() > 1 {
                    report.push_error(
                        path,
                        None,
                        format!(
                            "Duplicate 5-Block banner '{marker}' ({} occurrences)",
                            banner_lines.len()
                        ),
                    );
                } else {
                    let line_no = banner_lines[0];
                    if line_no < prev_line {
                        report.push_error(
                            path,
                            Some(line_no),
                            format!("Out-of-order structural banner '{marker}'"),
                        );
                    }
                    prev_line = line_no;
                }
            }
        }
        AuditScope::BlockUnit { present_mask, .. } => {
            if present_mask == 0 {
                report.push_error(
                    path,
                    None,
                    "Block-unit tablet audit found 0 structural 'BLOCK 1..5:' banners",
                );
            } else {
                let mut prev_line = 0usize;
                for (b_idx, marker) in rules.required_blocks.iter().enumerate() {
                    if (present_mask & (1u8 << b_idx)) == 0 {
                        continue;
                    }
                    let banner_lines: Vec<usize> = lines
                        .iter()
                        .enumerate()
                        .filter_map(|(i, l)| is_block_banner_line(l, marker).then_some(i + 1))
                        .collect();
                    if banner_lines.len() > 1 {
                        report.push_error(
                            path,
                            None,
                            format!(
                                "Duplicate 5-Block banner '{marker}' ({} occurrences)",
                                banner_lines.len()
                            ),
                        );
                    } else if let Some(&line_no) = banner_lines.first() {
                        if line_no < prev_line {
                            report.push_error(
                                path,
                                Some(line_no),
                                format!("Out-of-order structural banner '{marker}'"),
                            );
                        }
                        prev_line = line_no;
                    }
                }
            }
        }
    }

    if !text.contains("ROOM ") && (!scope.is_block_unit() || scope.has_block(3)) {
        report.push_error(
            path,
            None,
            "Tablet vault contains no framed Inner Room (`ROOM X.Y`) section",
        );
    }

    if scope.has_block(1) {
        let meta_end = text.find("BLOCK 2:").unwrap_or(text.len());
        let meta_slice = &text[..meta_end];
        if !rules.wx_markers.iter().any(|m| meta_slice.contains(m.as_str())) {
            report.push_error(
                path,
                None,
                "Block 1 missing W^X passivity marker (`wx_safe` or `pure_data`)",
            );
        }
    }

    if scope.has_block(1) {
        crate::auditors::metadata::audit_metadata_scoped(
            path,
            text,
            crate::auditors::metadata::MetadataFileKind::Tablet,
            rules,
            scope,
            report,
        );
    }
    if scope.has_block(2) {
        crate::auditors::opening::audit_opening_scoped(
            path,
            text,
            crate::auditors::metadata::MetadataFileKind::Tablet,
            rules,
            scope,
            report,
        );
    }
    if scope.has_block(3) {
        crate::auditors::body::audit_body_scoped(
            path,
            text,
            crate::auditors::metadata::MetadataFileKind::Tablet,
            rules,
            scope,
            report,
        );
    }
    if scope.has_block(4) {
        crate::auditors::audit::audit_audit_scoped(
            path,
            text,
            crate::auditors::metadata::MetadataFileKind::Tablet,
            rules,
            scope,
            report,
        );
    }
    if scope.has_block(5) {
        crate::auditors::closing::audit_closing_scoped(
            path,
            text,
            crate::auditors::metadata::MetadataFileKind::Tablet,
            rules,
            scope,
            report,
        );
    }

    report.push_trace(
        "tablet",
        path,
        format!(
            "{} lines ({vault_cols} cols, pillar@{pillar_col}, {} rooms, mask=0x{:02X})",
            lines.len(),
            text.matches("ROOM ").count(),
            scope.present_mask()
        ),
    );
}

/// Audits a `.tablet` passive geometric data file using the given [`RuleSet`].
pub fn audit_tablet_content_with_rules(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    audit_tablet_content_scoped(path, raw, rules, ScopeMode::Auto, report);
}

/// Audits a `.tablet` file using compiled Rev 5 default rules.
pub fn audit_tablet_content(path: &Path, raw: &[u8], report: &mut CheckReport) {
    let defaults = RuleSet::builtin_rev5();
    audit_tablet_content_with_rules(path, raw, &defaults, report);
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Companion `.toml` 1:1 Pairing Verifier
// -----------------------------------------------------------------------------

/// Runs [`audit_tablet_content_scoped`] and verifies companion `<stem>.toml`
/// pairing whenever a sibling `.toml` file sits beside a whole `.tablet` on disk.
pub fn audit_tablet_with_pair_scoped(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    scope_mode: ScopeMode,
    report: &mut CheckReport,
) {
    audit_tablet_content_scoped(path, raw, rules, scope_mode, report);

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
                format!(
                    "Sibling '{expected_pair}' exists but is unreferenced inside .tablet"
                ),
            );
        }
    }
}

/// Runs [`audit_tablet_content_with_rules`] and verifies companion `<stem>.toml`
/// pairing whenever a sibling `.toml` file sits beside the `.tablet` on disk.
pub fn audit_tablet_with_pair_with_rules(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    audit_tablet_with_pair_scoped(path, raw, rules, ScopeMode::Auto, report);
}

/// Runs companion `.toml` pair verification using compiled Rev 5 defaults.
pub fn audit_tablet_with_pair(path: &Path, raw: &[u8], report: &mut CheckReport) {
    let defaults = RuleSet::builtin_rev5();
    audit_tablet_with_pair_with_rules(path, raw, &defaults, report);
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Internal Self-Audit Probe & Four-Section Ontological Unit Suite )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Internal Tablet Auditor Self-Audit Probe
// -----------------------------------------------------------------------------

fn build_valid_140_sample_tablet() -> String {
    let cap = format!("+{}+", "=".repeat(141));
    let tjoint = format!("+{}+{}+", "=".repeat(121), "=".repeat(19));
    let row = |court: &str, gut: &str| format!("|| {:<118} || {:<15} ||\n", court, gut);
    let box_open = |title: &str| {
        let p = format!("+---[ {title} ]");
        format!("{p}{}+", "-".repeat(117usize.saturating_sub(p.len())))
    };
    let box_row = |txt: &str| format!("| {:<114} |", txt);
    let box_close = format!("+{}+", "-".repeat(116));
    let sanc_open = |title: &str| {
        let mut s = format!("  + - [ {title} ]");
        while s.len() + 2 <= 117 {
            s.push_str(" -");
        }
        while s.len() < 117 {
            s.push(' ');
        }
        s.push('+');
        s
    };
    let sanc_row = |txt: &str| format!("  : {:<112} :", txt);
    let sanc_close = format!("  + - -{} -+", " -".repeat(54));
    let tbl_sep = format!(
        "+{}+{}+{}+{}+{}+{}+",
        "-".repeat(10),
        "-".repeat(10),
        "-".repeat(10),
        "-".repeat(10),
        "-".repeat(10),
        "-".repeat(61)
    );

    let mut out = String::new();
    let tag_line = |k: &str, v: &str| row(&box_row(&format!("{k:<16}{v}")), "[META]");
    out.push_str(&cap);
    out.push('\n');
    out.push_str(&row(
        "BLOCK 1: METADATA BLOCK ( Z=+1 Outer Court | Sample 143-Col )",
        "[STAGE 1]",
    ));
    out.push_str(&row(&box_open("ROOM 1.1: M.1: SOVEREIGN METADATA (Z=0 / wx_safe)"), "[M.1]"));
    out.push_str(&tag_line("@project", "OmniCode"));
    out.push_str(&tag_line("@file", "data/abi/demo.tablet"));
    out.push_str(&tag_line("@id", "omnicode.track0.data.abi.demo.tablet"));
    out.push_str(&tag_line("@layer", "Track 0"));
    out.push_str(&tag_line("@archetype", "data_contract"));
    out.push_str(&tag_line("@version", "0.1.3-dev"));
    out.push_str(&tag_line("@coordinate", "13%"));
    out.push_str(&tag_line("@interface_rev", "Rev 5"));
    out.push_str(&tag_line("@created", "2026-11-22"));
    out.push_str(&tag_line("@updated", "2026-11-24"));
    out.push_str(&tag_line("@author", "CreativeWorkzStudio LLC"));
    out.push_str(&tag_line("@repository", "https://github.com/Novaking34/OmniCode"));
    out.push_str(&tag_line("@system", "OmniCode Hardware Schema"));
    out.push_str(&tag_line("@role", "Demo 143-col Option A contract vault"));
    out.push_str(&tag_line("@maturity", "Rev 5 Standardized"));
    out.push_str(&tag_line("@chassis", "pure_data_wx_safe"));
    out.push_str(&tag_line("@scale", "O(1) table lookup"));
    out.push_str(&tag_line("@seams", "in:demo.toml | out:Track 0 readers"));
    out.push_str(&tag_line("@invariants", "M.2: File  M.3: State  M.4: Craft"));
    out.push_str(&tag_line("@wx_safe", "true"));
    out.push_str(&row(
        &box_row("M.5: Physics  M.6: Purpose  M.7: Everyday Builders & Systems Architects"),
        "[M.5..M.7]",
    ));
    out.push_str(&row(
        &box_row("For Everyday Builders: static lookup sheet. For Systems: W^X vault."),
        "[WHY]",
    ));
    out.push_str(&row(&box_close, "[CLOSE 1.1]"));
    let (kjv_w, web_w) = if let Some(root) = crate::scripture::discover_scripture_root() {
        (
            crate::scripture::load_witness_from_store(&root, "KJV", "Proverbs 22:28")
                .unwrap_or(crate::scripture::LoadedWitness {
                    reference: "Proverbs 22:28".into(),
                    text: "Remove not the ancient landmark, which thy fathers have set.".into(),
                    coord: crate::scripture::coord_from_ordinal(17034),
                }),
            crate::scripture::load_witness_from_store(&root, "WEB", "Proverbs 24:3")
                .unwrap_or(crate::scripture::LoadedWitness {
                    reference: "Proverbs 24:3".into(),
                    text: concat!(
                        "Through wisdom a house is built; ",
                        "by understanding it is established;",
                    )
                    .into(),
                    coord: crate::scripture::coord_from_ordinal(17080),
                }),
        )
    } else {
        (
            crate::scripture::LoadedWitness {
                reference: "Proverbs 22:28".into(),
                text: "Remove not the ancient landmark, which thy fathers have set.".into(),
                coord: crate::scripture::coord_from_ordinal(17034),
            },
            crate::scripture::LoadedWitness {
                reference: "Proverbs 24:3".into(),
                text: concat!(
                    "Through wisdom a house is built; ",
                    "by understanding it is established;",
                )
                .into(),
                coord: crate::scripture::coord_from_ordinal(17080),
            },
        )
    };
    let principle = "Balanced weights anchor hardware tables cleanly.";
    let file_id = "omnicode.track0.data.abi.demo.tablet";
    let group_tag = "track0.data.abi";
    let (third_w, third_text) = if !crate::scripture::is_local_cipher_available() {
        (
            crate::scripture::ThirdKeyWitness {
                mode: crate::scripture::SealMode::Open,
                plane: "WEB".into(),
                ordinal: 15994,
                reference: "Psalm 119:105".into(),
                coord: crate::scripture::coord_from_ordinal(15994),
                variant_sentinel: None,
                prelock_signal: None,
                txt_path: None,
            },
            "Your word is a lamp to my feet, and a light for my path.".into(),
        )
    } else if let Some(root) = crate::scripture::discover_scripture_root() {
            let tw = crate::scripture::derive_third_key_witness(
                &root,
                &kjv_w,
                &web_w,
                file_id,
                group_tag,
                principle,
                crate::scripture::SealMode::Open,
            )
            .unwrap();
            let tt = crate::scripture::load_third_key_text(&root, &tw).unwrap();
            (tw, tt)
        } else {
            crate::scripture::derive_third_key_offline(
                &kjv_w,
                &web_w,
                file_id,
                group_tag,
                principle,
                crate::scripture::SealMode::Open,
            )
            .unwrap()
        };
    let placeholder_seal =
        "OMNI-SEAL-V2:O:000000000000000000000000:000000000000000000000000000000000000000000000000";

    out.push_str(&row(&sanc_open("ROOM 1.2: M.8: SEAL SANCTUARY (Z=-1)"), "[M.8]"));
    out.push_str(&row(&sanc_row("PURPOSE & ARCHITECTURAL ROLE:"), "[PURPOSE]"));
    out.push_str(&row(
        &sanc_row("For Everyday Builders: static lookup sheet. For Systems Architects: W^X."),
        "[WHY]",
    ));
    out.push_str(&row(&sanc_row("@scripture_kjv Proverbs 22:28"), "[KJV]"));
    out.push_str(&row(&sanc_row(&format!("KJV: \"{}\"", kjv_w.text)), "[KJV]"));
    out.push_str(&row(&sanc_row("@scripture_web Proverbs 24:3"), "[WEB]"));
    out.push_str(&row(&sanc_row(&format!("WEB: \"{}\"", web_w.text)), "[WEB]"));
    out.push_str(&row(&sanc_row(&format!("@principle \"{principle}\"")), "[PRINC]"));
    out.push_str(&row(
        &sanc_row(&format!("@scripture_seal {placeholder_seal}")),
        "[SEAL]",
    ));
    out.push_str(&row(&sanc_row("@group track0.data.abi"), "[GROUP]"));
    out.push_str(&row(&sanc_close, "[CLOSE 1.2]"));
    out.push_str(&tjoint);
    out.push('\n');

    out.push_str(&row(
        "BLOCK 2: OPENING BLOCK ( Z=+1 Outer Court | V-SPACE | OPENING --> BODY )",
        "[STAGE 2]",
    ));
    out.push_str(&row(&box_open("ROOM 2.1: O.1: SCHEMA IDENTITY [schema] (Z=0)"), "[O.1]"));
    out.push_str(&row(
        &box_row("id : omnicode.track0.data.abi.demo | name : demo | toml_pair : demo.toml"),
        "[SCHEMA]",
    ));
    out.push_str(&row(
        &box_row("O.2: Policy | python_allowed : false | allow_global_egress : false"),
        "[O.2]",
    ));
    out.push_str(&row(
        &box_row("@intake_posture phase=t0_standing | mode=passive | python_allowed=false"),
        "[POSTURE]",
    ));
    out.push_str(&row(
        &box_row("O.3: Boundaries | zero_brick_probes : false | Outputs: static slices"),
        "[O.3]",
    ));
    out.push_str(&row(
        &box_row("O.4: Inputs 140-col lines | O.5: For Everyday: vestibule. For Systems: W^X"),
        "[O.4/O.5]",
    ));
    out.push_str(&row(&box_close, "[CLOSE 2.1]"));
    out.push_str(&row(&sanc_open("ROOM 2.2: O.6: STOP GATE (Z=-1)"), "[O.6]"));
    out.push_str(&row(&sanc_row("Stops on exec shebang or unsealed data."), "[Z=-1]"));
    out.push_str(&row(&sanc_close, "[CLOSE 2.2]"));
    out.push_str(&tjoint);
    out.push('\n');

    out.push_str(&row(
        "BLOCK 3: BODY BLOCK ( Z=+1 | EXEC | BODY --> AUDIT )",
        "[STAGE 3]",
    ));
    out.push_str(&row(&box_open("ROOM 3.0: B.0: SUMMARY & CONTRACT (Z=0)"), "[B.0]"));
    out.push_str(&row(
        &box_row("@body_contract archetype=data_contract|records=1|no_leak=true"),
        "[CONTRACT]",
    ));
    out.push_str(&row(
        &box_row("For Everyday Builders: static table. For Systems Architects: fixed lanes."),
        "[WHY]",
    ));
    out.push_str(&row(&box_close, "[CLOSE 3.0]"));
    out.push_str(&row(&box_open("ROOM 3.1: B.1: REGISTERS (Z=0)"), "[B.1]"));
    out.push_str(&row(&box_row("IDX | TRIB | CODE | NAME | PLANE | GROUP"), "[HDR]"));
    out.push_str(&row(&tbl_sep, "[DIV]"));
    out.push_str(&row(&box_row("+14 | +--  | P+14 | tmp5 | pos   | tmp"), "[REC]"));
    out.push_str(&row(&box_close, "[CLOSE 3.1]"));
    out.push_str(&row(&sanc_open("ROOM 3.2: SANCTUARY INVARIANT (Z=-1)"), "[Z=-1]"));
    out.push_str(&row(&sanc_row("No heap allocation or active dispatch."), "[INV]"));
    out.push_str(&row(&sanc_close, "[CLOSE 3.2]"));
    out.push_str(&tjoint);
    out.push('\n');

    out.push_str(&row(
        "BLOCK 4: AUDIT BLOCK ( Z=+1 | T4 Gate | AUDIT --> CLOSING )",
        "[STAGE 4]",
    ));
    out.push_str(&row(&box_open("ROOM 4.1: S.1..S.4 DATA INVARIANTS (Z=0)"), "[S.1..S.4]"));
    out.push_str(&row(
        &box_row("@audit_contract tiers=1,2,3,4|max_errors=0|no_leak=true"),
        "[CONTRACT]",
    ));
    out.push_str(&row(
        &box_row("For Everyday Builders: 4 inspection gates. For Systems QA: T1..T4 checks."),
        "[WHY]",
    ));
    out.push_str(&row(
        &box_row("(S.1) always_pass: true | (S.2) never_fail: true | (S.3) ascii_only : true"),
        "[T4]",
    ));
    out.push_str(&row(&box_row("(S.4) exec_lines : 0 | zero_heap : true"), "[S.4]"));
    out.push_str(&row(&box_close, "[CLOSE 4.1]"));
    out.push_str(&row(&sanc_open("ROOM 4.2: ROLLBACK SANCTUARY (Z=-1)"), "[Z=-1]"));
    out.push_str(&row(
        &sanc_row("T1..T4 verify exact width and zero exec opcodes."),
        "[Z=-1]",
    ));
    out.push_str(&row(&sanc_close, "[CLOSE 4.2]"));
    out.push_str(&tjoint);
    out.push('\n');

    out.push_str(&row(
        "BLOCK 5: CLOSING BLOCK ( Z=+1 | 4-Position Relay | CLOSING --> CONSUMERS )",
        "[STAGE 5]",
    ));
    out.push_str(&row(&box_open("ROOM 5.1: C.1: HANDSHAKE & SEAL (Z=0)"), "[C.1]"));
    out.push_str(&row(
        &box_row("@closing_contract positions=halt,await,proceed,rollback|third_key=true"),
        "[CONTRACT]",
    ));
    out.push_str(&row(
        &box_row("C.2: For Everyday Builders: sign-off. C.3: For Systems Engineers: exit."),
        "[WHY]",
    ));
    out.push_str(&row(
        &box_row("halt : fracture | await : pending | proceed : clean | rollback : bad_row"),
        "[POSITIONS]",
    ));
    out.push_str(&row(
        &box_row("C.4: Verdict Handshake & Baton Delivery"),
        "[C.4]",
    ));
    out.push_str(&row(
        &box_row("t4_state : +1:STANDARD | downstream_consumers : [Track 0]"),
        "[READY]",
    ));
    out.push_str(&row(&box_close, "[CLOSE 5.1]"));
    out.push_str(&row(&sanc_open("ROOM 5.2: 3RD KEY SANCTUARY (Z=-1)"), "[Z=-1]"));
    let third_hdr = format!(
        "@scripture_third_key {} (open:WEB) [{}]",
        third_w.reference, third_w.coord.label
    );
    out.push_str(&row(&sanc_row(&third_hdr), "[3RD KEY]"));
    let quote_line = format!("\"{third_text}\"");
    let quote_short = if quote_line.len() > 110 {
        format!("{}...\"", &quote_line[..106])
    } else {
        quote_line
    };
    out.push_str(&row(&sanc_row(&quote_short), "[VERSE]"));
    out.push_str(&row(&sanc_close, "[CLOSE 5.2]"));
    out.push_str(&cap);
    out.push('\n');

    if !crate::scripture::is_local_cipher_available() {
        return out;
    }
    let shape = crate::scripture::compute_file_shape_digest("tablet", Some(&out));
    let tok = crate::scripture::seal_metadata_payload_v2(
        &kjv_w,
        &web_w,
        &third_w,
        &third_text,
        file_id,
        group_tag,
        principle,
        &shape,
    )
    .unwrap();
    out.replacen(placeholder_seal, &tok.token, 1)
}

/// Executes O(1) pure in-memory verification of `.tablet` collider logic.
///
/// Checks `expected_vault_roof().len() == TABLET_VAULT_COLS`, nominal `100`-col
/// and `140`-col vault acceptance via in-memory probes, and fault inversion on
/// width fractures and missing Block 1 `W^X` markers.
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

    let valid_140 = build_valid_140_sample_tablet();
    let mut ok_140 = CheckReport::default();
    audit_tablet_content(Path::new("probe140.ok.tablet"), valid_140.as_bytes(), &mut ok_140);
    if ok_140.verdict() != T4Verdict::Proceed {
        return Err("tablet self-audit failed: valid 140-col probe rejected");
    }
    if extract_tablet_data_identity(valid_140.as_bytes()).map(|i| i.id)
        != Some("omnicode.track0.data.abi.demo".to_string())
    {
        return Err("tablet self-audit failed: 140-col Block 2 schema id extraction drifted");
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

    #[test]
    fn test_tablet_sec1_always_pass_140col_vault() {
        let doc = build_valid_140_sample_tablet();
        let mut r = CheckReport::default();
        audit_tablet_content(Path::new("sample_140.tablet"), doc.as_bytes(), &mut r);
        assert_eq!(r.verdict(), T4Verdict::Proceed, "issues: {:?}", r.issues);
        let ident = extract_tablet_data_identity(doc.as_bytes()).expect("140-col identity");
        assert_eq!(ident.id, "omnicode.track0.data.abi.demo");
        assert_eq!(ident.pair_ref, "demo.toml");
        assert_eq!(ident.t4_state, "+1:STANDARD");
    }

    #[test]
    fn test_tablet_sec1_always_pass_v020_template_5of5_standard() {
        let blocks = [
            include_str!("../../../../../../templates/tablet/metadata_block.tablet"),
            include_str!("../../../../../../templates/tablet/opening_block.tablet"),
            include_str!("../../../../../../templates/tablet/body_block.tablet"),
            include_str!("../../../../../../templates/tablet/audit_block.tablet"),
            include_str!("../../../../../../templates/tablet/closing_block.tablet"),
        ];
        let mut raw_doc = String::new();
        let mut prev_last: Option<&str> = None;
        for b in blocks {
            let mut lines = b.trim_end_matches('\n').lines();
            if let Some(first) = lines.next() {
                if prev_last != Some(first) {
                    raw_doc.push_str(first);
                    raw_doc.push('\n');
                }
                let mut last = first;
                for ln in lines {
                    raw_doc.push_str(ln);
                    raw_doc.push('\n');
                    last = ln;
                }
                prev_last = Some(last);
            }
        }
        let (kjv_w, web_w) = if crate::scripture::is_local_cipher_available()
            && let Some(root) = crate::scripture::discover_scripture_root()
        {
            (
                crate::scripture::load_witness_from_store(&root, "KJV", "Proverbs 22:28")
                    .unwrap(),
                crate::scripture::load_witness_from_store(&root, "WEB", "Proverbs 24:3")
                    .unwrap(),
            )
        } else {
            return;
        };
        let file_id = "omnicode.track0.data.abi.template.tablet";
        let group_tag = "track0.data.abi";
        let principle = "Stone vaults keep hardware truth immovable and passive.";
        let root = crate::scripture::discover_scripture_root().unwrap();
        let third_w = crate::scripture::derive_third_key_witness(
            &root,
            &kjv_w,
            &web_w,
            file_id,
            group_tag,
            principle,
            crate::scripture::SealMode::Open,
        )
        .unwrap();
        let third_text = crate::scripture::load_third_key_text(&root, &third_w).unwrap();
        let pad_sanc = |body: &str, gut: &str| {
            format!("||   : {:<112} : || {:<15} ||", body, gut)
        };
        let pad_box = |body: &str, gut: &str| {
            format!("|| | {:<114} | || {:<15} ||", body, gut)
        };
        let placeholder = concat!(
            "OMNI-SEAL-V2:O:000000000000000000000000:",
            "000000000000000000000000000000000000000000000000"
        );
        let mut doc = String::new();
        for ln in raw_doc.lines() {
            let replaced = if ln.contains("@id ") && ln.contains("omnicode.track<N>") {
                pad_box(&format!("@id             {file_id}"), "[M.2] ID")
            } else if ln.contains("@group ") && ln.contains("track<N>.") {
                pad_box(&format!("@group          {group_tag}"), "[M.2] GROUP")
            } else if ln.contains("@created ") && ln.contains("<YYYY-MM-DD>") {
                pad_box("@created        2026-12-23", "[M.3] CREATED")
            } else if ln.contains("@scripture_kjv ") {
                pad_sanc("@scripture_kjv Proverbs 22:28", "[Z:-1] KJV (0)")
            } else if ln.contains("\"<Exact Track 3 KJV") {
                pad_sanc(
                    &format!("  \"{}\" [{}]", kjv_w.text, kjv_w.coord.label),
                    "[Z:-1] ANCHOR",
                )
            } else if ln.contains("@scripture_web ") {
                pad_sanc("@scripture_web Proverbs 24:3", "[Z:-1] WEB (+1)")
            } else if ln.contains("\"<Exact Track 3 WEB") {
                pad_sanc(
                    &format!("  \"{}\" [{}]", web_w.text, web_w.coord.label),
                    "[Z:-1] LIGHT",
                )
            } else if ln.contains("@principle ") {
                pad_sanc(&format!("@principle     \"{principle}\""), "[M.7] BRIDGE")
            } else if ln.contains("@scripture_seal ") {
                pad_sanc(&format!("@scripture_seal {placeholder}"), "[Z:-1] CIPHER")
            } else if ln.contains("@scripture_third_key ") {
                pad_sanc(
                    &format!(
                        "@scripture_third_key {} (open:WEB) [{}]",
                        third_w.reference, third_w.coord.label
                    ),
                    "[C.5] 3RD_KEY",
                )
            } else if ln.contains("\"<Exact Track 3 .txt") {
                let q = format!("  \"{third_text}\"");
                let q_fit = if q.len() > 110 {
                    format!("{}...\"", &q[..106])
                } else {
                    q
                };
                pad_sanc(&q_fit, "[C.5] 3RD_TXT")
            } else {
                ln.to_string()
            };
            doc.push_str(&replaced);
            doc.push('\n');
        }
        let shape = crate::scripture::compute_file_shape_digest("tablet", Some(&doc));
        let tok = crate::scripture::seal_metadata_payload_v2(
            &kjv_w,
            &web_w,
            &third_w,
            &third_text,
            file_id,
            group_tag,
            principle,
            &shape,
        )
        .unwrap();
        let sealed = doc.replacen(placeholder, &tok.token, 1);

        let rules = RuleSet::builtin_rev5();
        let mut r = CheckReport::default();
        audit_tablet_content_with_rules(
            Path::new("template.tablet"),
            sealed.as_bytes(),
            &rules,
            &mut r,
        );
        assert_eq!(r.verdict(), T4Verdict::Proceed, "issues: {:?}", r.issues);

        let mut rm = CheckReport::default();
        let am = crate::auditors::metadata::audit_metadata_with_rules(
            Path::new("template.tablet"),
            &sealed,
            crate::auditors::metadata::MetadataFileKind::Tablet,
            &rules,
            &mut rm,
        );
        assert_eq!(am.tier, crate::core::MetadataTier::Standard, "meta gaps: {:?}", am.gaps);

        let mut ro = CheckReport::default();
        let ao = crate::auditors::opening::audit_opening_with_rules(
            Path::new("template.tablet"),
            &sealed,
            crate::auditors::metadata::MetadataFileKind::Tablet,
            &rules,
            &mut ro,
        );
        assert_eq!(ao.tier, crate::core::OpeningTier::Standard, "open gaps: {:?}", ao.gaps);

        let mut rb = CheckReport::default();
        let ab = crate::auditors::body::audit_body_with_rules(
            Path::new("template.tablet"),
            &sealed,
            crate::auditors::metadata::MetadataFileKind::Tablet,
            &rules,
            &mut rb,
        );
        assert_eq!(ab.tier, crate::core::BodyTier::Standard, "body gaps: {:?}", ab.gaps);

        let mut ra = CheckReport::default();
        let aa = crate::auditors::audit::audit_audit_with_rules(
            Path::new("template.tablet"),
            &sealed,
            crate::auditors::metadata::MetadataFileKind::Tablet,
            &rules,
            &mut ra,
        );
        assert_eq!(aa.tier, crate::core::AuditTier::Standard, "audit gaps: {:?}", aa.gaps);

        let mut rc = CheckReport::default();
        let ac = crate::auditors::closing::audit_closing_with_rules(
            Path::new("template.tablet"),
            &sealed,
            crate::auditors::metadata::MetadataFileKind::Tablet,
            &rules,
            &mut rc,
        );
        assert_eq!(ac.tier, crate::core::ClosingTier::Standard, "close gaps: {:?}", ac.gaps);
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
