// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Fractal Opening Block Auditor: O.1..O.6 Intake & Posture Truth )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/opening.rs
// @id            omnicode.track7.validator.omnicheck.auditors.opening
// @layer         Track 7: Automated Toolchain - Fractal Block 2 Opening Auditor
// @archetype     operational | sovereign_opening_validator
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-22
// @updated       2026-11-22
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck`)
// @role          Classify Block 2 Conformance, Audit O.1..O.6 & Verify Posture
// @maturity      Rev 5 5-Block Hardened | 3-Tier Fractal Mini-Machine Auditor
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) single-pass Block 2 intake, preamble & posture analyzer
// @seams         in: core + rules + metadata | out: all format auditors + cli
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Classifies Block 2 cleanly into -1:ROLLBACK, 0:PASSED_OUTDATED,
//                   or +1:STANDARD without breaking clean legacy Rev 5 files.
//                3. Extracts deterministic IntakeBehavioralProfile and rejects
//                   any contradiction between @intake_posture and live wiring.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Validates Block 2 (`OPENING BLOCK` / `SETUP` / `HEAD`) as each file's
//   fractal `t = 0` mini-machine power-on manifold across manifests, build
//   scripts, source code, and AsciiDoc manuals.
//
//   ### For Everyday Builders & Non-Programmers:
//   Checks the "start-up checklist" room of every file (`O.1..O.6`) to make
//   sure setup lines weren't left dangling outside Block 2, plain-English
//   reasoning appears before heavy code starts, and safety promises match
//   what the file actually loads.
//
//   ### For Systems Programmers & Validator Architects:
//   Measures orphan preamble lines between Block 1 and Block 2, validates
//   `140`-col Opening Vestibule spans via shared `inspect_sovereign_140_span`,
//   verifies `[V-SPACE] 0 SHALEM` / `OPENING --> BODY` flow markers, and emits
//   a deterministic [`IntakeBehavioralProfile`] feeding future `ALGO-02` seals.
// =============================================================================

//! Fractal Block 2 (`OPENING BLOCK`) intake manifold & behavioral posture auditor.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Auditor Identifier, Intake Behavioral Profile & Three-Tier Assessment )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Standard Library & Shared Track 7 Imports
// -----------------------------------------------------------------------------

use std::collections::BTreeMap;
use std::path::Path;

use crate::auditors::metadata::{
    MetadataFileKind, contains_z_compact, strip_metadata_line_decor,
};
use crate::core::{
    CheckReport, OpeningTier, find_opening_vestibule_span, is_block_banner_line,
    strip_unquoted_hash, strip_vault_comment_prefix,
};
use crate::rules::RuleSet;

/// Canonical module identifier registered inside `ACTIVE_AUDITORS`.
pub const OPENING_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.opening";

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Deterministic Intake Behavioral Profile & Assessment
// -----------------------------------------------------------------------------

/// Deterministic behavioral intake vector extracted from Block 2 wiring and
/// declared `@intake_posture` contracts, ready for future `ALGO-02` v2 binding.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IntakeBehavioralProfile {
    /// Declared `@intake_posture` key-value promises (lowercased keys).
    pub declared_posture: BTreeMap<String, String>,
    /// True when the buffer has no leading `#!` executable shebang.
    pub observed_wx_passive: bool,
    /// True when Block 2 contains non-empty external dependencies.
    pub observed_has_external_deps: bool,
    /// Observed `python_allowed` setting when declared (`Some(true/false)`).
    pub observed_python_allowed: Option<bool>,
    /// Observed `allow_global_egress_default` setting when declared.
    pub observed_egress_allowed: Option<bool>,
    /// Observed `zero_brick_read_only_probes` setting when declared.
    pub observed_read_only_probes: Option<bool>,
    /// True when CMake/Clang strict warning walls (`-Werror` / `/WX`) appear.
    pub observed_strict_warnings: bool,
    /// Count of active non-comment preamble lines stranded before `BLOCK 2:`.
    pub orphan_preamble_lines: usize,
    /// Detected `O.1..O.6` chamber markers inside Block 2.
    pub chambers_found: Vec<String>,
    /// Detected `Z=+1`, `Z=0`, `Z=-1` markers inside Block 2.
    pub z_markers_found: Vec<String>,
    /// True when `BLOCK 2:` opens a wide `140`-col Sovereign Opening Vestibule.
    pub has_140_vestibule: bool,
    /// True when Vestibule flow gate markers (`V-SPACE`, `OPENING`, `BODY`, `-->`) appear.
    pub has_flow_gate: bool,
    /// True when dual-audience Block 2 rationale (`Everyday` + `Systems`/`Architect`) appears.
    pub has_dual_audience: bool,
    /// Hard hull geometry errors on a declared `140`-col Opening Vestibule.
    pub vestibule_geometry_errors: Vec<(usize, String)>,
    /// Direct contradictions between declared `@intake_posture` and live wiring.
    pub contradictions: Vec<String>,
    /// True when active Block 2 C/C++ code exposes an `extern "C"` or `__cplusplus` guard.
    pub observed_has_extern_c: bool,
    /// True when active Block 2 C/C++ code includes `<stdio.h>`, `<stdlib.h>`, or `<string.h>`.
    pub observed_has_hosted_c_include: bool,
    /// True when active Block 2 C/C++ code calls `malloc`, `calloc`, `realloc`, or `free`.
    pub observed_has_heap_alloc: bool,
    /// True when `BLOCK 2:` banner exists in the buffer.
    pub has_block2_banner: bool,
}

