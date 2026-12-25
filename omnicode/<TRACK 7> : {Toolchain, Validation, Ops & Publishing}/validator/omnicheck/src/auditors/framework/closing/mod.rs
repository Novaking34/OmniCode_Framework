// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Fractal Closing Block Auditor: C.0..C.4 Output, T4 Switch & Seal )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/framework/closing/mod.rs
// @id            omnicode.track7.validator.omnicheck.auditors.closing
// @layer         Track 7: Automated Toolchain - Fractal Block 5 Closing Auditor
// @archetype     operational | sovereign_closing_validator
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-22
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck`)
// @role          Classify Block 5 Conformance, Audit C.0..C.4 & T4 Switch Truth
// @maturity      Rev 5 5-Block Hardened | Quad-State Fractal Output Port Auditor
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) single-pass Block 5 output, profile & 4-position verifier
// @seams         in: core + rules + metadata | out: all format auditors + cli
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Classifies Block 5 cleanly into NULL:ERROR, -1:OUTDATED,
//                   0:MINIMAL, or +1:STANDARD without breaking clean legacy files.
//                3. Enforces Quad-State T4 Positions (+1/0/-1/NULL), countable
//                   C.0 -> C.1..C.N chambers, zero Block 1..4 leakage, WEB echo
//                   presence, and @closing_contract truth.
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
    MetadataFileKind, contains_z_compact, inspect_framed_image_span,
    inspect_open_border_adoc_span, strip_metadata_line_decor,
};
use crate::auditors::opening::{has_c_call_token, has_rust_heap_alloc};
use crate::common::lex::{strip_c_comments_on_line, strip_rust_comments_on_line};
use crate::common::paths::{
    is_cargo_config_toml_path, is_cargo_manifest_toml_path, is_cmake_module_path,
};
use crate::core::{
    AuditScope, CheckReport, ClosingTier, GroupCoord, SubsectionCoord,
    audit_subsection_group_hierarchy, find_closing_frame_span, find_open_border_adoc_span,
    is_block_banner_line, is_open_border_beam, is_supported_vault_width, strip_unquoted_hash,
    vault_pillar_idx_for_width, vault_room_right_idx_for_width,
};
use crate::rules::RuleSet;

/// Canonical module identifier registered inside `ACTIVE_AUDITORS`.
pub const CLOSING_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.closing";

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Deterministic Closing Contract Profile & Assessment
// -----------------------------------------------------------------------------

/// Deterministic Block 5 vector extracted from `C.0..C.N` output ports, `T4`
/// switch positions, profiles, and WEB echoes for `@closing_contract` truth.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClosingContractProfile {
    /// Declared `@closing_contract` key-value promises (lowercased keys).
    pub declared_contract: BTreeMap<String, String>,
    /// Detected `C.1..C.N` closing room declarations inside Block 5 (`C.<N>`).
    pub rooms_found: Vec<String>,
    /// Numeric `C.1..C.N` chamber indices in declaration order (`1..=N`).
    pub room_numbers: Vec<usize>,
    /// Chamber indices listed inside the `C.0` Closing Index box.
    pub closing_index_rooms: Vec<usize>,
    /// Detected `Z=+1`, `Z=0`, `Z=-1` structural relief markers inside Block 5.
    pub z_markers_found: Vec<String>,
    /// Detected quad-state `T4` switch roles (`proceed`, `await`, `rollback`, `halt`).
    pub observed_t4_positions: BTreeSet<&'static str>,
    /// True when a `BLOCK 5:` banner line exists in the buffer.
    pub has_block5_banner: bool,
    /// True when Block 5 opens a wide Sovereign Closing Frame (`140` or `143` cols).
    pub has_140_frame: bool,
    /// Detected width of the Block 5 Closing Frame (`143`, `140`, or `0`).
    pub detected_vault_cols: usize,
    /// True when the file declares `@archetype ... skeleton` or `@closing_skeleton`.
    pub has_skeleton_marker: bool,
    /// True when unframed Block 5 contains legacy Rev 5 directives/sections/code.
    pub has_legacy_active_code: bool,
    /// True when Block 5 explicitly marks an optional chamber as `[OMITTED]` / `[RESERVED]`.
    pub has_omitted_marker: bool,
    /// True when Block 5 declares `C.0` (`Closing Index` / `Closing Map`).
    pub has_closing_map: bool,
    /// True when Block 5 contains non-empty rooms or active output code.
    pub has_content: bool,
    /// True when Block 5 flow markers (`AUDIT`, `CLOSING`, `T4`, `-->`) appear.
    pub has_flow_gate: bool,
    /// True when dual-audience Block 5 WHY rationale appears (`Everyday` + `Systems`).
    pub has_dual_audience: bool,
    /// True when tri-audience (`Everyday` + `Intermediate` + `Senior/Systems/CPI-SI`) appears.
    pub has_tri_audience: bool,
    /// True when upstream Block 1-4 tables or build defs leaked into Block 5.
    pub has_block_leakage: bool,
    /// True when `[profile.dev]` or `[ [profile.dev] ]` is declared in Block 5.
    pub has_profile_dev: bool,
    /// True when `[profile.release]` or `[ [profile.release] ]` appears in Block 5.
    pub has_profile_release: bool,
    /// True when `[profile.bench]` or `[ [profile.bench] ]` appears in Block 5.
    pub has_profile_bench: bool,
    /// True when a `[closing]` or `[closing.*]` TOML table appears in Block 5.
    pub has_closing_table: bool,
    /// True when `[package.metadata.closing]` or `[package.metadata.closing.*]` appears.
    pub has_pkg_closing_table: bool,
    /// True when a Cargo `[term]` table appears in Block 5.
    pub has_cargo_term_table: bool,
    /// True when Double-Rail reverse walk evidence (`double_rail`/`reverse_walk`/`<--`) appears.
    pub has_double_rail_reverse_walk: bool,
    /// True when Triple-Rail reverse walk evidence (`triple_rail`/`<--Body`) appears.
    pub has_triple_rail_reverse_walk: bool,
    /// True when Block 5 explicitly binds to Block 4 Proof Sheet (`proof_sheet` / `[PROOF]`).
    pub has_proof_sheet_binding: bool,
    /// Observed `t4_verdict` from Block 4 Proof Sheet (`lines[..b5_idx]`) when present.
    pub block4_t4_verdict: Option<String>,
    /// Observed C.5 state witness identifiers (`proceed`, `await`, `rollback`, `halt`).
    pub observed_witness_states: BTreeSet<&'static str>,
    /// Count of downstream consumers in `baton_consumers` when declared.
    pub observed_baton_consumers: Option<usize>,
    /// Observed `t4_state` string value when declared inside Block 5.
    pub observed_t4_state: Option<String>,
    /// Observed `role` scalar inside `[closing.handoff]` or `[package.metadata.closing]`.
    pub observed_closing_role: Option<String>,
    /// True when Block 5 carries legacy `@scripture_web_echo` / `[SCRIPTURE:WEB:ECHO]`.
    pub has_web_echo: bool,
    /// True when Block 5 carries triadic V2 `@scripture_third_key` / `[SCRIPTURE:THIRD:KEY]`.
    pub has_third_key: bool,
    /// True when active C Block 5 defines an `OMNI_` or `OMNICODE_` seal macro.
    pub observed_c_seal_macro: bool,
    /// True when active C Block 5 closes a header guard (`#endif`).
    pub observed_c_guard_close: bool,
    /// True when active C Block 5 closes `extern "C"` (`#ifdef __cplusplus` + `}`).
    pub observed_c_extern_c_close: bool,
    /// True when active C/C++ Block 5 exposes `is_ready()` / `*_is_ready()`.
    pub observed_c_readiness_probe: bool,
    /// True when Block 5 synthesizes or declares a live Flight Card (`*_flight_card`).
    pub observed_flight_card: bool,
    /// True when active C++ Block 5 closes an outer Block 2 namespace (`}` > `{`).
    pub observed_cpp_namespace_close: bool,
    /// True when active C++ Block 5 defines a `constexpr` module/unit ID constant.
    pub observed_cpp_module_id: bool,
    /// True when active C Block 5 uses raw `NULL` instead of `OMNI_NULL`.
    pub observed_c_raw_null: bool,
    /// True when active C++ Block 5 uses forbidden exceptions or RTTI tokens.
    pub observed_cpp_exception_or_rtti: bool,
    /// Count of Option A `143`-col lines ending with an empty right-rail gutter.
    pub blank_gutter_lines: usize,
    /// True when Block 5 uses legacy detached `+ - [ DOC:` sub-boxes.
    pub has_detached_doc_box: bool,
    /// True when Block 5 working chambers carry welded `DOC: WHAT/WHY/HOW` lines.
    pub has_room_doc: bool,
    /// Count of `---[ C.x.y:` sub-room dividers observed inside Block 5.
    pub subroom_count: usize,
    /// Extracted 3-level `Subsection` coordinates (`---[ C.y.z: ... ]---`) inside Block 5.
    pub subsections_found: Vec<SubsectionCoord>,
    /// Extracted 4-level `Group` coordinates (`- - [ Group C.y.z.<g>: ... ] - -`) inside Block 5.
    pub groups_found: Vec<GroupCoord>,
    /// True when forbidden heap allocator calls appear in active Block 5 code.
    pub observed_has_heap_alloc: bool,
    /// True when active Rust Block 5 exposes `is_*_ready()` and `*_status()`.
    pub observed_rust_readiness_probe: bool,
    /// True when active Rust Block 5 declares a `pub const *_MODULE_ID` / `*_ID`.
    pub observed_rust_module_id: bool,
    /// True when active Go Block 5 exposes `Is*Ready()` and `*Status*()`.
    pub observed_go_readiness_probe: bool,
    /// True when active Go Block 5 declares a `const *ModuleID` / `*_ID`.
    pub observed_go_module_id: bool,
    /// Hard geometry faults observed inside a declared Closing Frame.
    pub frame_geometry_errors: Vec<(usize, String)>,
    /// Direct contradictions between `@closing_contract` and live Block 5 code.
    pub contradictions: Vec<String>,
    /// True when Block 5 uses modern `100`-col tagged open-border ceilings/floors.
    pub is_open_border_doc: bool,
}

