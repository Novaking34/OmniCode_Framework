// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Rung 3 Option A Formatter Zones, Rail Geometry & Landmark Scanners )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/fmt/zones.rs
// @id            omnicode.track7.validator.omnicheck.fmt.zones
// @layer         Track 7: Automated Toolchain - Rung 3 Formatter Zones Leaf
// @archetype     operational | zero_dep_fmt_zones
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-12-24
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Clean-Room Track 7 Validator (`omnicheck`)
// @role          Classify Option A Relief Zones, Rail Columns & Tolerance Bands
// @maturity      Rev 5 5-Block Rung-3 Leaf
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(1) per formatted line
// @seams         parent: fmt/mod.rs | peers: profiles.rs, engine.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Dedicated leaf inside `src/fmt/` housing `Z=+1/0/-1` relief-zone helpers,
//   pillar coordinates, Tier 1/2/3 tolerance bounds, and landmark scanners.
//
//   ### For Everyday Builders & Non-Programmers:
//   Measures wall spacing and decides whether a line is safe to auto-align.
//
//   ### For Systems Programmers & Crate Architects:
//   Keeps geometric column arithmetic and landmark scanning pure and isolated
//   from template disk I/O and atomic file mutation.
// =============================================================================

//! Rung 3 Option A formatter zone geometry and landmark scanner leaf.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Imports & Canonical Option A Column Coordinates )
// =============================================================================

use std::path::Path;

use crate::common::vault::{contains_z_compact, strip_metadata_line_decor};
use crate::core::{detect_framed_code_rail, is_block_banner_line};

/// Zero-based central pillar start column inside canonical `143`-col Option A frames (`122`).
pub const OPTION_A_PILLAR_IDX: usize = 122;

/// Zero-based inner right wall column inside canonical `143`-col Option A frames (`120`).
pub const OPTION_A_ROOM_RIGHT_IDX: usize = 120;

/// Default near-alignment repair tolerance (`+/- 8` columns around `143`).
pub const DEFAULT_FMT_TOLERANCE: usize = 8;

/// Minimum allowed `--tolerance` setting (`1` column).
pub const MIN_FMT_TOLERANCE: usize = 1;

/// Maximum allowed `--tolerance` setting (`24` columns).
pub const MAX_FMT_TOLERANCE: usize = 24;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Tolerance Bounds, Hull/Rail Detectors & Structural Landmark Scanners )
// =============================================================================

/// Returns `true` when `observed` lies within `target +/- tolerance` inclusive.
#[must_use]
pub const fn within_tolerance(observed: usize, target: usize, tolerance: usize) -> bool {
    observed.abs_diff(target) <= tolerance
}

/// Parses optional `--tolerance` numeric string and clamps into `[1, 24]`.
///
/// # Errors
/// Returns a static diagnostic message if `raw` is not an integer in `1..=24`.
pub fn parse_tolerance_value(raw: &str) -> Result<usize, &'static str> {
    let Ok(val) = raw.parse::<usize>() else {
        return Err("--tolerance requires an integer between 1 and 24");
    };
    if !(MIN_FMT_TOLERANCE..=MAX_FMT_TOLERANCE).contains(&val) {
        return Err("--tolerance must lie between 1 and 24");
    }
    Ok(val)
}

/// Splits leading Option A comment prefix (`"// "`, `"# "`, or `""`).
pub(super) fn split_comment_prefix(line: &str) -> (&str, &str) {
    if let Some(rest) = line.strip_prefix("// ") {
        ("// ", rest)
    } else if let Some(rest) = line.strip_prefix("# ") {
        ("# ", rest)
    } else {
        ("", line)
    }
}

/// Returns true if `line` is a horizontal Option A hull or `<FRAME>` cap.
pub(super) fn is_hull_cap_candidate(line: &str) -> bool {
    let (_, rest) = split_comment_prefix(line);
    (rest.starts_with("+===") || rest.starts_with("+==[")) && rest.ends_with('+')
}

/// Returns true if `line` carries a Tier 3 immutable Scripture/Seal directive.
pub(super) fn is_tier3_immutable_line(line: &str) -> bool {
    line.contains("@scripture_kjv")
        || line.contains("@scripture_third_key")
        || line.contains("@scripture_web_echo")
        || line.contains("@scripture_web")
        || line.contains("@principle")
        || line.contains("@scripture_seal")
}

/// Returns true when `path` requires a `+` pillar junction on commented Option A hull caps.
pub fn should_enforce_cap_junction(path: &Path) -> bool {
    !matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase)
            .as_deref(),
        Some("tablet" | "slate" | "frame" | "omni" | "tape")
    )
}

/// Matches a canonical active code rail marker (`// | ||`, `# ==| ||`, etc.).
pub(super) fn split_active_code_marker(line: &str) -> Option<(&str, &str, &str)> {
    let (left, marker, gutter) = detect_framed_code_rail(line)?;
    Some((left, marker.as_str(), gutter))
}

/// Returns `true` when chamber token `tok` belongs to the fixed Bedrock spine
/// (`M.0..M.9`, `O.1..O.6`, `B.0`, `A.0`, `C.0`) rather than extension/domain cogs.
pub(super) fn is_bedrock_chamber(tok: &str) -> bool {
    let Some((head, num)) = tok.split_once('.') else {
        return false;
    };
    let Ok(n) = num.parse::<usize>() else {
        return false;
    };
    match head {
        "M" => n <= 9,
        "O" => n <= 6,
        "B" | "A" | "C" => n == 0,
        _ => false,
    }
}

