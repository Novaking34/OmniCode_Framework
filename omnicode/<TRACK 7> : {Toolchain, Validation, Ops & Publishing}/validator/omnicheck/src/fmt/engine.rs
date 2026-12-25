// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Rung 3 Option A Formatter Engine Leaf: Tier 1/2/3 Line Repair & Writer )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/fmt/engine.rs
// @id            omnicode.track7.validator.omnicheck.fmt.engine
// @layer         Track 7: Automated Toolchain - Rung 3 Formatter Repair Engine
// @archetype     operational | zero_dep_fmt_engine
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-12-24
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Clean-Room Track 7 Validator (`omnicheck`)
// @role          Drive Tier 1 Auto-Fix, Tier 2 Report-Only & Tier 3 Locks
// @maturity      Rev 5 5-Block Rung-3 Leaf
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) line-by-line deterministic transformation
// @seams         parent: fmt/mod.rs | peers: profiles.rs, zones.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Dedicated leaf inside `src/fmt/` hosting the three-tier Option A line
//   repair pass, conformance alignment scorer, atomic file writer, and Tier 3
//   Scripture lock guard.
//
//   ### For Everyday Builders & Non-Programmers:
//   Aligns box walls automatically while refusing to touch locked Scripture seals.
//
//   ### For Systems Programmers & Crate Architects:
//   Separates mutating Tier-1 repair logic cleanly from template profiles and
//   pure geometric zone helpers.
// =============================================================================

//! Rung 3 Option A line-repair engine leaf for `omnicheck::fmt`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Imports, Revision Pin & Three-Tier Formatter Contracts )
// =============================================================================

use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::io::Write;
use std::path::Path;

use super::profiles::{
    FmtTemplateProfile, FmtTemplateSet, TemplateAlignment, TemplateFamily, TemplatePosture,
};
use super::zones::{
    MAX_FMT_TOLERANCE, extract_block1_at_tag_key, extract_chamber_tokens, has_block_marker_line,
    has_bounded_chamber_token, has_contract_marker_line, has_z_relief_line, is_bedrock_chamber,
    is_hull_cap_candidate, is_tier3_immutable_line, should_enforce_cap_junction,
    split_comment_prefix,
};
use crate::common::lex::is_multiline_doc_window_open;
use crate::core::{
    BANNER_COLS, CheckReport, ColumnZone, ColumnZoneMetrics, LEGACY_VAULT_COLS, MAX_LINE_COLS,
    classify_framed_code_zone, detect_framed_code_rail, is_block_banner_line,
};
use crate::rules::RuleSet;

/// Formatter repair engine revision pin (`Rev 5`).
pub const FMT_ENGINE_REV: u32 = 5;

/// Execution mode for `omnicheck fmt` and `omnitool fmt`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FmtMode {
    /// Non-mutating verification mode; exits `1` if any Tier 1/2/3 issue exists.
    #[default]
    Check,
    /// Non-mutating diff preview mode; prints line-by-line diffs and notices.
    Diff,
    /// Safe atomic repair mode; writes Tier 1 fixes unless Tier 3 lock refuses.
    Write,
}

/// Three-tier formatting classification aligned with OmniCode safety locks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FmtTier {
    /// Safe horizontal padding or `CRLF -> LF` repair inside `target +/- tol`.
    Tier1AutoFix,
    /// Report-only structural defect requiring manual edit (never auto-rewritten).
    Tier2ReportOnly,
    /// Hard immutable lock (`@scripture_*`, `@principle`, or non-ASCII bytes).
    Tier3Locked,
}

impl fmt::Display for FmtTier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Tier1AutoFix => f.write_str("Tier1:AutoFix"),
            Self::Tier2ReportOnly => f.write_str("Tier2:ReportOnly"),
            Self::Tier3Locked => f.write_str("Tier3:Locked"),
        }
    }
}

/// Non-auto-fixed diagnostic notice emitted during Option A formatting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FmtDiagnostic {
    /// One-based source line number where the condition occurred.
    pub line: usize,
    /// Safety tier governing why automatic rewriting was skipped or blocked.
    pub tier: FmtTier,
    /// Concise human-readable diagnostic summary.
    pub message: String,
}

/// Line-level before/after delta produced by safe Tier 1 formatting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FmtLineDiff {
    /// One-based line number modified cleanly by Tier 1 auto-fix.
    pub line: usize,
    /// Exact original line text (stripped of line ending).
    pub before: String,
    /// Repaired Option A line text matching template `target_cols`.
    pub after: String,
}

/// Complete deterministic outcome of formatting one text buffer in memory.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FmtFileResult {
    /// Output text buffer (`formatted == original` whenever `changed == false`).
    pub formatted: String,
    /// True when Tier 1 line repair or `CRLF -> LF` normalization altered text.
    pub changed: bool,
    /// True when skipped cleanly as untemplated `[80, 100]` or `140`-col legacy.
    pub skipped_legacy: bool,
    /// Count of Option A lines repaired cleanly to template `target_cols`.
    pub lines_fixed: usize,
    /// Count of `\r\n` endings normalized to `\n`.
    pub crlf_normalized: usize,
    /// Ordered Tier 1 per-line diffs suitable for `--diff` output.
    pub diffs: Vec<FmtLineDiff>,
    /// Tier 2 report-only and Tier 3 immutable lock diagnostics.
    pub diagnostics: Vec<FmtDiagnostic>,
    /// Quantitative conformance assessment against the active loaded template.
    pub alignment: TemplateAlignment,
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Tier-3 Lock Guard, Tier-1 Repair Primitives, Scorer & File Writer )
// =============================================================================

/// Returns `true` when `line` carries a Tier-3 immutable witness lock tag.
#[must_use]
pub fn is_tier3_locked_line(line: &str) -> bool {
    is_tier3_immutable_line(line)
}

/// Returns true when a file is untemplated (`[80, 100]` or exact `140` legacy)
/// rather than targeting Option A `profile.target_cols` framing.
fn should_skip_as_legacy(lines: &[&str], tolerance: usize, profile: &FmtTemplateProfile) -> bool {
    let mut cap_widths = Vec::new();
    for &line in lines {
        let trimmed_cr = line.strip_suffix('\r').unwrap_or(line);
        if is_hull_cap_candidate(trimmed_cr) && trimmed_cr.len() >= profile.room_right_idx {
            cap_widths.push(trimmed_cr.len());
        }
    }
    if cap_widths.is_empty() {
        return true;
    }
    let all_exact_140 = cap_widths.iter().all(|&w| w == LEGACY_VAULT_COLS);
    let has_near_target = lines.iter().any(|l| {
        let len = l.strip_suffix('\r').unwrap_or(l).len();
        len > LEGACY_VAULT_COLS && len.abs_diff(profile.target_cols) <= tolerance
    });
    all_exact_140 && !has_near_target
}

