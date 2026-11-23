// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Fractal Closing Block Auditor: C.0..C.4 Output, T4 Switch & Seal )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/closing.rs
// @id            omnicode.track7.validator.omnicheck.auditors.closing
// @layer         Track 7: Automated Toolchain - Fractal Block 5 Closing Auditor
// @archetype     operational | sovereign_closing_validator
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-22
// @updated       2026-11-23
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck`)
// @role          Classify Block 5 Conformance, Audit C.0..C.4 & T4 Switch Truth
// @maturity      Rev 5 5-Block Hardened | 3-Tier Fractal Output Port Auditor
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) single-pass Block 5 output, profile & 4-position verifier
// @seams         in: core + rules + metadata | out: all format auditors + cli
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Classifies Block 5 cleanly into -1:ROLLBACK, 0:PASSED_OUTDATED,
//                   or +1:STANDARD without breaking clean legacy Rev 5 files.
//                3. Enforces Quad-State T4 Positions (+1/0/-1/NULL), zero Block
//                   1..4 leakage, WEB echo presence, and @closing_contract truth.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Validates Block 5 (`CLOSING BLOCK` / `REEL`) as each file's Output, Live
//   Execution, and Final Send-Off Port authorized by Block 4 (`AUDIT`).
//
//   ### For Everyday Builders & Non-Programmers:
//   Checks the shipping and execution dock (`C.0..C.4`) of each file to confirm
//   all four safety switch positions (`Proceed`, `Awaiting`, `Rollback`,
//   `Halted`) are explicitly stated, downstream handoffs match reality, and
//   closing Scripture echoes remain intact.
//
//   ### For Systems Programmers & Validator Architects:
//   Reuses `core::find_closing_frame_span` and `metadata::inspect_framed_image_span`
//   to enforce `140`-col Closing Frames, parses `[profile.{dev,release}]`,
//   `t4_state`, `baton_consumers` arrays, and the 4 `T4` switch positions before
//   cross-checking every `@closing_contract` assertion.
// =============================================================================

//! Fractal Block 5 (`CLOSING BLOCK`) output port, `T4` switch & seal auditor.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Auditor Identifier, Closing Contract Profile & Three-Tier Assessment )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Standard Library & Shared Track 7 Imports
// -----------------------------------------------------------------------------

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::auditors::metadata::{
    MetadataFileKind, contains_z_compact, inspect_framed_image_span, strip_metadata_line_decor,
};
use crate::auditors::opening::{has_c_call_token, strip_c_comments_on_line};
use crate::core::{
    CheckReport, ClosingTier, find_closing_frame_span, is_block_banner_line, strip_unquoted_hash,
};
use crate::rules::RuleSet;

/// Canonical module identifier registered inside `ACTIVE_AUDITORS`.
pub const CLOSING_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.closing";

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Deterministic Closing Contract Profile & Assessment
// -----------------------------------------------------------------------------

/// Deterministic Block 5 vector extracted from `C.0..C.4` output ports, `T4`
/// switch positions, profiles, and WEB echoes for `@closing_contract` truth.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClosingContractProfile {
    /// Declared `@closing_contract` key-value promises (lowercased keys).
    pub declared_contract: BTreeMap<String, String>,
    /// Detected `C.1..C.9` closing room declarations inside Block 5.
    pub rooms_found: Vec<String>,
    /// Detected `Z=+1`, `Z=0`, `Z=-1` structural relief markers inside Block 5.
    pub z_markers_found: Vec<String>,
    /// Detected quad-state `T4` switch roles (`proceed`, `await`, `rollback`, `halt`).
    pub observed_t4_positions: BTreeSet<&'static str>,
    /// True when a `BLOCK 5:` banner line exists in the buffer.
    pub has_block5_banner: bool,
    /// True when Block 5 opens a wide `140`-col Sovereign Closing Frame.
    pub has_140_frame: bool,
    /// True when Block 5 declares `C.0` (`Closing Index` / `Closing Map`).
    pub has_closing_map: bool,
    /// True when Block 5 contains non-empty rooms or active output code.
    pub has_content: bool,
    /// True when Block 5 flow markers (`AUDIT`, `CLOSING`, `T4`, `-->`) appear.
    pub has_flow_gate: bool,
    /// True when dual-audience Block 5 WHY rationale appears (`Everyday` + `Systems`).
    pub has_dual_audience: bool,
    /// True when upstream Block 1-4 tables or build defs leaked into Block 5.
    pub has_block_leakage: bool,
    /// True when `[profile.dev]` or `[ [profile.dev] ]` is declared in Block 5.
    pub has_profile_dev: bool,
    /// True when `[profile.release]` or `[ [profile.release] ]` appears in Block 5.
    pub has_profile_release: bool,
    /// Count of downstream consumers in `baton_consumers` when declared.
    pub observed_baton_consumers: Option<usize>,
    /// Observed `t4_state` string value when declared inside Block 5.
    pub observed_t4_state: Option<String>,
    /// True when Block 5 carries `@scripture_web_echo` / `[SCRIPTURE:WEB:ECHO]`.
    pub has_web_echo: bool,
    /// True when active C Block 5 defines an `OMNI_` or `OMNICODE_` seal macro.
    pub observed_c_seal_macro: bool,
    /// True when active C Block 5 closes a header guard (`#endif`).
    pub observed_c_guard_close: bool,
    /// True when active C Block 5 closes `extern "C"` (`#ifdef __cplusplus` + `}`).
    pub observed_c_extern_c_close: bool,
    /// True when forbidden heap allocator calls appear in active Block 5 C code.
    pub observed_has_heap_alloc: bool,
    /// Hard geometry faults observed inside a declared `140`-col Block 5 Frame.
    pub frame_geometry_errors: Vec<(usize, String)>,
    /// Direct contradictions between `@closing_contract` and live Block 5 code.
    pub contradictions: Vec<String>,
}

