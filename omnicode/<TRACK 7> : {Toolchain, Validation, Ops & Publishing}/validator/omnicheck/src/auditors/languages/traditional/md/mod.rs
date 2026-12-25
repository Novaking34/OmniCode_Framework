// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Markdown Auditor: Tagged 100-Col Borders, Legacy .agents, Fences & Links )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/languages/traditional/md/mod.rs
// @id            omnicode.track7.validator.omnicheck.auditors.md
// @layer         Track 7: Automated Toolchain - Markdown Format Auditor
// @archetype     operational | md_syntax_fence_and_link_auditor
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-29
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck`)
// @role          Enforce Dual-Tier 5-Block Markdown, Comments, Fences & Links
// @maturity      Rev 5 5-Block Hardened | Dual-Posture Markdown Auditor
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) bytes in-memory scan with zero external subprocesses
// @seams         in: core + rules + metadata..closing | out: auditors/mod + cli
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5).
//                2. Enforces strict <=100-col 7-bit ASCII + tag::/end:: pairs
//                   on tagged open-border Markdown templates.
//                3. Preserves legacy UTF-8 <=80-col BIOS .md compatibility
//                   when `md_allow_80_col_legacy` is true.
//                4. Verifies balanced fences, HTML comments & local links.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Validates OmniCode Markdown documents (`.md`) across both tagged 100-col
//   open-border templates (such as `document_wireframe.md`) and portable
//   legacy Markdown files (`README.md`, `.agents/**/*.md`), verifying block
//   ordering, fenced code blocks, HTML comments, relative links, and all 5
//   per-block structural auditors cleanly in pure Rust.
//
//   ### For Everyday Builders & Non-Programmers:
//   Acts like a careful proofreader for web storefronts and portable project
//   notes: catches unclosed code boxes, broken relative links, stray comment
//   tags, and missing section borders before pages publish cleanly.
//
//   ### For Systems Programmers & Crate Architects:
//   Combines a length-aware GFM fence + HTML comment FSM (`extract_visible`)
//   with stacked `[label](target)` and reference link parsing plus unified
//   dispatch into `metadata..closing` via `MetadataFileKind::Md`.
// =============================================================================

//! Structural, delimiter, and local-link auditor for Markdown (`.md`) docs.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Standard Library, Core Hygiene & Block Auditor Imports )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Standard Library & Crate Core Imports
// -----------------------------------------------------------------------------

use std::path::Path;

use crate::auditors::audit::audit_audit_scoped;
use crate::auditors::body::audit_body_scoped;
use crate::auditors::closing::audit_closing_scoped;
use crate::auditors::metadata::{MetadataFileKind, audit_metadata_scoped};
use crate::auditors::opening::audit_opening_scoped;
use crate::core::{
    CheckReport, ScopeMode, T4Verdict, audit_common_hygiene_scoped, audit_optional_page_markers,
    audit_tagged_open_border_pairs, detect_audit_scope, is_block_banner_line,
    is_scaffold_heading_with, is_tagged_open_border_md_open, url_decode_ascii,
};
use crate::rules::RuleSet;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Markdown Dual-Posture Spine, Fence/Comment FSM & Link Verifier )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Dual-Posture Entry Points & Structural Pass
// -----------------------------------------------------------------------------

/// Canonical module identifier registered inside `ACTIVE_AUDITORS`.
pub const MD_AUDITOR_ID: &str = "md";

/// Audits a Markdown document using default [`RuleSet::builtin_rev5`].
pub fn audit_md_content(path: &Path, content: &[u8], report: &mut CheckReport) {
    let rules = RuleSet::builtin_rev5();
    audit_md_content_with_rules(path, content, &rules, report);
}

/// Audits a Markdown document under explicit [`RuleSet`] configuration and [`ScopeMode`].
pub fn audit_md_content_scoped(
    path: &Path,
    content: &[u8],
    rules: &RuleSet,
    scope_mode: ScopeMode,
    report: &mut CheckReport,
) {
    report.items_checked += 1;

    let Ok(preview) = std::str::from_utf8(content) else {
        report.push_error(path, None, "Markdown file is not valid UTF-8");
        return;
    };
    let is_tagged = preview
        .lines()
        .any(|line| is_tagged_open_border_md_open(line, rules.md_ceiling_cols));
    let strict_posture = is_tagged || !rules.md_allow_80_col_legacy;
    let scope = detect_audit_scope(path, preview, scope_mode);

    let text: String;
    if strict_posture {
        let Some(checked) = audit_common_hygiene_scoped(path, content, false, rules, scope, report)
        else {
            return;
        };
        text = checked;
        for (idx, line) in text.lines().enumerate() {
            if line.len() > rules.md_max_line_cols
                && !crate::core::is_md_v2_seal_exempt_line(line)
            {
                report.push_error(
                    path,
                    Some(idx + 1),
                    format!(
                        "Line length {} cols exceeds {} cols Markdown ceiling",
                        line.len(),
                        rules.md_max_line_cols
                    ),
                );
            }
        }
        let lines: Vec<&str> = text.lines().collect();
        for (ln, msg) in audit_tagged_open_border_pairs(&lines, true, rules.md_ceiling_cols) {
            report.push_error(path, Some(ln), msg);
        }
        for (ln, msg) in audit_optional_page_markers(&lines, true) {
            report.push_error(path, Some(ln), msg);
        }
    } else {
        if content.contains(&b'\r') {
            report.push_error(path, None, "CR (\\r) byte found; Unix LF required");
            return;
        }
        text = preview.to_string();
        audit_legacy_five_block_order(path, &text, report);
    }

    let lines: Vec<&str> = text.lines().collect();
    audit_fences_comments_and_links(path, &lines, strict_posture, rules, report);

    if scope.has_block(1) {
        audit_metadata_scoped(path, &text, MetadataFileKind::Md, rules, scope, report);
    }
    if scope.has_block(2) {
        audit_opening_scoped(path, &text, MetadataFileKind::Md, rules, scope, report);
    }
    if scope.has_block(3) {
        audit_body_scoped(path, &text, MetadataFileKind::Md, rules, scope, report);
    }
    if scope.has_block(4) {
        audit_audit_scoped(path, &text, MetadataFileKind::Md, rules, scope, report);
    }
    if scope.has_block(5) {
        audit_closing_scoped(path, &text, MetadataFileKind::Md, rules, scope, report);
    }

    let mode = if strict_posture {
        "tagged-open100"
    } else {
        "legacy-md"
    };
    report.push_trace(
        "md",
        path,
        format!("{} lines; 5-Block + fences + links ({mode})", lines.len()),
    );
}

/// Audits a Markdown document under explicit [`RuleSet`] configuration and [`ScopeMode::Auto`].
pub fn audit_md_content_with_rules(
    path: &Path,
    content: &[u8],
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    audit_md_content_scoped(path, content, rules, ScopeMode::Auto, report);
}

fn audit_legacy_five_block_order(path: &Path, text: &str, report: &mut CheckReport) {
    let markers = ["BLOCK 1:", "BLOCK 2:", "BLOCK 3:", "BLOCK 4:", "BLOCK 5:"];
    let mut seen = [false; 5];
    let mut max_seen = 0usize;

    for (idx, line) in text.lines().enumerate() {
        let line_no = idx + 1;
        for (m_idx, marker) in markers.iter().enumerate() {
            if is_block_banner_line(line, marker) {
                if seen[m_idx] {
                    report.push_error(
                        path,
                        Some(line_no),
                        format!("Duplicate Markdown structural banner '{marker}'"),
                    );
                } else if m_idx + 1 < max_seen {
                    report.push_error(
                        path,
                        Some(line_no),
                        format!("Out-of-order Markdown structural banner '{marker}'"),
                    );
                }
                seen[m_idx] = true;
                max_seen = max_seen.max(m_idx + 1);
                break;
            }
        }
    }

    for (m_idx, marker) in markers.iter().enumerate() {
        if !seen[m_idx] {
            report.push_error(
                path,
                None,
                format!("Missing mandatory Markdown structural banner '{marker}'"),
            );
        }
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Fenced Code, HTML Comments & Visible Heading Pass
// -----------------------------------------------------------------------------

fn audit_fences_comments_and_links(
    path: &Path,
    lines: &[&str],
    strict_posture: bool,
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    let mut fence: Option<(u8, usize, usize)> = None;
    let mut comment_open_line: Option<usize> = None;

    for (idx, &raw_line) in lines.iter().enumerate() {
        let line_no = idx + 1;
        if let Some((f_ch, f_len, _)) = fence {
            if is_closing_fence(raw_line, f_ch, f_len) {
                fence = None;
            }
            continue;
        }

        if comment_open_line.is_none()
            && let Some((f_ch, f_len)) = detect_opening_fence(raw_line)
        {
            fence = Some((f_ch, f_len, line_no));
            continue;
        }

        let visible = extract_visible_md_line(raw_line, line_no, &mut comment_open_line);
        if visible.trim().is_empty() {
            continue;
        }

        if strict_posture && let Some(heading_text) = extract_atx_heading_text(&visible)
            && is_scaffold_heading_with(heading_text, &rules.scaffold_heads)
        {
            report.push_error(
                path,
                Some(line_no),
                format!("Exposed scaffold heading in tagged Markdown: '{heading_text}'"),
            );
        }

        verify_md_links_on_line(path, &visible, line_no, report);
    }

    if let Some((ch, _, open_ln)) = fence {
        let tok = if ch == b'`' { "```" } else { "~~~" };
        report.push_error(
            path,
            Some(open_ln),
            format!("Unclosed fenced code block '{tok}' opened at line {open_ln}"),
        );
    }
    if let Some(open_ln) = comment_open_line {
        report.push_error(
            path,
            Some(open_ln),
            format!("Unclosed HTML comment '<!--' opened at line {open_ln}"),
        );
    }
}