/// Checks whether a line at `profile.target_cols` satisfies Option A framing.
fn is_clean_option_a_line(
    line: &str,
    profile: &FmtTemplateProfile,
    enforce_cap_junction: bool,
) -> bool {
    if line.len() != profile.target_cols || !line.is_ascii() {
        return false;
    }
    let b = line.as_bytes();
    let p = profile.pillar_idx;
    if is_hull_cap_candidate(line) {
        let (prefix, _) = split_comment_prefix(line);
        if enforce_cap_junction && !prefix.is_empty() {
            return b[p] == b'+';
        }
        return b[p] == b'=' || b[p] == b'+';
    }
    &b[p..p + 2] == b"||" && &b[profile.target_cols - 2..profile.target_cols] == b"||"
}

/// Normalizes outer gutter payload into an exact `width`-byte ` <label> ` slice.
fn normalize_gutter(raw: &str, width: usize) -> Result<String, String> {
    if raw.len() == width {
        return Ok(raw.to_string());
    }
    let core = raw.trim();
    if width < 2 {
        return Err("template gutter budget below minimum width".to_string());
    }
    if core.len() > width {
        let over = core.len() - width;
        return Err(format!(
            "outer gutter label is {}/{} cols (+{over} over)",
            core.len(),
            width
        ));
    }
    if core.len() == width {
        return Ok(core.to_string());
    }
    let pad = width - 1 - core.len();
    Ok(format!(" {core}{}", " ".repeat(pad)))
}

/// Repairs Pattern 1 horizontal hull caps (`+===...=+` & `+==[ sec ]==...+`).
fn try_repair_hull_cap(
    line: &str,
    profile: &FmtTemplateProfile,
    enforce_cap_junction: bool,
) -> Result<Option<String>, (String, FmtTier)> {
    let (prefix, rest) = split_comment_prefix(line);
    let is_cap = rest.starts_with("+===") || rest.starts_with("+==[");
    if !(is_cap && rest.ends_with('+') && rest.len() >= 26) {
        return Ok(None);
    }
    let inner = &rest[1..rest.len() - 1];
    if inner.bytes().all(|b| b == b'=') {
        if enforce_cap_junction && !prefix.is_empty() {
            let left_eq = profile.pillar_idx - prefix.len() - 1;
            let right_eq = profile.right_cap_len - 2;
            return Ok(Some(format!(
                "{prefix}+{}+{}+",
                "=".repeat(left_eq),
                "=".repeat(right_eq)
            )));
        }
        let eq_count = profile.target_cols - prefix.len() - 2;
        return Ok(Some(format!("{prefix}+{}+", "=".repeat(eq_count))));
    }
    let label_end = if inner.starts_with("==[") {
        inner.find(']').map_or(inner.len(), |i| i + 1)
    } else {
        0
    };
    if let Some(plus_rel) = inner[label_end..].find('+') {
        let plus_pos = label_end + plus_rel;
        let label_prefix = &inner[..label_end];
        let left_eq = &inner[label_end..plus_pos];
        let right_eq = &inner[plus_pos + 1..];
        let pillar_eq_len = profile.pillar_idx - prefix.len() - 1;
        if left_eq.bytes().all(|b| b == b'=')
            && right_eq.bytes().all(|b| b == b'=')
            && (!right_eq.is_empty() || plus_pos.abs_diff(pillar_eq_len) <= MAX_FMT_TOLERANCE)
        {
            if pillar_eq_len <= label_end {
                return Err((
                    "hull cap label collides with gutter pillar".to_string(),
                    FmtTier::Tier2ReportOnly,
                ));
            }
            let fill_left = pillar_eq_len - label_end;
            let target_right = profile.right_cap_len - 2;
            return Ok(Some(format!(
                "{prefix}+{label_prefix}{}+{}+",
                "=".repeat(fill_left),
                "=".repeat(target_right)
            )));
        }
    }
    Err((
        "unrecognized hull cap structure inside Tier 1".to_string(),
        FmtTier::Tier2ReportOnly,
    ))
}

/// Validates and repairs Pattern 2 active framed code/doc/TOML lines without cutting code.
fn check_or_repair_active_line(
    line: &str,
    profile: &FmtTemplateProfile,
) -> Result<Option<String>, (String, FmtTier)> {
    let Some((left, marker, gutter_raw)) = detect_framed_code_rail(line) else {
        return Ok(None);
    };
    let marker_str = marker.as_str();
    let code_trimmed = left.trim_end();
    if code_trimmed.ends_with('\\') {
        return Err((
            "C backslash continuation inside framed lane is forbidden".to_string(),
            FmtTier::Tier2ReportOnly,
        ));
    }
    let code_len = code_trimmed.len();
    let max_code = marker.max_code_cols_for_pillar(profile.pillar_idx);
    if code_len > max_code {
        let over = code_len - max_code;
        return Err((
            format!(
                "Zone4:GutterCut: active code is {code_len}/{max_code} cols (+{over} over) \
                 -- cuts into OmniCode hotlink gutter; stop and rethink line structure"
            ),
            FmtTier::Tier2ReportOnly,
        ));
    }
    if code_len > MAX_LINE_COLS {
        let over = code_len - MAX_LINE_COLS;
        return Err((
            format!(
                "Zone3:Refactor: active code is {code_len}/{MAX_LINE_COLS} cols (+{over} over) \
                 -- lies in 101..max refactor/optimize zone; simplify before auto-format"
            ),
            FmtTier::Tier2ReportOnly,
        ));
    }
    let target_left_len = profile.pillar_idx + 2 - marker_str.len();
    let gutter = normalize_gutter(gutter_raw, profile.gutter_width)
        .map_err(|e| (e, FmtTier::Tier2ReportOnly))?;
    let pad = target_left_len - code_len;
    Ok(Some(format!(
        "{code_trimmed}{}{marker_str}{gutter}||",
        " ".repeat(pad)
    )))
}

/// Adjusts an interior `mid` slice of a Z=0 or Z=+1 solid/notched border line.
fn repair_solid_border_mid(mid: &str, target_mid: usize) -> Option<String> {
    let work = mid.strip_suffix(' ').unwrap_or(mid).trim_end();
    if !(work.starts_with(" +---")
        || work.starts_with(" +--[")
        || work.starts_with(" +===")
        || work.starts_with(" +-"))
    {
        return None;
    }
    let target_rail = target_mid - 1;
    let body = work.strip_suffix('+')?;
    let (prefix_core, notch_suffix, fill_char) = if let Some(b) = body.strip_suffix("====")
        && b.ends_with('-')
    {
        (b.trim_end_matches('-'), "====", '-')
    } else if body.starts_with(" +===") {
        (body.trim_end_matches('='), "", '=')
    } else {
        (body.trim_end_matches('-'), "", '-')
    };
    let fixed_len = prefix_core.len() + notch_suffix.len() + 1;
    if fixed_len > target_rail {
        return None;
    }
    let fill_count = target_rail - fixed_len;
    let mut out = String::with_capacity(target_mid);
    out.push_str(prefix_core);
    for _ in 0..fill_count {
        out.push(fill_char);
    }
    out.push_str(notch_suffix);
    out.push('+');
    out.push(' ');
    Some(out)
}