/// Complete three-tier Block 5 assessment outcome for a single audited file.
#[derive(Debug, Clone)]
pub struct ClosingAssessment {
    /// Final three-tier classification (`Standard`, `AlignedOutdated`, `Misaligned`).
    pub tier: ClosingTier,
    /// Extracted Block 5 output rooms, `T4` positions, and contract honesty profile.
    pub profile: ClosingContractProfile,
    /// Itemized upgrade debt gaps when `tier != Standard`.
    pub gaps: Vec<String>,
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Extraction, T4 Positions / Profiles / Baton Inspection & Classifier )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Format-Aware Block 5 Frame & Output Port Extractor
// -----------------------------------------------------------------------------

/// Extracts Block 5 Closing rooms, `140`-col frame geometry, `T4` switch
/// positions, profiles, and [`ClosingContractProfile`] honesty signals.
pub fn extract_closing_profile_with_rules(
    text: &str,
    kind: MetadataFileKind,
    rules: &RuleSet,
) -> ClosingContractProfile {
    let mut prof = ClosingContractProfile::default();
    let lines: Vec<&str> = text.lines().collect();

    let Some(b5_idx) = lines
        .iter()
        .position(|line| is_block_banner_line(line, "BLOCK 5:"))
    else {
        return prof;
    };
    prof.has_block5_banner = true;
    let b5_line = b5_idx + 1;
    let total_lines = lines.len();

    if kind.supports_vault_140()
        && let Some((start_ln, end_ln)) = find_closing_frame_span(
            text,
            b5_line,
            total_lines,
            rules.max_line_cols,
            rules.vault_cols,
        )
    {
        prof.has_140_frame = true;
        let span = &lines[start_ln.saturating_sub(1)..end_ln.min(lines.len())];
        prof.frame_geometry_errors = inspect_framed_image_span(
            span,
            start_ln,
            "BLOCK 5 (Closing Frame)",
            matches!(kind, MetadataFileKind::Frame | MetadataFileKind::Tablet),
            rules,
        );
    }

    let block_slice = &lines[b5_idx..];
    scan_block5_slice(block_slice, b5_line, kind, rules, &mut prof);
    verify_closing_contract_consistency(kind, &mut prof);
    prof
}

#[derive(Default)]
struct CBlock5State {
    in_block_comment: bool,
    saw_cpp_guard: bool,
    saw_close_brace: bool,
}

/// Scans Block 5 lines for `C.0..C.9` rooms, `Z`-markers, flow/audience cues,
/// all 4 `T4` switch positions, profiles, `baton_consumers`, and leak guards.
fn scan_block5_slice(
    block_slice: &[&str],
    b5_line: usize,
    kind: MetadataFileKind,
    rules: &RuleSet,
    prof: &mut ClosingContractProfile,
) {
    let mut has_why = false;
    let mut has_everyday = false;
    let mut has_systems = false;
    let mut has_arrow = false;
    let mut flow_seen: BTreeSet<String> = BTreeSet::new();
    let mut last_room: usize = 0;
    let mut c_state = CBlock5State::default();

    let mut in_baton_array = false;
    let mut baton_buf = String::new();

    for (rel_idx, &raw_line) in block_slice.iter().enumerate() {
        let line_no = b5_line + rel_idx;
        if kind == MetadataFileKind::Adoc && raw_line.trim() == "////" {
            last_room = 0;
        }
        let clean = strip_metadata_line_decor(raw_line, rules.vault_cols);
        parse_closing_contract_directives(raw_line, &clean, &mut prof.declared_contract);

        for z in ["Z=+1", "Z=0", "Z=-1"] {
            if contains_z_compact(raw_line, z) && !prof.z_markers_found.iter().any(|x| x == z) {
                prof.z_markers_found.push(z.to_string());
            }
        }

        if clean.starts_with("@scripture_web_echo")
            || clean.contains("[SCRIPTURE:WEB:ECHO]")
            || clean.starts_with("scripture_web_echo")
        {
            prof.has_web_echo = true;
        }

        detect_closing_room_and_markers(&clean, line_no, &mut last_room, prof);

        let upper = clean.to_ascii_uppercase();
        if upper.contains("WHY") {
            has_why = true;
        }
        if upper.contains("EVERYDAY") || upper.contains("NON-PROGRAMMER") {
            has_everyday = true;
        }
        if upper.contains("SYSTEMS") || upper.contains("ARCHITECT") || upper.contains("CONSUMER") {
            has_systems = true;
        }
        if clean.contains("-->") || upper.contains("GATE") || upper.contains("HANDOFF") {
            has_arrow = true;
        }
        for marker in &rules.closing_flow_markers {
            if upper.contains(&marker.to_ascii_uppercase()) {
                flow_seen.insert(marker.clone());
            }
        }
        collect_t4_position_tokens(&upper, &mut prof.observed_t4_positions);
        if kind == MetadataFileKind::C {
            inspect_c_block5_line(raw_line, rules, &mut c_state, prof);
        }

        let Some(active) = extract_active_closing_line(raw_line, kind) else {
            continue;
        };
        if active.is_empty() {
            continue;
        }
        prof.has_content = true;

        let active_low = active.to_ascii_lowercase();
        if has_closing_block_leak(&active_low, kind) {
            prof.has_block_leakage = true;
        }
        scan_closing_profiles_and_state(
            active,
            &active_low,
            &mut in_baton_array,
            &mut baton_buf,
            prof,
        );
    }

    prof.has_dual_audience = has_why && has_everyday && has_systems;
    prof.has_flow_gate =
        has_arrow && rules.closing_flow_markers.iter().all(|m| flow_seen.contains(m));
    prof.observed_c_extern_c_close = c_state.saw_cpp_guard && c_state.saw_close_brace;
    if !prof.rooms_found.is_empty() {
        prof.has_content = true;
    }
}