fn detect_opening_fence(line: &str) -> Option<(u8, usize)> {
    let leading_spaces = line.bytes().take_while(|&b| b == b' ').count();
    if leading_spaces > 3 {
        return None;
    }
    let trimmed = &line[leading_spaces..];
    let first = *trimmed.as_bytes().first()?;
    if first != b'`' && first != b'~' {
        return None;
    }
    let count = trimmed.bytes().take_while(|&b| b == first).count();
    if count < 3 {
        return None;
    }
    let info = &trimmed[count..];
    if first == b'`' && info.contains('`') {
        return None;
    }
    Some((first, count))
}

fn is_closing_fence(line: &str, f_ch: u8, min_len: usize) -> bool {
    let leading_spaces = line.bytes().take_while(|&b| b == b' ').count();
    if leading_spaces > 3 {
        return false;
    }
    let trimmed = &line[leading_spaces..];
    let count = trimmed.bytes().take_while(|&b| b == f_ch).count();
    count >= min_len && trimmed[count..].trim().is_empty()
}

fn extract_visible_md_line(
    line: &str,
    line_no: usize,
    comment_open_line: &mut Option<usize>,
) -> String {
    let bytes = line.as_bytes();
    let mut out = String::with_capacity(line.len());
    let mut i = 0usize;

    while i < bytes.len() {
        if comment_open_line.is_some() {
            if let Some(end_rel) = line[i..].find("-->") {
                *comment_open_line = None;
                i += end_rel + 3;
            } else {
                break;
            }
            continue;
        }

        if bytes[i] == b'\\' && i + 1 < bytes.len() {
            out.push(bytes[i] as char);
            out.push(bytes[i + 1] as char);
            i += 2;
            continue;
        }

        if bytes[i] == b'`' {
            let tick_len = bytes[i..].iter().take_while(|&&b| b == b'`').count();
            let close_rel = find_matching_backticks(&bytes[i + tick_len..], tick_len);
            if let Some(rel) = close_rel {
                let end = i + tick_len + rel + tick_len;
                out.push_str(&line[i..end]);
                i = end;
            } else {
                out.push_str(&line[i..i + tick_len]);
                i += tick_len;
            }
            continue;
        }

        if line[i..].starts_with("<!--") {
            *comment_open_line = Some(line_no);
            i += 4;
            continue;
        }

        let ch = line[i..].chars().next().unwrap_or('\0');
        out.push(ch);
        i += ch.len_utf8();
    }

    out
}