/// Adjusts an interior `mid` slice of a Z=-1 `- ` sanctuary border line.
fn repair_recessed_border_mid(mid: &str, target_mid: usize) -> Option<String> {
    let work = mid.strip_suffix(' ').unwrap_or(mid).trim_end();
    if !(work.starts_with("   + -") && work.ends_with('+')) {
        return None;
    }
    let target_rail = target_mid - 1;
    let body = work.strip_suffix('+')?;
    let stripped = body.trim_end_matches(['-', ' ']);
    if stripped.len() + 1 >= target_rail {
        return None;
    }
    let mut out = String::with_capacity(target_mid);
    out.push_str(stripped);
    while out.len() + 2 < target_rail {
        out.push_str(" -");
    }
    while out.len() < target_rail - 1 {
        out.push(' ');
    }
    out.push('+');
    out.push(' ');
    (out.len() == target_mid).then_some(out)
}

/// Adjusts an interior ` | ---[ X.Y.Z: Title ]---...--- |` 3-level subsection row cleanly.
fn repair_subsection_divider_mid(mid: &str, target_mid: usize) -> Option<String> {
    let work = mid.strip_suffix(' ').unwrap_or(mid).trim_end();
    let inner = work.strip_prefix(" |")?.strip_suffix('|')?;
    let trimmed = inner.trim_start();
    if !trimmed.starts_with("---[") {
        return None;
    }
    let close_rel = inner.find(']')?;
    let tail = &inner[close_rel + 1..];
    if !tail.contains('-') || !tail.bytes().all(|b| b == b'-' || b == b' ') {
        return None;
    }
    let target_rail = target_mid - 1;
    let prefix = format!(" |{}", &inner[..=close_rel]);
    if prefix.len() + 2 >= target_rail {
        return None;
    }
    let fill_count = target_rail - 2 - prefix.len();
    let mut out = String::with_capacity(target_mid);
    out.push_str(&prefix);
    for _ in 0..fill_count {
        out.push('-');
    }
    out.push_str(" | ");
    (out.len() == target_mid).then_some(out)
}

/// Adjusts an interior ` | - - ... - |` unlabeled OR labeled ` | - - [ Group ... ] - - ... |`
/// dashed sub-divider row cleanly in Tier 1.
fn repair_dashed_divider_mid(mid: &str, target_mid: usize) -> Option<String> {
    let work = mid.strip_suffix(' ').unwrap_or(mid).trim_end();
    let inner = work.strip_prefix(" |")?.strip_suffix('|')?;
    let target_rail = target_mid - 1;
    if inner.contains('-') && inner.bytes().all(|b| b == b'-' || b == b' ') {
        let mut out = String::with_capacity(target_mid);
        out.push_str(" | ");
        while out.len() + 2 < target_rail {
            out.push_str("- ");
        }
        while out.len() + 1 < target_rail {
            out.push(' ');
        }
        out.push('|');
        out.push(' ');
        return (out.len() == target_mid).then_some(out);
    }
    let trimmed = inner.trim_start();
    if trimmed.starts_with("- - [")
        && let Some(close_rel) = inner.find(']')
    {
        let tail = &inner[close_rel + 1..];
        if tail.bytes().all(|b| b == b'-' || b == b' ') {
            let prefix = format!(" |{}", &inner[..=close_rel]);
            if prefix.len() + 3 >= target_rail {
                return None;
            }
            let mut out = String::with_capacity(target_mid);
            out.push_str(&prefix);
            while out.len() + 4 < target_rail {
                out.push_str(" -");
            }
            while out.len() + 1 < target_rail {
                out.push(' ');
            }
            out.push('|');
            out.push(' ');
            return (out.len() == target_mid).then_some(out);
        }
    }
    None
}

/// Adjusts a bordered box content row (` | ... |` or `   : ... :`) cleanly.
fn repair_bordered_content_mid(
    mid: &str,
    border: char,
    target_mid: usize,
) -> Result<Option<String>, (String, FmtTier)> {
    let work = mid.strip_suffix(' ').unwrap_or(mid).trim_end();
    let Some(before_border) = work.strip_suffix(border) else {
        return Ok(None);
    };
    let trimmed_left = before_border.trim_end();
    if trimmed_left.is_empty() {
        return Ok(None);
    }
    let content_budget = target_mid - 2;
    if trimmed_left.len() > content_budget {
        let over = trimmed_left.len() - content_budget;
        return Err((
            format!(
                "inner box content is {}/{content_budget} cols (+{over} over) \
                 -- collides with inner right border rail",
                trimmed_left.len()
            ),
            FmtTier::Tier2ReportOnly,
        ));
    }
    let pad = content_budget - trimmed_left.len();
    Ok(Some(format!("{trimmed_left}{}{border} ", " ".repeat(pad))))
}

/// Adjusts Block header banners (` BLOCK ...`, ` Level 2 ...`, etc.).
fn repair_banner_mid(mid: &str, target_mid: usize) -> Option<String> {
    let is_banner_text = mid.starts_with(" BLOCK ")
        || mid.starts_with(" Level 2 ")
        || mid.starts_with(" Chambers:")
        || mid.starts_with(" Chambers ")
        || mid.starts_with(" Cogs:")
        || mid.starts_with(" Route ")
        || mid.starts_with(" Org Map:")
        || mid.starts_with(" AUDIT -->");
    if !is_banner_text {
        return None;
    }
    let clean = mid.trim_end();
    let trail_len = mid.len() - clean.len();
    if mid.len() < target_mid {
        if trail_len <= 1
            && let Some(idx) = mid.rfind(" | [Z:")
            && mid[..idx].ends_with(' ')
        {
            let left = mid[..idx].trim_end();
            let right = mid[idx + 1..].trim_end();
            let keep_trail = trail_len.max(1);
            let target_right_end = target_mid.saturating_sub(keep_trail);
            if left.len() + right.len() < target_right_end {
                let pad = target_right_end - left.len() - right.len();
                return Some(format!(
                    "{left}{}{right}{}",
                    " ".repeat(pad),
                    " ".repeat(keep_trail)
                ));
            }
            return None;
        }
        return Some(format!("{mid}{}", " ".repeat(target_mid - mid.len())));
    }
    if clean.len() < target_mid {
        return Some(format!("{clean}{}", " ".repeat(target_mid - clean.len())));
    }
    if let Some(idx) = mid.rfind(" | [Z:")
        && mid[..idx].ends_with(' ')
    {
        let left = mid[..idx].trim_end();
        let right = mid[idx + 1..].trim_end();
        let target_right_end = target_mid - 1;
        if left.len() + right.len() < target_right_end {
            let pad = target_right_end - left.len() - right.len();
            return Some(format!("{left}{}{right} ", " ".repeat(pad)));
        }
    }
    None
}