/// Inspects a C/C++ Block 5 line for leaked upstream items/allocs and captures
/// seal macros, header guard closure (`#endif`), and `extern "C"` closures.
fn inspect_c_block5_line(
    raw_line: &str,
    rules: &RuleSet,
    st: &mut CBlock5State,
    prof: &mut ClosingContractProfile,
) {
    let code = strip_c_comments_on_line(raw_line, &mut st.in_block_comment);
    let active = code.trim();
    if active.is_empty() {
        return;
    }
    prof.has_content = true;
    if active.starts_with("#include")
        && rules
            .forbidden_includes
            .iter()
            .any(|inc| active.contains(inc.as_str()))
    {
        prof.has_block_leakage = true;
    }
    if rules
        .forbidden_allocs
        .iter()
        .any(|alloc| has_c_call_token(active, alloc))
    {
        prof.observed_has_heap_alloc = true;
        prof.has_block_leakage = true;
    }
    if has_c_call_token(active, "OMNI_STATIC_ASSERT")
        || has_c_call_token(active, "static_assert")
        || has_c_call_token(active, "_Static_assert")
    {
        prof.has_block_leakage = true;
    }
    if active.starts_with("#define OMNI_") || active.starts_with("#define OMNICODE_") {
        prof.observed_c_seal_macro = true;
    }
    if active.starts_with("#endif") {
        prof.observed_c_guard_close = true;
    }
    if active.contains("__cplusplus") {
        st.saw_cpp_guard = true;
    }
    if active == "}" || active.starts_with('}') {
        st.saw_close_brace = true;
    }
}

/// Detects the 4 `T4` switch positions (`proceed`, `await`, `rollback`, `halt`).
fn collect_t4_position_tokens(upper: &str, out: &mut BTreeSet<&'static str>) {
    if upper.contains("PROCEED_POS1")
        || upper.contains("+1:PROCEED")
        || upper.contains("+1 : PROCEED")
        || upper.contains("OMNI_TRACK0_POS_PROCEED")
        || upper.contains("PROCEED POSITION")
    {
        out.insert("proceed");
    }
    if upper.contains("AWAIT_0")
        || upper.contains("0:AWAIT")
        || upper.contains("0 : AWAIT")
        || upper.contains("OMNI_TRACK0_POS_AWAIT")
        || upper.contains("AWAIT POSITION")
        || upper.contains("AWAITING POSITION")
    {
        out.insert("await");
    }
    if upper.contains("ROLLBACK_NEG1")
        || upper.contains("-1:ROLLBACK")
        || upper.contains("-1 : ROLLBACK")
        || upper.contains("OMNI_TRACK0_POS_ROLLBACK")
        || upper.contains("ROLLBACK POSITION")
    {
        out.insert("rollback");
    }
    if upper.contains("HALT_NULL")
        || upper.contains("NULL:HALT")
        || upper.contains("NULL : HALT")
        || upper.contains("OMNI_TRACK0_POS_HALT")
        || upper.contains("HALTED POSITION")
    {
        out.insert("halt");
    }
}

/// Parses `@closing_contract` and `@closing_contract+` directives into `out`.
fn parse_closing_contract_directives(
    raw_line: &str,
    clean: &str,
    out: &mut BTreeMap<String, String>,
) {
    let trimmed = raw_line.trim();
    let payload = clean
        .strip_prefix("@closing_contract+")
        .or_else(|| clean.strip_prefix("@closing_contract"))
        .or_else(|| trimmed.strip_prefix("# @closing_contract+"))
        .or_else(|| trimmed.strip_prefix("# @closing_contract"))
        .or_else(|| trimmed.strip_prefix("// @closing_contract+"))
        .or_else(|| trimmed.strip_prefix("// @closing_contract"))
        .or_else(|| trimmed.strip_prefix(": @closing_contract+"))
        .or_else(|| trimmed.strip_prefix(": @closing_contract"));

    let Some(rest) = payload else {
        return;
    };
    let clean_tail = rest.trim().trim_end_matches(':').trim_end_matches('|').trim();
    for pair in clean_tail.split('|') {
        if let Some((k, v)) = pair.split_once('=') {
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim().trim_end_matches(':').trim().to_string();
            if !key.is_empty() {
                out.insert(key, val);
            }
        }
    }
}

/// Detects `C.0:` Closing Index and monotonic `C.1..C.9:` room declarations.
fn detect_closing_room_and_markers(
    clean: &str,
    line_no: usize,
    last_room: &mut usize,
    prof: &mut ClosingContractProfile,
) {
    if !clean.contains("BLOCK 5:") {
        for n in 0..=9usize {
            let colon = format!("C.{n}:");
            let paren = format!("(C.{n})");
            let code = format!("(`C.{n}`)");
            if clean.contains(&colon) || clean.contains(&paren) || clean.contains(&code) {
                if n == 0 {
                    prof.has_closing_map = true;
                } else {
                    let tag = format!("C.{n}");
                    if !prof.rooms_found.iter().any(|r| r == &tag) {
                        prof.rooms_found.push(tag.clone());
                    }
                    if prof.has_140_frame && n < *last_room {
                        prof.frame_geometry_errors.push((
                            line_no,
                            format!(
                                "Out-of-order Block 5 chambers: C.{} declared before {tag}",
                                *last_room
                            ),
                        ));
                    } else {
                        *last_room = n;
                    }
                }
                break;
            }
        }
    }
    if clean.contains("CLOSING INDEX") || clean.contains("CLOSING MAP") {
        prof.has_closing_map = true;
    }
}