/// Complete three-tier Block 2 assessment outcome for a single audited file.
#[derive(Debug, Clone)]
pub struct OpeningAssessment {
    /// Final three-tier classification (`Standard`, `AlignedOutdated`, `Misaligned`).
    pub tier: OpeningTier,
    /// Extracted fractal intake chambers, preamble count, and posture profile.
    pub profile: IntakeBehavioralProfile,
    /// Itemized upgrade debt gaps when `tier != Standard`.
    pub gaps: Vec<String>,
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Extraction, Preamble Analysis, Posture Cross-Check & Classifier )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Format-Aware Block 2 Intake & Orphan Preamble Extractor
// -----------------------------------------------------------------------------

/// Extracts Block 2 `O.1..O.6` chambers, `140`-col Opening Vestibule geometry,
/// orphan preamble line counts, and [`IntakeBehavioralProfile`] truth signals.
pub fn extract_opening_profile_with_rules(
    text: &str,
    kind: MetadataFileKind,
    rules: &RuleSet,
) -> IntakeBehavioralProfile {
    let mut prof = IntakeBehavioralProfile {
        observed_wx_passive: !text.starts_with("#!"),
        ..Default::default()
    };

    let lines: Vec<&str> = text.lines().collect();
    let block2_opt = lines.iter().position(|l| is_block_banner_line(l, "BLOCK 2:"));
    let Some(block2_idx) = block2_opt else {
        return prof;
    };
    prof.has_block2_banner = true;

    let block3_idx = lines
        .iter()
        .enumerate()
        .skip(block2_idx + 1)
        .find(|(_, l)| is_block_banner_line(l, "BLOCK 3:"))
        .map(|(i, _)| i)
        .unwrap_or(lines.len());
    let block2_line = block2_idx + 1;
    let block3_line = block3_idx + 1;

    if kind.supports_vault_140() {
        inspect_opening_vestibule_geometry(
            text,
            &lines,
            kind,
            block2_line,
            block3_line,
            rules,
            &mut prof,
        );
    }

    let preamble_end = if prof.has_140_vestibule && block2_idx > 0 {
        let prev_trim = strip_vault_comment_prefix(lines[block2_idx - 1]);
        let shared_frame_joint = block2_idx >= 2
            && prev_trim.starts_with("+===")
            && strip_vault_comment_prefix(lines[block2_idx - 2]).starts_with("||");
        if shared_frame_joint {
            block2_idx
        } else if prev_trim.starts_with("+===") {
            block2_idx - 1
        } else {
            block2_idx
        }
    } else {
        block2_idx
    };
    prof.orphan_preamble_lines = count_orphan_preamble_lines(&lines[..preamble_end], kind, rules);

    let scan_start = if prof.has_140_vestibule && block2_idx > 0
        && strip_vault_comment_prefix(lines[block2_idx - 1]).starts_with("+===")
    {
        block2_idx - 1
    } else {
        preamble_end
    };
    let block2_lines = &lines[scan_start..block3_idx];
    scan_block2_chambers_and_wiring(block2_lines, scan_start + 1, kind, rules, &mut prof);
    verify_posture_consistency(&mut prof);

    prof
}

fn inspect_opening_vestibule_geometry(
    text: &str,
    lines: &[&str],
    kind: MetadataFileKind,
    block2_line: usize,
    block3_line: usize,
    rules: &RuleSet,
    prof: &mut IntakeBehavioralProfile,
) {
    if let Some((start_ln, end_ln)) = find_opening_vestibule_span(
        text,
        block2_line,
        block3_line,
        rules.max_line_cols,
        rules.vault_cols,
    ) {
        prof.has_140_vestibule = true;
        let span = &lines[start_ln - 1..end_ln];
        let errs = crate::auditors::metadata::inspect_framed_image_span(
            span,
            start_ln,
            "Opening Image",
            matches!(kind, MetadataFileKind::Frame | MetadataFileKind::Tablet),
            rules,
        );
        prof.vestibule_geometry_errors.extend(errs);
        return;
    }

    let lo = block2_line.saturating_sub(2);
    let hi = (block2_line + 1).min(lines.len()).min(block3_line - 1);
    for (idx, line) in lines.iter().enumerate().take(hi).skip(lo) {
        let b = strip_vault_comment_prefix(line);
        let prev_hull = idx > 0 && strip_vault_comment_prefix(lines[idx - 1]).starts_with("||");
        let next_is_double_hull = idx + 1 < lines.len()
            && strip_vault_comment_prefix(lines[idx + 1]).starts_with("||");
        if line.len() > rules.max_line_cols
            && b.starts_with("+===")
            && !prev_hull
            && (kind != MetadataFileKind::Frame || next_is_double_hull)
        {
            prof.has_140_vestibule = true;
            prof.vestibule_geometry_errors.push((
                idx + 1,
                "Block 2 Opening Vestibule opens without closing `+===...===+` cap".into(),
            ));
            break;
        }
    }
}