/// Repairs Pattern 3 Sovereign hull interior rows (`<prefix>|| ... ||<gutter>||`).
fn try_repair_hull_interior(
    line: &str,
    profile: &FmtTemplateProfile,
) -> Result<Option<String>, (String, FmtTier)> {
    let (prefix, rest) = split_comment_prefix(line);
    let Some(after_left) = rest.strip_prefix("||") else {
        return Ok(None);
    };
    let Some(without_right_wall) = after_left.strip_suffix("||") else {
        return Ok(None);
    };
    let Some(pillar_rel) = without_right_wall.rfind("||") else {
        return Ok(None);
    };
    let mid_inner = &without_right_wall[..pillar_rel];
    let gutter_raw = &without_right_wall[pillar_rel + 2..];
    let outer_gutter = normalize_gutter(gutter_raw, profile.gutter_width)
        .map_err(|e| (e, FmtTier::Tier2ReportOnly))?;
    let target_mid = profile.pillar_idx - prefix.len() - 2;

    let repaired_mid = if mid_inner.trim().is_empty() {
        " ".repeat(target_mid)
    } else if let Some(s) = repair_solid_border_mid(mid_inner, target_mid) {
        s
    } else if let Some(s) = repair_recessed_border_mid(mid_inner, target_mid) {
        s
    } else if let Some(s) = repair_subsection_divider_mid(mid_inner, target_mid) {
        s
    } else if let Some(s) = repair_dashed_divider_mid(mid_inner, target_mid) {
        s
    } else if mid_inner.trim_start().starts_with(':') && mid_inner.trim_end().ends_with(':') {
        match repair_bordered_content_mid(mid_inner, ':', target_mid)? {
            Some(s) => s,
            None => {
                return Err((
                    "unrecognized sanctuary box line in Tier 1".to_string(),
                    FmtTier::Tier2ReportOnly,
                ));
            }
        }
    } else if mid_inner.trim_start().starts_with('|') && mid_inner.trim_end().ends_with('|') {
        match repair_bordered_content_mid(mid_inner, '|', target_mid)? {
            Some(s) => s,
            None => {
                return Err((
                    "unrecognized inner box content row in Tier 1".to_string(),
                    FmtTier::Tier2ReportOnly,
                ));
            }
        }
    } else if let Some(s) = repair_banner_mid(mid_inner, target_mid) {
        s
    } else {
        return Err((
            "unrecognized drifted hull interior row".to_string(),
            FmtTier::Tier2ReportOnly,
        ));
    };

    Ok(Some(format!("{prefix}||{repaired_mid}||{outer_gutter}||")))
}

/// Returns true when a slice of lines contains Option A hull caps or framed rails.
fn is_segment_option_a_framed(
    seg: &[&str],
    tolerance: usize,
    profile: &FmtTemplateProfile,
) -> bool {
    seg.iter().any(|&raw| {
        let t = raw.strip_suffix('\r').unwrap_or(raw);
        let wide_cap = is_hull_cap_candidate(t)
            && t.len() >= profile.room_right_idx
            && t.len() != LEGACY_VAULT_COLS;
        let framed_rail = (t.ends_with("||") || detect_framed_code_rail(t).is_some())
            && t.len().abs_diff(profile.target_cols) <= tolerance;
        wide_cap || framed_rail
    })
}

/// Computes per-line mask of Option A framed blocks vs classic `[80, 100]` blocks,
/// returning `(mask, framed_banner_block_count)` for hybrid block-by-block upgrades.
fn compute_option_a_block_mask(
    raw_lines: &[&str],
    tolerance: usize,
    profile: &FmtTemplateProfile,
) -> (Vec<bool>, usize) {
    let banners: [&str; 5] = [
        "BLOCK 1:", "BLOCK 2:", "BLOCK 3:", "BLOCK 4:", "BLOCK 5:",
    ];
    let mut segs: Vec<(usize, bool)> = Vec::new();
    for (idx, &raw) in raw_lines.iter().enumerate() {
        if !banners.iter().any(|m| is_block_banner_line(raw, m)) {
            continue;
        }
        let mut start = idx;
        if idx > 0 {
            let prev = raw_lines[idx - 1].strip_suffix('\r').unwrap_or(raw_lines[idx - 1]);
            let (_, prev_rest) = split_comment_prefix(prev);
            let is_classic_beam =
                prev_rest.len() >= 20 && prev_rest.bytes().all(|b| b == b'=');
            let is_shared_floor = idx >= 2
                && raw_lines[idx - 2]
                    .strip_suffix('\r')
                    .unwrap_or(raw_lines[idx - 2])
                    .contains("||");
            if is_classic_beam || (is_hull_cap_candidate(prev) && !is_shared_floor) {
                start = idx - 1;
            }
        }
        if segs.last().is_none_or(|&(prev_s, _)| start > prev_s) {
            segs.push((start, true));
        }
    }

    if segs.is_empty() {
        return (vec![true; raw_lines.len()], 1);
    }

    let mut mask = vec![false; raw_lines.len()];
    if segs[0].0 > 0 {
        let lead_framed =
            is_segment_option_a_framed(&raw_lines[..segs[0].0], tolerance, profile);
        for slot in &mut mask[..segs[0].0] {
            *slot = lead_framed;
        }
    }

    let mut framed_blocks = 0usize;
    for i in 0..segs.len() {
        let start = segs[i].0;
        let end = segs.get(i + 1).map_or(raw_lines.len(), |&(s, _)| s);
        let seg_lines = &raw_lines[start..end];
        let framed = is_segment_option_a_framed(seg_lines, tolerance, profile);
        if framed && segs[i].1 {
            framed_blocks += 1;
        }
        let is_ledger_stream = framed
            && seg_lines.iter().any(|l| l.trim() == "[[seals]]")
            && seg_lines.iter().any(|l| l.trim().starts_with("[groups."));
        if is_ledger_stream {
            let mut in_card = false;
            for (rel_idx, &raw) in seg_lines.iter().enumerate() {
                let t = raw.strip_suffix('\r').unwrap_or(raw);
                let wide_cap = is_hull_cap_candidate(t)
                    && t.len() >= profile.room_right_idx
                    && t.len() != LEGACY_VAULT_COLS;
                if wide_cap {
                    mask[start + rel_idx] = true;
                    if !in_card {
                        in_card = true;
                    } else {
                        let continues_inside_frame = seg_lines[rel_idx + 1..]
                            .iter()
                            .map(|l| l.strip_suffix('\r').unwrap_or(l))
                            .find(|l| !l.trim().is_empty())
                            .is_some_and(|next| next.starts_with("# || "));
                        in_card = continues_inside_frame;
                    }
                } else if in_card {
                    mask[start + rel_idx] = !t.trim().is_empty();
                }
            }
        } else {
            for slot in &mut mask[start..end] {
                *slot = framed;
            }
        }
    }

    (mask, framed_blocks)
}