/// Complete quad-state Block 5 assessment outcome for a single audited file.
#[derive(Debug, Clone)]
pub struct ClosingAssessment {
    /// Final quad-state classification (`Standard`, `Minimal`, `AlignedOutdated`, `Misaligned`).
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

/// Extracts Block 5 Closing rooms (`C.0 -> C.1..C.N`), `143`-col frame geometry,
/// `T4` switch positions, profiles, and [`ClosingContractProfile`] honesty signals.
pub fn extract_closing_profile_with_rules(
    text: &str,
    kind: MetadataFileKind,
    rules: &RuleSet,
) -> ClosingContractProfile {
    extract_closing_profile_inner(None, text, kind, rules)
}

fn extract_closing_profile_inner(
    path: Option<&Path>,
    text: &str,
    kind: MetadataFileKind,
    rules: &RuleSet,
) -> ClosingContractProfile {
    let mut prof = ClosingContractProfile::default();
    let lines: Vec<&str> = text.lines().collect();

    let Some(b5_idx) = lines
        .iter()
        .rposition(|line| is_block_banner_line(line, "BLOCK 5:"))
    else {
        return prof;
    };
    prof.has_block5_banner = true;
    let b5_line = b5_idx + 1;
    let total_lines = lines.len();

    if kind.supports_vault_140() {
        if let Some((start_ln, end_ln)) = find_closing_frame_span(
            text,
            b5_line,
            total_lines,
            rules.max_line_cols,
            rules.vault_cols,
        ) {
            prof.has_140_frame = true;
            let span = &lines[start_ln.saturating_sub(1)..end_ln.min(lines.len())];
            prof.detected_vault_cols = span.first().copied().map_or(rules.vault_cols, str::len);
            prof.frame_geometry_errors = inspect_framed_image_span(
                span,
                start_ln,
                "BLOCK 5 (Closing Frame)",
                matches!(kind, MetadataFileKind::Frame | MetadataFileKind::Tablet),
                rules,
            );
        } else if kind == MetadataFileKind::Adoc {
            if let Some((start_ln, end_ln)) = find_open_border_adoc_span(
                &lines,
                b5_line,
                total_lines.saturating_add(1),
                rules.adoc_ceiling_cols,
            ) {
                prof.has_140_frame = true;
                let span = &lines[start_ln.saturating_sub(1)..end_ln.min(lines.len())];
                prof.detected_vault_cols =
                    span.first().copied().map_or(rules.adoc_ceiling_cols, str::len);
                prof.is_open_border_doc = crate::core::is_tagged_open_border_adoc_open(
                    lines[start_ln.saturating_sub(1)],
                    rules.adoc_ceiling_cols,
                );
                let max_cols = if prof.is_open_border_doc {
                    rules.adoc_max_line_cols
                } else {
                    crate::core::effective_adoc_max_line_cols(text, rules)
                };
                prof.frame_geometry_errors = inspect_open_border_adoc_span(
                    span,
                    start_ln,
                    "BLOCK 5 (Closing Frame)",
                    rules.adoc_ceiling_cols,
                    max_cols,
                );
            } else {
                let lo = b5_line.saturating_sub(2);
                let hi = (b5_line + 1).min(lines.len());
                if let Some((idx, _)) = lines
                    .iter()
                    .enumerate()
                    .take(hi)
                    .skip(lo)
                    .find(|(_, l)| is_open_border_beam(l, rules.adoc_ceiling_cols))
                {
                    prof.has_140_frame = true;
                    prof.frame_geometry_errors.push((
                        idx + 1,
                        "Block 5 Open-Border Closing opens without closing `===...===` floor"
                            .into(),
                    ));
                }
            }
        } else if kind == MetadataFileKind::Md {
            if let Some((start_ln, end_ln)) = crate::core::find_open_border_md_span(
                &lines,
                b5_line,
                total_lines.saturating_add(1),
                rules.md_ceiling_cols,
            ) {
                prof.has_140_frame = true;
                prof.is_open_border_doc = true;
                let span = &lines[start_ln.saturating_sub(1)..end_ln.min(lines.len())];
                prof.detected_vault_cols =
                    span.first().copied().map_or(rules.md_ceiling_cols, str::len);
                prof.frame_geometry_errors =
                    crate::auditors::metadata::inspect_open_border_md_span(
                        span,
                        start_ln,
                        "BLOCK 5 (Closing Frame)",
                        rules.md_ceiling_cols,
                        rules.md_max_line_cols,
                    );
            } else if b5_line >= 1
                && b5_line <= lines.len()
                && crate::core::is_tagged_open_border_md_open(
                    lines[b5_line - 1],
                    rules.md_ceiling_cols,
                )
            {
                prof.has_140_frame = true;
                prof.is_open_border_doc = true;
                prof.frame_geometry_errors.push((
                    b5_line,
                    "Block 5 Open-Border Closing opens without closing HTML floor".into(),
                ));
            }
        }
    }

    if lines[..b5_idx].iter().any(|l| {
        let lower = l.to_ascii_lowercase();
        (lower.contains("@archetype") && lower.contains("skeleton"))
            || lower.contains("@closing_skeleton")
    }) {
        prof.has_skeleton_marker = true;
    }

    if let Some(b4_idx) = lines[..b5_idx]
        .iter()
        .rposition(|line| is_block_banner_line(line, "BLOCK 4:"))
    {
        for &raw_b4 in &lines[b4_idx..b5_idx] {
            if let Some(active_b4) = extract_active_closing_line(raw_b4, kind)
                && let Some((lhs, rhs)) = split_closing_kv(active_b4)
                && lhs == "t4_verdict"
            {
                let val = rhs.trim().trim_matches('"').to_string();
                if !val.is_empty() {
                    prof.block4_t4_verdict = Some(val);
                }
            } else if prof.block4_t4_verdict.is_none() {
                let clean_b4 = strip_metadata_line_decor(raw_b4, rules.vault_cols);
                if clean_b4.contains("PROOF_SHEET")
                    && let Some(val) = extract_comment_kv(&clean_b4, "T4_VERDICT")
                {
                    prof.block4_t4_verdict = Some(val);
                }
            }
        }
    }

    let cmake_module = (kind == MetadataFileKind::Cmake)
        .then(|| path.map(is_cmake_module_path))
        .flatten();
    let is_cpp_file = path
        .and_then(|p| p.extension())
        .and_then(|e| e.to_str())
        .is_some_and(|e| {
            matches!(
                e.to_ascii_lowercase().as_str(),
                "hpp" | "hh" | "hxx" | "cpp" | "cc" | "cxx"
            )
        });
    let block_slice = &lines[b5_idx..];
    let (h_subs, h_grps, h_errs) = audit_subsection_group_hierarchy('C', block_slice, b5_line);
    prof.subsections_found = h_subs;
    prof.groups_found = h_grps;
    prof.subroom_count = prof.subroom_count.max(prof.subsections_found.len());
    prof.frame_geometry_errors.extend(h_errs);
    scan_block5_slice(block_slice, b5_line, kind, is_cpp_file, rules, &mut prof);
    verify_closing_contract_consistency(kind, path, cmake_module, rules, &mut prof);
    prof
}

#[derive(Default)]
struct CBlock5State {
    in_block_comment: bool,
    saw_cpp_guard: bool,
    saw_close_brace: bool,
    brace_opens: usize,
    brace_closes: usize,
    saw_ready_fn: bool,
    saw_flight_card: bool,
    saw_cpp_module_id: bool,
    saw_raw_null: bool,
    saw_cpp_exception_or_rtti: bool,
}

#[derive(Default)]
struct RustBlock5State {
    block_depth: usize,
    saw_ready_fn: bool,
    saw_status_fn: bool,
    saw_flight_card: bool,
    saw_rust_leak: bool,
}

#[derive(Default)]
struct GoBlock5State {
    in_block_comment: bool,
    saw_ready_fn: bool,
    saw_status_fn: bool,
    saw_flight_card: bool,
    saw_go_leak: bool,
}

/// Scans Block 5 lines for countable `C.0 -> C.1..C.N` rooms, `Z`-markers,
/// flow/audience cues, all 4 `T4` switch positions, profiles, `baton_consumers`,
/// logical EOF guard closure, and Block 1..4 leak guards.
fn scan_block5_slice(
    block_slice: &[&str],
    b5_line: usize,
    kind: MetadataFileKind,
    is_cpp_file: bool,
    rules: &RuleSet,
    prof: &mut ClosingContractProfile,
) {
    let mut has_why = false;
    let mut has_everyday = false;
    let mut has_intermediate = false;
    let mut has_systems = false;
    let mut has_arrow = false;
    let mut flow_seen: BTreeSet<String> = BTreeSet::new();
    let mut last_room: usize = 0;
    let mut in_c0_box = false;
    let mut c_state = CBlock5State::default();
    let mut rust_state = RustBlock5State::default();
    let mut go_state = GoBlock5State::default();

    let mut in_baton_array = false;
    let mut baton_buf = String::new();
    let mut current_toml_section = String::new();

    for (rel_idx, &raw_line) in block_slice.iter().enumerate() {
        let line_no = b5_line + rel_idx;
        if kind == MetadataFileKind::Adoc && raw_line.trim() == "////" {
            last_room = 0;
            in_c0_box = false;
        }
        let is_open_seam = prof.is_open_border_doc
            && ((kind == MetadataFileKind::Adoc
                && crate::core::is_tagged_open_border_adoc_seam(raw_line, rules.adoc_ceiling_cols))
                || (kind == MetadataFileKind::Md
                    && crate::core::is_tagged_open_border_md_seam(
                        raw_line,
                        rules.md_ceiling_cols,
                    )));
        if is_open_seam && raw_line.contains(" end::") {
            in_c0_box = false;
        }
        let clean = strip_metadata_line_decor(raw_line, rules.vault_cols);
        parse_closing_contract_directives(raw_line, &clean, &mut prof.declared_contract);

        if prof.detected_vault_cols == rules.vault_cols
            && raw_line.ends_with("||                 ||")
        {
            prof.blank_gutter_lines += 1;
        }
        if clean.starts_with("+ - [ DOC:") || clean.starts_with("+---[ DOC:") {
            prof.has_detached_doc_box = true;
        }
        if clean.contains("DOC: WHAT")
            || clean.contains("DOC: WHY")
            || clean.contains("DOC: HOW")
        {
            prof.has_room_doc = true;
        }
        if clean.contains("---[ C.") {
            prof.subroom_count += 1;
        }
        if prof.observed_t4_state.is_none()
            && clean.contains("PROOF_CARD")
            && let Some(val) = extract_comment_kv(&clean, "T4_STATE")
        {
            prof.observed_t4_state = Some(val);
        }

        for z in ["Z=+1", "Z=0", "Z=-1"] {
            if contains_z_compact(raw_line, z) && !prof.z_markers_found.iter().any(|x| x == z) {
                prof.z_markers_found.push(z.to_string());
            }
        }

        if clean.starts_with("@scripture_third_key")
            || clean.starts_with("@scripture-third-key")
            || clean.contains("[SCRIPTURE:THIRD:KEY]")
            || clean.starts_with("scripture_third_key")
            || clean.starts_with("scripture-third-key")
        {
            prof.has_third_key = true;
        }
        if clean.starts_with("@scripture_web_echo")
            || clean.contains("[SCRIPTURE:WEB:ECHO]")
            || clean.starts_with("scripture_web_echo")
        {
            prof.has_web_echo = true;
        }
        let clean_low = clean.to_ascii_lowercase();
        if clean.contains("[OMITTED]")
            || clean.contains("[RESERVED]")
            || clean_low.contains("omit=")
        {
            prof.has_omitted_marker = true;
        }

        if prof.is_open_border_doc {
            if is_open_seam {
                detect_closing_room_and_markers(
                    &clean,
                    line_no,
                    &mut last_room,
                    &mut in_c0_box,
                    prof,
                );
            }
        } else {
            detect_closing_room_and_markers(
                &clean,
                line_no,
                &mut last_room,
                &mut in_c0_box,
                prof,
            );
        }

        let upper = clean.to_ascii_uppercase();
        if upper.contains("WHY") {
            has_why = true;
        }
        if upper.contains("EVERYDAY")
            || upper.contains("NON-PROGRAMMER")
            || upper.contains("LAYMAN")
            || upper.contains("PLAIN")
        {
            has_everyday = true;
        }
        if upper.contains("FOR INTERMEDIATE") || upper.contains("INTERMEDIATE:") {
            has_intermediate = true;
        }
        if upper.contains("SYSTEMS")
            || upper.contains("SENIOR")
            || upper.contains("CPI-SI")
            || upper.contains("ARCHITECT")
            || upper.contains("CONSUMER")
            || upper.contains("EXPERT")
            || upper.contains("ENGINEER")
        {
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
        if !clean_low.contains("@closing_contract") {
            if clean_low.contains("double_rail")
                || clean_low.contains("reverse_walk")
                || clean_low.contains("double_halt")
                || clean.contains("<--")
            {
                prof.has_double_rail_reverse_walk = true;
            }
            if clean_low.contains("triple_rail")
                || clean_low.contains("triple-rail")
                || clean_low.contains("<--body")
                || clean_low.contains("<-- body")
            {
                prof.has_triple_rail_reverse_walk = true;
            }
            if clean_low.contains("proof_sheet_ref")
                || clean_low.contains("audit.proof_sheet")
                || clean_low.contains("proof_sheet")
                || upper.contains("[PROOF]")
            {
                prof.has_proof_sheet_binding = true;
            }
            if matches!(
                kind,
                MetadataFileKind::Toml
                    | MetadataFileKind::Slate
                    | MetadataFileKind::Frame
                    | MetadataFileKind::Tablet
            ) && clean_low.contains("flight_card")
            {
                prof.observed_flight_card = true;
            }
        }
        if clean_low.contains("witness_proceed") {
            prof.observed_witness_states.insert("proceed");
        }
        if clean_low.contains("witness_await") {
            prof.observed_witness_states.insert("await");
        }
        if clean_low.contains("witness_rollback") {
            prof.observed_witness_states.insert("rollback");
        }
        if clean_low.contains("witness_halt") {
            prof.observed_witness_states.insert("halt");
        }
        if kind == MetadataFileKind::C {
            inspect_c_block5_line(raw_line, is_cpp_file, rules, &mut c_state, prof);
        } else if kind == MetadataFileKind::Rust {
            inspect_rust_block5_line(raw_line, &mut rust_state, prof);
        } else if kind == MetadataFileKind::Go {
            inspect_go_block5_line(raw_line, &mut go_state, prof);
        }

        if kind == MetadataFileKind::Frame
            && let Some(rest) = raw_line.trim().strip_prefix("+==[")
            && let Some(end) = rest.find(']')
        {
            let sec_low = rest[..end].trim().to_ascii_lowercase();
            current_toml_section = sec_low.clone();
            if sec_low == "closing" || sec_low.starts_with("closing.") {
                prof.has_closing_table = true;
            }
        }

        let Some(active) = extract_active_closing_line(raw_line, kind) else {
            continue;
        };
        if active.is_empty() {
            continue;
        }
        prof.has_content = true;
        if !prof.has_140_frame {
            prof.has_legacy_active_code = true;
        }

        let active_low = active.to_ascii_lowercase();
        if has_closing_block_leak(&active_low, kind) {
            prof.has_block_leakage = true;
        }
        scan_closing_profiles_and_state(
            active,
            &active_low,
            &mut current_toml_section,
            &mut in_baton_array,
            &mut baton_buf,
            prof,
        );
    }

    prof.has_dual_audience = has_why && has_everyday && has_systems;
    prof.has_tri_audience = has_why && has_everyday && has_intermediate && has_systems;
    prof.has_flow_gate = has_arrow
        && rules
            .closing_flow_markers
            .iter()
            .all(|m| flow_seen.contains(m));
    prof.observed_c_extern_c_close = c_state.saw_cpp_guard && c_state.saw_close_brace;
    prof.observed_c_readiness_probe = c_state.saw_ready_fn;
    prof.observed_cpp_namespace_close = c_state.brace_closes > c_state.brace_opens;
    prof.observed_cpp_module_id = c_state.saw_cpp_module_id;
    prof.observed_c_raw_null = c_state.saw_raw_null;
    prof.observed_cpp_exception_or_rtti = c_state.saw_cpp_exception_or_rtti;
    prof.observed_rust_readiness_probe = rust_state.saw_ready_fn && rust_state.saw_status_fn;
    prof.observed_go_readiness_probe = go_state.saw_ready_fn && go_state.saw_status_fn;
    if kind == MetadataFileKind::C {
        prof.observed_flight_card = c_state.saw_flight_card;
    } else if kind == MetadataFileKind::Rust {
        prof.observed_flight_card = rust_state.saw_flight_card;
    } else if kind == MetadataFileKind::Go {
        prof.observed_flight_card = go_state.saw_flight_card;
    }
    if kind == MetadataFileKind::Rust
        && rust_state.saw_rust_leak
        && (prof.has_140_frame
            || prof.declared_contract.get("no_leak").map(String::as_str) == Some("true"))
    {
        prof.has_block_leakage = true;
    }
    if kind == MetadataFileKind::Go
        && go_state.saw_go_leak
        && (prof.has_140_frame
            || prof.declared_contract.get("no_leak").map(String::as_str) == Some("true"))
    {
        prof.has_block_leakage = true;
    }
    if !prof.rooms_found.is_empty() {
        prof.has_content = true;
    }
}

/// Strips C/C++ string and character literals so brace and keyword scans stay literal-safe.
fn strip_c_string_and_char_literals(active: &str) -> String {
    let bytes = active.as_bytes();
    let mut out = String::with_capacity(bytes.len());
    let mut i = 0usize;
    let mut quote: Option<u8> = None;
    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            if b == b'\\' && i + 1 < bytes.len() {
                i += 2;
                continue;
            }
            if b == q {
                quote = None;
            }
            out.push(' ');
            i += 1;
        } else if b == b'"' || b == b'\'' {
            quote = Some(b);
            out.push(' ');
            i += 1;
        } else {
            out.push(b as char);
            i += 1;
        }
    }
    out
}

/// Returns `true` when `token` appears as a standalone C/C++ identifier inside `text`.
fn has_c_ident_token(text: &str, token: &str) -> bool {
    let bytes = text.as_bytes();
    let tlen = token.len();
    let mut start = 0usize;
    while let Some(rel) = text[start..].find(token) {
        let idx = start + rel;
        let prev_ok =
            idx == 0 || (!bytes[idx - 1].is_ascii_alphanumeric() && bytes[idx - 1] != b'_');
        let end = idx + tlen;
        let next_ok =
            end == bytes.len() || (!bytes[end].is_ascii_alphanumeric() && bytes[end] != b'_');
        if prev_ok && next_ok {
            return true;
        }
        start = idx + tlen;
    }
    false
}

/// Extracts `KEY=VALUE` from a pipe-delimited comment-framed `PROOF_SHEET` or `PROOF_CARD`.
fn extract_comment_kv(clean: &str, key_upper: &str) -> Option<String> {
    let tail = clean.split_once(':').map_or(clean, |(_, rhs)| rhs);
    for seg in tail.split('|') {
        if let Some((lhs, rhs)) = seg.trim().split_once('=')
            && lhs.trim().eq_ignore_ascii_case(key_upper)
        {
            let val = rhs.trim().trim_matches('"').to_string();
            if !val.is_empty() {
                return Some(val);
            }
        }
    }
    None
}