fn find_matching_backticks(rest: &[u8], tick_len: usize) -> Option<usize> {
    let mut j = 0usize;
    while j < rest.len() {
        if rest[j] == b'`' {
            let run = rest[j..].iter().take_while(|&&b| b == b'`').count();
            if run == tick_len {
                return Some(j);
            }
            j += run;
        } else {
            j += 1;
        }
    }
    None
}

fn extract_atx_heading_text(visible_line: &str) -> Option<&str> {
    let t = visible_line.trim_start();
    let hashes = t.bytes().take_while(|&b| b == b'#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let after = &t[hashes..];
    if after.is_empty() || !after.starts_with([' ', '\t']) {
        return None;
    }
    let clean = after.trim().trim_end_matches('#').trim();
    if clean.is_empty() {
        None
    } else {
        Some(clean)
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.3: Inline & Reference Local Link Resolver
// -----------------------------------------------------------------------------

/// Extracts inline `[label](target)` and reference `[id]: target` local links
/// outside inline code spans and verifies referenced workspace files exist.
pub fn verify_md_links_on_line(
    path: &Path,
    line: &str,
    line_no: usize,
    report: &mut CheckReport,
) {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let scan = strip_inline_backticks(line);

    if let Some(ref_target) = parse_ref_link_target(&scan) {
        check_local_target(path, parent, line_no, ref_target, report);
    }

    let bytes = scan.as_bytes();
    let mut bracket_stack = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() {
            i += 2;
            continue;
        }
        if bytes[i] == b'[' {
            bracket_stack += 1;
            i += 1;
            continue;
        }
        if bytes[i] == b']' && bracket_stack > 0 {
            bracket_stack -= 1;
            if bytes.get(i + 1) == Some(&b'(')
                && let Some((raw_inner, next_i)) = extract_paren_target(&scan, i + 2)
            {
                check_local_target(path, parent, line_no, raw_inner, report);
                i = next_i;
                continue;
            }
        }
        i += 1;
    }
}

fn strip_inline_backticks(line: &str) -> String {
    let bytes = line.as_bytes();
    let mut out = String::with_capacity(line.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'`' {
            let run = bytes[i..].iter().take_while(|&&b| b == b'`').count();
            if let Some(rel) = find_matching_backticks(&bytes[i + run..], run) {
                i += run + rel + run;
                continue;
            }
            out.push_str(&line[i..i + run]);
            i += run;
            continue;
        }
        let ch = line[i..].chars().next().unwrap_or('\0');
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn parse_ref_link_target(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    if !trimmed.starts_with('[') || trimmed.starts_with("[^") {
        return None;
    }
    let bytes = trimmed.as_bytes();
    let mut i = 1usize;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() {
            i += 2;
            continue;
        }
        if bytes[i] == b']' {
            if bytes.get(i + 1) == Some(&b':') {
                let after = trimmed[i + 2..].trim();
                if after.is_empty() {
                    return None;
                }
                return Some(after);
            }
            return None;
        }
        i += 1;
    }
    None
}

fn extract_paren_target(s: &str, open_end: usize) -> Option<(&str, usize)> {
    let bytes = s.as_bytes();
    let mut depth = 1usize;
    let mut i = open_end;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() {
            i += 2;
            continue;
        }
        if bytes[i] == b'(' {
            depth += 1;
        } else if bytes[i] == b')' {
            depth -= 1;
            if depth == 0 {
                return Some((&s[open_end..i], i + 1));
            }
        }
        i += 1;
    }
    None
}

fn check_local_target(
    path: &Path,
    parent: &Path,
    line_no: usize,
    raw_dest: &str,
    report: &mut CheckReport,
) {
    let mut dest = raw_dest.trim();
    if dest.is_empty() {
        return;
    }
    if dest.starts_with('<') {
        let Some(end_angle) = dest.find('>') else {
            return;
        };
        let inner = dest[1..end_angle].trim();
        if is_placeholder_target(inner) {
            return;
        }
        dest = inner;
    } else {
        dest = dest.split_whitespace().next().unwrap_or("");
        if dest.starts_with('<') && dest.ends_with('>') {
            return;
        }
    }
    if dest.is_empty()
        || dest.starts_with('#')
        || dest.starts_with("http://")
        || dest.starts_with("https://")
        || dest.starts_with("mailto:")
        || dest.starts_with("file://")
        || is_placeholder_target(dest)
    {
        return;
    }
    let no_frag = dest.split('#').next().unwrap_or(dest);
    let no_query = no_frag.split('?').next().unwrap_or(no_frag);
    if no_query.is_empty() {
        return;
    }
    let decoded = url_decode_ascii(no_query);
    let candidate = parent.join(&decoded);
    if !candidate.exists() {
        report.push_error(
            path,
            Some(line_no),
            format!("Broken local Markdown link target: '{dest}'"),
        );
    }
}

fn is_placeholder_target(dest: &str) -> bool {
    let low = dest.to_ascii_lowercase();
    dest.contains('<')
        || dest.contains('>')
        || matches!(low.as_str(), "url" | "path" | "target" | "link" | "file")
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Unit Tests )
// =============================================================================

/// Runs in-memory self-audit checks on the Markdown auditor.
pub fn md_self_audit() -> Result<(), &'static str> {
    let mut r_ok = CheckReport::default();
    let sample = sample_clean_tagged_md();
    audit_md_content(Path::new("sample.md"), sample.as_bytes(), &mut r_ok);
    if r_ok.verdict() != T4Verdict::Proceed {
        return Err("md self-audit failed on clean tagged 5-Block sample");
    }

    let mut r_bad = CheckReport::default();
    let bad = concat!(
        "<!-- BLOCK 1: METADATA -->\n<!-- BLOCK 2: OPENING -->\n",
        "<!-- BLOCK 3: BODY -->\n```rust\nlet x = 1;\n",
        "<!-- BLOCK 4: AUDIT -->\n<!-- BLOCK 5: CLOSING -->\n",
    );
    audit_md_content(Path::new("unclosed.md"), bad.as_bytes(), &mut r_bad);
    if r_bad.verdict() != T4Verdict::Rollback {
        return Err("md self-audit did not reject unclosed code fence");
    }
    Ok(())
}

/// Returns concise readiness label for CLI telemetry.
pub fn md_auditor_status() -> &'static str {
    if is_md_auditor_ready() {
        "READY"
    } else {
        "DEGRADED"
    }
}