/// Computes `TemplateAlignment` comparing file lines against `profile` goal.
#[allow(clippy::too_many_arguments)]
fn assess_template_alignment(
    raw_lines: &[&str],
    skipped_legacy: bool,
    changed: bool,
    diagnostics: &[FmtDiagnostic],
    profile: &FmtTemplateProfile,
    line_counts: (usize, usize),
    framed_blocks: usize,
    zone_metrics: ColumnZoneMetrics,
) -> TemplateAlignment {
    let (aligned_lines, framed_lines) = line_counts;
    let mut present_mask = 0u8;
    let mut blocks_matched = 0usize;
    let mut missing_landmarks = Vec::new();
    if skipped_legacy {
        missing_landmarks.push(format!("Option A {}-col hull", profile.target_cols));
    }
    for (idx, b) in profile.block_markers.iter().enumerate() {
        if raw_lines.iter().any(|l| has_block_marker_line(l, b)) {
            blocks_matched += 1;
            if idx < 5 {
                present_mask |= 1u8 << idx;
            }
        }
    }
    let is_block_fragment = !skipped_legacy && present_mask != 0 && present_mask != 0x1F;
    let has_blk = |b_num: usize| -> bool {
        !is_block_fragment
            || ((1..=5).contains(&b_num) && (present_mask & (1u8 << (b_num - 1))) != 0)
    };
    let blocks_expected = if is_block_fragment {
        blocks_matched
    } else {
        for (idx, b) in profile.block_markers.iter().enumerate() {
            if idx < 5 && (present_mask & (1u8 << idx)) == 0 {
                missing_landmarks.push(b.trim_end_matches(':').to_string());
            }
        }
        profile.block_markers.len()
    };

    let expected_chambers: Vec<&String> = profile
        .bedrock_chambers
        .iter()
        .filter(|ch| {
            let b_num = match ch.as_bytes().first().copied() {
                Some(b'M') => 1,
                Some(b'O') => 2,
                Some(b'B') => 3,
                Some(b'A') => 4,
                Some(b'C') => 5,
                _ => 0,
            };
            b_num == 0 || has_blk(b_num)
        })
        .collect();
    let mut bedrock_chambers_matched = 0usize;
    let mut missing_chambers_list = Vec::new();
    for ch in &expected_chambers {
        if raw_lines.iter().any(|l| has_bounded_chamber_token(l, ch)) {
            bedrock_chambers_matched += 1;
        } else {
            missing_chambers_list.push((*ch).clone());
        }
    }
    if !missing_chambers_list.is_empty() {
        if missing_chambers_list.len() <= 10 {
            missing_landmarks.extend(missing_chambers_list);
        } else {
            missing_landmarks.push(format!("chambers(-{})", missing_chambers_list.len()));
        }
    }

    let rules = RuleSet::builtin_rev5();
    let std_tags: BTreeSet<&str> = rules.all_standard_metadata_tags().into_iter().collect();
    let mut found_block1_tags: BTreeSet<String> = BTreeSet::new();
    if has_blk(1) {
        for l in raw_lines {
            if has_block_marker_line(l, "BLOCK 2:") {
                break;
            }
            if let Some(key) = extract_block1_at_tag_key(l, profile.target_cols) {
                found_block1_tags.insert(key);
            }
        }
    }
    let expected_tags: &[String] = if has_blk(1) {
        &profile.bedrock_tags
    } else {
        &[]
    };
    let mut bedrock_tags_matched = 0usize;
    let mut missing_tags = Vec::new();
    for tag in expected_tags {
        if found_block1_tags.contains(tag.as_str()) {
            bedrock_tags_matched += 1;
        } else {
            missing_tags.push(format!("@{tag}"));
        }
    }
    if !missing_tags.is_empty() {
        if missing_tags.len() <= 6 {
            missing_landmarks.extend(missing_tags);
        } else {
            missing_landmarks.push(format!("tags(-{})", missing_tags.len()));
        }
    }
    let ext_tags_count = found_block1_tags
        .iter()
        .filter(|k| !std_tags.contains(k.as_str()) && k.as_str() != "metadata_contract")
        .count();
    let ext_chambers_count = extract_chamber_tokens(raw_lines.iter().copied())
        .into_iter()
        .filter(|tok| !is_bedrock_chamber(tok))
        .count();

    let expected_flows: Vec<&String> = profile
        .bedrock_flow_markers
        .iter()
        .filter(|f| match f.as_str() {
            "METADATA --> OPENING" => has_blk(1),
            "OPENING --> BODY" => has_blk(2),
            "BODY --> AUDIT" => has_blk(3),
            "AUDIT --> CLOSING" => has_blk(4) || has_blk(5),
            _ => true,
        })
        .collect();
    let mut flow_matched = 0usize;
    for f in &expected_flows {
        if raw_lines.iter().any(|l| l.contains(f.as_str())) {
            flow_matched += 1;
        } else {
            missing_landmarks.push((*f).clone());
        }
    }

    let expected_contracts: Vec<&String> = profile
        .contract_markers
        .iter()
        .filter(|c| match c.as_str() {
            "@metadata_contract" | "@scripture_seal" => has_blk(1),
            "@intake_posture" => has_blk(2),
            "@body_contract" => has_blk(3),
            "@audit_contract" => has_blk(4),
            "@closing_contract" | "@scripture_third_key" | "@scripture_web_echo" => has_blk(5),
            _ => true,
        })
        .collect();
    let mut contracts_matched = 0usize;
    for c in &expected_contracts {
        if raw_lines.iter().any(|l| has_contract_marker_line(l, c)) {
            contracts_matched += 1;
        } else {
            missing_landmarks.push((*c).clone());
        }
    }

    let z_relief_matched = profile
        .z_relief_markers
        .iter()
        .filter(|z| raw_lines.iter().any(|l| has_z_relief_line(l, z)))
        .count();

    let expects_exec_here = profile.expects_exec_port && has_blk(5);
    let has_exec_port = raw_lines
        .iter()
        .any(|l| l.contains("C.1") && l.contains("[EXEC]"));
    if expects_exec_here && !has_exec_port {
        missing_landmarks.push("C.1 [EXEC]".to_string());
    }

    let geometry_pct = if skipped_legacy || framed_lines == 0 {
        0u8
    } else {
        ((aligned_lines * 100) / framed_lines).min(100) as u8
    };

    let matched_landmarks = blocks_matched
        + bedrock_chambers_matched
        + bedrock_tags_matched
        + flow_matched
        + contracts_matched
        + z_relief_matched
        + usize::from(expects_exec_here && has_exec_port);
    let expected_landmarks = blocks_expected
        + expected_chambers.len()
        + expected_tags.len()
        + expected_flows.len()
        + expected_contracts.len()
        + profile.z_relief_markers.len()
        + usize::from(expects_exec_here);

    let structure_pct = (matched_landmarks * 100)
        .checked_div(expected_landmarks)
        .map_or(100, |v| v.min(100)) as u8;

    let alignment_pct = if skipped_legacy {
        if structure_pct == 0 {
            0
        } else {
            ((usize::from(structure_pct) * 40) / 100).clamp(1, 100) as u8
        }
    } else {
        ((usize::from(geometry_pct) * 60 + usize::from(structure_pct) * 40) / 100).min(100) as u8
    };

    let has_140_cap = raw_lines.iter().any(|l| {
        let t = l.strip_suffix('\r').unwrap_or(l);
        is_hull_cap_candidate(t) && t.len() == LEGACY_VAULT_COLS
    });

    let posture = if skipped_legacy {
        if blocks_matched > 0 || has_140_cap {
            TemplatePosture::UntemplatedClassic
        } else {
            TemplatePosture::UntemplatedRaw
        }
    } else if !diagnostics.is_empty() {
        TemplatePosture::DriftedTemplate
    } else if changed {
        TemplatePosture::NearTemplate
    } else if blocks_matched == profile.block_markers.len()
        && framed_blocks >= profile.block_markers.len()
    {
        TemplatePosture::OnTemplate
    } else {
        TemplatePosture::OnTemplateFragment
    };

    TemplateAlignment {
        family: profile.family,
        source: profile.source.clone(),
        posture,
        target_cols: profile.target_cols,
        target_pillar_idx: profile.pillar_idx,
        blocks_matched,
        blocks_expected,
        chambers_matched: bedrock_chambers_matched,
        chambers_expected: expected_chambers.len(),
        bedrock_chambers_matched,
        bedrock_chambers_expected: expected_chambers.len(),
        bedrock_tags_matched,
        bedrock_tags_expected: expected_tags.len(),
        ext_tags_count,
        ext_chambers_count,
        contracts_matched,
        contracts_expected: expected_contracts.len(),
        z_relief_matched,
        z_relief_expected: profile.z_relief_markers.len(),
        has_exec_port,
        aligned_lines,
        framed_lines,
        geometry_pct,
        structure_pct,
        alignment_pct,
        zone_metrics,
        missing_landmarks,
    }
}