fn count_orphan_preamble_lines(
    preamble: &[&str],
    kind: MetadataFileKind,
    rules: &RuleSet,
) -> usize {
    if matches!(kind, MetadataFileKind::Tablet | MetadataFileKind::Adoc) {
        return 0;
    }
    let is_wide_cap = |l: &str| -> bool {
        let b = strip_vault_comment_prefix(l);
        l.len() > rules.max_line_cols && b.starts_with("+===") && b.ends_with('+')
    };
    let mut start_idx = 0usize;
    if let Some(first_cap) = preamble.iter().position(|l| is_wide_cap(l)) {
        let mut close = first_cap;
        for (idx, line) in preamble.iter().enumerate().skip(first_cap + 1) {
            let b = strip_vault_comment_prefix(line);
            if b.starts_with("+==[") {
                break;
            }
            if is_wide_cap(line) {
                close = idx;
            } else if !(b.starts_with("||") || b.starts_with('|') || b.starts_with('+')) {
                break;
            }
        }
        if close > first_cap {
            start_idx = close + 1;
        }
    }

    let mut count = 0usize;
    for raw in &preamble[start_idx..] {
        let t = raw.trim();
        if t.is_empty()
            || t.starts_with('#')
            || t.starts_with("//")
            || t.starts_with("/*")
            || t.starts_with('*')
            || t == "////"
        {
            continue;
        }
        if kind == MetadataFileKind::Rust
            && (t.starts_with("//!") || t.starts_with("#![") || t.starts_with("pub "))
        {
            continue;
        }
        if kind == MetadataFileKind::C
            && (t.starts_with("#ifndef") || t.starts_with("#define") || t == "#pragma once")
        {
            continue;
        }
        count += 1;
    }
    count
}

fn detect_chamber_decl(clean: &str) -> Option<usize> {
    if clean.contains("BLOCK 2:") || clean.contains("V-SPACE") {
        return None;
    }
    for n in 1..=6usize {
        let colon = format!("O.{n}:");
        let paren = format!("(O.{n})");
        let code = format!("(`O.{n}`)");
        if clean.contains(&colon) || clean.contains(&paren) || clean.contains(&code) {
            return Some(n);
        }
    }
    None
}

fn scan_block2_chambers_and_wiring(
    block2_lines: &[&str],
    scan_start_ln: usize,
    kind: MetadataFileKind,
    rules: &RuleSet,
    prof: &mut IntakeBehavioralProfile,
) {
    let mut has_everyday = false;
    let mut has_systems = false;
    let mut has_vspace = false;
    let mut has_flow_arrow = false;
    let mut in_deps_section = false;
    let mut active_toml_sec = String::new();
    let mut active_frame_sec = String::new();
    let mut last_chamber = 0usize;
    let mut in_c_block_comment = false;

    for (rel_idx, raw_line) in block2_lines.iter().enumerate() {
        let line_no = scan_start_ln + rel_idx;
        if kind == MetadataFileKind::Adoc && raw_line.trim() == "////" {
            last_chamber = 0;
            continue;
        }
        let clean = strip_metadata_line_decor(raw_line, rules.vault_cols);
        for c in &rules.open_standard_chambers {
            if contains_chamber_token(&clean, c) && !prof.chambers_found.contains(c) {
                prof.chambers_found.push(c.clone());
            }
        }
        if prof.has_140_vestibule
            && let Some(n) = detect_chamber_decl(&clean)
        {
            if n < last_chamber {
                prof.vestibule_geometry_errors.push((
                    line_no,
                    format!(
                        "Out-of-order Block 2 chambers: O.{last_chamber} declared before O.{n}"
                    ),
                ));
            } else {
                last_chamber = n;
            }
        }
        for z in &rules.meta_z_markers {
            if (raw_line.contains(z.as_str()) || contains_z_compact(raw_line, z))
                && !prof.z_markers_found.contains(z)
            {
                prof.z_markers_found.push(z.clone());
            }
        }
        if raw_line.contains("V-SPACE") || raw_line.contains("0 SHALEM") {
            has_vspace = true;
        }
        if raw_line.contains("-->") && raw_line.contains("OPENING") && raw_line.contains("BODY") {
            has_flow_arrow = true;
        }
        if raw_line.contains("For Everyday") {
            has_everyday = true;
        }
        if raw_line.contains("For Systems")
            || raw_line.contains("Engine Architects")
            || raw_line.contains("Systems Architects")
        {
            has_systems = true;
        }
        if let Some(after) = clean.strip_prefix("@intake_posture") {
            parse_posture_tokens(after, &mut prof.declared_posture);
        } else if let Some(after) = raw_line.trim().strip_prefix("# @intake_posture") {
            parse_posture_tokens(after, &mut prof.declared_posture);
        } else if let Some(after) = raw_line.trim().strip_prefix("// @intake_posture") {
            parse_posture_tokens(after, &mut prof.declared_posture);
        }

        if raw_line.contains("OMNI_BEDROCK_STRICT_FLAGS")
            || raw_line.contains("strict_flags")
            || raw_line.contains("-Werror")
            || raw_line.contains("/WX")
        {
            prof.observed_strict_warnings = true;
        }

        if kind == MetadataFileKind::C {
            let active_c = strip_c_comments_on_line(raw_line, &mut in_c_block_comment);
            inspect_c_wiring_line(&active_c, rules, prof);
        } else if matches!(
            kind,
            MetadataFileKind::Toml
                | MetadataFileKind::Slate
                | MetadataFileKind::Frame
                | MetadataFileKind::Cmake
                | MetadataFileKind::Tablet
        ) {
            inspect_active_wiring_line(
                raw_line,
                kind,
                rules.vault_cols,
                &mut active_toml_sec,
                &mut active_frame_sec,
                &mut in_deps_section,
                prof,
            );
        }
    }

    prof.has_dual_audience = has_everyday && has_systems;
    prof.has_flow_gate = has_vspace && has_flow_arrow;
}