/// Extracts active code payload from a Block 5 line, ignoring pure comment prose.
fn extract_active_closing_line(raw_line: &str, kind: MetadataFileKind) -> Option<&str> {
    if kind == MetadataFileKind::Adoc {
        return None;
    }
    if kind == MetadataFileKind::Tablet {
        if raw_line.len() >= 140
            && raw_line.starts_with("|| | ")
            && raw_line.get(119..121) == Some("||")
        {
            return Some(raw_line[4..117].trim());
        }
        return None;
    }
    if kind == MetadataFileKind::Frame {
        if raw_line.starts_with('|') && !raw_line.starts_with("||") {
            let (left, _) = raw_line.split_once("| ||").unwrap_or((raw_line, ""));
            return Some(left.trim_start_matches('|').trim());
        }
        return None;
    }
    if matches!(kind, MetadataFileKind::Rust | MetadataFileKind::C) {
        let code = raw_line
            .split_once("// | ||")
            .map_or(raw_line, |(left, _)| left)
            .trim();
        if code.is_empty()
            || code.starts_with("//")
            || code.starts_with("/*")
            || code.starts_with('*')
        {
            return None;
        }
        return Some(code);
    }

    let code = raw_line
        .split_once("# | ||")
        .map_or(raw_line, |(left, _)| left)
        .trim();
    if code.is_empty() || code.starts_with('#') {
        return None;
    }
    let active = strip_unquoted_hash(code).trim();
    if active.is_empty() {
        None
    } else {
        Some(active)
    }
}

/// Checks if an active Block 5 line illegally leaks upstream Block 1-4 items.
fn has_closing_block_leak(active_low: &str, kind: MetadataFileKind) -> bool {
    let trimmed = active_low.trim();
    if matches!(kind, MetadataFileKind::Toml | MetadataFileKind::Slate) {
        let norm: String = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
        return norm.starts_with("[schema]")
            || norm.starts_with("[package]")
            || norm.starts_with("[dependencies]")
            || norm.starts_with("[dev-dependencies]")
            || norm.starts_with("[features]")
            || norm.starts_with("[lib]")
            || norm.starts_with("[[layers]]")
            || norm.starts_with("[surfaces]")
            || norm.starts_with("[seams]")
            || norm.starts_with("[audit.")
            || norm.starts_with("[package.metadata.audit]")
            || norm.starts_with("[[cmake.audit]]");
    }
    if kind == MetadataFileKind::Cmake {
        return trimmed.starts_with("project(")
            || trimmed.starts_with("add_library(")
            || trimmed.starts_with("function(")
            || trimmed.starts_with("add_test(")
            || trimmed.starts_with("omnicode_add_track0_probe(");
    }
    false
}

/// Tracks `[profile.*]`, `t4_state`, and `baton_consumers` array length in Block 5.
fn scan_closing_profiles_and_state(
    active: &str,
    active_low: &str,
    in_baton_array: &mut bool,
    baton_buf: &mut String,
    prof: &mut ClosingContractProfile,
) {
    let norm: String = active_low.chars().filter(|c| !c.is_whitespace()).collect();
    if norm == "[profile.dev]" || norm == "[[profile.dev]]" {
        prof.has_profile_dev = true;
    } else if norm == "[profile.release]" || norm == "[[profile.release]]" {
        prof.has_profile_release = true;
    }

    if *in_baton_array {
        baton_buf.push(' ');
        baton_buf.push_str(active);
        if active.contains(']') {
            prof.observed_baton_consumers = Some(count_bracket_items(baton_buf));
            *in_baton_array = false;
            baton_buf.clear();
        }
        return;
    }

    for seg in active.split('|') {
        let seg_t = seg.trim();
        if let Some((lhs, rhs)) = split_closing_kv(seg_t) {
            if lhs == "t4_state" {
                let clean = rhs.trim().trim_matches('"').to_string();
                if !clean.is_empty() {
                    prof.observed_t4_state = Some(clean);
                }
            } else if (lhs == "baton_consumers" || lhs == "downstream_consumers")
                && !*in_baton_array
            {
                if rhs.contains('[') {
                    baton_buf.clear();
                    baton_buf.push_str(rhs);
                    if rhs.contains(']') {
                        prof.observed_baton_consumers = Some(count_bracket_items(baton_buf));
                        baton_buf.clear();
                    } else {
                        *in_baton_array = true;
                    }
                } else {
                    let clean_csv = rhs.trim().trim_end_matches(',').trim();
                    if !clean_csv.is_empty() {
                        let cnt = clean_csv
                            .split(',')
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                            .count();
                        if cnt > 0 {
                            prof.observed_baton_consumers = Some(cnt);
                        }
                    }
                }
            }
        }
    }
}

/// Splits `key (= | := | => | :) rhs` cleanly without mis-splitting `t4_state : +1:PROCEED`.
fn split_closing_kv(line: &str) -> Option<(&str, &str)> {
    if let Some(pair) = split_assignment(line) {
        return Some(pair);
    }
    let (lhs, rhs) = line.split_once(':')?;
    let k = lhs.trim();
    if matches!(k, "t4_state" | "baton_consumers" | "downstream_consumers") {
        Some((k, rhs.trim()))
    } else {
        None
    }
}

/// Splits `key (= | := | =>) rhs` on a single assignment line.
fn split_assignment(line: &str) -> Option<(&str, &str)> {
    for op in [":=", "=>", "="] {
        if let Some((lhs, rhs)) = line.split_once(op) {
            return Some((lhs.trim(), rhs.trim()));
        }
    }
    None
}