/// Safely formats an in-memory Option A buffer using an explicit loaded
/// [`FmtTemplateProfile`] and hull-cap pillar-junction toggle.
pub fn format_option_a_content_with_options(
    text: &str,
    tolerance: usize,
    profile: &FmtTemplateProfile,
    enforce_cap_junction: bool,
) -> FmtFileResult {
    let mut res = FmtFileResult::default();
    if text.is_empty() {
        res.alignment = assess_template_alignment(
            &[],
            true,
            false,
            &[],
            profile,
            (0, 0),
            0,
            ColumnZoneMetrics::default(),
        );
        return res;
    }

    let ends_with_lf = text.ends_with('\n');
    let body = text.strip_suffix('\n').unwrap_or(text);
    let raw_lines: Vec<&str> = body.split('\n').collect();

    if should_skip_as_legacy(&raw_lines, tolerance, profile) {
        res.formatted = text.to_string();
        res.skipped_legacy = true;
        let framed = raw_lines
            .iter()
            .filter(|l| {
                let t = l.strip_suffix('\r').unwrap_or(l).trim();
                !t.is_empty() && !(t.starts_with("#endif") && !t.contains("||"))
            })
            .count();
        res.alignment = assess_template_alignment(
            &raw_lines,
            true,
            false,
            &[],
            profile,
            (0, framed),
            0,
            ColumnZoneMetrics::default(),
        );
        return res;
    }

    let (opt_a_mask, framed_blocks) = compute_option_a_block_mask(&raw_lines, tolerance, profile);
    let mut out_lines = Vec::with_capacity(raw_lines.len());
    let mut aligned_lines = 0usize;
    let mut framed_lines = 0usize;
    let mut zone_metrics = ColumnZoneMetrics::default();
    let mut in_tier3_multiline_principle = false;
    let allow_doc_win = matches!(
        profile.family,
        TemplateFamily::C
            | TemplateFamily::CSubOrchestrator
            | TemplateFamily::Rust
            | TemplateFamily::RustModHub
            | TemplateFamily::RustTest
            | TemplateFamily::RustBin
            | TemplateFamily::Go
            | TemplateFamily::GoMod
            | TemplateFamily::GoCmd
    );
    let mut in_multiline_doc = false;

    for (idx, &raw_line) in raw_lines.iter().enumerate() {
        let line_no = idx + 1;
        let had_cr = raw_line.ends_with('\r');
        let line = match raw_line.strip_suffix('\r') {
            Some(stripped) => {
                res.crlf_normalized += 1;
                res.changed = true;
                stripped
            }
            None => raw_line,
        };

        let trimmed = line.trim();
        if trimmed.is_empty() || (trimmed.starts_with("#endif") && !line.contains("||")) {
            out_lines.push(line.to_string());
            continue;
        }
        if !opt_a_mask[idx] {
            if !line.is_ascii() {
                res.diagnostics.push(FmtDiagnostic {
                    line: line_no,
                    tier: FmtTier::Tier3Locked,
                    message: "non-ASCII byte(s) refuse auto-formatting".to_string(),
                });
            }
            out_lines.push(line.to_string());
            continue;
        }
        framed_lines += 1;

        if !line.is_ascii() {
            res.diagnostics.push(FmtDiagnostic {
                line: line_no,
                tier: FmtTier::Tier3Locked,
                message: "non-ASCII byte(s) refuse auto-formatting".to_string(),
            });
            out_lines.push(line.to_string());
            continue;
        }

        if matches!(
            profile.family,
            TemplateFamily::Makefile | TemplateFamily::MakefileForwarder
        ) && line.contains('\t')
        {
            res.diagnostics.push(FmtDiagnostic {
                line: line_no,
                tier: FmtTier::Tier2ReportOnly,
                message: "literal TAB (0x09) forbidden in Option A Makefile; use .RECIPEPREFIX := >"
                    .to_string(),
            });
            out_lines.push(line.to_string());
            continue;
        }

        if allow_doc_win
            && !in_multiline_doc
            && is_multiline_doc_window_open(line)
        {
            in_multiline_doc = true;
            let trimmed_end = line.trim_end();
            if trimmed_end.len() > MAX_LINE_COLS {
                res.diagnostics.push(FmtDiagnostic {
                    line: line_no,
                    tier: FmtTier::Tier2ReportOnly,
                    message: format!(
                        "Multi-line docstring open line is {}/{MAX_LINE_COLS} cols",
                        trimmed_end.len()
                    ),
                });
                out_lines.push(line.to_string());
            } else if trimmed_end.len() < line.len() {
                res.changed = true;
                res.lines_fixed += 1;
                res.diffs.push(FmtLineDiff {
                    line: line_no,
                    before: line.to_string(),
                    after: trimmed_end.to_string(),
                });
                out_lines.push(trimmed_end.to_string());
            } else {
                if !had_cr {
                    aligned_lines += 1;
                }
                zone_metrics.record(if line.len() <= BANNER_COLS {
                    ColumnZone::Golden
                } else {
                    ColumnZone::RiskyValid
                });
                out_lines.push(line.to_string());
            }
            continue;
        }

        if in_multiline_doc {
            if line.contains("*/") {
                in_multiline_doc = false;
            } else if line.contains("||") || line.trim_start().starts_with("//") {
                res.diagnostics.push(FmtDiagnostic {
                    line: line_no,
                    tier: FmtTier::Tier2ReportOnly,
                    message: "Unclosed multi-line docstring window collided with frame border"
                        .to_string(),
                });
                in_multiline_doc = false;
                out_lines.push(line.to_string());
                continue;
            } else {
                let trimmed_end = line.trim_end();
                if trimmed_end.len() > MAX_LINE_COLS {
                    res.diagnostics.push(FmtDiagnostic {
                        line: line_no,
                        tier: FmtTier::Tier2ReportOnly,
                        message: format!(
                            "Multi-line docstring line is {}/{MAX_LINE_COLS} cols",
                            trimmed_end.len()
                        ),
                    });
                    out_lines.push(line.to_string());
                } else if !trimmed_end.trim_start().starts_with('*') {
                    res.diagnostics.push(FmtDiagnostic {
                        line: line_no,
                        tier: FmtTier::Tier2ReportOnly,
                        message: "Multi-line docstring interior line must start with '*'"
                            .to_string(),
                    });
                    out_lines.push(line.to_string());
                } else if trimmed_end.len() < line.len() {
                    res.changed = true;
                    res.lines_fixed += 1;
                    res.diffs.push(FmtLineDiff {
                        line: line_no,
                        before: line.to_string(),
                        after: trimmed_end.to_string(),
                    });
                    out_lines.push(trimmed_end.to_string());
                } else {
                    if !had_cr {
                        aligned_lines += 1;
                    }
                    zone_metrics.record(if line.len() <= BANNER_COLS {
                        ColumnZone::Golden
                    } else {
                        ColumnZone::RiskyValid
                    });
                    out_lines.push(line.to_string());
                }
                continue;
            }
        }

        if let Some((left, marker, _)) = detect_framed_code_rail(line) {
            let eff_len = if line.len() > profile.target_cols {
                line.len()
            } else {
                profile.target_cols
            };
            zone_metrics.record(classify_framed_code_zone(
                left.trim_end().len(),
                eff_len,
                marker,
                profile.target_cols,
            ));
        } else if line.len() > profile.target_cols && !is_tier3_immutable_line(line) {
            zone_metrics.record(ColumnZone::HullOverflow);
        }

        if line.contains("@principle") {
            in_tier3_multiline_principle = true;
        } else if is_block_banner_line(line, "BLOCK 2:")
            || line.contains("@scripture_seal")
            || line.contains("+ - -")
        {
            in_tier3_multiline_principle = false;
        }

        if is_tier3_immutable_line(line) || in_tier3_multiline_principle {
            if is_clean_option_a_line(line, profile, enforce_cap_junction) {
                if !had_cr {
                    aligned_lines += 1;
                }
            } else {
                res.diagnostics.push(FmtDiagnostic {
                    line: line_no,
                    tier: FmtTier::Tier3Locked,
                    message: "Tier 3 immutable scripture/seal line drifted; manual repair needed"
                        .to_string(),
                });
            }
            out_lines.push(line.to_string());
            continue;
        }

        if is_clean_option_a_line(line, profile, enforce_cap_junction) {
            if let Err((msg, tier)) = check_or_repair_active_line(line, profile) {
                res.diagnostics.push(FmtDiagnostic {
                    line: line_no,
                    tier,
                    message: msg,
                });
            } else if !had_cr {
                aligned_lines += 1;
            }
            out_lines.push(line.to_string());
            continue;
        }

        let within_tol = line.len().abs_diff(profile.target_cols) <= tolerance;
        let repaired = if detect_framed_code_rail(line).is_some() {
            match check_or_repair_active_line(line, profile) {
                Ok(Some(fixed)) => Ok(fixed),
                Ok(None) => Err((
                    "unrecognized framed code rail".to_string(),
                    FmtTier::Tier2ReportOnly,
                )),
                Err(e) => Err(e),
            }
        } else {
            match try_repair_hull_cap(line, profile, enforce_cap_junction) {
                Ok(Some(fixed)) => Ok(fixed),
                Err((msg, tier)) if within_tol || msg.contains("collides") => Err((msg, tier)),
                Err(_) | Ok(None) => match try_repair_hull_interior(line, profile) {
                    Ok(Some(fixed)) => Ok(fixed),
                    Err((msg, tier))
                        if within_tol || msg != "unrecognized drifted hull interior row" =>
                    {
                        Err((msg, tier))
                    }
                    _ if !within_tol => Err((
                        format!(
                            "line length {} drifts beyond tolerance (+/-{tolerance} around {})",
                            line.len(),
                            profile.target_cols
                        ),
                        FmtTier::Tier2ReportOnly,
                    )),
                    Ok(None) | Err(_) => Err((
                        "drifted Option A line does not match safe Tier 1 geometry".to_string(),
                        FmtTier::Tier2ReportOnly,
                    )),
                },
            }
        };

        match repaired {
            Ok(after) if after == line => out_lines.push(line.to_string()),
            Ok(after) => {
                res.changed = true;
                res.lines_fixed += 1;
                res.diffs.push(FmtLineDiff {
                    line: line_no,
                    before: line.to_string(),
                    after: after.clone(),
                });
                out_lines.push(after);
            }
            Err((msg, tier)) => {
                res.diagnostics.push(FmtDiagnostic {
                    line: line_no,
                    tier,
                    message: msg,
                });
                out_lines.push(line.to_string());
            }
        }
    }
    if in_multiline_doc {
        res.diagnostics.push(FmtDiagnostic {
            line: raw_lines.len(),
            tier: FmtTier::Tier2ReportOnly,
            message: "Unclosed multi-line docstring window at EOF".to_string(),
        });
    }

    res.formatted = out_lines.join("\n");
    if ends_with_lf {
        res.formatted.push('\n');
    }
    res.alignment = assess_template_alignment(
        &raw_lines,
        false,
        res.changed,
        &res.diagnostics,
        profile,
        (aligned_lines, framed_lines),
        framed_blocks,
        zone_metrics,
    );
    res
}