fn md_border_open(prefix: &str, fill_ch: char, tag: &str) -> String {
    let suffix = format!(" tag::{tag}[] -->");
    let fill_len = 100usize.saturating_sub(prefix.len() + suffix.len());
    let fill: String = std::iter::repeat_n(fill_ch, fill_len).collect();
    format!("{prefix}{fill}{suffix}")
}

fn md_border_close(fill_ch: char, tag: &str) -> String {
    let prefix = "<!-- ";
    let suffix = format!(" end::{tag}[] -->");
    let fill_len = 100usize.saturating_sub(prefix.len() + suffix.len());
    let fill: String = std::iter::repeat_n(fill_ch, fill_len).collect();
    format!("{prefix}{fill}{suffix}")
}

fn sample_clean_tagged_md() -> String {
    let mut lines = vec![
        md_border_open("<!-- ===[ BLOCK 1: METADATA ]", '=', "b1"),
        md_border_open("<!-- ---[ M.0: INDEX ]", '-', "m0"),
        "<!-- M.1..M.9 -->".to_string(),
        md_border_close('-', "m0"),
        md_border_open("<!-- ---[ M.1..M.3: IDENTITY ]", '-', "m1"),
        concat!(
            "<!--\n",
            "@doc-project: OmniCode\n@doc-file: sample.md\n@doc-id: demo.md\n",
            "@doc-group: track7.demo\n@doc-layer: demo\n@doc-archetype: demo\n",
            "@doc-version: 0.1.3-dev\n@doc-coordinate: 16%\n@doc-interface-rev: Rev 5\n",
            "@doc-created: 2026-11-29\n@doc-updated: 2026-11-29\n",
            "@doc-repository: https://github.com/Novaking34/OmniCode_Framework\n-->",
        )
        .to_string(),
        md_border_close('-', "m1"),
        md_border_open("<!-- ---[ M.4..M.6: PLACEMENT ]", '-', "m4"),
        concat!(
            "<!--\n",
            "@doc-role: Demo\n@doc-maturity: Active\n@doc-seams: in: a | out: b\n",
            "@doc-invariants: <=100 cols; 7-bit ASCII; LF\n-->",
        )
        .to_string(),
        md_border_close('-', "m4"),
        md_border_open("<!-- ---[ M.7: SCRIPTURE ]", '-', "m7"),
        concat!(
            "<!--\n",
            "@scripture-kjv: Proverbs 25:11\n@scripture-web: Habakkuk 2:2\n",
            "@scripture-principle: Fit words framed cleanly.\n",
            "@scripture-seal: PENDING_SAMPLE_MD_SEAL\n-->",
        )
        .to_string(),
        md_border_close('-', "m7"),
        md_border_open("<!-- ---[ M.8: PURPOSE ]", '-', "m8"),
        concat!(
            "<!--\n",
            "@purpose-layman: Plain English demo.\n",
            "@purpose-expert: Exact 5-Block sample for Systems Architects.\n-->",
        )
        .to_string(),
        md_border_close('-', "m8"),
        md_border_open("<!-- ---[ M.9: CONTRACT ]", '-', "m9"),
        "<!-- @meta-contract: archetype=md_metadata|ceiling_cols=100|no_leak=true -->"
            .to_string(),
        md_border_close('-', "m9"),
        md_border_close('=', "b1"),
        md_border_open("<!-- ===[ BLOCK 2: OPENING ]", '=', "b2"),
        md_border_open("<!-- ---[ O.1: PREAMBLE ]", '-', "o1"),
        "# Sample\n\nPlain prose for Everyday Builders and Systems Architects.".to_string(),
        md_border_close('-', "o1"),
        md_border_open("<!-- ---[ O.2: OVERVIEW ]", '-', "o2"),
        "Lead overview.".to_string(),
        md_border_close('-', "o2"),
        md_border_open("<!-- ---[ O.3: BOUNDARY ]", '-', "o3"),
        "Boundary note.".to_string(),
        md_border_close('-', "o3"),
        md_border_open("<!-- ---[ O.4: SCOPE ]", '-', "o4"),
        "Scope note.".to_string(),
        md_border_close('-', "o4"),
        md_border_open("<!-- ---[ O.5: TERMS ]", '-', "o5"),
        "Vocabulary note.".to_string(),
        md_border_close('-', "o5"),
        md_border_open("<!-- ---[ O.6: BOUNDS ]", '-', "o6"),
        "Bounds note.".to_string(),
        md_border_close('-', "o6"),
        md_border_open("<!-- ---[ O.7: POSTURE ]", '-', "o7"),
        "<!-- :intake-posture: archetype=axioms|ceiling_cols=100|no_leak=true -->".to_string(),
        md_border_close('-', "o7"),
        md_border_close('=', "b2"),
        md_border_open("<!-- ===[ BLOCK 3: BODY ]", '=', "b3"),
        md_border_open("<!-- ---[ B.0: MAP ]", '-', "b0"),
        "<!-- B.0 -> [B.1] | - [B.1] [Square] Core : Main section -->".to_string(),
        md_border_close('-', "b0"),
        md_border_open("<!-- ---[ T.1: CORE CLAIM ]", '-', "c1"),
        "## 1. Body\n\nPlain prose for everyday builders; systems architects verify `<!--`."
            .to_string(),
        "<!-- :body-contract: archetype=documentation.theorem|no_leak=true -->".to_string(),
        md_border_close('-', "c1"),
        md_border_close('=', "b3"),
        md_border_open("<!-- ===[ BLOCK 4: AUDIT ]", '=', "b4"),
        "## 2. Audit\n\nWHY: Plain checks for everyday readers and systems engineers."
            .to_string(),
        "<!-- :audit-contract: archetype=proofs|ceiling_cols=100 -->".to_string(),
        md_border_close('=', "b4"),
        md_border_open("<!-- ===[ BLOCK 5: CLOSING ]", '=', "b5"),
        md_border_open("<!-- ---[ C.4: SEAL ]", '-', "c4"),
        "## 3. Closing\n\nWHY: Plain outcome for everyday builders and systems consumers."
            .to_string(),
        "<!-- :closing-contract: archetype=statement|third_key=pending -->".to_string(),
        md_border_close('-', "c4"),
        md_border_close('=', "b5"),
    ];
    let _ = lines.len();
    lines.push(String::new());
    lines.join("\n")
}