/// Inspects a C/C++ Block 5 line for leaked upstream items/DAR checks/allocs
/// and captures seal macros, header guard closure (`#endif`), `extern "C"`,
/// C++ namespace closure, readiness probes, raw `NULL`, and exception/RTTI leaks.
fn inspect_c_block5_line(
    raw_line: &str,
    is_cpp_file: bool,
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
    let unlit = strip_c_string_and_char_literals(active);
    st.brace_opens += unlit.bytes().filter(|&b| b == b'{').count();
    st.brace_closes += unlit.bytes().filter(|&b| b == b'}').count();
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
        || has_c_call_token(active, "OMNI_TRIPWIRE")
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
    if unlit.contains("is_ready(") || unlit.contains("_is_ready(") {
        st.saw_ready_fn = true;
    }
    if unlit.contains("flight_card(")
        || unlit.contains("_flight_card(")
        || unlit.contains("FlightCard")
    {
        st.saw_flight_card = true;
    }
    if unlit.contains("constexpr")
        && (unlit.contains("kModuleId")
            || unlit.contains("kHeaderId")
            || unlit.contains("kUnitId")
            || unlit.contains("_ID"))
    {
        st.saw_cpp_module_id = true;
    }
    if has_c_ident_token(&unlit, "NULL") {
        st.saw_raw_null = true;
    }
    if is_cpp_file
        && (has_c_ident_token(&unlit, "throw")
            || has_c_ident_token(&unlit, "try")
            || has_c_ident_token(&unlit, "catch")
            || has_c_ident_token(&unlit, "dynamic_cast")
            || has_c_ident_token(&unlit, "typeid"))
    {
        st.saw_cpp_exception_or_rtti = true;
    }
}

/// Inspects a Rust Block 5 line for leaked unit tests/asserts/heap allocs and
/// captures readiness probes (`is_*_ready`, `*_status`) and `pub const *_ID`.
fn inspect_rust_block5_line(
    raw_line: &str,
    st: &mut RustBlock5State,
    prof: &mut ClosingContractProfile,
) {
    let code = strip_rust_comments_on_line(raw_line, &mut st.block_depth);
    let active = code.trim();
    if active.is_empty() {
        return;
    }
    prof.has_content = true;
    if active.contains("#[test]")
        || active.contains("#[cfg(test)]")
        || active.contains("const _: () = assert!(")
    {
        st.saw_rust_leak = true;
    }
    if has_rust_heap_alloc(active) {
        prof.observed_has_heap_alloc = true;
    }
    if active.contains("fn is_") && active.contains("_ready(") {
        st.saw_ready_fn = true;
    }
    if active.contains("fn ") && active.contains("_status(") {
        st.saw_status_fn = true;
    }
    if active.contains("flight_card(") || active.contains("FlightCard") {
        st.saw_flight_card = true;
    }
    if active.contains("pub const ") && (active.contains("_MODULE_ID:") || active.contains("_ID:"))
    {
        prof.observed_rust_module_id = true;
    }
}