/// Safely formats an in-memory Option A buffer against an explicit loaded
/// [`FmtTemplateProfile`], enforcing commented hull-cap pillar junctions.
pub fn format_option_a_content_with_profile(
    text: &str,
    tolerance: usize,
    profile: &FmtTemplateProfile,
) -> FmtFileResult {
    format_option_a_content_with_options(text, tolerance, profile, true)
}

/// Formats an Option A buffer using `path`'s extension to select cap-junction rules.
pub fn format_option_a_content_for_path(
    path: &Path,
    text: &str,
    tolerance: usize,
    profile: &FmtTemplateProfile,
) -> FmtFileResult {
    format_option_a_content_with_options(
        text,
        tolerance,
        profile,
        should_enforce_cap_junction(path),
    )
}

/// Safely formats an in-memory Option A buffer using the embedded Rust template
/// goal, skipping untemplated `[80, 100]` and `140`-col legacy files cleanly.
pub fn format_option_a_content(text: &str, tolerance: usize) -> FmtFileResult {
    match FmtTemplateSet::load_embedded() {
        Ok(set) => format_option_a_content_with_profile(text, tolerance, &set.rust),
        Err(msg) => FmtFileResult {
            formatted: text.to_string(),
            diagnostics: vec![FmtDiagnostic {
                line: 1,
                tier: FmtTier::Tier2ReportOnly,
                message: msg,
            }],
            ..Default::default()
        },
    }
}