fn inspect_active_wiring_line(
    raw_line: &str,
    kind: MetadataFileKind,
    vault_cols: usize,
    active_toml_sec: &mut String,
    active_frame_sec: &mut String,
    in_deps_section: &mut bool,
    prof: &mut IntakeBehavioralProfile,
) {
    if kind == MetadataFileKind::Tablet {
        if raw_line.len() == vault_cols
            && raw_line.starts_with("|| | ")
            && raw_line.get(119..121) == Some("||")
            && let Some(court) = raw_line.get(4..117).map(str::trim)
        {
            for seg in court.split('|') {
                if let Some((lhs, rhs)) = seg.split_once(':') {
                    match lhs.trim() {
                        "python_allowed" => {
                            prof.observed_python_allowed = parse_bool_prefix(rhs);
                        }
                        "allow_global_egress" | "allow_global_egress_default" => {
                            prof.observed_egress_allowed = parse_bool_prefix(rhs);
                        }
                        "zero_brick_probes" | "zero_brick_read_only_probes" => {
                            prof.observed_read_only_probes = parse_bool_prefix(rhs);
                        }
                        _ => {}
                    }
                }
            }
        }
        return;
    }
    let trim = raw_line.trim();
    if kind == MetadataFileKind::Frame {
        if let Some(rest) = trim.strip_prefix("+==[") {
            if let Some(end) = rest.find(']') {
                *active_frame_sec = rest[..end].trim().to_string();
            }
            return;
        }
        if trim.starts_with("+==") || trim.starts_with("+--") || trim.starts_with("||") {
            return;
        }
        let court = if raw_line.len() == vault_cols && raw_line.get(119..121) == Some("||") {
            raw_line[..118].trim_end().strip_suffix('|').unwrap_or(&raw_line[..118]).trim()
        } else {
            trim
        };
        let body = court.strip_prefix('|').unwrap_or(court).trim();
        if let Some((lhs, rhs)) = body.split_once(":=") {
            match lhs.trim() {
                "python_allowed" => prof.observed_python_allowed = parse_bool_prefix(rhs),
                "allow_global_egress" | "allow_global_egress_default" => {
                    prof.observed_egress_allowed = parse_bool_prefix(rhs);
                }
                "zero_brick_read_only_probes" => {
                    prof.observed_read_only_probes = parse_bool_prefix(rhs);
                }
                _ => {}
            }
        }
        let _ = active_frame_sec;
        return;
    }

    let active = strip_unquoted_hash(raw_line).trim();
    if active.is_empty() {
        return;
    }
    if kind == MetadataFileKind::Slate {
        if active.starts_with('[') && active.ends_with(']') {
            let sec = active.trim_matches(|c| c == '[' || c == ']' || c == ' ');
            *in_deps_section = sec == "dependencies" || sec == "dev-dependencies";
            *active_toml_sec = sec.to_string();
            return;
        }
        if *in_deps_section {
            prof.observed_has_external_deps = true;
        }
        if let Some((lhs, rhs)) = active.split_once("=>")
            && lhs.trim() == "external_libs"
        {
            let r = rhs.trim();
            if !r.starts_with("[]") {
                prof.observed_has_external_deps = true;
            }
        }
        return;
    }

    if kind == MetadataFileKind::Toml {
        if active.starts_with('[') && active.ends_with(']') {
            let sec = active
                .trim_start_matches('[')
                .trim_end_matches(']')
                .trim();
            *active_toml_sec = sec.to_string();
            *in_deps_section = sec == "dependencies" || sec == "dev-dependencies";
            return;
        }
        if *in_deps_section {
            prof.observed_has_external_deps = true;
        }
        if let Some((lhs, rhs)) = active.split_once('=') {
            match lhs.trim() {
                "python_allowed" => prof.observed_python_allowed = parse_bool_prefix(rhs),
                "allow_global_egress" | "allow_global_egress_default" => {
                    prof.observed_egress_allowed = parse_bool_prefix(rhs);
                }
                "zero_brick_read_only_probes" => {
                    prof.observed_read_only_probes = parse_bool_prefix(rhs);
                }
                _ => {}
            }
        }
    }
}