/// Counts non-empty items inside `[ ... ]`.
fn count_bracket_items(buf: &str) -> usize {
    let Some(start) = buf.find('[') else {
        return 0;
    };
    let end = buf.rfind(']').unwrap_or(buf.len());
    if end <= start + 1 {
        return 0;
    }
    buf[start + 1..end]
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .count()
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Live `@closing_contract` Honesty Cross-Check & Classifier
// -----------------------------------------------------------------------------

/// Verifies every declared `@closing_contract` promise against live Block 5 state.
fn verify_closing_contract_consistency(
    kind: MetadataFileKind,
    prof: &mut ClosingContractProfile,
) {
    if prof.declared_contract.is_empty() {
        return;
    }
    for (k, v) in &prof.declared_contract {
        if v.is_empty() {
            prof.contradictions
                .push(format!("@closing_contract key '{k}' has empty value"));
            continue;
        }
        match k.as_str() {
            "archetype" => {}
            "no_leak" if v == "true" && prof.has_block_leakage => {
                prof.contradictions.push(
                    "@closing_contract claims no_leak=true while upstream items leaked into Block 5"
                        .to_string(),
                );
            }
            "web_echo" if v == "true" && !prof.has_web_echo => {
                prof.contradictions.push(
                    "@closing_contract claims web_echo=true without @scripture_web_echo"
                        .to_string(),
                );
            }
            "profiles" if v == "dev+release" => {
                if !prof.has_profile_dev || !prof.has_profile_release {
                    prof.contradictions.push(
                        "@closing_contract claims profiles=dev+release without both profiles"
                            .to_string(),
                    );
                }
            }
            "baton_consumers" => match v.parse::<usize>() {
                Ok(expected) if matches!(
                    kind,
                    MetadataFileKind::Toml
                        | MetadataFileKind::Slate
                        | MetadataFileKind::Frame
                        | MetadataFileKind::Tablet
                ) => {
                    match prof.observed_baton_consumers {
                        Some(actual) if actual != expected => {
                            prof.contradictions.push(format!(
                                "@closing_contract claims baton_consumers={expected}, \
                                 found {actual}"
                            ));
                        }
                        None => prof.contradictions.push(format!(
                            "@closing_contract claims baton_consumers={expected}, \
                             found none"
                        )),
                        _ => {}
                    }
                }
                Ok(_) => {}
                Err(_) => prof.contradictions.push(format!(
                    "@closing_contract key 'baton_consumers={v}' is not an unsigned integer"
                )),
            },
            "t4_state" if matches!(
                kind,
                MetadataFileKind::Toml
                    | MetadataFileKind::Slate
                    | MetadataFileKind::Frame
                    | MetadataFileKind::Tablet
            ) => {
                if prof.observed_t4_state.as_deref() != Some(v.as_str()) {
                    prof.contradictions.push(format!(
                        "@closing_contract claims t4_state={v}, observed {:?}",
                        prof.observed_t4_state
                    ));
                }
            }
            "t4_positions" => match v.parse::<usize>() {
                Ok(expected) if prof.observed_t4_positions.len() < expected => {
                    prof.contradictions.push(format!(
                        "@closing_contract claims t4_positions={expected}, observed {} ({:?})",
                        prof.observed_t4_positions.len(),
                        prof.observed_t4_positions
                    ));
                }
                Ok(_) => {}
                Err(_) => prof.contradictions.push(format!(
                    "@closing_contract key 't4_positions={v}' is not an unsigned integer"
                )),
            },
            "seal_macro"
                if v == "true" && kind == MetadataFileKind::C && !prof.observed_c_seal_macro =>
            {
                prof.contradictions.push(
                    "@closing_contract claims seal_macro=true without #define OMNI_*".to_string(),
                );
            }
            "guard_close"
                if v == "true" && kind == MetadataFileKind::C && !prof.observed_c_guard_close =>
            {
                prof.contradictions.push(
                    "@closing_contract claims guard_close=true without #endif closure".to_string(),
                );
            }
            "extern_c_close"
                if v == "true"
                    && kind == MetadataFileKind::C
                    && !prof.observed_c_extern_c_close =>
            {
                prof.contradictions.push(
                    "@closing_contract claims extern_c_close=true without __cplusplus }"
                        .to_string(),
                );
            }
            "zero_heap" if v == "true" && prof.observed_has_heap_alloc => {
                prof.contradictions.push(
                    "@closing_contract claims zero_heap=true while heap allocator appeared"
                        .to_string(),
                );
            }
            _ => {}
        }
    }
}

/// Audits Block 5 Closing Output Port for one file, recording `[CLOSING]` tier counters.
pub fn audit_closing_with_rules(
    path: &Path,
    text: &str,
    kind: MetadataFileKind,
    rules: &RuleSet,
    report: &mut CheckReport,
) -> ClosingAssessment {
    let profile = extract_closing_profile_with_rules(text, kind, rules);
    let mut hard_failed = false;
    let mut gaps = Vec::new();

    if rules.require_5block && rules.closing_require_block5 && !profile.has_block5_banner {
        hard_failed = true;
        report.push_error(
            path,
            None,
            "BLOCK 5 (`CLOSING BLOCK`) missing under strict 5-Block standard",
        );
    }

    for &(ln, ref msg) in &profile.frame_geometry_errors {
        hard_failed = true;
        report.push_error(path, Some(ln), msg.clone());
    }

    let enforce_guard = kind != MetadataFileKind::Adoc;
    if rules.closing_forbid_block_leakage && enforce_guard && profile.has_block_leakage {
        hard_failed = true;
        report.push_error(
            path,
            None,
            "Block leakage in BLOCK 5: Block 1-4 tables or defs found inside CLOSING BLOCK",
        );
    }

    if rules.closing_require_contract_honesty {
        for lie in &profile.contradictions {
            hard_failed = true;
            report.push_error(path, None, lie.clone());
        }
    }

    if kind.supports_vault_140() && rules.closing_require_frame_140 && !profile.has_140_frame {
        gaps.push(format!(
            "frame-{} (missing 140-col Block 5 Closing Frame)",
            rules.vault_cols
        ));
    }

    if rules.closing_require_closing_map && !profile.has_closing_map {
        gaps.push("closing-map (missing C.0: Closing Index)".to_string());
    }
    if rules.closing_require_non_empty && (profile.rooms_found.is_empty() || !profile.has_content) {
        gaps.push("rooms-content (missing C.1..C.K chambers or Closing body)".to_string());
    }
    if rules.closing_require_flow_gate && !profile.has_flow_gate {
        gaps.push("flow-gate (missing AUDIT --> CLOSING & T4 gate)".to_string());
    }
    if rules.closing_require_dual_audience && !profile.has_dual_audience {
        gaps.push("dual-audience (missing WHY Everyday + Systems rationale)".to_string());
    }
    if rules.closing_require_t4_positions && profile.observed_t4_positions.len() < 4 {
        gaps.push(format!(
            "t4-positions (need all 4 switch states +1/0/-1/NULL, found {})",
            profile.observed_t4_positions.len()
        ));
    }
    if rules.closing_require_contract && profile.declared_contract.is_empty() {
        gaps.push("closing-contract (missing @closing_contract declaration)".to_string());
    }

    let tier = if hard_failed {
        ClosingTier::Misaligned
    } else if gaps.is_empty() {
        ClosingTier::Standard
    } else {
        ClosingTier::AlignedOutdated
    };
    report.record_closing_tier(tier);

    ClosingAssessment {
        tier,
        profile,
        gaps,
    }
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Pure In-Memory Self-Audit Probe & Four-Section Ontological Unit Tests )
// =============================================================================

/// Executes O(1) in-memory verification of Block 5 3-tier classification and
/// `@closing_contract` contradiction catching.
///
/// # Errors
/// Returns a static diagnostic string if classification or honesty gates drift.
pub fn closing_self_audit() -> Result<(), &'static str> {
    let rules = RuleSet::builtin_rev5();
    let legacy = "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n[closing.seal]\n";
    let mut r_leg = CheckReport::default();
    let a_leg = audit_closing_with_rules(
        Path::new("leg.toml"),
        legacy,
        MetadataFileKind::Toml,
        &rules,
        &mut r_leg,
    );
    if a_leg.tier != ClosingTier::AlignedOutdated || r_leg.error_count() != 0 {
        return Err("closing self-audit failed: clean legacy did not yield PASSED_OUTDATED");
    }

    let dishonest = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
        "# @closing_contract profiles=dev+release | web_echo=true\n",
        "[profile.dev]\n",
    );
    let mut r_bad = CheckReport::default();
    let a_bad = audit_closing_with_rules(
        Path::new("bad.toml"),
        dishonest,
        MetadataFileKind::Toml,
        &rules,
        &mut r_bad,
    );
    if a_bad.tier != ClosingTier::Misaligned || r_bad.error_count() == 0 {
        return Err("closing self-audit failed: contract contradiction escaped detection");
    }

    Ok(())
}