#[cfg(test)]
#[allow(clippy::items_after_test_module)]
mod tests {
    use super::*;

    // -------------------------------------------------------------------------
    // Section 1: Always Pass (Live Wireframe + Tagged + Legacy 80-Col .agents)
    // -------------------------------------------------------------------------

    #[test]
    fn test_md_sec1_always_pass_wireframe_and_legacy_bios_md() {
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let wf_path = manifest_dir.join("../templates/md/document_wireframe.md");
        let wf_raw = std::fs::read(&wf_path).expect("read document_wireframe.md");
        let mut r_wf = CheckReport::default();
        audit_md_content(&wf_path, &wf_raw, &mut r_wf);
        assert_eq!(r_wf.verdict(), T4Verdict::Proceed, "{:?}", r_wf.issues);
        assert_eq!(r_wf.error_count(), 0);

        let fixture = sample_clean_tagged_md();
        let mut r_fix = CheckReport::default();
        audit_md_content(Path::new("fixture.md"), fixture.as_bytes(), &mut r_fix);
        assert_eq!(r_fix.verdict(), T4Verdict::Proceed, "{:?}", r_fix.issues);

        let long_prose = "x".repeat(120);
        let legacy_bios = format!(
            concat!(
                "<!-- {}\nBLOCK 1: METADATA\n{}\n-->\n",
                "<!-- BLOCK 2: OPENING -->\n## Block 2: Opening\n{}\n",
                "<!-- BLOCK 3: BODY -->\n## Body\n{}\n",
                "<!-- BLOCK 4: AUDIT -->\n## Block 4 (Audit)\n",
                "<!-- BLOCK 5: CLOSING -->\n### PLAY\n- em-dash \u{2014} valid UTF-8.\n",
            ),
            "=".repeat(72),
            "=".repeat(72),
            long_prose,
            "`<!-- example -->` inline backticks stay safe.",
        );
        let mut r_leg = CheckReport::default();
        audit_md_content(Path::new("bios_note.md"), legacy_bios.as_bytes(), &mut r_leg);
        assert_eq!(r_leg.verdict(), T4Verdict::Proceed, "{:?}", r_leg.issues);
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fences, Comments, Links, Order & Scaffolds)
    // -------------------------------------------------------------------------