/// Runs `omnicheck fmt` on one file using a loaded [`FmtTemplateSet`] and emits
/// template-alignment telemetry, diffs, or atomic Tier 1 writes safely.
pub fn format_option_a_file_with_templates(
    path: &Path,
    mode: FmtMode,
    tolerance: usize,
    templates: &FmtTemplateSet,
    report: &mut CheckReport,
    out: &mut impl Write,
) -> FmtFileResult {
    report.items_checked += 1;
    let raw_bytes = match fs::read(path) {
        Ok(b) => b,
        Err(e) => {
            report.push_error(path, None, format!("Failed to read file: {e}"));
            return FmtFileResult::default();
        }
    };
    let text = match String::from_utf8(raw_bytes) {
        Ok(s) => s,
        Err(_) => {
            report.push_error(
                path,
                None,
                "Tier3:Locked non-UTF-8/non-ASCII bytes refuse auto-formatting",
            );
            return FmtFileResult {
                diagnostics: vec![FmtDiagnostic {
                    line: 1,
                    tier: FmtTier::Tier3Locked,
                    message: "non-UTF-8 bytes refuse auto-formatting".to_string(),
                }],
                ..Default::default()
            };
        }
    };

    let profile = templates.profile_for_path_and_text(path, &text);
    let res = format_option_a_content_for_path(path, &text, tolerance, profile);
    report.push_trace("fmt", path, res.alignment.summary_line());
    if res.skipped_legacy {
        return res;
    }

    let has_tier3 = res
        .diagnostics
        .iter()
        .any(|d| d.tier == FmtTier::Tier3Locked);

    match mode {
        FmtMode::Check => {
            if res.crlf_normalized > 0 {
                report.push_error(
                    path,
                    None,
                    format!(
                        "{} CRLF line ending(s) need LF normalization (run --write)",
                        res.crlf_normalized
                    ),
                );
            }
            for diff in &res.diffs {
                report.push_error(
                    path,
                    Some(diff.line),
                    format!(
                        "Option A spacing drift ({} -> {} cols; fixable via --write)",
                        diff.before.len(),
                        diff.after.len()
                    ),
                );
            }
            for diag in &res.diagnostics {
                report.push_error(
                    path,
                    Some(diag.line),
                    format!("{}: {}", diag.tier, diag.message),
                );
            }
        }
        FmtMode::Diff => {
            for diff in &res.diffs {
                let _ = writeln!(
                    out,
                    "--- {}:{}\n- {}\n+ {}",
                    path.display(),
                    diff.line,
                    diff.before,
                    diff.after
                );
                report.push_error(
                    path,
                    Some(diff.line),
                    "Option A spacing diff pending (--write to apply)",
                );
            }
            if res.crlf_normalized > 0 && res.diffs.is_empty() {
                report.push_error(
                    path,
                    None,
                    format!(
                        "{} CRLF ending(s) pending LF normalization (--write)",
                        res.crlf_normalized
                    ),
                );
            }
            for diag in &res.diagnostics {
                report.push_error(
                    path,
                    Some(diag.line),
                    format!("{}: {}", diag.tier, diag.message),
                );
            }
        }
        FmtMode::Write => {
            if has_tier3 {
                report.push_error(
                    path,
                    None,
                    "Refused --write: Tier 3 immutable lock error present; file untouched",
                );
                for diag in &res.diagnostics {
                    report.push_error(
                        path,
                        Some(diag.line),
                        format!("{}: {}", diag.tier, diag.message),
                    );
                }
                return res;
            }
            if res.changed {
                if let Err(e) = fs::write(path, res.formatted.as_bytes()) {
                    report.push_error(path, None, format!("Failed to write formatted file: {e}"));
                    return res;
                }
                report.notes.push(format!(
                    "Formatted {}: {} line(s) repaired, {} CRLF normalized [{}]",
                    path.display(),
                    res.lines_fixed,
                    res.crlf_normalized,
                    res.alignment.family.as_str()
                ));
            }
            for diag in &res.diagnostics {
                report.push_error(
                    path,
                    Some(diag.line),
                    format!("{}: {}", diag.tier, diag.message),
                );
            }
        }
    }

    res
}

/// Runs `omnicheck fmt` on one file resolving default disk/embedded templates.
pub fn format_option_a_file(
    path: &Path,
    mode: FmtMode,
    tolerance: usize,
    report: &mut CheckReport,
    out: &mut impl Write,
) -> FmtFileResult {
    match FmtTemplateSet::load_default() {
        Ok(set) => format_option_a_file_with_templates(path, mode, tolerance, &set, report, out),
        Err(msg) => {
            report.items_checked += 1;
            report.push_error(path, None, msg);
            FmtFileResult::default()
        }
    }
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Static Calipers & Non-Destructive Self-Audit )
// =============================================================================

const _: () = assert!(FMT_ENGINE_REV == 5);

/// Verifies Tier-3 witness lock detection for `fmt::engine`.
///
/// # Errors
/// Returns a static diagnostic string if Tier-3 lock detection drifts.
pub fn engine_self_audit() -> Result<(), &'static str> {
    if !is_tier3_locked_line("@scripture_seal OMNI-SEAL-V2:O:0:0")
        || is_tier3_locked_line("plain code")
    {
        return Err("fmt::engine self-audit failed: Tier-3 lock guard drifted");
    }
    Ok(())
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Module Identity Seal )
// =============================================================================

/// Canonical dot-separated module identity for `fmt::engine`.
pub const FMT_ENGINE_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.fmt.engine";