#[cfg(test)]
#[allow(clippy::items_after_test_module)]
mod tests {
    use super::*;
    use crate::core::T4Verdict;

    fn sample_standard_closing_toml() -> String {
        fn row_hull(left: &str, right: &str) -> String {
            format!("# || {left:<114}|| {right:<16}||")
        }
        fn row_code(code: &str, right: &str) -> String {
            format!("{code:<115}# | || {right:<16}||")
        }
        let cap = format!("# +{}+{}+", "=".repeat(116), "=".repeat(19));
        let box_bot = format!("+{}+", "-".repeat(111));
        [
            "# BLOCK 1: METADATA BLOCK".to_string(),
            "# BLOCK 2: OPENING BLOCK".to_string(),
            "# BLOCK 3: BODY BLOCK".to_string(),
            "# BLOCK 4: AUDIT PROCEDURES BLOCK".to_string(),
            cap.clone(),
            row_hull(
                "BLOCK 5: CLOSING BLOCK (Output Port, 4 T4 Switch Positions & WEB Seal)",
                "Z=+1 | [B5]",
            ),
            row_hull(
                &format!(
                    "+---[ C.0: CLOSING INDEX & AUDIT --> CLOSING GATE ] {}+",
                    "-".repeat(58)
                ),
                "Z=0 | [C.0]",
            ),
            row_hull(
                &format!(
                    "| {:<110}|",
                    "WHY Everyday: Fires output port. WHY Systems: 4 T4 positions & consumers."
                ),
                "Z=-1 | WHY",
            ),
            row_hull(
                &format!(
                    "| {:<110}|",
                    "[C.1] Output Profiles | [C.2] 4 T4 Positions | [C.3] Handoff & WEB Echo"
                ),
                "Z=-1 | MAP",
            ),
            row_hull(
                &format!(
                    "| {:<110}|",
                    "@closing_contract archetype=cargo | profiles=dev+release | baton_consumers=2"
                ),
                "Z=-1 | CONTRACT",
            ),
            row_hull(
                &format!(
                    "| {:<110}|",
                    concat!(
                        "@closing_contract+ t4_state=0:AWAIT | t4_positions=4 | ",
                        "web_echo=true | no_leak=true"
                    )
                ),
                "Z=-1 | CONTRACT+",
            ),
            row_hull(&box_bot, "Z=0 | [/C.0]"),
            row_hull(
                &format!("+---[ C.1: COMPILER OUTPUT PROFILES ] {}+", "-".repeat(72)),
                "Z=0 | C.1: PORT",
            ),
            row_code("[profile.dev]", "Z=+1 | DEV"),
            row_code("[profile.release]", "Z=+1 | RELEASE"),
            row_hull(&box_bot, "Z=0 | [/C.1]"),
            row_hull(
                &format!("+---[ C.2: QUAD-STATE T4 POSITIONS ] {}+", "-".repeat(73)),
                "Z=0 | C.2: T4",
            ),
            row_code("[closing.positions]", "Z=0 | SWITCH"),
            row_code("proceed_pos1 = \"+1:PROCEED -> all gates clear\"", "Z=+1 | +1 OK"),
            row_code("await_0 = \"0:AWAIT -> standby equilibrium\"", "Z=0 |  0 AWAIT"),
            row_code("rollback_neg1 = \"-1:ROLLBACK -> brake before halt\"", "Z=-1 | -1 BRAKE"),
            row_code("halt_null = \"NULL:HALT -> lock for inspection\"", "Z=-1 | NULL HALT"),
            row_hull(&box_bot, "Z=0 | [/C.2]"),
            row_hull(
                &format!("+---[ C.3: HANDOFF & WEB ECHO ] {}+", "-".repeat(78)),
                "Z=0 | C.3: SEAL",
            ),
            row_code("[closing.handoff]", "Z=0 | HANDOFF"),
            row_code("t4_state = \"0:AWAIT\"", "Z=0 | STATE"),
            row_code("baton_consumers = [\"track_1\", \"track_4\"]", "Z=0 | BATON"),
            row_hull(
                &format!(
                    "| {:<110}|",
                    "@scripture_web_echo 1 Thessalonians 5:21 :: \"Test all things...\""
                ),
                "Z=-1 | WEB ECHO",
            ),
            row_hull(&box_bot, "Z=0 | [/C.3]"),
            cap,
        ]
        .join("\n")
    }