    #[test]
    fn test_md_sec2_never_fail_rejects_fences_comments_links_order_scaffold() {
        let unclosed_fence = concat!(
            "<!-- BLOCK 1: A -->\n<!-- BLOCK 2: B -->\n<!-- BLOCK 3: C -->\n",
            "~~~bash\necho hi\n<!-- BLOCK 4: D -->\n<!-- BLOCK 5: E -->\n",
        );
        let mut r1 = CheckReport::default();
        audit_md_content(Path::new("f.md"), unclosed_fence.as_bytes(), &mut r1);
        assert_eq!(r1.verdict(), T4Verdict::Rollback);

        let unclosed_comment = concat!(
            "<!-- BLOCK 1: A -->\n<!-- BLOCK 2: B -->\n<!-- BLOCK 3: C -->\n",
            "<!-- BLOCK 4: D -->\n<!-- BLOCK 5: E -->\n<!-- dangling unclosed\n",
        );
        let mut r2 = CheckReport::default();
        audit_md_content(Path::new("c.md"), unclosed_comment.as_bytes(), &mut r2);
        assert_eq!(r2.verdict(), T4Verdict::Rollback);

        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let broken_link_path = manifest_dir.join("../templates/md/broken_probe.md");
        let broken_link = concat!(
            "<!-- BLOCK 1: A -->\n<!-- BLOCK 2: B -->\n<!-- BLOCK 3: C -->\n",
            "See [missing](./does_not_exist_999.md).\n",
            "<!-- BLOCK 4: D -->\n<!-- BLOCK 5: E -->\n",
        );
        let mut r3 = CheckReport::default();
        audit_md_content(&broken_link_path, broken_link.as_bytes(), &mut r3);
        assert_eq!(r3.verdict(), T4Verdict::Rollback);

        let ooo = "<!-- BLOCK 2: A -->\n<!-- BLOCK 1: B -->\n<!-- BLOCK 3: C -->\n";
        let mut r4 = CheckReport::default();
        audit_md_content(Path::new("o.md"), ooo.as_bytes(), &mut r4);
        assert_eq!(r4.verdict(), T4Verdict::Rollback);

        let scaffold_tagged = sample_clean_tagged_md().replace(
            "## 1. Body",
            "## Block 3: Exposed Scaffold",
        );
        let mut r5 = CheckReport::default();
        audit_md_content(
            Path::new("scaffold.md"),
            scaffold_tagged.as_bytes(),
            &mut r5,
        );
        assert_eq!(r5.verdict(), T4Verdict::Rollback);
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Module ID, Inline Backticks & Nested Badges)
    // -------------------------------------------------------------------------