/// Inspects a Go Block 5 line for leaked test functions and captures readiness probes
/// (`Is*Ready`, `*Status*`) and `const *ModuleID` declarations.
fn inspect_go_block5_line(
    raw_line: &str,
    st: &mut GoBlock5State,
    prof: &mut ClosingContractProfile,
) {
    let code = strip_c_comments_on_line(raw_line, &mut st.in_block_comment);
    let active = code.trim();
    if active.is_empty() {
        return;
    }
    prof.has_content = true;
    if active.starts_with("func Test") || active.starts_with("func Benchmark") {
        st.saw_go_leak = true;
    }
    if (active.starts_with("func Is") || active.starts_with("func is"))
        && active.contains("Ready(")
    {
        st.saw_ready_fn = true;
    }
    if active.starts_with("func ") && active.contains("Status") && active.contains('(') {
        st.saw_status_fn = true;
    }
    if active.contains("FlightCard") || active.contains("flightCard(") {
        st.saw_flight_card = true;
    }
    if active.starts_with("const ")
        && (active.contains("ModuleID") || active.contains("_ID"))
    {
        prof.observed_go_module_id = true;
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
    let trimmed = raw_line
        .trim()
        .strip_suffix("-->")
        .unwrap_or(raw_line.trim())
        .trim();
    let html = trimmed.strip_prefix("<!-- ").unwrap_or("");
    let payload = clean
        .strip_prefix("@closing_contract+")
        .or_else(|| clean.strip_prefix("@closing_contract"))
        .or_else(|| trimmed.strip_prefix("# @closing_contract+"))
        .or_else(|| trimmed.strip_prefix("# @closing_contract"))
        .or_else(|| trimmed.strip_prefix("// @closing_contract+"))
        .or_else(|| trimmed.strip_prefix("// @closing_contract"))
        .or_else(|| trimmed.strip_prefix(": @closing_contract+"))
        .or_else(|| trimmed.strip_prefix(": @closing_contract"))
        .or_else(|| trimmed.strip_prefix("// :closing-contract:"))
        .or_else(|| html.strip_prefix(":closing-contract:"))
        .or_else(|| html.strip_prefix("@closing_contract:"));

    let Some(rest) = payload else {
        return;
    };
    let clean_tail = rest
        .trim()
        .trim_end_matches(':')
        .trim_end_matches('|')
        .trim();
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

fn extract_c_numbers(s: &str, accept_brackets: bool, accept_space: bool) -> Vec<usize> {
    let mut out = Vec::new();
    let bytes = s.as_bytes();
    let mut i = 0usize;
    while i + 2 < bytes.len() {
        if bytes[i] == b'C' && bytes[i + 1] == b'.' {
            let prev_ok = i == 0
                || (!bytes[i - 1].is_ascii_alphanumeric()
                    && bytes[i - 1] != b'.'
                    && bytes[i - 1] != b'/'
                    && bytes[i - 1] != b'_');
            let mut j = i + 2;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            if prev_ok && j > i + 2 {
                let is_range = j + 1 < bytes.len() && bytes[j] == b'.' && bytes[j + 1] == b'.';
                let next_ok = !is_range
                    && j < bytes.len()
                    && (bytes[j] == b':'
                        || bytes[j] == b')'
                        || (bytes[j] == b'`' && j + 1 < bytes.len() && bytes[j + 1] == b')')
                        || (accept_brackets && bytes[j] == b']')
                        || (accept_space && bytes[j] == b' '));
                if next_ok
                    && let Ok(n) = s[i + 2..j].parse::<usize>()
                    && n >= 1
                    && !out.contains(&n)
                {
                    out.push(n);
                }
            }
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

fn is_c0_header_line(clean: &str) -> bool {
    !clean.contains("BLOCK 5:")
        && !clean.contains("Level 2 ")
        && (clean.contains("C.0:") || clean.contains("[C.0]") || clean.contains("(C.0)"))
}

fn is_closing_box_boundary(clean: &str) -> bool {
    clean.starts_with("+===")
        || ((clean.starts_with("+---") || clean.starts_with("+-")) && !clean.contains('['))
}

/// Detects `C.0:` Closing Index and open-ended monotonic `C.1..C.N:` room declarations.
fn detect_closing_room_and_markers(
    clean: &str,
    line_no: usize,
    last_room: &mut usize,
    in_c0_box: &mut bool,
    prof: &mut ClosingContractProfile,
) {
    if is_c0_header_line(clean) {
        prof.has_closing_map = true;
        *in_c0_box = true;
        return;
    }
    if *in_c0_box {
        if is_closing_box_boundary(clean) {
            *in_c0_box = false;
        } else {
            for n in extract_c_numbers(clean, true, true) {
                if !prof.closing_index_rooms.contains(&n) {
                    prof.closing_index_rooms.push(n);
                }
            }
            return;
        }
    }
    if !clean.contains("BLOCK 5:") && !clean.contains("Level 2 ") {
        for n in extract_c_numbers(clean, false, false) {
            let tag = format!("C.{n}");
            if !prof.rooms_found.iter().any(|r| r == &tag) {
                prof.rooms_found.push(tag.clone());
                prof.room_numbers.push(n);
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
    }
    if clean.contains("CLOSING INDEX") || clean.contains("CLOSING MAP") {
        prof.has_closing_map = true;
    }
}

/// Extracts active code payload from a Block 5 line, ignoring pure comment prose.
fn extract_active_closing_line(raw_line: &str, kind: MetadataFileKind) -> Option<&str> {
    if matches!(kind, MetadataFileKind::Adoc | MetadataFileKind::Md) {
        return None;
    }
    if kind == MetadataFileKind::Tablet {
        if is_supported_vault_width(raw_line.len(), crate::core::SOVEREIGN_VAULT_COLS)
            && raw_line.starts_with("|| | ")
        {
            let p = vault_pillar_idx_for_width(raw_line.len());
            let r = vault_room_right_idx_for_width(raw_line.len());
            if raw_line.get(p..p + 2) == Some("||") {
                return Some(raw_line[4..r].trim());
            }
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
    if matches!(
        kind,
        MetadataFileKind::Rust | MetadataFileKind::C | MetadataFileKind::Go
    ) {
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
            || norm.starts_with("[package.metadata.audit.")
            || norm.starts_with("[[cmake.audit]]");
    }
    if kind == MetadataFileKind::Cmake {
        return trimmed.starts_with("project(")
            || trimmed.starts_with("include_guard(")
            || trimmed.starts_with("add_library(")
            || trimmed.starts_with("function(")
            || trimmed.starts_with("add_test(")
            || (trimmed.starts_with("omnicode_add_") && trimmed.contains("_probe("));
    }
    false
}

/// Tracks `[profile.*]`, `t4_state`, `role`, and `baton_consumers` array length in Block 5.
fn scan_closing_profiles_and_state(
    active: &str,
    active_low: &str,
    current_section: &mut String,
    in_baton_array: &mut bool,
    baton_buf: &mut String,
    prof: &mut ClosingContractProfile,
) {
    let norm: String = active_low.chars().filter(|c| !c.is_whitespace()).collect();
    let is_hdr = norm.starts_with('[') && norm.ends_with(']') && !norm.contains('=');
    let sec_clean = if is_hdr {
        norm.trim_matches(|c| c == '[' || c == ']')
    } else {
        ""
    };
    if sec_clean == "profile.dev" {
        prof.has_profile_dev = true;
    } else if sec_clean == "profile.release" {
        prof.has_profile_release = true;
    } else if sec_clean == "profile.bench" {
        prof.has_profile_bench = true;
    }
    if sec_clean == "closing" || sec_clean.starts_with("closing.") {
        prof.has_closing_table = true;
    }
    if sec_clean == "package.metadata.closing" || sec_clean.starts_with("package.metadata.closing.")
    {
        prof.has_pkg_closing_table = true;
    }
    if sec_clean == "term" {
        prof.has_cargo_term_table = true;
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

    if norm.starts_with('[') && norm.ends_with(']') && !norm.contains('=') {
        *current_section = norm.trim_matches(|c| c == '[' || c == ']').to_string();
    }

    let unwrapped = active
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .filter(|inner| inner.contains(":=") || inner.contains("=>"))
        .map_or(active, str::trim);
    for seg_outer in unwrapped.split("::") {
        for seg in seg_outer.split('|') {
            let seg_t = seg
                .trim()
                .trim_start_matches(['[', '<', '{', ' '])
                .trim_end_matches(['>', '}', ' ']);
            if let Some((lhs, rhs)) = split_closing_kv(seg_t) {
                if lhs == "t4_state" {
                    let clean = rhs
                        .trim()
                        .trim_end_matches(']')
                        .trim()
                        .trim_matches('"')
                        .to_string();
                    if !clean.is_empty() {
                        prof.observed_t4_state = Some(clean);
                    }
                } else if lhs == "role"
                    && matches!(
                        current_section.as_str(),
                        "closing.handoff" | "package.metadata.closing"
                    )
                {
                    let clean = rhs
                        .trim()
                        .trim_end_matches(']')
                        .trim()
                        .trim_matches('"')
                        .to_string();
                    if !clean.is_empty() {
                        prof.observed_closing_role = Some(clean);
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
    path: Option<&Path>,
    cmake_module: Option<bool>,
    rules: &RuleSet,
    prof: &mut ClosingContractProfile,
) {
    if prof.observed_cpp_exception_or_rtti {
        prof.contradictions.push(
            "C++ Block 5 violates -fno-exceptions/-fno-rtti discipline (throw/try/catch/RTTI)"
                .to_string(),
        );
    }
    if prof.declared_contract.is_empty() {
        return;
    }
    let path_ext = path
        .and_then(|p| p.extension())
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase);
    let is_v020_c = kind == MetadataFileKind::C
        && (prof.declared_contract.contains_key("schema_tier")
            || prof
                .declared_contract
                .get("class")
                .is_some_and(|c| c.contains('.')));
    let is_v020_rust = kind == MetadataFileKind::Rust
        && (prof.declared_contract.contains_key("schema_tier")
            || prof
                .declared_contract
                .get("class")
                .is_some_and(|c| c.contains('.')));
    let is_v020_go = kind == MetadataFileKind::Go
        && (prof.declared_contract.contains_key("schema_tier")
            || prof
                .declared_contract
                .get("class")
                .is_some_and(|c| c.contains('.')));
    for (k, v) in &prof.declared_contract {
        if v.is_empty() {
            prof.contradictions
                .push(format!("@closing_contract key '{k}' has empty value"));
            continue;
        }
        match k.as_str() {
            "archetype" => {
                if is_v020_c
                    && !rules.closing_c_archetypes.is_empty()
                    && !rules.closing_c_archetypes.iter().any(|a| a == v)
                {
                    prof.contradictions.push(format!(
                        "@closing_contract declares unknown v0.2.0 C/C++ archetype '{v}' \
                         (allowed: {:?})",
                        rules.closing_c_archetypes
                    ));
                }
                if is_v020_rust
                    && !rules.closing_rust_archetypes.is_empty()
                    && !rules.closing_rust_archetypes.iter().any(|a| a == v)
                {
                    prof.contradictions.push(format!(
                        "@closing_contract declares unknown v0.2.0 Rust archetype '{v}' \
                         (allowed: {:?})",
                        rules.closing_rust_archetypes
                    ));
                }
                if is_v020_go
                    && !rules.closing_go_archetypes.is_empty()
                    && !rules.closing_go_archetypes.iter().any(|a| a == v)
                {
                    prof.contradictions.push(format!(
                        "@closing_contract declares unknown v0.2.0 Go archetype '{v}' \
                         (allowed: {:?})",
                        rules.closing_go_archetypes
                    ));
                }
            }
            "lifecycle" => {
                if is_v020_c
                    && !rules.closing_c_lifecycles.is_empty()
                    && !rules.closing_c_lifecycles.iter().any(|l| l == v)
                {
                    prof.contradictions.push(format!(
                        "@closing_contract declares unknown v0.2.0 C/C++ lifecycle '{v}' \
                         (allowed: {:?})",
                        rules.closing_c_lifecycles
                    ));
                }
                if is_v020_rust
                    && !rules.closing_rust_lifecycles.is_empty()
                    && !rules.closing_rust_lifecycles.iter().any(|l| l == v)
                {
                    prof.contradictions.push(format!(
                        "@closing_contract declares unknown v0.2.0 Rust lifecycle '{v}' \
                         (allowed: {:?})",
                        rules.closing_rust_lifecycles
                    ));
                }
                if is_v020_go
                    && !rules.closing_go_lifecycles.is_empty()
                    && !rules.closing_go_lifecycles.iter().any(|l| l == v)
                {
                    prof.contradictions.push(format!(
                        "@closing_contract declares unknown v0.2.0 Go lifecycle '{v}' \
                         (allowed: {:?})",
                        rules.closing_go_lifecycles
                    ));
                }
            }
            "role" => {
                if let Some(ref obs) = prof.observed_closing_role
                    && obs != v
                {
                    prof.contradictions.push(format!(
                        "@closing_contract claims role={v} while closing table declares \
                         role=\"{obs}\""
                    ));
                }
                if is_v020_c
                    && !rules.closing_c_roles.is_empty()
                    && !rules.closing_c_roles.iter().any(|r| r == v)
                {
                    prof.contradictions.push(format!(
                        "@closing_contract declares unknown v0.2.0 C/C++ role '{v}' \
                         (allowed: {:?})",
                        rules.closing_c_roles
                    ));
                }
                if is_v020_rust
                    && !rules.closing_rust_roles.is_empty()
                    && !rules.closing_rust_roles.iter().any(|r| r == v)
                {
                    prof.contradictions.push(format!(
                        "@closing_contract declares unknown v0.2.0 Rust role '{v}' \
                         (allowed: {:?})",
                        rules.closing_rust_roles
                    ));
                }
                if is_v020_go
                    && !rules.closing_go_roles.is_empty()
                    && !rules.closing_go_roles.iter().any(|r| r == v)
                {
                    prof.contradictions.push(format!(
                        "@closing_contract declares unknown v0.2.0 Go role '{v}' \
                         (allowed: {:?})",
                        rules.closing_go_roles
                    ));
                }
            }
            "class" if kind == MetadataFileKind::Cmake => {
                const CMAKE_SUBS: &[&str] = &["orchestrator", "module"];
                match crate::core::split_class_and_subclass(v) {
                    Err(msg) => prof.contradictions.push(format!("@closing_contract {msg}")),
                    Ok((root, sub)) => {
                        if !rules.closing_cmake_classes.iter().any(|c| c == root) {
                            prof.contradictions.push(format!(
                                "@closing_contract declares unknown CMake class '{v}' \
                                 (allowed: {:?})",
                                rules.closing_cmake_classes
                            ));
                        } else if root == "cmake_closing" {
                            if let Some(s) = sub {
                                if !CMAKE_SUBS.contains(&s) {
                                    prof.contradictions.push(format!(
                                        "@closing_contract declares unknown CMake subclass '{s}' \
                                         (allowed: {CMAKE_SUBS:?})"
                                    ));
                                } else if cmake_module == Some(true) && s != "module" {
                                    prof.contradictions.push(format!(
                                        "@closing_contract declares class={v} on CMake module \
                                         (*.cmake); expected class=cmake_closing.module or \
                                         legacy class=cmake_module"
                                    ));
                                } else if cmake_module == Some(false) && s != "orchestrator" {
                                    prof.contradictions.push(format!(
                                        "@closing_contract declares class={v} on CMakeLists.txt; \
                                         expected class=cmake_closing.orchestrator or legacy \
                                         class=cmake_orchestrator"
                                    ));
                                }
                            }
                        } else if sub.is_some() {
                            prof.contradictions.push(format!(
                                "@closing_contract legacy class={v} cannot take subclass \
                                 (use class=cmake_closing.<orchestrator|module>)"
                            ));
                        } else if cmake_module == Some(true) && root != "cmake_module" {
                            prof.contradictions.push(format!(
                                "@closing_contract declares class={v} on CMake module (*.cmake); \
                                 expected class=cmake_closing.module or legacy class=cmake_module"
                            ));
                        } else if cmake_module == Some(false) && root != "cmake_orchestrator" {
                            prof.contradictions.push(format!(
                                "@closing_contract declares class={v} on CMakeLists.txt; \
                                 expected class=cmake_closing.orchestrator or legacy \
                                 class=cmake_orchestrator"
                            ));
                        }
                    }
                }
            }
            "class" if kind == MetadataFileKind::Slate => {
                let fname = path
                    .and_then(|p| p.file_name())
                    .and_then(|s| s.to_str())
                    .unwrap_or("");
                match crate::core::split_class_and_subclass(v) {
                    Err(msg) => prof.contradictions.push(format!("@closing_contract {msg}")),
                    Ok((root, sub)) => {
                        if rules.closing_slate_classes.iter().any(|c| c == root) {
                            if let Some(s) = sub {
                                if !rules.closing_slate_subclasses.iter().any(|c| c == s) {
                                    prof.contradictions.push(format!(
                                        "@closing_contract declares unknown Slate subclass '{s}' \
                                         (allowed: {:?})",
                                        rules.closing_slate_subclasses
                                    ));
                                } else if fname.eq_ignore_ascii_case("cargo.slate")
                                    && s != "cargo_manifest"
                                {
                                    prof.contradictions.push(format!(
                                        "@closing_contract class={v} conflicts with cargo.slate \
                                         (expected class=slate_closing.cargo_manifest)"
                                    ));
                                } else if fname.eq_ignore_ascii_case("config.slate")
                                    && s != "cargo_config"
                                {
                                    prof.contradictions.push(format!(
                                        "@closing_contract class={v} conflicts with config.slate \
                                         (expected class=slate_closing.cargo_config)"
                                    ));
                                } else if fname.eq_ignore_ascii_case("cmake.slate") && s != "cmake"
                                {
                                    prof.contradictions.push(format!(
                                        "@closing_contract class={v} conflicts with cmake.slate \
                                         (expected class=slate_closing.cmake)"
                                    ));
                                } else if s == "cargo_manifest" && !prof.has_pkg_closing_table {
                                    prof.contradictions.push(concat!(
                                        "@closing_contract claims ",
                                        "class=slate_closing.cargo_manifest ",
                                        "without [ [package.metadata.closing*] ]"
                                    ).to_string());
                                } else if s == "cargo_config"
                                    && !prof.has_cargo_term_table
                                    && !prof.has_closing_table
                                {
                                    prof.contradictions.push(
                                        "@closing_contract claims class=slate_closing.cargo_config \
                                         without [ [term] ] or [ [closing.*] ]"
                                            .to_string(),
                                    );
                                }
                            } else if !prof.has_closing_table
                                && !prof.has_pkg_closing_table
                                && !prof.has_cargo_term_table
                            {
                                prof.contradictions.push(
                                    "@closing_contract claims class=slate_closing without \
                                     closing/term slate tables"
                                        .to_string(),
                                );
                            }
                        } else if rules.closing_toml_classes.iter().any(|c| c == root) {
                            let allowed_subs = if root == "cargo_closing" {
                                &rules.closing_cargo_subclasses
                            } else {
                                &rules.closing_toml_subclasses
                            };
                            if let Some(s) = sub
                                && !allowed_subs.iter().any(|c| c == s)
                            {
                                prof.contradictions.push(format!(
                                    "@closing_contract declares unknown subclass '{s}' for \
                                     '{root}' (allowed: {allowed_subs:?})"
                                ));
                            } else if root == "toml_closing" && !prof.has_closing_table {
                                prof.contradictions.push(
                                    "@closing_contract claims class=toml_closing without \
                                     [closing.*] tables"
                                        .to_string(),
                                );
                            } else if root == "cargo_closing"
                                && !prof.has_pkg_closing_table
                                && !prof.has_cargo_term_table
                            {
                                prof.contradictions.push(
                                    "@closing_contract claims class=cargo_closing without \
                                     [package.metadata.closing*] or [term]"
                                        .to_string(),
                                );
                            }
                        } else {
                            prof.contradictions.push(format!(
                                "@closing_contract key 'class={v}' unsupported for Slate Closing"
                            ));
                        }
                    }
                }
            }
            "class" if kind == MetadataFileKind::Frame => {
                const FRAME_SUBS: &[&str] = &["track", "module", "house"];
                let fname = path
                    .and_then(|p| p.file_name())
                    .and_then(|s| s.to_str())
                    .unwrap_or("");
                match crate::core::split_class_and_subclass(v) {
                    Err(msg) => prof.contradictions.push(format!("@closing_contract {msg}")),
                    Ok((root, sub)) => {
                        if root == "frame_closing" {
                            if let Some(s) = sub {
                                if !FRAME_SUBS.contains(&s) {
                                    prof.contradictions.push(format!(
                                        "@closing_contract declares unknown Frame subclass '{s}' \
                                         (allowed: {FRAME_SUBS:?})"
                                    ));
                                } else if fname.eq_ignore_ascii_case("track.frame") && s != "track"
                                {
                                    prof.contradictions.push(format!(
                                        "@closing_contract class={v} conflicts with track.frame \
                                         (expected class=frame_closing.track)"
                                    ));
                                }
                            }
                            if !prof.has_closing_table {
                                prof.contradictions.push(
                                    "@closing_contract claims class=frame_closing without \
                                     +==[ closing.* ]==+ sections"
                                        .to_string(),
                                );
                            }
                        } else {
                            prof.contradictions.push(format!(
                                "@closing_contract key 'class={v}' unsupported for Frame Closing \
                                 (expected frame_closing.<track|module|house>)"
                            ));
                        }
                    }
                }
            }
            "class" if kind == MetadataFileKind::Tablet => {
                const TABLET_SUBS: &[&str] = &[
                    "abi",
                    "data",
                    "error_codes",
                    "profile",
                    "config",
                    "rules",
                    "rule",
                ];
                match crate::core::split_class_and_subclass(v) {
                    Err(msg) => prof.contradictions.push(format!("@closing_contract {msg}")),
                    Ok((root, sub)) => {
                        if root == "tablet_closing" {
                            if let Some(s) = sub
                                && !TABLET_SUBS.contains(&s)
                            {
                                prof.contradictions.push(format!(
                                    "@closing_contract declares unknown Tablet subclass '{s}' \
                                     (allowed: {TABLET_SUBS:?})"
                                ));
                            }
                        } else if root == "toml_closing" {
                            if let Some(s) = sub
                                && !rules.closing_toml_subclasses.iter().any(|c| c == s)
                            {
                                prof.contradictions.push(format!(
                                    "@closing_contract declares unknown legacy Tablet subclass \
                                     '{s}' (allowed: {:?})",
                                    rules.closing_toml_subclasses
                                ));
                            }
                        } else {
                            prof.contradictions.push(format!(
                                "@closing_contract key 'class={v}' unsupported for Tablet Closing \
                                 (expected tablet_closing.<subclass>)"
                            ));
                        }
                    }
                }
            }
            "class" if kind == MetadataFileKind::Toml => {
                let cargo_manifest = path.is_some_and(is_cargo_manifest_toml_path);
                let cargo_config = path.is_some_and(is_cargo_config_toml_path);
                let cargo_strict = cargo_manifest || cargo_config;
                let fname = path
                    .and_then(|p| p.file_name())
                    .and_then(|s| s.to_str())
                    .unwrap_or("");
                match crate::core::split_class_and_subclass(v) {
                    Err(msg) => prof.contradictions.push(format!("@closing_contract {msg}")),
                    Ok((root, sub)) => {
                        if !rules.closing_toml_classes.iter().any(|c| c == root) {
                            prof.contradictions.push(format!(
                                "@closing_contract key 'class={v}' unsupported for TOML Closing"
                            ));
                        } else if root == "toml_closing" {
                            if cargo_strict {
                                prof.contradictions.push(format!(
                                    "@closing_contract class={v} conflicts with Cargo-strict TOML \
                                     (expected class=cargo_closing.{})",
                                    if cargo_config { "config" } else { "manifest" }
                                ));
                            } else if let Some(s) = sub {
                                if !rules.closing_toml_subclasses.iter().any(|c| c == s) {
                                    prof.contradictions.push(format!(
                                        "@closing_contract declares unknown TOML subclass '{s}' \
                                         (allowed: {:?})",
                                        rules.closing_toml_subclasses
                                    ));
                                } else if fname.eq_ignore_ascii_case("track.toml") && s != "track" {
                                    prof.contradictions.push(format!(
                                        "@closing_contract class={v} conflicts with track.toml \
                                         (expected class=toml_closing.track)"
                                    ));
                                } else if fname.eq_ignore_ascii_case("scripture_hash_ledger.toml")
                                    && s != "ledger"
                                {
                                    prof.contradictions.push(format!(
                                        "@closing_contract class={v} conflicts with hash ledger \
                                         (expected class=toml_closing.ledger)"
                                    ));
                                }
                            }
                            if !prof.has_closing_table {
                                prof.contradictions.push(
                                    "@closing_contract claims class=toml_closing without \
                                     [closing.*] tables"
                                        .to_string(),
                                );
                            }
                        } else if root == "cargo_closing" {
                            if path.is_some() && !cargo_strict {
                                prof.contradictions.push(format!(
                                    "@closing_contract class={v} used on non-Cargo TOML \
                                     (expected class=toml_closing)"
                                ));
                            } else if let Some(s) = sub {
                                if !rules.closing_cargo_subclasses.iter().any(|c| c == s) {
                                    prof.contradictions.push(format!(
                                        "@closing_contract declares unknown Cargo subclass '{s}' \
                                         (allowed: {:?})",
                                        rules.closing_cargo_subclasses
                                    ));
                                } else if cargo_manifest && s != "manifest" {
                                    prof.contradictions.push(format!(
                                        "@closing_contract class={v} conflicts with Cargo.toml \
                                         (expected class=cargo_closing.manifest)"
                                    ));
                                } else if cargo_config && s != "config" {
                                    prof.contradictions.push(format!(
                                        "@closing_contract class={v} conflicts with \
                                         .cargo/config.toml (expected class=cargo_closing.config)"
                                    ));
                                } else if s == "manifest" && !prof.has_pkg_closing_table {
                                    prof.contradictions.push(
                                        "@closing_contract claims class=cargo_closing.manifest \
                                         without [package.metadata.closing*]"
                                            .to_string(),
                                    );
                                } else if s == "config" {
                                    if !prof.has_cargo_term_table {
                                        prof.contradictions.push(
                                            "@closing_contract claims class=cargo_closing.config \
                                             without [term]"
                                                .to_string(),
                                        );
                                    }
                                    if prof.has_pkg_closing_table {
                                        prof.contradictions.push(
                                            "@closing_contract class=cargo_closing.config forbids \
                                             [package.metadata.closing*] (keep C.2..C.3 [RESERVED])"
                                                .to_string(),
                                        );
                                    }
                                }
                            } else if !prof.has_pkg_closing_table && !prof.has_cargo_term_table {
                                prof.contradictions.push(
                                    "@closing_contract claims class=cargo_closing without \
                                     [package.metadata.closing*] or [term]"
                                        .to_string(),
                                );
                            }
                        }
                    }
                }
            }
            "class" if kind == MetadataFileKind::Makefile => {
                let is_fwd_file = path
                    .and_then(|p| p.file_name())
                    .and_then(|s| s.to_str())
                    .is_some_and(|n| n.to_ascii_lowercase().contains("forwarder"));
                match crate::core::split_class_and_subclass(v) {
                    Err(msg) => prof.contradictions.push(format!("@closing_contract {msg}")),
                    Ok((root, sub)) => {
                        if !rules.closing_makefile_classes.iter().any(|c| c == root) {
                            prof.contradictions.push(format!(
                                "@closing_contract declares unknown Makefile class '{v}' \
                                 (expected makefile_closing.<hub|forwarder>)"
                            ));
                        } else if root == "makefile_closing" {
                            if let Some(s) = sub {
                                if !rules.makefile_subclasses.iter().any(|c| c == s) {
                                    prof.contradictions.push(format!(
                                        "@closing_contract declares unknown Makefile subclass \
                                         '{s}' (allowed: {:?})",
                                        rules.makefile_subclasses
                                    ));
                                } else if is_fwd_file && s != "forwarder" {
                                    prof.contradictions.push(format!(
                                        "@closing_contract class={v} conflicts with forwarder \
                                         template (expected class=makefile_closing.forwarder)"
                                    ));
                                }
                            }
                        } else if sub.is_some() {
                            prof.contradictions.push(format!(
                                "@closing_contract legacy class={v} cannot take subclass \
                                 (use makefile_closing.<hub|forwarder>)"
                            ));
                        }
                    }
                }
            }
            "class" if kind == MetadataFileKind::C => {
                let fname_low = path
                    .and_then(|p| p.file_name())
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                let is_sub_orch_tmpl = fname_low.contains("_sub_orchestrator.");
                match crate::core::split_class_and_subclass(v) {
                    Err(msg) => prof.contradictions.push(format!("@closing_contract {msg}")),
                    Ok((root, sub)) => {
                        if !rules.closing_c_classes.iter().any(|c| c == root) {
                            prof.contradictions.push(format!(
                                "@closing_contract declares unknown C/C++ class '{v}' \
                                 (allowed: {:?})",
                                rules.closing_c_classes
                            ));
                        } else if root == "c_closing" {
                            if let Some(ref ext) = path_ext
                                && matches!(
                                    ext.as_str(),
                                    "hpp" | "hh" | "hxx" | "cpp" | "cc" | "cxx"
                                )
                            {
                                prof.contradictions.push(format!(
                                    "@closing_contract class={v} conflicts with .{ext} file \
                                     (expected class=cpp_closing.<subclass>)"
                                ));
                            } else if let Some(s) = sub {
                                if !rules.c_subclasses.iter().any(|c| c == s) {
                                    prof.contradictions.push(format!(
                                        "@closing_contract declares unknown C subclass '{s}' \
                                         (allowed: {:?})",
                                        rules.c_subclasses
                                    ));
                                } else if is_sub_orch_tmpl && s != "sub_orchestrator" {
                                    prof.contradictions.push(format!(
                                        "@closing_contract class={v} conflicts with \
                                         sub-orchestrator template (expected \
                                         class=c_closing.sub_orchestrator)"
                                    ));
                                } else if path_ext.as_deref() == Some("h")
                                    && !matches!(
                                        s,
                                        "base"
                                            | "header"
                                            | "sub_orchestrator"
                                            | "orchestrator"
                                            | "reader"
                                            | "abi"
                                    )
                                {
                                    prof.contradictions.push(format!(
                                        "@closing_contract declares class={v} on .h file \
                                         (expected base|header|sub_orchestrator|orchestrator|\
                                         reader|abi)"
                                    ));
                                } else if path_ext.as_deref() == Some("c")
                                    && !matches!(s, "unit" | "entry" | "probe")
                                {
                                    prof.contradictions.push(format!(
                                        "@closing_contract declares class={v} on .c file \
                                         (expected unit|entry|probe)"
                                    ));
                                }
                            }
                        } else if root == "cpp_closing" {
                            if let Some(ref ext) = path_ext
                                && matches!(ext.as_str(), "h" | "c")
                            {
                                prof.contradictions.push(format!(
                                    "@closing_contract class={v} conflicts with .{ext} file \
                                     (expected class=c_closing.<subclass>)"
                                ));
                            } else if let Some(s) = sub {
                                if !rules.c_subclasses.iter().any(|c| c == s) {
                                    prof.contradictions.push(format!(
                                        "@closing_contract declares unknown C++ subclass '{s}' \
                                         (allowed: {:?})",
                                        rules.c_subclasses
                                    ));
                                } else if is_sub_orch_tmpl && s != "sub_orchestrator" {
                                    prof.contradictions.push(format!(
                                        "@closing_contract class={v} conflicts with \
                                         sub-orchestrator template (expected \
                                         class=cpp_closing.sub_orchestrator)"
                                    ));
                                } else if matches!(
                                    path_ext.as_deref(),
                                    Some("hpp" | "hh" | "hxx")
                                ) && !matches!(
                                    s,
                                    "base"
                                        | "header"
                                        | "sub_orchestrator"
                                        | "orchestrator"
                                        | "reader"
                                        | "abi"
                                ) {
                                    prof.contradictions.push(format!(
                                        "@closing_contract declares class={v} on C++ header \
                                         (expected base|header|sub_orchestrator|orchestrator|\
                                         reader|abi)"
                                    ));
                                } else if matches!(
                                    path_ext.as_deref(),
                                    Some("cpp" | "cc" | "cxx")
                                ) && !matches!(s, "unit" | "entry" | "probe")
                                {
                                    prof.contradictions.push(format!(
                                        "@closing_contract declares class={v} on C++ unit \
                                         (expected unit|entry|probe)"
                                    ));
                                }
                            }
                        } else if sub.is_some() {
                            prof.contradictions.push(format!(
                                "@closing_contract legacy class={v} cannot take subclass \
                                 (use c_closing.<subclass> or cpp_closing.<subclass>)"
                            ));
                        } else if let Some(ref ext) = path_ext {
                            let allowed: &[&str] = match ext.as_str() {
                                "h" => &["c_header", "c_sub_orchestrator"],
                                "c" => &["c_unit", "c_probe"],
                                "hpp" | "hh" | "hxx" => &["cpp_header", "cpp_sub_orchestrator"],
                                "cpp" | "cc" | "cxx" => &["cpp_unit", "cpp_probe"],
                                _ => &[],
                            };
                            if !allowed.is_empty() && !allowed.contains(&root) {
                                prof.contradictions.push(format!(
                                    "@closing_contract declares class={v} on .{ext} file \
                                     (expected one of {allowed:?})"
                                ));
                            }
                        }
                    }
                }
            }
            "class" if kind == MetadataFileKind::Rust => {
                match crate::core::split_class_and_subclass(v) {
                    Err(msg) => prof.contradictions.push(format!("@closing_contract {msg}")),
                    Ok((root, sub)) => {
                        if !rules.closing_rust_classes.iter().any(|c| c == root) {
                            prof.contradictions.push(format!(
                                "@closing_contract declares unknown Rust class '{v}' \
                                 (allowed: {:?})",
                                rules.closing_rust_classes
                            ));
                        } else if root == "rust_closing" {
                            if let Some(s) = sub
                                && !rules.rust_subclasses.iter().any(|c| c == s)
                            {
                                prof.contradictions.push(format!(
                                    "@closing_contract declares unknown Rust subclass '{s}' \
                                     (allowed: {:?})",
                                    rules.rust_subclasses
                                ));
                            }
                        } else if sub.is_some() {
                            prof.contradictions.push(format!(
                                "@closing_contract legacy class={v} cannot take subclass \
                                 (use rust_closing.<subclass>)"
                            ));
                        }
                    }
                }
            }
            "class" if kind == MetadataFileKind::Go => {
                match crate::core::split_class_and_subclass(v) {
                    Err(msg) => prof.contradictions.push(format!("@closing_contract {msg}")),
                    Ok((root, sub)) => {
                        if !rules.closing_go_classes.iter().any(|c| c == root) {
                            prof.contradictions.push(format!(
                                "@closing_contract declares unknown Go class '{v}' \
                                 (allowed: {:?})",
                                rules.closing_go_classes
                            ));
                        } else if root == "go_closing" {
                            if let Some(s) = sub
                                && !rules.go_subclasses.iter().any(|c| c == s)
                            {
                                prof.contradictions.push(format!(
                                    "@closing_contract declares unknown Go subclass '{s}' \
                                     (allowed: {:?})",
                                    rules.go_subclasses
                                ));
                            }
                        } else if sub.is_some() {
                            prof.contradictions.push(format!(
                                "@closing_contract legacy class={v} cannot take subclass \
                                 (use go_closing.<subclass>)"
                            ));
                        }
                    }
                }
            }
            "no_leak" if v == "true" && prof.has_block_leakage => {
                prof.contradictions.push(
                    "@closing_contract claims no_leak=true while upstream items leaked into Block 5"
                        .to_string(),
                );
            }
            "third_key" if v == "true" && !prof.has_third_key => {
                prof.contradictions.push(
                    "@closing_contract claims third_key=true without @scripture_third_key"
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
            "profiles" if v == "dev+release+bench" => {
                if !prof.has_profile_dev || !prof.has_profile_release || !prof.has_profile_bench {
                    prof.contradictions.push(
                        "@closing_contract claims profiles=dev+release+bench without all three \
                         profiles"
                            .to_string(),
                    );
                }
            }
            "double_rail" if v == "true" && !prof.has_double_rail_reverse_walk => {
                prof.contradictions.push(
                    "@closing_contract claims double_rail=true without Double-Rail reverse-walk \
                     diagnostics"
                        .to_string(),
                );
            }
            "triple_rail" if v == "true" && !prof.has_triple_rail_reverse_walk => {
                prof.contradictions.push(
                    "@closing_contract claims triple_rail=true without Triple-Rail reverse-walk \
                     diagnostics (<--Body / triple_rail)"
                        .to_string(),
                );
            }
            "proof_bound" if v == "true" => {
                if !prof.has_proof_sheet_binding {
                    prof.contradictions.push(
                        "@closing_contract claims proof_bound=true without Proof Sheet binding \
                         in C.3"
                            .to_string(),
                    );
                }
                if prof.observed_t4_state.as_deref() == Some("+1:PROCEED")
                    && matches!(
                        prof.block4_t4_verdict.as_deref(),
                        Some("0:AWAIT" | "-1:ROLLBACK" | "NULL:HALT")
                    )
                {
                    prof.contradictions.push(format!(
                        "@closing_contract claims proof_bound=true & t4_state=+1:PROCEED while \
                         Block 4 t4_verdict is {}",
                        prof.block4_t4_verdict.as_deref().unwrap_or("unknown")
                    ));
                }
            }
            "commit_mode" => match v.as_str() {
                "pass_on" => {
                    if let Some(ref obs) = prof.observed_t4_state
                        && obs != "+1:PROCEED"
                    {
                        prof.contradictions.push(format!(
                            "@closing_contract claims commit_mode=pass_on while t4_state is {obs}"
                        ));
                    }
                    if prof.declared_contract.get("proof_bound").map(String::as_str) == Some("true")
                        && matches!(
                            prof.block4_t4_verdict.as_deref(),
                            Some("0:AWAIT" | "-1:ROLLBACK" | "NULL:HALT")
                        )
                    {
                        prof.contradictions.push(format!(
                            "@closing_contract claims commit_mode=pass_on over Block 4 \
                             t4_verdict={}",
                            prof.block4_t4_verdict.as_deref().unwrap_or("unknown")
                        ));
                    }
                }
                "rest" => {
                    if let Some(ref obs) = prof.observed_t4_state
                        && obs != "0:AWAIT"
                    {
                        prof.contradictions.push(format!(
                            "@closing_contract claims commit_mode=rest while t4_state is {obs}"
                        ));
                    }
                }
                "refused" => {
                    if let Some(ref obs) = prof.observed_t4_state
                        && obs != "-1:ROLLBACK"
                        && obs != "NULL:HALT"
                    {
                        prof.contradictions.push(format!(
                            "@closing_contract claims commit_mode=refused while t4_state is {obs}"
                        ));
                    }
                }
                _ => {
                    prof.contradictions.push(format!(
                        "@closing_contract key 'commit_mode={v}' must be pass_on|rest|refused"
                    ));
                }
            },
            "witness_states" => match v.parse::<usize>() {
                Ok(expected) if prof.observed_witness_states.len() < expected => {
                    prof.contradictions.push(format!(
                        "@closing_contract claims witness_states={expected}, observed {} ({:?})",
                        prof.observed_witness_states.len(),
                        prof.observed_witness_states
                    ));
                }
                Ok(_) => {}
                Err(_) => prof.contradictions.push(format!(
                    "@closing_contract key 'witness_states={v}' is not an unsigned integer"
                )),
            },
            "baton_consumers" => match v.parse::<usize>() {
                Ok(expected)
                    if matches!(
                        kind,
                        MetadataFileKind::Toml
                            | MetadataFileKind::Slate
                            | MetadataFileKind::Frame
                            | MetadataFileKind::Tablet
                    ) =>
                {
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
            "t4_state"
                if matches!(
                    kind,
                    MetadataFileKind::Toml
                        | MetadataFileKind::Slate
                        | MetadataFileKind::Frame
                        | MetadataFileKind::Tablet
                ) =>
            {
                if prof.observed_t4_state.as_deref() != Some(v.as_str()) {
                    prof.contradictions.push(format!(
                        "@closing_contract claims t4_state={v}, observed {:?}",
                        prof.observed_t4_state
                    ));
                }
            }
            "t4_state" if kind == MetadataFileKind::C => {
                if let Some(ref obs) = prof.observed_t4_state
                    && obs != v
                {
                    prof.contradictions.push(format!(
                        "@closing_contract claims t4_state={v}, observed {obs}"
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
            "namespace_close"
                if v == "true"
                    && kind == MetadataFileKind::C
                    && !prof.observed_cpp_namespace_close =>
            {
                prof.contradictions.push(
                    "@closing_contract claims namespace_close=true without unmatched closing `}`"
                        .to_string(),
                );
            }
            "omni_null"
                if v == "true" && kind == MetadataFileKind::C && prof.observed_c_raw_null =>
            {
                prof.contradictions.push(
                    "@closing_contract claims omni_null=true while raw `NULL` appeared in Block 5"
                        .to_string(),
                );
            }
            "zero_heap" if v == "true" && prof.observed_has_heap_alloc => {
                prof.contradictions.push(
                    "@closing_contract claims zero_heap=true while heap allocator appeared"
                        .to_string(),
                );
            }
            "readiness_probe"
                if v == "true"
                    && ((kind == MetadataFileKind::C && !prof.observed_c_readiness_probe)
                        || (kind == MetadataFileKind::Rust && !prof.observed_rust_readiness_probe)
                        || (kind == MetadataFileKind::Go && !prof.observed_go_readiness_probe)) =>
            {
                prof.contradictions.push(
                    "@closing_contract claims readiness_probe=true without Ready/Status probes"
                        .to_string(),
                );
            }
            "flight_card" if v == "true" && !prof.observed_flight_card => {
                prof.contradictions.push(
                    "@closing_contract claims flight_card=true without active Block 5 \
                     flight_card synthesis"
                        .to_string(),
                );
            }
            "module_id"
                if v == "true"
                    && ((kind == MetadataFileKind::C
                        && !prof.observed_cpp_module_id
                        && !prof.observed_c_seal_macro)
                        || (kind == MetadataFileKind::Rust && !prof.observed_rust_module_id)
                        || (kind == MetadataFileKind::Go && !prof.observed_go_module_id)) =>
            {
                prof.contradictions.push(
                    "@closing_contract claims module_id=true without ModuleID / *_ID const"
                        .to_string(),
                );
            }
            "audience" => {
                if v == "tri" && !prof.has_tri_audience {
                    prof.contradictions.push(
                        "@closing_contract claims audience=tri without WHY + Everyday + \
                         Intermediate + Senior/Systems prose in Block 5"
                            .to_string(),
                    );
                } else if !matches!(v.as_str(), "dual" | "tri") {
                    prof.contradictions.push(format!(
                        "@closing_contract declares unknown audience='{v}' (expected dual|tri)"
                    ));
                }
            }
            "schema_tier" if !crate::core::is_valid_schema_tier(v) => {
                prof.contradictions.push(format!(
                    "@closing_contract declares unknown schema_tier='{v}' \
                     (minimum|standard|extended|template_schema)"
                ));
            }
            "subsections" => match v.parse::<usize>() {
                Ok(expected) if expected != prof.subsections_found.len() => {
                    prof.contradictions.push(format!(
                        "@closing_contract claims subsections={expected} while Block 5 \
                         declares {}",
                        prof.subsections_found.len()
                    ));
                }
                Err(_) => prof.contradictions.push(format!(
                    "@closing_contract key 'subsections={v}' is not a valid uint"
                )),
                _ => {}
            },
            "groups" => match v.parse::<usize>() {
                Ok(expected) if expected != prof.groups_found.len() => {
                    prof.contradictions.push(format!(
                        "@closing_contract claims groups={expected} while Block 5 declares {}",
                        prof.groups_found.len()
                    ));
                }
                Err(_) => prof.contradictions.push(format!(
                    "@closing_contract key 'groups={v}' is not a valid uint"
                )),
                _ => {}
            },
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
    audit_closing_scoped(path, text, kind, rules, AuditScope::WholeFile, report)
}

/// Audits Block 5 Closing Output Port with explicit whole-file vs block-unit [`AuditScope`].
pub fn audit_closing_scoped(
    path: &Path,
    text: &str,
    kind: MetadataFileKind,
    rules: &RuleSet,
    _scope: AuditScope,
    report: &mut CheckReport,
) -> ClosingAssessment {
    let profile = extract_closing_profile_inner(Some(path), text, kind, rules);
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

    let enforce_guard = !matches!(kind, MetadataFileKind::Adoc | MetadataFileKind::Md);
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

    let open_ceiling_cols = if kind == MetadataFileKind::Md {
        rules.md_ceiling_cols
    } else {
        rules.adoc_ceiling_cols
    };
    let is_matched_open_border =
        profile.is_open_border_doc && profile.detected_vault_cols == open_ceiling_cols;
    if kind.supports_vault_140() && rules.closing_require_frame_140 && !profile.has_140_frame {
        gaps.push(format!(
            "frame-{} (missing {}-col Block 5 Closing Frame)",
            rules.vault_cols, rules.vault_cols
        ));
    } else if kind.supports_vault_140()
        && rules.closing_require_frame_140
        && profile.has_140_frame
        && !is_matched_open_border
        && profile.detected_vault_cols != 0
        && profile.detected_vault_cols != rules.vault_cols
    {
        gaps.push(format!(
            "frame-{} (transitional {}-col hull; upgrade to Option A {}+1 LF = {} B)",
            rules.vault_cols,
            profile.detected_vault_cols,
            rules.vault_cols,
            rules.vault_cols + 1
        ));
    }

    if rules.closing_require_closing_map && !profile.has_closing_map {
        gaps.push("closing-map (missing C.0: Closing Index)".to_string());
    }
    if rules.closing_require_non_empty && (profile.rooms_found.is_empty() || !profile.has_content) {
        gaps.push("rooms-content (missing C.1..C.K chambers or Closing body)".to_string());
    }
    if !profile.is_open_border_doc && rules.closing_require_flow_gate && !profile.has_flow_gate {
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
    if !profile.has_third_key
        && (profile.has_web_echo || profile.declared_contract.contains_key("web_echo"))
    {
        gaps.push(
            "legacy:block5-web-echo (upgrade @scripture_web_echo + web_echo=true to \
             @scripture_third_key + third_key=true)"
                .to_string(),
        );
    }
    if profile.detected_vault_cols == rules.vault_cols && profile.blank_gutter_lines > 0 {
        gaps.push(format!(
            "blank-gutter ({} empty Option A right-rail lines inside Block 5)",
            profile.blank_gutter_lines
        ));
    }
    if profile.has_detached_doc_box {
        gaps.push(
            "detached-doc (upgrade standalone `+ - [ DOC:` box to room-welded `DOC:` lines)"
                .to_string(),
        );
    }
    if matches!(
        kind,
        MetadataFileKind::Toml
            | MetadataFileKind::Cmake
            | MetadataFileKind::Makefile
            | MetadataFileKind::C
            | MetadataFileKind::Rust
            | MetadataFileKind::Go
    ) && profile.detected_vault_cols == rules.vault_cols
    {
        if !profile.declared_contract.contains_key("class") {
            gaps.push("closing-class (missing class=... in @closing_contract)".to_string());
        }
        if !profile.has_proof_sheet_binding {
            gaps.push(
                "proof-card (missing PROOF_CARD / proof_sheet_ref binding in Block 5)".to_string(),
            );
        }
        if profile.observed_witness_states.len() < 4 {
            gaps.push(format!(
                "witness-states (missing 4 witness_proceed..witness_halt statements, found {})",
                profile.observed_witness_states.len()
            ));
        }
        if matches!(
            kind,
            MetadataFileKind::Cmake
                | MetadataFileKind::Makefile
                | MetadataFileKind::C
                | MetadataFileKind::Rust
                | MetadataFileKind::Go
        ) {
            if !profile.has_room_doc {
                gaps.push("room-doc (missing room-welded DOC: WHAT/WHY/HOW lines)".to_string());
            }
            if profile.subroom_count == 0 {
                gaps.push(
                    "minimal:closing-subrooms (missing C.x.y sub-room dividers)".to_string(),
                );
            }
        }
        if kind == MetadataFileKind::C {
            let is_pure_types = matches!(
                profile.declared_contract.get("archetype").map(String::as_str),
                Some("pure_types" | "documentation")
            );
            let cls = profile
                .declared_contract
                .get("class")
                .map(String::as_str)
                .unwrap_or("");
            if !is_pure_types {
                if profile.declared_contract.get("double_rail").map(String::as_str) != Some("true")
                {
                    gaps.push(
                        "minimal:double-rail (declare double_rail=true Macro CPI- <-> Micro -SI \
                         for +1:STANDARD)"
                            .to_string(),
                    );
                }
                if matches!(
                    cls,
                    "c_header"
                        | "c_sub_orchestrator"
                        | "cpp_header"
                        | "cpp_sub_orchestrator"
                        | "c_closing.base"
                        | "c_closing.header"
                        | "c_closing.sub_orchestrator"
                        | "c_closing.orchestrator"
                        | "c_closing.reader"
                        | "c_closing.abi"
                        | "cpp_closing.base"
                        | "cpp_closing.header"
                        | "cpp_closing.sub_orchestrator"
                        | "cpp_closing.orchestrator"
                        | "cpp_closing.reader"
                        | "cpp_closing.abi"
                ) && profile.declared_contract.get("flight_card").map(String::as_str)
                    != Some("true")
                {
                    gaps.push(
                        "minimal:flight-card (declare flight_card=true + stack POD Flight Card \
                         in C.1 for +1:STANDARD)"
                            .to_string(),
                    );
                }
            }
        }
    }
    if !hard_failed
        && matches!(
            kind,
            MetadataFileKind::Toml
                | MetadataFileKind::Slate
                | MetadataFileKind::Frame
                | MetadataFileKind::Tablet
                | MetadataFileKind::Cmake
                | MetadataFileKind::Makefile
                | MetadataFileKind::C
                | MetadataFileKind::Rust
                | MetadataFileKind::Go
        )
        && profile.has_140_frame
    {
        if let Some(cls) = profile.declared_contract.get("class").map(String::as_str) {
            if kind == MetadataFileKind::Tablet && !cls.starts_with("tablet_closing.") {
                gaps.push(format!(
                    "legacy:v0.2-tablet-class (upgrade class={cls} to tablet_closing.<subclass>)"
                ));
            } else if kind == MetadataFileKind::Makefile && !cls.starts_with("makefile_closing.") {
                gaps.push(format!(
                    "legacy:v0.2-makefile-class (upgrade class={cls} to \
                     makefile_closing.<hub|forwarder>)"
                ));
            } else if !cls.contains('.') {
                gaps.push(format!(
                    "legacy:v0.2-subclass (upgrade bare class={cls} to dotted <root>.<subclass>)"
                ));
            }
        } else if matches!(
            kind,
            MetadataFileKind::Slate | MetadataFileKind::Frame | MetadataFileKind::Tablet
        ) {
            gaps.push(
                "legacy:v0.2-subclass (declare dotted class=<root>.<subclass> in \
                 @closing_contract)"
                    .to_string(),
            );
        }
        let schema_tier = profile
            .declared_contract
            .get("schema_tier")
            .map(|v| v.to_ascii_lowercase());
        match schema_tier.as_deref() {
            None => gaps.push(
                "legacy:v0.2-schema-tier (declare schema_tier=minimum|standard|extended \
                 in @closing_contract)"
                    .to_string(),
            ),
            Some("minimum") => gaps.push(
                "minimal:schema-tier-minimum (explicit v0.2.0 minimum schema tier)".to_string(),
            ),
            Some(_) => {}
        }
        let audience = profile
            .declared_contract
            .get("audience")
            .map(|v| v.to_ascii_lowercase());
        if schema_tier.as_deref() != Some("minimum")
            && (audience.as_deref() != Some("tri") || !profile.has_tri_audience)
        {
            gaps.push(
                "legacy:v0.2-tri-audience (upgrade Block 5 WHY & @closing_contract to \
                 audience=tri)"
                    .to_string(),
            );
        }
        if kind == MetadataFileKind::Tablet && schema_tier.as_deref() != Some("minimum") {
            if !profile.has_proof_sheet_binding {
                gaps.push(
                    "legacy:v0.2-proof-card (upgrade Block 5 to include PROOF_CARD / \
                     proof_sheet_ref)"
                        .to_string(),
                );
            }
            if profile.observed_witness_states.len() < 4 {
                gaps.push(format!(
                    "legacy:v0.2-witness-states (upgrade Block 5 to 4 \
                     witness_proceed..witness_halt statements, found {})",
                    profile.observed_witness_states.len()
                ));
            }
        }
    }

    let is_transitional_140 = profile.has_140_frame
        && !is_matched_open_border
        && profile.detected_vault_cols != 0
        && profile.detected_vault_cols != rules.vault_cols;
    let has_legacy_gap = gaps.iter().any(|g| g.starts_with("legacy:"));
    let has_non_minimal_gap = gaps.iter().any(|g| !g.starts_with("minimal:"));
    let is_legacy_rev5 = !profile.has_skeleton_marker
        && (profile.has_legacy_active_code
            || has_legacy_gap
            || (profile.has_140_frame && has_non_minimal_gap));

    let tier = if hard_failed {
        ClosingTier::Misaligned
    } else if gaps.is_empty() {
        ClosingTier::Standard
    } else if !rules.closing_allow_minimal_skeleton || is_transitional_140 || is_legacy_rev5 {
        ClosingTier::AlignedOutdated
    } else {
        ClosingTier::Minimal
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

/// Executes O(1) in-memory verification of Block 5 Quad-State T4 classification
/// (`+1:STANDARD`, `0:MINIMAL`, `-1:OUTDATED`, `NULL:ERROR`) and `@closing_contract`
/// contradiction catching.
///
/// # Errors
/// Returns a static diagnostic string if classification or honesty gates drift.
pub fn closing_self_audit() -> Result<(), &'static str> {
    let rules = RuleSet::builtin_rev5();
    let skeleton = "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n";
    let mut r_skel = CheckReport::default();
    let a_skel = audit_closing_with_rules(
        Path::new("skel.toml"),
        skeleton,
        MetadataFileKind::Toml,
        &rules,
        &mut r_skel,
    );
    if a_skel.tier != ClosingTier::Minimal || r_skel.error_count() != 0 {
        return Err("closing self-audit failed: clean skeleton did not yield 0:MINIMAL");
    }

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
        return Err("closing self-audit failed: clean legacy did not yield -1:OUTDATED");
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
            format!("# || {left:<117}|| {right:<16}||")
        }
        fn row_code(code: &str, right: &str) -> String {
            format!("{code:<118}# | || {right:<16}||")
        }
        let cap = format!("# +{}+{}+", "=".repeat(119), "=".repeat(19));
        let box_bot = format!("+{}+", "-".repeat(114));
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
                    "-".repeat(61)
                ),
                "Z=0 | [C.0]",
            ),
            row_hull(
                &format!(
                    "| {:<113}|",
                    "WHY Everyday: Fires output port. WHY Systems: 4 T4 positions & consumers."
                ),
                "Z=-1 | WHY",
            ),
            row_hull(
                &format!(
                    "| {:<113}|",
                    "For Intermediate Developers: Maps [profile.*] & [closing.*] to 4 exits."
                ),
                "Z=-1 | MID",
            ),
            row_hull(
                &format!(
                    "| {:<113}|",
                    "[C.1] Output Profiles | [C.2] 4 T4 Positions | [C.3] Handoff & 3RD KEY"
                ),
                "Z=-1 | MAP",
            ),
            row_hull(
                &format!(
                    "| {:<113}|",
                    "@closing_contract archetype=cargo | profiles=dev+release | baton_consumers=2"
                ),
                "Z=-1 | CONTRACT",
            ),
            row_hull(
                &format!(
                    "| {:<113}|",
                    concat!(
                        "@closing_contract+ t4_state=0:AWAIT | t4_positions=4 | ",
                        "third_key=true | no_leak=true"
                    )
                ),
                "Z=-1 | CONTRACT+",
            ),
            row_hull(
                &format!(
                    "| {:<113}|",
                    concat!(
                        "@closing_contract+ class=toml_closing.data | proof_bound=true | ",
                        "witness_states=4"
                    )
                ),
                "Z=-1 | CONTRACT2",
            ),
            row_hull(
                &format!(
                    "| {:<113}|",
                    "@closing_contract+ audience=tri | schema_tier=standard"
                ),
                "Z=-1 | CONTRACT3",
            ),
            row_hull(&box_bot, "Z=0 | [/C.0]"),
            row_hull(
                &format!("+---[ C.1: COMPILER OUTPUT PROFILES ] {}+", "-".repeat(75)),
                "Z=0 | C.1: PORT",
            ),
            row_code("[profile.dev]", "Z=+1 | DEV"),
            row_code("[profile.release]", "Z=+1 | RELEASE"),
            row_hull(&box_bot, "Z=0 | [/C.1]"),
            row_hull(
                &format!("+---[ C.2: QUAD-STATE T4 POSITIONS ] {}+", "-".repeat(76)),
                "Z=0 | C.2: T4",
            ),
            row_code("[closing.positions]", "Z=0 | SWITCH"),
            row_code(
                "proceed_pos1 = \"+1:PROCEED -> all gates clear\"",
                "Z=+1 | +1 OK",
            ),
            row_code(
                "await_0 = \"0:AWAIT -> standby equilibrium\"",
                "Z=0 |  0 AWAIT",
            ),
            row_code(
                "rollback_neg1 = \"-1:ROLLBACK -> brake before halt\"",
                "Z=-1 | -1 BRAKE",
            ),
            row_code(
                "halt_null = \"NULL:HALT -> lock for inspection\"",
                "Z=-1 | NULL HALT",
            ),
            row_hull(&box_bot, "Z=0 | [/C.2]"),
            row_hull(
                &format!("+---[ C.3: HANDOFF & 3RD KEY ] {}+", "-".repeat(82)),
                "Z=0 | C.3: SEAL",
            ),
            row_code("[closing.handoff]", "Z=0 | HANDOFF"),
            row_code("t4_state = \"0:AWAIT\"", "Z=0 | STATE"),
            row_code("proof_sheet_ref = \"Block 4 A.5\"", "Z=0 | PROOF"),
            row_code(
                "baton_consumers = [\"track_1\", \"track_4\"]",
                "Z=0 | BATON",
            ),
            row_hull(
                &format!(
                    "| {:<113}|",
                    "- witness_proceed | - witness_await | - witness_rollback | - witness_halt"
                ),
                "Z=-1 | WITNESS",
            ),
            row_hull(
                &format!(
                    "| {:<113}|",
                    "@scripture_third_key 1 Thessalonians 5:21 (open:WEB) [C121.209]"
                ),
                "Z=-1 | 3RD KEY",
            ),
            row_hull(&box_bot, "Z=0 | [/C.3]"),
            cap,
        ]
        .join("\n")
    }

    fn sample_standard_c_closing_header() -> String {
        fn row_hull(left: &str, right: &str) -> String {
            format!("// || {left:<116}|| {right:<16}||")
        }
        fn row_code(code: &str, right: &str) -> String {
            format!("{code:<117}// | || {right:<16}||")
        }
        let cap = format!("// +{}+{}+", "=".repeat(118), "=".repeat(19));
        let box_bot = format!("+{}+", "-".repeat(113));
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
                    "-".repeat(60)
                ),
                "Z=0 | [C.0]",
            ),
            row_hull(
                &format!(
                    "| {:<112}|",
                    concat!(
                        "WHY Everyday: Closes header bus cleanly. ",
                        "Intermediate: Flight Card. Systems: 4 T4 switches."
                    )
                ),
                "Z=-1 | WHY",
            ),
            row_hull(
                &format!(
                    "| {:<112}|",
                    "[C.1] Seal | [C.2] T4 Switch | [C.3] Extern C | [C.4] 3RD KEY"
                ),
                "Z=-1 | MAP",
            ),
            row_hull(
                &format!(
                    "| {:<112}|",
                    concat!(
                        "@closing_contract class=c_closing.header|archetype=c_closing_port|",
                        "seal_macro=true|guard_close=true"
                    )
                ),
                "Z=-1 | CONTRACT",
            ),
            row_hull(
                &format!(
                    "| {:<112}|",
                    concat!(
                        "@closing_contract+ extern_c_close=true|t4_positions=4|",
                        "double_rail=true|triple_rail=true|proof_bound=true"
                    )
                ),
                "Z=-1 | CONTRACT+",
            ),
            row_hull(
                &format!(
                    "| {:<112}|",
                    concat!(
                        "@closing_contract+ flight_card=true|witness_states=4|",
                        "third_key=true|zero_heap=true|no_leak=true"
                    )
                ),
                "Z=-1 | CONTRACT2",
            ),
            row_hull(
                &format!("| {:<112}|", "@closing_contract+ audience=tri|schema_tier=standard"),
                "Z=-1 | CONTRACT3",
            ),
            row_hull(&box_bot, "Z=0 | [/C.0]"),
            row_hull(
                &format!("+---[ C.1: SEAL MACRO ] {}+", "-".repeat(89)),
                "Z=0 | C.1: SEAL",
            ),
            row_hull(
                &format!("| {:<112}|", "DOC: WHAT - Emits Flight Card & canonical seal macro."),
                "Z=0 | DOC_WHAT",
            ),
            row_hull(
                &format!("| {:<112}|", "DOC: WHY  - Gates header readiness cleanly on stack."),
                "Z=0 | DOC_WHY",
            ),
            row_hull(
                &format!("| {:<112}|", "DOC: HOW  - Declares flight_card & OMNI_TEST_HEADER_ID."),
                "Z=0 | DOC_HOW",
            ),
            row_hull(
                &format!("| ---[ C.1.1: Flight Card & Seal Macro ]{} |", "-".repeat(72)),
                "[C.1.1] EXEC",
            ),
            row_code("int omni_test_flight_card(void);", "Z=0 | FC"),
            row_code(
                "#define OMNI_TEST_HEADER_ID \"omnicode.track0.test.h\"",
                "Z=+1 | ID",
            ),
            row_hull(&box_bot, "Z=0 | [/C.1]"),
            row_hull(
                &format!("+---[ C.2: T4 SWITCH ] {}+", "-".repeat(90)),
                "Z=0 | C.2: T4",
            ),
            row_hull(
                &format!(
                    "| {:<112}|",
                    concat!(
                        "+1:PROCEED | 0:AWAIT | -1:ROLLBACK | NULL:HALT ",
                        "(double_rail | Closing<--Audit<--Body)"
                    )
                ),
                "Z=-1 | SWITCH",
            ),
            row_hull(
                &format!(
                    "| {:<112}|",
                    "PROOF_CARD: PROOF_SHEET_REF=Block 4 A.5 | T4_STATE=+1:PROCEED"
                ),
                "Z=0 | PROOF",
            ),
            row_hull(&box_bot, "Z=0 | [/C.2]"),
            row_hull(
                &format!("+---[ C.3: EXTERN C CLOSURE ] {}+", "-".repeat(83)),
                "Z=0 | C.3: CPP",
            ),
            row_code("#ifdef __cplusplus", "Z=0 | CPP"),
            row_code("}", "Z=0 | CPP_END"),
            row_code("#endif", "Z=0 | ENDIF"),
            row_hull(&box_bot, "Z=0 | [/C.3]"),
            row_hull(
                &format!("+---[ C.4: SCRIPTURE 3RD KEY ] {}+", "-".repeat(82)),
                "Z=0 | C.4: 3RD",
            ),
            row_hull(
                &format!(
                    "| {:<112}|",
                    "- witness_proceed | - witness_await | - witness_rollback | - witness_halt"
                ),
                "Z=-1 | WITNESS",
            ),
            row_hull(
                &format!(
                    "| {:<112}|",
                    "@scripture_third_key Leviticus 19:35 (open:WEB) [C14.129]"
                ),
                "Z=-1 | 3RD",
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
        assert!(a.profile.has_third_key);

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
        assert_eq!(ac.profile.room_numbers, vec![1, 2, 3, 4]);

        let c_eof_guard = format!(
            "{}\n#endif /* OMNI_TEST_EOF_H */\n",
            sample_standard_c_closing_header()
                .replacen("#endif /* OMNI_TEST_H */", "/* guard closed below */", 1)
        );
        let mut rc_eof = CheckReport::default();
        let ac_eof = audit_closing_with_rules(
            Path::new("eof.h"),
            &c_eof_guard,
            MetadataFileKind::C,
            &rules,
            &mut rc_eof,
        );
        assert_eq!(
            ac_eof.tier,
            ClosingTier::Standard,
            "eof gaps: {:?}, issues: {:?}",
            ac_eof.gaps,
            rc_eof.issues
        );
        assert!(ac_eof.profile.observed_c_guard_close);

        let open_c10 = sample_standard_closing_toml().replacen(
            &format!("# +{}+{}+", "=".repeat(119), "=".repeat(19)),
            &format!(
                "# || {:<117}|| {:<16}||\n# || {:<117}|| {:<16}||\n# +{}+{}+",
                format!("+---[ C.10: EXTENDED SEAL ] {}+", "-".repeat(86)),
                "Z=0 | C.10",
                format!("+{}+", "-".repeat(114)),
                "Z=0 | [/C.10]",
                "=".repeat(119),
                "=".repeat(19)
            ),
            2,
        );
        let open_c10 = open_c10.replacen(
            "/* eof */",
            "",
            1,
        );
        let mut r_c10 = CheckReport::default();
        let a_c10 = audit_closing_with_rules(
            Path::new("c10.toml"),
            &open_c10,
            MetadataFileKind::Toml,
            &rules,
            &mut r_c10,
        );
        assert_eq!(a_c10.tier, ClosingTier::Standard);
        assert_eq!(a_c10.profile.room_numbers, vec![1, 2, 3, 10]);

        // v0.1.3 bare class + dual-only + no schema_tier -> -1:OUTDATED, 0 errors, PROCEED.
        let v013_close = sample_standard_closing_toml()
            .replace(
                "For Intermediate Developers: Maps [profile.*] & [closing.*] to 4 exits.",
                "Legacy v0.1.3 closing rationale line.                                  ",
            )
            .replace("class=toml_closing.data", "class=toml_closing     ")
            .replace(
                "@closing_contract+ audience=tri | schema_tier=standard",
                "Legacy v0.1.3 closing summary note.                   ",
            );
        let mut r_leg = CheckReport::default();
        let a_leg = audit_closing_with_rules(
            Path::new("v013_close.toml"),
            &v013_close,
            MetadataFileKind::Toml,
            &rules,
            &mut r_leg,
        );
        assert_eq!(r_leg.verdict(), T4Verdict::Proceed, "{:?}", r_leg.issues);
        assert_eq!(r_leg.error_count(), 0);
        assert_eq!(a_leg.tier, ClosingTier::AlignedOutdated, "gaps: {:?}", a_leg.gaps);
        assert!(a_leg.gaps.iter().any(|g| g.starts_with("legacy:v0.2-subclass")));
        assert!(a_leg.gaps.iter().any(|g| g.starts_with("legacy:v0.2-schema-tier")));
        assert!(a_leg.gaps.iter().any(|g| g.starts_with("legacy:v0.2-tri-audience")));

        // v0.2.0 explicit schema_tier=minimum with dotted subclass -> 0:MINIMAL, 0 errors.
        let v020_min = sample_standard_closing_toml()
            .replace(
                "For Intermediate Developers: Maps [profile.*] & [closing.*] to 4 exits.",
                "Compact v0.2.0 minimum closing note.                                   ",
            )
            .replace(
                "@closing_contract+ audience=tri | schema_tier=standard",
                "@closing_contract+ schema_tier=minimum                ",
            );
        let mut r_min = CheckReport::default();
        let a_min = audit_closing_with_rules(
            Path::new("v020_min_close.toml"),
            &v020_min,
            MetadataFileKind::Toml,
            &rules,
            &mut r_min,
        );
        assert_eq!(r_min.verdict(), T4Verdict::Proceed, "{:?}", r_min.issues);
        assert_eq!(r_min.error_count(), 0);
        assert_eq!(a_min.tier, ClosingTier::Minimal, "gaps: {:?}", a_min.gaps);
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Rejects Lies, Leaks, Missing Profiles/Switch)
    // -------------------------------------------------------------------------

    #[test]
    fn test_closing_sec2_never_fail_rejects_lies_leaks_and_frame_faults() {
        let rules = RuleSet::builtin_rev5();

        let bad_baton =
            sample_standard_closing_toml().replacen("baton_consumers=2", "baton_consumers=5", 1);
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

        let no_release =
            sample_standard_closing_toml().replacen("[profile.release]", "[profile.chk]", 1);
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

        let c_no_brace = sample_standard_c_closing_header().replacen("}", "// }", 1);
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

        let c_leak_tripwire = sample_standard_c_closing_header().replacen(
            "#endif /* OMNI_TEST_H */",
            "OMNI_TRIPWIRE(1, \"leaked\");",
            1,
        );
        let mut rc3 = CheckReport::default();
        let ac3 = audit_closing_with_rules(
            Path::new("trip_b5.h"),
            &c_leak_tripwire,
            MetadataFileKind::C,
            &rules,
            &mut rc3,
        );
        assert_eq!(ac3.tier, ClosingTier::Misaligned);
        assert!(ac3.profile.has_block_leakage);

        let ooo_c10 = sample_standard_closing_toml().replacen(
            "C.2: QUAD-STATE T4 POSITIONS",
            "C.10: OUT OF ORDER",
            1,
        );
        let ooo_c10 = ooo_c10.replacen(
            "C.3: HANDOFF & 3RD KEY",
            "C.4: LATE ROOM",
            1,
        );
        let mut r_ooo = CheckReport::default();
        let a_ooo = audit_closing_with_rules(
            Path::new("ooo.toml"),
            &ooo_c10,
            MetadataFileKind::Toml,
            &rules,
            &mut r_ooo,
        );
        assert_eq!(a_ooo.tier, ClosingTier::Misaligned);
        assert!(!a_ooo.profile.frame_geometry_errors.is_empty());

        let rs_bad = concat!(
            "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n",
            "// @",
            "closing_contract readiness_probe=true|module_id=true|zero_heap=true|no_leak=true\n",
            "#[test]\nfn leak_test() {}\npub fn is_x_ready() -> bool { true }\n",
        );
        let mut r_rs = CheckReport::default();
        let a_rs = audit_closing_with_rules(
            Path::new("bad.rs"),
            rs_bad,
            MetadataFileKind::Rust,
            &rules,
            &mut r_rs,
        );
        assert_eq!(a_rs.tier, ClosingTier::Misaligned);
        assert!(a_rs.profile.has_block_leakage);
        assert!(a_rs.profile.contradictions.len() >= 2);
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Quad-State 0:MINIMAL Skeleton & -1:OUTDATED Legacy)
    // -------------------------------------------------------------------------

    #[test]
    fn test_closing_sec3_invariants_legacy_rev5_outdated_zero_errors() {
        let rules = RuleSet::builtin_rev5();
        let skeleton = "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n";
        let mut r_skel = CheckReport::default();
        let a_skel = audit_closing_with_rules(
            Path::new("skel.toml"),
            skeleton,
            MetadataFileKind::Toml,
            &rules,
            &mut r_skel,
        );
        assert_eq!(a_skel.tier, ClosingTier::Minimal);
        assert_eq!(a_skel.tier.as_token(), "0:MINIMAL");
        assert!(a_skel.tier.is_passing());
        assert_eq!(r_skel.error_count(), 0);
        assert_eq!(r_skel.closing_minimal, 1);

        let legacy = "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n[closing.seal]\n";
        let mut r = CheckReport::default();
        let a = audit_closing_with_rules(
            Path::new("legacy.toml"),
            legacy,
            MetadataFileKind::Toml,
            &rules,
            &mut r,
        );
        assert_eq!(a.tier, ClosingTier::AlignedOutdated);
        assert_eq!(a.tier.as_token(), "-1:OUTDATED");
        assert!(a.tier.is_passing());
        assert_eq!(r.error_count(), 0);
        assert_eq!(r.closing_outdated, 1);

        let contract_new = format!(
            "{:<113}|",
            "@closing_contract+ t4_state=0:AWAIT | t4_positions=4 | third_key=true | no_leak=true"
        );
        let contract_old = format!(
            "{:<113}|",
            "@closing_contract+ t4_state=0:AWAIT | t4_positions=4 | web_echo=true | no_leak=true"
        );
        let key_new = format!(
            "{:<113}|",
            "@scripture_third_key 1 Thessalonians 5:21 (open:WEB) [C121.209]"
        );
        let key_old = format!(
            "{:<113}|",
            "@scripture_web_echo 1 Thessalonians 5:21 :: \"Test all things...\""
        );
        let legacy_echo = sample_standard_closing_toml()
            .replace(&contract_new, &contract_old)
            .replace(&key_new, &key_old);
        let mut rl = CheckReport::default();
        let al = audit_closing_with_rules(
            Path::new("legacy_echo.toml"),
            &legacy_echo,
            MetadataFileKind::Toml,
            &rules,
            &mut rl,
        );
        assert_eq!(al.tier, ClosingTier::AlignedOutdated, "issues: {:?}", rl.issues);
        assert_eq!(rl.error_count(), 0);
        assert!(al.gaps.iter().any(|g| g.starts_with("legacy:")));
    }

    #[test]
    fn test_closing_sec3_flags_handoff_role_mismatch() {
        let rules = RuleSet::builtin_rev5();
        let c_old = format!(
            "{:<113}|",
            "@closing_contract archetype=cargo | profiles=dev+release | baton_consumers=2"
        );
        let c_bad = format!(
            "{:<113}|",
            "@closing_contract archetype=cargo | role=abi_dataset | profiles=dev+release | \
             baton_consumers=2"
        );
        let h_old = format!("{:<118}# | || {:<16}||", "[closing.handoff]", "Z=0 | HANDOFF");
        let h_new = format!(
            "{h_old}\n{:<118}# | || {:<16}||",
            "role = \"elastic_profile\"", "Z=0 | ROLE"
        );
        let mismatch = sample_standard_closing_toml()
            .replace(&c_old, &c_bad)
            .replace(&h_old, &h_new);
        let mut r_bad = CheckReport::default();
        let a_bad = audit_closing_with_rules(
            Path::new("role_bad.toml"),
            &mismatch,
            MetadataFileKind::Toml,
            &rules,
            &mut r_bad,
        );
        assert!(
            a_bad
                .profile
                .contradictions
                .iter()
                .any(|c| c.contains("claims role=abi_dataset")),
            "expected role mismatch contradiction, got {:?}",
            a_bad.profile.contradictions
        );
        assert!(r_bad.error_count() > 0);

        let c_ok = format!(
            "{:<113}|",
            "@closing_contract archetype=cargo | role=elastic_profile | profiles=dev+release | \
             baton_consumers=2"
        );
        let aligned = mismatch.replace(&c_bad, &c_ok);
        let mut r_ok = CheckReport::default();
        let a_ok = audit_closing_with_rules(
            Path::new("role_ok.toml"),
            &aligned,
            MetadataFileKind::Toml,
            &rules,
            &mut r_ok,
        );
        assert!(a_ok.profile.contradictions.is_empty(), "{:?}", r_ok.issues);
        assert_eq!(r_ok.error_count(), 0);
    }

    #[test]
    fn test_closing_sec2_cmake_class_and_block5_leak_guard() {
        let rules = RuleSet::builtin_rev5();
        let mod_wrong_cls = concat!(
            "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
            "# @closing_contract class=cmake_orchestrator | no_leak=true\n",
        );
        let mut r1 = CheckReport::default();
        let a1 = audit_closing_with_rules(
            Path::new("cmake/toolchain.cmake"),
            mod_wrong_cls,
            MetadataFileKind::Cmake,
            &rules,
            &mut r1,
        );
        assert_eq!(a1.tier, ClosingTier::Misaligned);
        assert!(
            r1.issues
                .iter()
                .any(|i| i.message.contains("expected class=cmake_closing.module")),
            "{:?}",
            r1.issues
        );

        let leak = concat!(
            "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
            "# @closing_contract class=cmake_module | no_leak=true\n",
            "include_guard(GLOBAL)\n",
        );
        let mut r2 = CheckReport::default();
        let a2 = audit_closing_with_rules(
            Path::new("cmake/toolchain.cmake"),
            leak,
            MetadataFileKind::Cmake,
            &rules,
            &mut r2,
        );
        assert_eq!(a2.tier, ClosingTier::Misaligned);
        assert!(r2.error_count() > 0, "{:?}", r2.issues);
    }

    #[test]
    fn test_closing_sec2_triple_rail_contract_honesty() {
        let rules = RuleSet::builtin_rev5();
        let src_ok = concat!(
            "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n",
            "# A.5 PROOF SHEET\n",
            "# BLOCK 5: CLOSING BLOCK\n",
            "# Closing<--Audit(-1:THROW)<--Body(0:CATCH): halt cleanly\n",
            "# @closing_contract class=cmake_module | triple_rail=true | no_leak=true\n",
        );
        let mut r_ok = CheckReport::default();
        let a_ok = audit_closing_with_rules(
            Path::new("cmake/toolchain.cmake"),
            src_ok,
            MetadataFileKind::Cmake,
            &rules,
            &mut r_ok,
        );
        assert!(
            !a_ok.profile.contradictions.iter().any(|c| c.contains("triple_rail")),
            "{:?}",
            a_ok.profile.contradictions
        );

        let src_lie = concat!(
            "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n",
            "# A.5 PROOF SHEET\n",
            "# BLOCK 5: CLOSING BLOCK\n",
            "# Double-Rail diagnostics only (no third rail)\n",
            "# @closing_contract class=cmake_module | triple_rail=true | no_leak=true\n",
        );
        let mut r_lie = CheckReport::default();
        let a_lie = audit_closing_with_rules(
            Path::new("cmake/toolchain.cmake"),
            src_lie,
            MetadataFileKind::Cmake,
            &rules,
            &mut r_lie,
        );
        assert!(
            a_lie.profile.contradictions.iter().any(|c| c.contains("triple_rail")),
            "{:?}",
            a_lie.profile.contradictions
        );
    }

    #[test]
    fn test_closing_sec1_c_cpp_templates_standard_and_sec2_faults() {
        let rules = RuleSet::builtin_rev5();
        let pairs: [(&str, &str, &str); 5] = [
            (
                "omni_template.h",
                include_str!("../../../../../templates/c/audit_block.h"),
                include_str!("../../../../../templates/c/closing_block.h"),
            ),
            (
                "omni_template_sub_orchestrator.h",
                include_str!("../../../../../templates/c/audit_block_sub_orchestrator.h"),
                include_str!("../../../../../templates/c/closing_block_sub_orchestrator.h"),
            ),
            (
                "omni_template.c",
                include_str!("../../../../../templates/c/audit_block.c"),
                include_str!("../../../../../templates/c/closing_block.c"),
            ),
            (
                "omni_template.hpp",
                include_str!("../../../../../templates/c/audit_block.hpp"),
                include_str!("../../../../../templates/c/closing_block.hpp"),
            ),
            (
                "omni_template.cpp",
                include_str!("../../../../../templates/c/audit_block.cpp"),
                include_str!("../../../../../templates/c/closing_block.cpp"),
            ),
        ];
        for (fname, b4, b5) in pairs {
            let doc = format!(
                "// BLOCK 1: METADATA\n// BLOCK 2: OPENING\n// BLOCK 3: BODY\n{b4}\n{b5}"
            );
            let mut rep = CheckReport::default();
            let a = audit_closing_with_rules(
                Path::new(fname),
                &doc,
                MetadataFileKind::C,
                &rules,
                &mut rep,
            );
            assert_eq!(
                a.tier,
                ClosingTier::Standard,
                "{fname} v0.2.0 living template expected Standard, gaps={:?} issues={:?}",
                a.gaps,
                rep.issues
            );
            assert!(a.gaps.is_empty(), "{fname} had unexpected gaps={:?}", a.gaps);
            assert_eq!(rep.error_count(), 0, "{fname} issues={:?}", rep.issues);
            assert!(a.profile.observed_c_readiness_probe, "{fname} readiness probe");
            assert!(a.profile.has_double_rail_reverse_walk, "{fname} double rail");
            assert!(a.profile.has_triple_rail_reverse_walk, "{fname} triple rail");
            assert!(a.profile.has_proof_sheet_binding, "{fname} proof bound");
            assert_eq!(a.profile.observed_witness_states.len(), 4, "{fname} witnesses");
            assert_eq!(a.profile.blank_gutter_lines, 0, "{fname} blank gutters");
        }

        // Legacy Stage-1 143-col C header missing class/DOC/PROOF_CARD/witnesses => -1:OUTDATED.
        let legacy_c = sample_standard_c_closing_header()
            .replacen("class=c_closing.header|", "                       ", 1)
            .replacen("|proof_bound=true", "                 ", 1)
            .replacen("witness_states=4|", "                 ", 1)
            .replacen("DOC: WHAT", "NOTE: WHT", 1)
            .replacen("PROOF_CARD:", "NOTE_CARD: ", 1)
            .replacen("witness_proceed", "note_proceed_p1", 1);
        let mut r_leg_c = CheckReport::default();
        let a_leg_c = audit_closing_with_rules(
            Path::new("legacy_hdr.h"),
            &legacy_c,
            MetadataFileKind::C,
            &rules,
            &mut r_leg_c,
        );
        assert_eq!(
            a_leg_c.tier,
            ClosingTier::AlignedOutdated,
            "gaps={:?} issues={:?}",
            a_leg_c.gaps,
            r_leg_c.issues
        );
        assert!(a_leg_c.gaps.iter().any(|g| g.starts_with("closing-class")));

        // Clean v0.1.3 C header (flat class=c_header, no schema_tier) degrades to -1:OUTDATED.
        let v013_c = sample_standard_c_closing_header()
            .replacen("class=c_closing.header", "class=c_header        ", 1)
            .replacen(
                "|audience=tri|schema_tier=standard",
                "                                  ",
                1,
            );
        let mut r_v013 = CheckReport::default();
        let a_v013 = audit_closing_with_rules(
            Path::new("v013_hdr.h"),
            &v013_c,
            MetadataFileKind::C,
            &rules,
            &mut r_v013,
        );
        assert_eq!(r_v013.error_count(), 0, "issues={:?}", r_v013.issues);
        assert_eq!(
            a_v013.tier,
            ClosingTier::AlignedOutdated,
            "gaps={:?} issues={:?}",
            a_v013.gaps,
            r_v013.issues
        );
        assert!(a_v013.gaps.iter().any(|g| g.starts_with("legacy:v0.2-subclass")));

        let bad_cls = format!(
            "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n// BLOCK 4:\n{}",
            include_str!("../../../../../templates/c/closing_block.h").replacen(
                "@closing_contract class=c_closing.header",
                "@closing_contract class=cpp_closing.unit",
                1
            )
        );
        let mut r_cls = CheckReport::default();
        let a_cls = audit_closing_with_rules(
            Path::new("wrong_cls.h"),
            &bad_cls,
            MetadataFileKind::C,
            &rules,
            &mut r_cls,
        );
        assert_eq!(a_cls.tier, ClosingTier::Misaligned);
        assert!(a_cls.profile.contradictions.iter().any(|c| c.contains("conflicts with .h file")));

        let no_ns = format!(
            "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n// BLOCK 4:\n{}",
            include_str!("../../../../../templates/c/closing_block.hpp")
                .replacen("} /* namespace omnicode::template_mod */", "// closed", 1)
        );
        let mut r_ns = CheckReport::default();
        let a_ns = audit_closing_with_rules(
            Path::new("no_ns.hpp"),
            &no_ns,
            MetadataFileKind::C,
            &rules,
            &mut r_ns,
        );
        assert_eq!(a_ns.tier, ClosingTier::Misaligned);
        assert!(
            a_ns.profile
                .contradictions
                .iter()
                .any(|c| c.contains("namespace_close"))
        );

        let raw_null = format!(
            "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n// BLOCK 4:\n{}",
            include_str!("../../../../../templates/c/closing_block.c")
                .replacen("out_clamped == OMNI_NULL", "out_clamped == NULL", 1)
        );
        let mut r_nl = CheckReport::default();
        let a_nl = audit_closing_with_rules(
            Path::new("raw_null.c"),
            &raw_null,
            MetadataFileKind::C,
            &rules,
            &mut r_nl,
        );
        assert_eq!(a_nl.tier, ClosingTier::Misaligned);
        assert!(a_nl.profile.contradictions.iter().any(|c| c.contains("omni_null")));

        let cpp_throw = format!(
            "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n// BLOCK 4:\n{}",
            include_str!("../../../../../templates/c/closing_block.cpp")
                .replacen("return static_cast<Status>(ps.t4_verdict);", "throw 1;", 1)
        );
        assert!(cpp_throw.contains("throw 1;"));
        let mut r_th = CheckReport::default();
        let a_th = audit_closing_with_rules(
            Path::new("bad_throw.cpp"),
            &cpp_throw,
            MetadataFileKind::C,
            &rules,
            &mut r_th,
        );
        assert_eq!(a_th.tier, ClosingTier::Misaligned);
        assert!(
            a_th.profile
                .contradictions
                .iter()
                .any(|c| c.contains("-fno-exceptions"))
        );

        let b4_await = include_str!("../../../../../templates/c/audit_block.h").replacen(
            "ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED",
            "ESCALATIONS=NONE | T4_VERDICT=0:AWAIT   ",
            1,
        );
        let mismatch_ps = format!(
            "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n{b4_await}\n{}",
            include_str!("../../../../../templates/c/closing_block.h")
        );
        let mut r_ps = CheckReport::default();
        let a_ps = audit_closing_with_rules(
            Path::new("ps_drift.h"),
            &mismatch_ps,
            MetadataFileKind::C,
            &rules,
            &mut r_ps,
        );
        assert_eq!(a_ps.tier, ClosingTier::Misaligned);
        assert!(
            a_ps.profile
                .contradictions
                .iter()
                .any(|c| c.contains("Block 4 t4_verdict"))
        );

        // Runtime 4-Signal Quad macros allowed in C.1 [EXEC]; flight_card=true enforced.
        let quad_c1 = concat!(
            "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n",
            "static inline int omni_demo_flight_card(int ok) {\n",
            "  OMNI_TRIPWIRE_GATE(ok >= -1, -2);\n",
            "  OMNI_THROW_IF(ok < 0, -1);\n",
            "  OMNI_CLEAR_IF(ok > 0, 1);\n",
            "  return OMNI_CATCH_OR(ok > 0, 1, 0);\n",
            "}\n",
            "// @closing_contract class=c_header | flight_card=true | no_leak=true\n",
        );
        let mut r_qc = CheckReport::default();
        let a_qc = audit_closing_with_rules(
            Path::new("quad_exec.h"),
            quad_c1,
            MetadataFileKind::C,
            &rules,
            &mut r_qc,
        );
        assert!(!a_qc.profile.has_block_leakage);
        assert!(a_qc.profile.observed_flight_card);
        assert_eq!(r_qc.error_count(), 0, "issues={:?}", r_qc.issues);

        let no_fc = quad_c1.replace("omni_demo_flight_card", "omni_demo_run");
        let mut r_nf = CheckReport::default();
        let a_nf = audit_closing_with_rules(
            Path::new("no_fc.h"),
            &no_fc,
            MetadataFileKind::C,
            &rules,
            &mut r_nf,
        );
        assert_eq!(a_nf.tier, ClosingTier::Misaligned);
        assert!(a_nf.profile.contradictions.iter().any(|c| c.contains("flight_card")));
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