    fn sample_standard_c_closing_header() -> String {
        fn row_hull(left: &str, right: &str) -> String {
            format!("// || {left:<113}|| {right:<16}||")
        }
        fn row_code(code: &str, right: &str) -> String {
            format!("{code:<114}// | || {right:<16}||")
        }
        let cap = format!("// +{}+{}+", "=".repeat(115), "=".repeat(19));
        let box_bot = format!("+{}+", "-".repeat(110));
        [
            "// BLOCK 1: METADATA BLOCK".to_string(),
            "// BLOCK 2: OPENING BLOCK".to_string(),
            "// BLOCK 3: BODY BLOCK".to_string(),
            "// BLOCK 4: AUDIT PROCEDURES BLOCK".to_string(),
            cap.clone(),
            row_hull(
                "BLOCK 5: CLOSING BLOCK (Seal, 4 T4 Positions & Guard Closure)",
                "Z=+1 | [B5]",
            ),
            row_hull(
                &format!(
                    "+---[ C.0: CLOSING INDEX & AUDIT --> CLOSING PORT ] {}+",
                    "-".repeat(57)
                ),
                "Z=0 | [C.0]",
            ),
            row_hull(
                &format!(
                    "| {:<109}|",
                    concat!(
                        "WHY Everyday: Closes header bus cleanly. ",
                        "WHY Systems: 4 T4 switches & extern C close."
                    )
                ),
                "Z=-1 | WHY",
            ),
            row_hull(
                &format!(
                    "| {:<109}|",
                    "[C.1] Seal | [C.2] T4 Switch | [C.3] Extern C | [C.4] WEB Echo"
                ),
                "Z=-1 | MAP",
            ),
            row_hull(
                &format!(
                    "| {:<109}|",
                    concat!(
                        "@closing_contract archetype=c_header|seal_macro=true|",
                        "guard_close=true|extern_c_close=true"
                    )
                ),
                "Z=-1 | CONTRACT",
            ),
            row_hull(
                &format!(
                    "| {:<109}|",
                    "@closing_contract+ t4_positions=4|web_echo=true|zero_heap=true|no_leak=true"
                ),
                "Z=-1 | CONTRACT+",
            ),
            row_hull(&box_bot, "Z=0 | [/C.0]"),
            row_hull(
                &format!("+---[ C.1: SEAL MACRO ] {}+", "-".repeat(86)),
                "Z=0 | C.1: SEAL",
            ),
            row_code(
                "#define OMNI_TEST_HEADER_ID \"omnicode.track0.test.h\"",
                "Z=+1 | ID",
            ),
            row_hull(&box_bot, "Z=0 | [/C.1]"),
            row_hull(
                &format!("+---[ C.2: T4 SWITCH ] {}+", "-".repeat(87)),
                "Z=0 | C.2: T4",
            ),
            row_hull(
                &format!(
                    "| {:<109}|",
                    "+1:PROCEED | 0:AWAIT | -1:ROLLBACK | NULL:HALT"
                ),
                "Z=-1 | SWITCH",
            ),
            row_hull(&box_bot, "Z=0 | [/C.2]"),
            row_hull(
                &format!("+---[ C.3: EXTERN C CLOSURE ] {}+", "-".repeat(80)),
                "Z=0 | C.3: CPP",
            ),
            row_code("#ifdef __cplusplus", "Z=0 | CPP"),
            row_code("}", "Z=0 | CPP_END"),
            row_code("#endif", "Z=0 | ENDIF"),
            row_hull(&box_bot, "Z=0 | [/C.3]"),
            row_hull(
                &format!("+---[ C.4: SCRIPTURE ECHO ] {}+", "-".repeat(82)),
                "Z=0 | C.4: ECHO",
            ),
            row_hull(
                &format!(
                    "| {:<109}|",
                    "@scripture_web_echo Leviticus 19:35 -- \"Just weights...\""
                ),
                "Z=-1 | WEB",
            ),
            row_code("#endif /* OMNI_TEST_H */", "Z=-1 | EOF"),
            row_hull(&box_bot, "Z=0 | [/C.4]"),
            cap,
        ]
        .join("\n")
    }

    // -------------------------------------------------------------------------
    // Section 1: Always Pass (Full +1:STANDARD 140-Col Block 5 & 4 T4 Switch)
    // -------------------------------------------------------------------------