pub(crate) fn strip_c_comments_on_line(line: &str, in_block_comment: &mut bool) -> String {
    let bytes = line.as_bytes();
    let mut out = String::new();
    let mut in_string = false;
    let mut i = 0usize;

    while i < bytes.len() {
        let b = bytes[i];
        if *in_block_comment {
            if b == b'*' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
                *in_block_comment = false;
                i += 2;
            } else {
                i += 1;
            }
            continue;
        }
        if !in_string && b == b'/' && i + 1 < bytes.len() {
            if bytes[i + 1] == b'/' {
                break;
            }
            if bytes[i + 1] == b'*' {
                *in_block_comment = true;
                i += 2;
                continue;
            }
        }
        if b == b'"' {
            let escaped = i > 0 && bytes[i - 1] == b'\\';
            if !escaped {
                in_string = !in_string;
            }
        }
        out.push(b as char);
        i += 1;
    }
    out
}

pub(crate) fn has_c_call_token(code: &str, sym: &str) -> bool {
    let bytes = code.as_bytes();
    let mut offset = 0usize;
    while let Some(pos) = code[offset..].find(sym) {
        let start = offset + pos;
        let end = start + sym.len();
        let left_ok = start == 0
            || !(bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_');
        if left_ok && code[end..].trim_start().starts_with('(') {
            return true;
        }
        offset = end;
    }
    false
}

fn inspect_c_wiring_line(active: &str, rules: &RuleSet, prof: &mut IntakeBehavioralProfile) {
    let trimmed = active.trim();
    if trimmed.is_empty() {
        return;
    }
    if trimmed.contains("extern \"C\"") || trimmed.contains("__cplusplus") {
        prof.observed_has_extern_c = true;
    }
    if trimmed.starts_with("#include")
        && rules
            .forbidden_includes
            .iter()
            .any(|inc| trimmed.contains(inc.as_str()))
    {
        prof.observed_has_hosted_c_include = true;
    }
    if rules
        .forbidden_allocs
        .iter()
        .any(|alloc| has_c_call_token(trimmed, alloc))
    {
        prof.observed_has_heap_alloc = true;
    }
}

fn contains_chamber_token(clean: &str, chamber: &str) -> bool {
    let colon = format!("{chamber}:");
    let bracket = format!("[{chamber}]");
    let dot_space = format!("{chamber} ");
    clean.contains(&colon) || clean.contains(&bracket) || clean.contains(&dot_space)
}

fn parse_bool_prefix(rhs: &str) -> Option<bool> {
    let tok = rhs.split_whitespace().next()?;
    match tok {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

fn parse_posture_tokens(raw: &str, out: &mut BTreeMap<String, String>) {
    for part in raw.split(['|', ' ', '\t']) {
        let p = part.trim().trim_start_matches(':').trim_end_matches(':').trim();
        if let Some((k, v)) = p.split_once('=') {
            let kl = k.trim().to_ascii_lowercase();
            let vl = v.trim().trim_end_matches(',').to_ascii_lowercase();
            if !kl.is_empty() && !vl.is_empty() {
                out.insert(kl, vl);
            }
        }
    }
}

fn verify_posture_consistency(prof: &mut IntakeBehavioralProfile) {
    let decl = &prof.declared_posture;
    if decl.get("wx_safe").map(String::as_str) == Some("true") && !prof.observed_wx_passive {
        prof.contradictions.push(
            "@intake_posture claims wx_safe=true but executable `#!` shebang was detected".into(),
        );
    }
    if decl.get("zero_deps").map(String::as_str) == Some("true") && prof.observed_has_external_deps
    {
        prof.contradictions.push(
            "@intake_posture claims zero_deps=true while external dependencies are declared".into(),
        );
    }
    if decl.get("python").map(String::as_str) == Some("false")
        && prof.observed_python_allowed == Some(true)
    {
        prof.contradictions.push(
            "@intake_posture claims python=false while python_allowed=true is enabled".into(),
        );
    }
    if decl.get("egress").map(String::as_str) == Some("false")
        && prof.observed_egress_allowed == Some(true)
    {
        prof.contradictions.push(
            "@intake_posture claims egress=false while allow_global_egress_default=true".into(),
        );
    }
    if decl.get("read_only").map(String::as_str) == Some("true")
        && prof.observed_read_only_probes == Some(false)
    {
        prof.contradictions.push(
            "@intake_posture claims read_only=true while zero_brick_read_only_probes=false"
                .into(),
        );
    }
    if decl.get("strict_warnings").map(String::as_str) == Some("true")
        && !prof.observed_strict_warnings
    {
        prof.contradictions.push(
            "@intake_posture claims strict_warnings=true without -Werror/strict warning wall"
                .into(),
        );
    }
    if (decl.get("freestanding").map(String::as_str) == Some("true")
        || decl.get("zero_deps").map(String::as_str) == Some("true"))
        && prof.observed_has_hosted_c_include
    {
        prof.contradictions.push(
            "@intake_posture claims freestanding/zero_deps=true while hosted C header included"
                .into(),
        );
    }
    if decl.get("zero_heap").map(String::as_str) == Some("true") && prof.observed_has_heap_alloc {
        prof.contradictions.push(
            "@intake_posture claims zero_heap=true while heap allocator call detected".into(),
        );
    }
    if decl.get("extern_c").map(String::as_str) == Some("true") && !prof.observed_has_extern_c {
        prof.contradictions.push(
            "@intake_posture claims extern_c=true without __cplusplus extern \"C\" guard".into(),
        );
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Three-Tier Opening Classifier
// -----------------------------------------------------------------------------

/// Audits Block 2 Opening Intake for one file, pushing hard errors on
/// `FAILED` violations and recording `[OPEN]` tier counters cleanly on `report`.
pub fn audit_opening_with_rules(
    path: &Path,
    text: &str,
    kind: MetadataFileKind,
    rules: &RuleSet,
    report: &mut CheckReport,
) -> OpeningAssessment {
    let profile = extract_opening_profile_with_rules(text, kind, rules);
    let mut hard_errors: Vec<(Option<usize>, String)> = Vec::new();
    let mut gaps: Vec<String> = Vec::new();

    if rules.require_5block && rules.open_require_block2 && !profile.has_block2_banner {
        hard_errors.push((None, "Missing BLOCK 2: OPENING envelope banner".into()));
    }

    for (line_no, msg) in &profile.vestibule_geometry_errors {
        hard_errors.push((Some(*line_no), msg.clone()));
    }

    if rules.open_require_posture_honesty {
        for c in &profile.contradictions {
            hard_errors.push((None, c.clone()));
        }
    }

    if kind.supports_vault_140() {
        if rules.open_forbid_orphan_preamble && profile.orphan_preamble_lines > 0 {
            gaps.push(format!(
                "orphan-preamble ({} active line(s) stranded before BLOCK 2)",
                profile.orphan_preamble_lines
            ));
        }
        if rules.open_require_vestibule_140 && !profile.has_140_vestibule {
            gaps.push(format!(
                "vestibule-{} (missing 140-col Block 2 Vestibule)",
                rules.vault_cols
            ));
        }
        for c in &rules.open_standard_chambers {
            if !profile.chambers_found.contains(c) {
                gaps.push(format!("chamber:{c}"));
            }
        }
        for z in &rules.meta_z_markers {
            if !profile.z_markers_found.contains(z) {
                gaps.push(format!("z-relief:{z}"));
            }
        }
        if rules.open_require_flow_gate && !profile.has_flow_gate {
            gaps.push("flow-gate (V-SPACE / OPENING --> BODY)".into());
        }
        if rules.open_require_dual_audience && !profile.has_dual_audience {
            gaps.push("dual-audience-opening (Everyday + Systems)".into());
        }
        if rules.open_require_intake_posture && profile.declared_posture.is_empty() {
            gaps.push("intake-posture (@intake_posture t=0 declaration)".into());
        }
        if profile.has_140_vestibule && !gaps.is_empty() {
            hard_errors.push((
                None,
                format!(
                    "Incomplete 140-col Opening Vestibule missing: {}",
                    gaps.join(", ")
                ),
            ));
        }
    } else if rules.open_require_intake_posture && profile.declared_posture.is_empty() {
        gaps.push("intake-posture (@intake_posture t=0 declaration)".into());
    }

    let tier = if !hard_errors.is_empty() {
        for (line_no, msg) in hard_errors {
            report.push_error(path, line_no, msg);
        }
        OpeningTier::Misaligned
    } else if gaps.is_empty() {
        OpeningTier::Standard
    } else {
        OpeningTier::AlignedOutdated
    };
    report.record_opening_tier(tier);
    OpeningAssessment {
        tier,
        profile,
        gaps,
    }
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Pure In-Memory Self-Audit Probe & Four-Section Ontological Unit Tests )
// =============================================================================

/// Executes O(1) in-memory verification of Block 2 3-tier classification and
/// `@intake_posture` contradiction catching.
///
/// # Errors
/// Returns a static diagnostic string if classification or honesty gates drift.
pub fn opening_self_audit() -> Result<(), &'static str> {
    let rules = RuleSet::builtin_rev5();
    let legacy = "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n";
    let mut r_leg = CheckReport::default();
    let a_leg = audit_opening_with_rules(
        Path::new("leg.toml"),
        legacy,
        MetadataFileKind::Toml,
        &rules,
        &mut r_leg,
    );
    if a_leg.tier != OpeningTier::AlignedOutdated || r_leg.error_count() != 0 {
        return Err("opening self-audit failed: clean legacy did not yield PASSED_OUTDATED");
    }

    let dishonest = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n",
        "# @intake_posture zero_deps=true\n",
        "[dependencies]\nserde = \"1.0\"\n",
        "# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
    );
    let mut r_bad = CheckReport::default();
    let a_bad = audit_opening_with_rules(
        Path::new("dishonest.toml"),
        dishonest,
        MetadataFileKind::Toml,
        &rules,
        &mut r_bad,
    );
    if a_bad.tier != OpeningTier::Misaligned || r_bad.error_count() == 0 {
        return Err("opening self-audit failed: posture contradiction escaped detection");
    }

    let c_dishonest = concat!(
        "/* BLOCK 1: */\n/* BLOCK 2: */\n",
        "// @intake_posture freestanding=true|extern_c=true|zero_heap=true\n",
        "#include <stdio.h>\n",
        "/* BLOCK 3: */\n/* BLOCK 4: */\n/* BLOCK 5: */\n",
    );
    let mut r_c_bad = CheckReport::default();
    let a_c_bad = audit_opening_with_rules(
        Path::new("dishonest.h"),
        c_dishonest,
        MetadataFileKind::C,
        &rules,
        &mut r_c_bad,
    );
    if a_c_bad.tier != OpeningTier::Misaligned || a_c_bad.profile.contradictions.len() < 2 {
        return Err("opening self-audit failed: C posture contradiction escaped detection");
    }

    let c_honest = concat!(
        "/* BLOCK 1: */\n/* BLOCK 2: */\n",
        "#include <stddef.h>\n",
        "#ifdef __cplusplus\nextern \"C\" {\n#endif\n",
        "// @intake_posture freestanding=true|zero_deps=true|zero_heap=true|extern_c=true\n",
        "/* BLOCK 3: */\n/* BLOCK 4: */\n/* BLOCK 5: */\n",
    );
    let mut r_c_ok = CheckReport::default();
    let a_c_ok = audit_opening_with_rules(
        Path::new("honest.h"),
        c_honest,
        MetadataFileKind::C,
        &rules,
        &mut r_c_ok,
    );
    if !a_c_ok.profile.contradictions.is_empty() || r_c_ok.error_count() != 0 {
        return Err("opening self-audit failed: honest C posture flagged false error");
    }

    Ok(())
}

#[cfg(test)]
#[allow(clippy::items_after_test_module)]
mod tests {
    use super::*;
    use crate::core::T4Verdict;

    fn sample_standard_opening_toml() -> String {
        let cap = format!("# +{}+{}+", "=".repeat(116), "=".repeat(19));
        let row = |left: &str, right: &str| -> String {
            let lpad = format!("{left:<114}");
            let rpad = format!("{right:<16}");
            format!("# || {lpad}|| {rpad}||")
        };
        let box_roof = |title: &str, right: &str| -> String {
            let head = format!("+---[ {title} ]");
            let dashes = "-".repeat(112usize.saturating_sub(head.len()));
            row(&format!("{head}{dashes}+"), right)
        };
        let box_floor = |right: &str| -> String {
            row(&format!("+{}+", "-".repeat(111)), right)
        };
        let code = |src: &str, right: &str| -> String {
            let lpad = format!("{src:<115}");
            let rpad = format!("{right:<16}");
            format!("{lpad}# | || {rpad}||")
        };
        let aside_roof = |title: &str, right: &str| -> String {
            let head = format!("  + - [ {title} ] ");
            let dashes = "-".repeat(111usize.saturating_sub(head.len()));
            row(&format!("{head}{dashes}+"), right)
        };
        let aside_floor = |right: &str| -> String {
            let body = " -".repeat(53);
            row(&format!("  +{body} - +"), right)
        };
        let out = vec![
            "# BLOCK 1: METADATA".to_string(),
            "".to_string(),
            cap.clone(),
            row(
                "BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | O.1..O.6",
                "[Z:+1] OPENING",
            ),
            cap.clone(),
            box_roof("O.1: Threshold & Toolchain", "[O.1] Z=0 BOX"),
            code("[track]", "[O.1] TRACK"),
            code("id = \"sample\"", "[O.1] ID"),
            code("python_allowed = false", "[O.1] NO_PYTHON"),
            box_floor("[O.1] END"),
            box_roof("O.2: Zero-Deps Firewall", "[O.2] Z=0 BOX"),
            code("[dependencies]", "[O.2] ZERO_DEPS"),
            box_floor("[O.2] END"),
            box_roof("O.3: Bounds & Constants", "[O.3] Z=0 BOX"),
            box_floor("[O.3] END"),
            box_roof("O.4: Switches", "[O.4] Z=0 BOX"),
            code("[features]", "[O.4] FEATURES"),
            box_floor("[O.4] END"),
            aside_roof("O.5: Dual-Audience Mental Model | Z=-1 SANCTUARY", "[O.5] Z=-1 BOX"),
            row("  : For Everyday Builders: Plain checklist before running probes.", "[O.5] HUMAN"),
            row(
                "  : For Systems Programmers & Architects: Fixed bounds + zero external deps.",
                "[O.5] ENGINE",
            ),
            aside_floor("[O.5] FLOOR"),
            aside_roof(
                "O.6: Pre-Body Equilibrium & Intake Posture | Z=-1 SANCTUARY",
                "[O.6] Z=-1 BOX",
            ),
            row(
                "  : @intake_posture wx_safe=true | zero_deps=true | python=false",
                "[O.6] PROMISE",
            ),
            row("  : OPENING --> BODY verified cleanly at t = 0.", "[O.6] READY"),
            aside_floor("[O.6] FLOOR"),
            cap,
            "# BLOCK 3: BODY".to_string(),
            "# BLOCK 4: AUDIT".to_string(),
            "# BLOCK 5: CLOSING".to_string(),
        ];
        out.join("\n")
    }

    // -------------------------------------------------------------------------
    // Section 1: Always Pass (Full 140-Col STANDARD Opening Terminal Image)
    // -------------------------------------------------------------------------

    #[test]
    fn test_opening_sec1_always_pass_standard_opening_vestibule() {
        let rules = RuleSet::builtin_rev5();
        let src = sample_standard_opening_toml();
        let mut r = CheckReport::default();
        let a = audit_opening_with_rules(
            Path::new("std.toml"),
            &src,
            MetadataFileKind::Toml,
            &rules,
            &mut r,
        );
        assert_eq!(r.verdict(), T4Verdict::Proceed, "{:?}", r.issues);
        assert_eq!(a.tier, OpeningTier::Standard, "gaps: {:?}", a.gaps);
        assert_eq!(r.opening_standard, 1);
        assert_eq!(a.profile.orphan_preamble_lines, 0);
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fractured Image, Open Box, Reorder & Lies)
    // -------------------------------------------------------------------------

    #[test]
    fn test_opening_sec2_never_fail_rejects_broken_vestibule_and_lies() {
        let rules = RuleSet::builtin_rev5();
        let fractured = sample_standard_opening_toml().replacen("|| [Z:+1]", "| [Z:+1]", 1);
        let mut r1 = CheckReport::default();
        let a1 = audit_opening_with_rules(
            Path::new("bad.toml"),
            &fractured,
            MetadataFileKind::Toml,
            &rules,
            &mut r1,
        );
        assert_eq!(a1.tier, OpeningTier::Misaligned);
        assert_eq!(r1.verdict(), T4Verdict::Rollback);

        let lied = sample_standard_opening_toml()
            .replacen("python_allowed = false", "python_allowed = true ", 1);
        let mut r2 = CheckReport::default();
        let a2 = audit_opening_with_rules(
            Path::new("lie.toml"),
            &lied,
            MetadataFileKind::Toml,
            &rules,
            &mut r2,
        );
        assert_eq!(a2.tier, OpeningTier::Misaligned);
        assert!(!a2.profile.contradictions.is_empty());

        let unclosed: String = sample_standard_opening_toml()
            .lines()
            .filter(|l| !l.contains("[O.1] END"))
            .collect::<Vec<_>>()
            .join("\n");
        let mut r3 = CheckReport::default();
        let a3 = audit_opening_with_rules(
            Path::new("openbox.toml"),
            &unclosed,
            MetadataFileKind::Toml,
            &rules,
            &mut r3,
        );
        assert_eq!(a3.tier, OpeningTier::Misaligned);

        let swapped = sample_standard_opening_toml()
            .replacen("O.2: Zero-Deps Firewall", "O.9_TMP", 1)
            .replacen("O.3: Bounds & Constants", "O.2: Zero-Deps Firewall", 1)
            .replacen("O.9_TMP", "O.3: Bounds & Constants", 1);
        let mut r4 = CheckReport::default();
        let a4 = audit_opening_with_rules(
            Path::new("swapped.toml"),
            &swapped,
            MetadataFileKind::Toml,
            &rules,
            &mut r4,
        );
        assert_eq!(a4.tier, OpeningTier::Misaligned);

        let long_code = format!(
            "id = \"{}\"{}# | || [O.1] LONG_ID    ||",
            "x".repeat(97),
            " ".repeat(10)
        );
        assert_eq!(long_code.len(), 140);
        let over100: String = sample_standard_opening_toml()
            .lines()
            .map(|l| {
                if l.contains("id = \"sample\"") {
                    long_code.as_str()
                } else {
                    l
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        let mut r5 = CheckReport::default();
        let a5 = audit_opening_with_rules(
            Path::new("over100.toml"),
            &over100,
            MetadataFileKind::Toml,
            &rules,
            &mut r5,
        );
        assert_eq!(a5.tier, OpeningTier::Misaligned);
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Legacy Preamble Stranded -> Outdated Zero Errors)
    // -------------------------------------------------------------------------

    #[test]
    fn test_opening_sec3_invariants_outdated_with_orphan_preamble_passes() {
        let rules = RuleSet::builtin_rev5();
        let legacy = "# BLOCK 1:\n[track]\nid = \"old\"\n# BLOCK 2:\n# BLOCK 3:\n\
                      # BLOCK 4:\n# BLOCK 5:\n";
        let mut r = CheckReport::default();
        let a = audit_opening_with_rules(
            Path::new("old.toml"),
            legacy,
            MetadataFileKind::Toml,
            &rules,
            &mut r,
        );
        assert_eq!(a.tier, OpeningTier::AlignedOutdated);
        assert_eq!(r.verdict(), T4Verdict::Proceed);
        assert_eq!(a.profile.orphan_preamble_lines, 2);
        assert!(a.gaps.iter().any(|g| g.contains("orphan-preamble")));
        assert!(a.gaps.iter().any(|g| g.contains("vestibule-140")));
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (Self-Audit Readiness Synthesis)
    // -------------------------------------------------------------------------

    #[test]
    fn test_opening_sec4_emergence_readiness() {
        assert!(opening_self_audit().is_ok());
        assert!(is_opening_auditor_ready());
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

/// Returns `true` when [`opening_self_audit`] succeeds cleanly.
pub fn is_opening_auditor_ready() -> bool {
    opening_self_audit().is_ok()
}