    #[test]
    fn test_md_sec3_invariants_module_id_backticks_and_nested_badges() {
        assert_eq!(MD_AUDITOR_ID, "md");
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let wf_path = manifest_dir.join("../templates/md/document_wireframe.md");
        let mut rep = CheckReport::default();
        verify_md_links_on_line(
            &wf_path,
            "`[ghost](nope.md)` and [![ok](document_wireframe.md)](document_wireframe.md)",
            12,
            &mut rep,
        );
        assert_eq!(rep.error_count(), 0, "{:?}", rep.issues);

        let seal_line = concat!(
            "@scripture-seal: OMNI-SEAL-V2:O:",
            "0123456789abcdef01234567:",
            "0123456789abcdef0123456789abcdef0123456789abcdef"
        );
        assert_eq!(seal_line.len(), 105);
        assert!(crate::core::is_md_v2_seal_exempt_line(seal_line));
        assert!(!crate::core::is_md_v2_seal_exempt_line(
            &"x".repeat(105)
        ));
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (Self-Audit Readiness Synthesis)
    // -------------------------------------------------------------------------

    #[test]
    fn test_md_sec4_emergence_readiness() {
        assert!(md_self_audit().is_ok());
        assert!(is_md_auditor_ready());
        assert_eq!(md_auditor_status(), "READY");
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

/// Returns `true` when [`md_self_audit`] succeeds cleanly.
pub fn is_md_auditor_ready() -> bool {
    md_self_audit().is_ok()
}