/// Checks whether a line declares `tok`, guarding `@metadata_contract` against prose.
pub(super) fn has_contract_marker_line(line: &str, tok: &str) -> bool {
    if tok == "@metadata_contract" {
        let inner = line
            .trim()
            .trim_start_matches(['/', '#', '*', ' '])
            .trim_start_matches([' ', '|', ':']);
        return inner.starts_with(tok);
    }
    line.contains(tok)
}

/// Extracts an `@tag` key from one Block 1 line after stripping Vault borders.
pub(super) fn extract_block1_at_tag_key(line: &str, vault_cols: usize) -> Option<String> {
    let inner = strip_metadata_line_decor(line, vault_cols);
    let after_at = inner.strip_prefix('@')?;
    let end = after_at
        .bytes()
        .position(|b| !(b.is_ascii_alphanumeric() || b == b'_'))
        .unwrap_or(after_at.len());
    (end > 0).then(|| after_at[..end].to_ascii_lowercase())
}

/// Extracts countable `<CH>.<N>` or `M.X` chamber IDs in declaration order
/// from box and Level 2 banner headers inside `lines`.
pub(super) fn extract_chamber_tokens<'a, I>(lines: I) -> Vec<String>
where
    I: IntoIterator<Item = &'a str>,
{
    let mut markers: Vec<String> = Vec::new();
    for raw_line in lines {
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        if !(line.contains("+---[")
            || line.contains("+ - [")
            || line.contains("| - [")
            || line.contains("Level 2 "))
        {
            continue;
        }
        let bytes = line.as_bytes();
        let mut i = 0usize;
        while i + 2 < bytes.len() {
            let ch = bytes[i];
            let prev_ok = i == 0
                || matches!(bytes[i - 1], b' ' | b'[' | b'|' | b'.' | b',' | b'/' | b'(');
            let third_ok = bytes[i + 2].is_ascii_digit()
                || (ch == b'M' && bytes[i + 2] == b'X');
            if prev_ok
                && matches!(ch, b'M' | b'O' | b'B' | b'A' | b'C')
                && bytes[i + 1] == b'.'
                && third_ok
            {
                let mut end = i + 3;
                if bytes[i + 2].is_ascii_digit()
                    && end < bytes.len()
                    && bytes[end].is_ascii_digit()
                {
                    end += 1;
                }
                let next_ok = end == bytes.len() || !bytes[end].is_ascii_alphanumeric();
                if next_ok {
                    let tok = &line[i..end];
                    if !markers.iter().any(|m| m == tok) {
                        markers.push(tok.to_string());
                    }
                }
                i = end;
                continue;
            }
            i += 1;
        }
    }
    markers
}

/// Extracts countable `<CH>.<N>` chamber IDs (`M.1..8`, `O.1..8`, `B.0..4`,
/// `A.0..4`, `C.0..5`) in declaration order from box/agenda headers.
pub(super) fn extract_chamber_markers(blocks: &[&str; 5]) -> Vec<String> {
    extract_chamber_tokens(blocks.iter().flat_map(|b| b.lines()))
}

/// Returns true if `line` contains `tok` cleanly bounded outside numbers/words.
pub(super) fn has_bounded_chamber_token(line: &str, tok: &str) -> bool {
    let mut start = 0usize;
    let bytes = line.as_bytes();
    while let Some(pos) = line[start..].find(tok) {
        let abs = start + pos;
        let end = abs + tok.len();
        let prev_ok = abs == 0 || !bytes[abs - 1].is_ascii_alphanumeric() && bytes[abs - 1] != b'_';
        let next_ok =
            end == bytes.len() || !bytes[end].is_ascii_alphanumeric() && bytes[end] != b'_';
        if prev_ok && next_ok {
            return true;
        }
        start = abs + 1;
    }
    false
}

/// Checks whether a line declares `BLOCK <N>:` via classic or Option A banner.
pub(super) fn has_block_marker_line(line: &str, marker: &str) -> bool {
    is_block_banner_line(line, marker)
        || (line.contains("||") && line.contains(marker))
        || line.trim_start().starts_with(&format!("// {marker}"))
        || line.trim_start().starts_with(&format!("# {marker}"))
}

/// Checks whether `line` contains compact `Z:+1`/`Z:0`/`Z:-1` or `Z=` equivalent.
pub(super) fn has_z_relief_line(line: &str, z_tok: &str) -> bool {
    let eq_tok = match z_tok {
        "Z:+1" => "Z=+1",
        "Z:0" => "Z=0",
        "Z:-1" => "Z=-1",
        other => other,
    };
    contains_z_compact(line, z_tok) || line.contains(eq_tok)
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Static Calipers & Non-Destructive Self-Audit )
// =============================================================================

const _: () = assert!(OPTION_A_PILLAR_IDX == 122 && OPTION_A_ROOM_RIGHT_IDX == 120);

/// Verifies tolerance math and landmark predicates for `fmt::zones`.
///
/// # Errors
/// Returns a static diagnostic string if geometry tolerance checks drift.
pub fn zones_self_audit() -> Result<(), &'static str> {
    if !within_tolerance(141, 143, 8)
        || within_tolerance(120, 143, 8)
        || parse_tolerance_value("8") != Ok(8)
        || parse_tolerance_value("0").is_ok()
    {
        return Err("fmt::zones self-audit failed: tolerance check drifted");
    }
    Ok(())
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Module Identity Seal )
// =============================================================================

/// Canonical dot-separated module identity for `fmt::zones`.
pub const FMT_ZONES_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.fmt.zones";