    #[test]
    fn test_closing_sec1_always_pass_standard_frame_and_positions() {
        let rules = RuleSet::builtin_rev5();
        let src = sample_standard_closing_toml();
        let mut r = CheckReport::default();
        let a = audit_closing_with_rules(
            Path::new("std.toml"),
            &src,
            MetadataFileKind::Toml,
            &rules,
            &mut r,
        );
        assert_eq!(
            a.tier,
            ClosingTier::Standard,
            "gaps: {:?}, issues: {:?}",
            a.gaps,
            r.issues
        );
        assert_eq!(r.error_count(), 0);
        assert_eq!(r.closing_standard, 1);
        assert_eq!(a.profile.observed_t4_positions.len(), 4);
        assert_eq!(a.profile.observed_baton_consumers, Some(2));
        assert!(a.profile.has_profile_dev && a.profile.has_profile_release);
        assert!(a.profile.has_web_echo);

        let c_src = sample_standard_c_closing_header();
        let mut rc = CheckReport::default();
        let ac = audit_closing_with_rules(
            Path::new("std.h"),
            &c_src,
            MetadataFileKind::C,
            &rules,
            &mut rc,
        );
        assert_eq!(
            ac.tier,
            ClosingTier::Standard,
            "c gaps: {:?}, issues: {:?}",
            ac.gaps,
            rc.issues
        );
        assert!(ac.profile.observed_c_seal_macro);
        assert!(ac.profile.observed_c_guard_close);
        assert!(ac.profile.observed_c_extern_c_close);
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Rejects Lies, Leaks, Missing Profiles/Switch)
    // -------------------------------------------------------------------------

    #[test]
    fn test_closing_sec2_never_fail_rejects_lies_leaks_and_frame_faults() {
        let rules = RuleSet::builtin_rev5();

        let bad_baton = sample_standard_closing_toml().replacen(
            "baton_consumers=2",
            "baton_consumers=5",
            1,
        );
        let mut r1 = CheckReport::default();
        let a1 = audit_closing_with_rules(
            Path::new("baton.toml"),
            &bad_baton,
            MetadataFileKind::Toml,
            &rules,
            &mut r1,
        );
        assert_eq!(a1.tier, ClosingTier::Misaligned);
        assert!(r1.error_count() >= 1);

        let leaked = sample_standard_closing_toml().replacen(
            "[closing.handoff]",
            "[dev-dependencies]\n[closing.handoff]",
            1,
        );
        let mut r2 = CheckReport::default();
        let a2 = audit_closing_with_rules(
            Path::new("leak.toml"),
            &leaked,
            MetadataFileKind::Toml,
            &rules,
            &mut r2,
        );
        assert_eq!(a2.tier, ClosingTier::Misaligned);
        assert_eq!(r2.verdict(), T4Verdict::Rollback);

        let no_release = sample_standard_closing_toml().replacen(
            "[profile.release]",
            "[profile.chk]",
            1,
        );
        let mut r3 = CheckReport::default();
        let a3 = audit_closing_with_rules(
            Path::new("norel.toml"),
            &no_release,
            MetadataFileKind::Toml,
            &rules,
            &mut r3,
        );
        assert_eq!(a3.tier, ClosingTier::Misaligned);

        let unclosed = sample_standard_closing_toml()
            .lines()
            .filter(|l| !l.contains("[/C.3]"))
            .collect::<Vec<_>>()
            .join("\n");
        let mut r4 = CheckReport::default();
        let a4 = audit_closing_with_rules(
            Path::new("unclosed.toml"),
            &unclosed,
            MetadataFileKind::Toml,
            &rules,
            &mut r4,
        );
        assert_eq!(a4.tier, ClosingTier::Misaligned);
        assert!(!a4.profile.frame_geometry_errors.is_empty());

        let missing_b5 = "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n";
        let mut r5 = CheckReport::default();
        let a5 = audit_closing_with_rules(
            Path::new("nob5.toml"),
            missing_b5,
            MetadataFileKind::Toml,
            &rules,
            &mut r5,
        );
        assert_eq!(a5.tier, ClosingTier::Misaligned);

        let c_no_brace = sample_standard_c_closing_header().replacen(
            "}",
            "// }",
            1,
        );
        let mut rc1 = CheckReport::default();
        let ac1 = audit_closing_with_rules(
            Path::new("no_brace.h"),
            &c_no_brace,
            MetadataFileKind::C,
            &rules,
            &mut rc1,
        );
        assert_eq!(ac1.tier, ClosingTier::Misaligned);
        assert!(!ac1.profile.observed_c_extern_c_close);

        let c_leak_assert = sample_standard_c_closing_header().replacen(
            "#endif /* OMNI_TEST_H */",
            "OMNI_STATIC_ASSERT(1 == 1, leak, \"bad\");",
            1,
        );
        let mut rc2 = CheckReport::default();
        let ac2 = audit_closing_with_rules(
            Path::new("leak_b5.h"),
            &c_leak_assert,
            MetadataFileKind::C,
            &rules,
            &mut rc2,
        );
        assert_eq!(ac2.tier, ClosingTier::Misaligned);
        assert!(ac2.profile.has_block_leakage);
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Legacy Rev 5 Files Pass Cleanly as 0:PASSED_OUTDATED)
    // -------------------------------------------------------------------------

    #[test]
    fn test_closing_sec3_invariants_legacy_rev5_outdated_zero_errors() {
        let rules = RuleSet::builtin_rev5();
        let legacy =
            "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n[closing.seal]\n";
        let mut r = CheckReport::default();
        let a = audit_closing_with_rules(
            Path::new("legacy.toml"),
            legacy,
            MetadataFileKind::Toml,
            &rules,
            &mut r,
        );
        assert_eq!(a.tier, ClosingTier::AlignedOutdated);
        assert_eq!(r.error_count(), 0);
        assert_eq!(r.closing_outdated, 1);
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence & Lifecycle (Self-Audit & Readiness Check)
    // -------------------------------------------------------------------------

    #[test]
    fn test_closing_sec4_emergence_readiness() {
        assert!(closing_self_audit().is_ok());
        assert!(is_closing_auditor_ready());
    }
}

/// Returns `true` when [`closing_self_audit`] succeeds cleanly.
pub fn is_closing_auditor_ready() -> bool {
    closing_self_audit().is_ok()
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Live Output Port Readiness, 4 T4 Switch States & Auditor Seal )
// =============================================================================
// T4 Positions: +1:PROCEED | 0:AWAIT | -1:ROLLBACK | NULL:HALT
// Handshake: CLOSING VERIFIED --> DOWNSTREAM OUTPUT READY (auditors::closing).
