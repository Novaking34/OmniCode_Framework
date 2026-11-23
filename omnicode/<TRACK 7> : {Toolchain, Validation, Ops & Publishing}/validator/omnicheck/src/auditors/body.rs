// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Fractal Body Block Auditor: Engine of Cogs, DAG & Contract Truth )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/body.rs
// @id            omnicode.track7.validator.omnicheck.auditors.body
// @layer         Track 7: Automated Toolchain - Fractal Block 3 Body Auditor
// @archetype     operational | sovereign_body_validator
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-22
// @updated       2026-11-22
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck`)
// @role          Classify Block 3 Conformance, Verify DAG & Block Leakage
// @maturity      Rev 5 5-Block Hardened | Variable-K Cogs & Contract Verifier
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N + L^2) single-pass Block 3 scanner & layer DAG verifier
// @seams         in: core + rules + metadata | out: all format auditors + cli
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Classifies Block 3 cleanly into -1:ROLLBACK, 0:PASSED_OUTDATED,
//                   or +1:STANDARD without breaking clean legacy Rev 5 files.
//                3. Verifies @body_contract honesty (acyclic downward DAGs,
//                   target counts, strict flags, and zero Block 2/4/5 leakage).
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Validates Block 3 (`BODY BLOCK` -- `HOW & WHY`) as a composable engine of
//   simple single-purpose cogs across manifests, CMake recipes, source code,
//   and manuals using `B.0` Org Charts and monotonic `B.1..B.K` chambers.
//
//   ### For Everyday Builders & Non-Programmers:
//   Checks the main workshop room of each file to confirm there is a clear
//   contents map (`B.0`), cleanly labeled cog boxes (`B.1..B.K`), plain-English
//   "why" notes before heavy details, and zero test/setup clutter sneaking in.
//
//   ### For Systems Programmers & Validator Architects:
//   Reuses `core::find_body_frame_span` and `metadata::inspect_framed_image_span`,
//   extracts `BodyContractProfile` telemetry (`[[layers]]` DAG ranks, `[surfaces]`,
//   Crate targets, CMake strict flags, and jurisdiction leaks), and rejects
//   any contradiction against declared `@body_contract` promises.
// =============================================================================

//! Fractal Block 3 (`BODY BLOCK`) engine-of-cogs & contract honesty auditor.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Auditor Identifier, Body Contract Profile & Three-Tier Assessment )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Standard Library & Shared Track 7 Imports
// -----------------------------------------------------------------------------

use std::collections::BTreeMap;
use std::path::Path;

use crate::auditors::metadata::{
    MetadataFileKind, contains_z_compact, inspect_framed_image_span, strip_metadata_line_decor,
};
use crate::auditors::opening::{has_c_call_token, strip_c_comments_on_line};
use crate::core::{
    BodyTier, CheckReport, find_body_frame_span, is_block_banner_line, strip_unquoted_hash,
    strip_vault_comment_prefix,
};
use crate::rules::RuleSet;

/// Canonical module identifier registered inside `ACTIVE_AUDITORS`.
pub const BODY_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.body";

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Deterministic Body Contract Profile & Assessment
// -----------------------------------------------------------------------------

/// Deterministic structural and contract profile extracted from Block 3 (`BODY`),
/// ready for `ALGO-02` verification and anti-leakage cross-checking.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BodyContractProfile {
    /// Declared `@body_contract` key-value promises (lowercased keys).
    pub declared_contract: BTreeMap<String, String>,
    /// True when `BLOCK 3:` banner exists in the buffer.
    pub has_block3_banner: bool,
    /// True when `BLOCK 3:` opens a wide `140`-col Body Terminal-Image Card.
    pub has_140_frame: bool,
    /// True when `[B.0]` / `B.0:` Internal Org Chart navigation map appears.
    pub has_org_chart: bool,
    /// Detected ordered room indices (`1..=9`) declared via `B.1..B.K`.
    pub rooms_found: Vec<usize>,
    /// Detected `Z=+1`, `Z=0`, `Z=-1` markers inside Block 3.
    pub z_markers_found: Vec<String>,
    /// True when `[EXEC]` / `SYNTYNE` and `BODY --> AUDIT` flow gate appear.
    pub has_flow_gate: bool,
    /// True when dual-audience Block 3 rationale (`Everyday` + `Systems`/`Architect`) appears.
    pub has_dual_audience: bool,
    /// True when Block 3 carries non-empty structural or operational content.
    pub has_content: bool,
    /// Observed downward architectural layers (`name`, `rank`, `allowed_dependencies`).
    pub observed_layers: Vec<(String, u8, Vec<String>)>,
    /// Observed required elastic surfaces count from `[surfaces]` / `+==[ surfaces ]`.
    pub observed_surfaces: usize,
    /// Observed architectural data records (`[[registers]]` / `[[sentinels]]` / table rows).
    pub observed_records: usize,
    /// Observed declared elasticity tiers (`[[tiers]]` / `[TIER N]`) inside Block 3.
    pub observed_tiers: usize,
    /// Observed `[lib]` / `[ [lib] ]` count inside Block 3.
    pub observed_lib: usize,
    /// Observed `[[test]]` / `[ [[test]] ]` count inside Block 3.
    pub observed_tests: usize,
    /// Observed `[[bin]]` / `[ [[bin]] ]` count inside Block 3.
    pub observed_bins: usize,
    /// True when strict Rust / Clippy lint tables appear inside Cargo/slate Block 3.
    pub observed_strict_lints: bool,
    /// True when strict `-Werror` / `OMNI_BEDROCK_STRICT_FLAGS` wiring appears in Block 3.
    pub observed_strict_link: bool,
    /// CMake `function(...)` or `.slate` `[ [cmake.cogs] ]` cog identifiers seen in Block 3.
    pub observed_factories: Vec<String>,
    /// True when heap allocator calls (`malloc`, `free`, etc.) appear in Block 3.
    pub observed_has_heap_alloc: bool,
    /// Count of `static inline` C/C++ definitions found directly in Block 3.
    pub observed_c_inline_fns: usize,
    /// Jurisdiction leakage findings (Block 2/4/5 sections placed inside Block 3).
    pub leakage_violations: Vec<(usize, String)>,
    /// Hard geometry or monotonic ordering errors on a declared `140`-col Body Image.
    pub frame_geometry_errors: Vec<(usize, String)>,
    /// Direct contradictions between declared `@body_contract` and live Block 3 code.
    pub contradictions: Vec<String>,
}

/// Complete three-tier Block 3 assessment outcome for a single audited file.
#[derive(Debug, Clone)]
pub struct BodyAssessment {
    /// Final three-tier classification (`Standard`, `AlignedOutdated`, `Misaligned`).
    pub tier: BodyTier,
    /// Extracted cogs, DAG topology, leakage checks, and contract profile.
    pub profile: BodyContractProfile,
    /// Itemized upgrade debt reasons when `tier != Standard`.
    pub gaps: Vec<String>,
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Extraction, DAG & Leakage Scanners, Contract Honesty & Classifier )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Format-Aware Block 3 Extraction & Frame Geometry Pass
// -----------------------------------------------------------------------------

/// Extracts Block 3 `B.0..B.K` cogs, `140`-col Body Card geometry, downward layer
/// DAGs, jurisdiction leaks, and [`BodyContractProfile`] honesty signals.
pub fn extract_body_profile_with_rules(
    text: &str,
    kind: MetadataFileKind,
    rules: &RuleSet,
) -> BodyContractProfile {
    let mut prof = BodyContractProfile::default();
    let lines: Vec<&str> = text.lines().collect();

    let Some(block3_idx) = lines.iter().position(|l| is_block_banner_line(l, "BLOCK 3:")) else {
        return prof;
    };
    prof.has_block3_banner = true;

    let block4_idx = lines
        .iter()
        .enumerate()
        .skip(block3_idx + 1)
        .find(|(_, l)| {
            is_block_banner_line(l, "BLOCK 4:") || is_block_banner_line(l, "BLOCK 5:")
        })
        .map(|(i, _)| i)
        .unwrap_or(lines.len());
    let block3_line = block3_idx + 1;
    let block4_line = block4_idx + 1;

    if kind.supports_vault_140() {
        inspect_body_frame_geometry(
            text,
            &lines,
            kind,
            block3_line,
            block4_line,
            rules,
            &mut prof,
        );
    }

    let scan_start = if prof.has_140_frame
        && block3_idx > 0
        && strip_vault_comment_prefix(lines[block3_idx - 1]).starts_with("+===")
    {
        block3_idx - 1
    } else {
        block3_idx
    };

    let block3_lines = &lines[scan_start..block4_idx];
    scan_block3_cogs_and_wiring(block3_lines, scan_start + 1, kind, rules, &mut prof);
    verify_body_contract_consistency(&lines[..block3_idx], kind, rules, &mut prof);

    prof
}

fn inspect_body_frame_geometry(
    text: &str,
    lines: &[&str],
    kind: MetadataFileKind,
    block3_line: usize,
    block4_line: usize,
    rules: &RuleSet,
    prof: &mut BodyContractProfile,
) {
    if let Some((start_ln, end_ln)) = find_body_frame_span(
        text,
        block3_line,
        block4_line,
        rules.max_line_cols,
        rules.vault_cols,
    ) {
        prof.has_140_frame = true;
        let span = &lines[start_ln - 1..end_ln];
        let errs = inspect_framed_image_span(
            span,
            start_ln,
            "Body Image",
            kind == MetadataFileKind::Frame,
            rules,
        );
        prof.frame_geometry_errors.extend(errs);
        return;
    }

    let lo = block3_line.saturating_sub(2);
    let hi = (block3_line + 1).min(lines.len()).min(block4_line - 1);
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
            prof.has_140_frame = true;
            prof.frame_geometry_errors.push((
                idx + 1,
                "Block 3 Body Image opens without closing `+===...===+` cap".into(),
            ));
            break;
        }
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Room Order, Active Cogs, Leakage & DAG Parser
// -----------------------------------------------------------------------------

#[derive(Default)]
struct BodyScanState {
    sec: String,
    in_layers: bool,
    cur_layer_name: String,
    cur_layer_rank: Option<u8>,
    cur_layer_deps: Vec<String>,
    in_deps_array: bool,
    in_surfaces_array: bool,
    in_crate_array: bool,
    crate_array_kind: u8,
    saw_rust_lint: bool,
    saw_clippy_lint: bool,
    last_room: usize,
    pending_frame_layer: String,
    in_c_block_comment: bool,
}

impl BodyScanState {
    fn flush_layer(&mut self, prof: &mut BodyContractProfile) {
        if self.in_layers && !self.cur_layer_name.is_empty() {
            let r = self.cur_layer_rank.unwrap_or(0);
            prof.observed_layers.push((
                self.cur_layer_name.clone(),
                r,
                std::mem::take(&mut self.cur_layer_deps),
            ));
        }
        self.cur_layer_name.clear();
        self.cur_layer_rank = None;
        self.cur_layer_deps.clear();
        self.in_deps_array = false;
    }
}

fn detect_room_decl(clean: &str) -> Option<usize> {
    if clean.contains("BLOCK 3:") || clean.contains("SYNTYNE") {
        return None;
    }
    for n in 0..=9usize {
        let colon = format!("B.{n}:");
        let paren = format!("(B.{n})");
        let code = format!("(`B.{n}`)");
        if clean.contains(&colon) || clean.contains(&paren) || clean.contains(&code) {
            return Some(n);
        }
    }
    None
}

fn scan_block3_cogs_and_wiring(
    block3_lines: &[&str],
    scan_start_ln: usize,
    kind: MetadataFileKind,
    rules: &RuleSet,
    prof: &mut BodyContractProfile,
) {
    let mut has_everyday = false;
    let mut has_systems = false;
    let mut has_exec = false;
    let mut has_flow_arrow = false;
    let mut st = BodyScanState::default();

    for (rel_idx, &raw_line) in block3_lines.iter().enumerate() {
        let line_no = scan_start_ln + rel_idx;
        if kind == MetadataFileKind::Adoc && raw_line.trim() == "////" {
            st.last_room = 0;
            continue;
        }
        let clean = strip_metadata_line_decor(raw_line, rules.vault_cols);
        if clean.contains("B.0:") || clean.contains("[B.0]") || clean.contains("(B.0)") {
            prof.has_org_chart = true;
        }
        if let Some(n) = detect_room_decl(&clean)
            && n >= 1
        {
            if !prof.rooms_found.contains(&n) {
                prof.rooms_found.push(n);
            }
            if prof.has_140_frame && n < st.last_room {
                prof.frame_geometry_errors.push((
                    line_no,
                    format!(
                        "Out-of-order Block 3 chambers: B.{} declared before B.{n}",
                        st.last_room
                    ),
                ));
            } else {
                st.last_room = n;
            }
        }
        for z in &rules.meta_z_markers {
            if (raw_line.contains(z.as_str()) || contains_z_compact(raw_line, z))
                && !prof.z_markers_found.contains(z)
            {
                prof.z_markers_found.push(z.clone());
            }
        }
        if raw_line.contains("EXEC") || raw_line.contains("SYNTYNE") {
            has_exec = true;
        }
        if raw_line.contains("-->") && raw_line.contains("BODY") && raw_line.contains("AUDIT") {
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
        if let Some(after) = clean.strip_prefix("@body_contract") {
            parse_kv_pipe_tokens(after, &mut prof.declared_contract);
        } else if let Some(after) = raw_line.trim().strip_prefix("# @body_contract") {
            parse_kv_pipe_tokens(after, &mut prof.declared_contract);
        } else if let Some(after) = raw_line.trim().strip_prefix("// @body_contract") {
            parse_kv_pipe_tokens(after, &mut prof.declared_contract);
        }

        if !clean.is_empty() && !is_block_banner_line(raw_line, "BLOCK 3:") {
            prof.has_content = true;
        }

        inspect_block3_active_line(raw_line, line_no, kind, rules, &mut st, prof);
    }

    st.flush_layer(prof);
    if kind == MetadataFileKind::Frame && !st.pending_frame_layer.is_empty() {
        parse_frame_layer_stmt(&st.pending_frame_layer, prof);
    }
    if st.saw_rust_lint && st.saw_clippy_lint {
        prof.observed_strict_lints = true;
    }
    prof.has_dual_audience = has_everyday && has_systems;
    prof.has_flow_gate = has_exec && has_flow_arrow;
}

fn inspect_block3_active_line(
    raw_line: &str,
    line_no: usize,
    kind: MetadataFileKind,
    rules: &RuleSet,
    st: &mut BodyScanState,
    prof: &mut BodyContractProfile,
) {
    if kind == MetadataFileKind::Adoc {
        return;
    }
    if kind == MetadataFileKind::Tablet {
        inspect_tablet_block3_line(raw_line, rules.vault_cols, prof);
        return;
    }
    if kind == MetadataFileKind::Frame {
        inspect_frame_block3_line(raw_line, line_no, rules.vault_cols, st, prof);
        return;
    }
    if kind == MetadataFileKind::C {
        inspect_c_block3_line(raw_line, line_no, rules, st, prof);
        return;
    }

    let raw_trim = raw_line.trim();
    if kind == MetadataFileKind::Rust && raw_trim == "#[cfg(test)]" {
        prof.leakage_violations
            .push((line_no, "Block 3 contains `#[cfg(test)]` leaked from Block 4".into()));
    }

    let active = strip_unquoted_hash(raw_line).trim();
    if active.is_empty() || is_block_banner_line(raw_line, "BLOCK 3:") {
        return;
    }
    if kind == MetadataFileKind::Cmake {
        inspect_cmake_block3_line(active, line_no, prof);
        return;
    }
    if kind == MetadataFileKind::Slate {
        inspect_slate_block3_line(active, line_no, st, prof);
        return;
    }
    if kind == MetadataFileKind::Toml {
        inspect_toml_block3_line(active, line_no, st, prof);
    }
}

fn inspect_tablet_block3_line(
    raw_line: &str,
    vault_cols: usize,
    prof: &mut BodyContractProfile,
) {
    if raw_line.len() != vault_cols || !raw_line.starts_with("|| ") {
        return;
    }
    if let Some(gutter) = raw_line.get(122..138).map(str::trim) {
        if gutter.contains("[TIER ") {
            prof.observed_tiers += 1;
        }
        if gutter.contains("[SURF ") {
            prof.observed_surfaces += 1;
        }
    }
    if raw_line.starts_with("|| | ")
        && raw_line.get(119..121) == Some("||")
        && let Some(court) = raw_line.get(4..117).map(str::trim)
        && court.matches('|').count() >= 5
    {
        let first = court.split('|').next().map(str::trim).unwrap_or("");
        let is_hdr = matches!(
            first,
            "" | "IDX"
                | "DEC"
                | "PLANE"
                | "BAND"
                | "SWAP_DEVICE"
                | "TIER"
                | "BIT"
                | "ID"
                | "KEY"
                | "SLOT"
        );
        if !is_hdr {
            prof.observed_records += 1;
        }
    }
}

fn check_c_include_and_alloc_leak(
    active: &str,
    line_no: usize,
    rules: &RuleSet,
    prof: &mut BodyContractProfile,
) {
    if active.starts_with("#include")
        && rules
            .forbidden_includes
            .iter()
            .any(|inc| active.contains(inc.as_str()))
    {
        prof.leakage_violations.push((
            line_no,
            "Hosted C header include belongs outside freestanding Block 3".into(),
        ));
    }
    if rules
        .forbidden_allocs
        .iter()
        .any(|alloc| has_c_call_token(active, alloc))
    {
        prof.observed_has_heap_alloc = true;
        prof.leakage_violations.push((
            line_no,
            "Heap allocator call violates zero-heap freestanding Block 3".into(),
        ));
    }
}

fn inspect_c_block3_line(
    raw_line: &str,
    line_no: usize,
    rules: &RuleSet,
    st: &mut BodyScanState,
    prof: &mut BodyContractProfile,
) {
    if raw_line.contains("@scripture_web_echo") {
        prof.leakage_violations.push((
            line_no,
            "Block 3 contains Block 5 `@scripture_web_echo` marker".into(),
        ));
    }
    let code = strip_c_comments_on_line(raw_line, &mut st.in_c_block_comment);
    let active = code.trim();
    if active.is_empty() {
        return;
    }
    check_c_include_and_alloc_leak(active, line_no, rules, prof);
    if has_c_call_token(active, "OMNI_STATIC_ASSERT")
        || has_c_call_token(active, "static_assert")
        || has_c_call_token(active, "_Static_assert")
        || has_c_call_token(active, "main")
    {
        prof.leakage_violations.push((
            line_no,
            "Compile-time assert or entrypoint belongs in Block 4, not Block 3".into(),
        ));
    }
    if active.contains("static inline") {
        prof.observed_c_inline_fns += 1;
    }
}

fn check_section_leakage(sec: &str, line_no: usize, prof: &mut BodyContractProfile) {
    let leaked = sec == "dependencies"
        || sec == "dev-dependencies"
        || sec == "schema"
        || sec.starts_with("profile.")
        || sec.starts_with("audit.")
        || sec == "audit"
        || sec.starts_with("closing.")
        || sec == "closing"
        || sec == "package.metadata.audit"
        || sec == "package.metadata.closing"
        || sec.ends_with(".audit")
        || sec.ends_with(".closing");
    if leaked {
        prof.leakage_violations.push((
            line_no,
            format!("Section `[{sec}]` belongs in Block 2/4/5, not Block 3"),
        ));
    }
}

fn inspect_cmake_block3_line(active: &str, line_no: usize, prof: &mut BodyContractProfile) {
    let lower = active.to_ascii_lowercase();
    if lower.starts_with("if(build_testing") {
        prof.leakage_violations.push((
            line_no,
            "Top-level `if(BUILD_TESTING)` belongs in Block 4, not Block 3".into(),
        ));
    }
    if let Some(after_fn) = active.strip_prefix("function(")
        && let Some(name) = after_fn.split_whitespace().next()
    {
        let clean = name.trim_end_matches(')').trim();
        if !clean.is_empty() {
            prof.observed_factories.push(clean.to_string());
        }
    }
    if active.contains("OMNI_BEDROCK_STRICT_FLAGS") || active.contains("target_compile_options") {
        prof.observed_strict_link = true;
    }
}

fn inspect_slate_block3_line(
    active: &str,
    line_no: usize,
    st: &mut BodyScanState,
    prof: &mut BodyContractProfile,
) {
    if active.starts_with('[') && active.ends_with(']') {
        let sec = active.trim_matches(|c| c == '[' || c == ']' || c == ' ');
        check_section_leakage(sec, line_no, prof);
        st.sec = sec.to_string();
        if sec == "lib" {
            prof.observed_lib += 1;
        } else if sec == "lints.rust" {
            st.saw_rust_lint = true;
        } else if sec == "lints.clippy" {
            st.saw_clippy_lint = true;
        }
        return;
    }
    if st.sec == "test" && active.starts_with(". ") {
        prof.observed_tests += 1;
    } else if st.sec == "bin" && active.starts_with(". ") {
        prof.observed_bins += 1;
    } else if st.sec == "cmake.cogs"
        && let Some((lhs, _)) = active.split_once("=>")
    {
        let name = lhs.trim().trim_start_matches('.').trim();
        if !name.is_empty() {
            prof.observed_factories.push(name.to_string());
        }
    }
    if active.contains("strict_link")
        || active.contains("strict_flags")
        || active.contains("-Werror")
    {
        prof.observed_strict_link = true;
    }
}

fn inspect_toml_block3_line(
    active: &str,
    line_no: usize,
    st: &mut BodyScanState,
    prof: &mut BodyContractProfile,
) {
    if active.starts_with('[') && active.ends_with(']') {
        st.flush_layer(prof);
        st.in_layers = active.starts_with("[[layers]]");
        let sec = active
            .trim_start_matches('[')
            .trim_end_matches(']')
            .trim();
        check_section_leakage(sec, line_no, prof);
        st.sec = sec.to_string();
        st.in_surfaces_array = false;
        if active.starts_with("[[test]]") {
            prof.observed_tests += 1;
        } else if active.starts_with("[[bin]]") {
            prof.observed_bins += 1;
        } else if active.starts_with("[[registers]]") || active.starts_with("[[sentinels]]") {
            prof.observed_records += 1;
        } else if active.starts_with("[[tiers]]") {
            prof.observed_tiers += 1;
        } else if active.starts_with("[[surfaces]]") {
            prof.observed_surfaces += 1;
        } else if sec == "lib" {
            prof.observed_lib += 1;
        } else if sec == "lints.rust" {
            st.saw_rust_lint = true;
        } else if sec == "lints.clippy" {
            st.saw_clippy_lint = true;
        }
        return;
    }

    if st.in_deps_array {
        extract_quoted_items(active, &mut st.cur_layer_deps);
        if active.contains(']') {
            st.in_deps_array = false;
        }
        return;
    }
    if st.in_surfaces_array {
        prof.observed_surfaces += count_quoted_items(active);
        if active.contains(']') {
            st.in_surfaces_array = false;
        }
        return;
    }
    if let Some((lhs, rhs)) = active.split_once('=') {
        let key = lhs.trim();
        let r = rhs.trim();
        if st.in_layers {
            match key {
                "name" => st.cur_layer_name = unquote_scalar(r),
                "rank" => st.cur_layer_rank = unquote_scalar(r).parse::<u8>().ok(),
                "allowed_dependencies" => {
                    extract_quoted_items(r, &mut st.cur_layer_deps);
                    if r.starts_with('[') && !r.contains(']') {
                        st.in_deps_array = true;
                    }
                }
                _ => {}
            }
        } else if st.sec == "surfaces" && key == "required" {
            prof.observed_surfaces += count_quoted_items(r);
            if r.starts_with('[') && !r.contains(']') {
                st.in_surfaces_array = true;
            }
        }
    }
}

fn inspect_frame_block3_line(
    raw_line: &str,
    line_no: usize,
    vault_cols: usize,
    st: &mut BodyScanState,
    prof: &mut BodyContractProfile,
) {
    let trim = raw_line.trim();
    if let Some(rest) = trim.strip_prefix("+==[") {
        if !st.pending_frame_layer.is_empty() {
            parse_frame_layer_stmt(&st.pending_frame_layer, prof);
            st.pending_frame_layer.clear();
        }
        if let Some(end) = rest.find(']') {
            let sec = rest[..end].trim();
            check_section_leakage(sec, line_no, prof);
            st.sec = sec.to_string();
        }
        st.in_crate_array = false;
        return;
    }
    if trim.starts_with("+==") || trim.starts_with("+--") || trim.starts_with("||") {
        return;
    }
    let room = if raw_line.len() == vault_cols && raw_line.get(119..121) == Some("||") {
        raw_line[..118]
            .trim_end()
            .strip_suffix('|')
            .unwrap_or(&raw_line[..118])
            .trim()
    } else {
        trim
    };
    let body = room.strip_prefix('|').unwrap_or(room).trim();
    if body.is_empty() {
        return;
    }
    if st.sec == "layers" {
        if body.starts_with('[') {
            if !st.pending_frame_layer.is_empty() {
                parse_frame_layer_stmt(&st.pending_frame_layer, prof);
            }
            st.pending_frame_layer = body.to_string();
        } else if !st.pending_frame_layer.is_empty() {
            st.pending_frame_layer.push(' ');
            st.pending_frame_layer.push_str(body);
        }
    } else if st.sec == "surfaces" {
        if st.in_surfaces_array {
            prof.observed_surfaces += count_quoted_items(body);
            if body.contains(']') {
                st.in_surfaces_array = false;
            }
        } else if let Some((lhs, rhs)) = body.split_once(":=")
            && lhs.trim() == "required"
        {
            prof.observed_surfaces += count_quoted_items(rhs);
            if rhs.trim().starts_with('[') && !rhs.contains(']') {
                st.in_surfaces_array = true;
            }
        }
    } else if st.sec == "crate_targets" {
        if st.in_crate_array {
            let n = count_quoted_items(body);
            if st.crate_array_kind == 1 {
                prof.observed_tests += n;
            }
            if body.contains(']') {
                st.in_crate_array = false;
            }
        } else if let Some((lhs, rhs)) = body.split_once(":=") {
            match lhs.trim() {
                "lib" => prof.observed_lib += usize::from(!rhs.trim().is_empty()),
                "tests" => {
                    prof.observed_tests += count_quoted_items(rhs);
                    if rhs.trim().starts_with('[') && !rhs.contains(']') {
                        st.in_crate_array = true;
                        st.crate_array_kind = 1;
                    }
                }
                "bin" => prof.observed_bins += usize::from(!rhs.trim().is_empty()),
                _ => {}
            }
        }
    }
}

fn parse_frame_layer_stmt(stmt: &str, prof: &mut BodyContractProfile) {
    let Some(r_end) = stmt.find(']') else {
        return;
    };
    let Ok(rank) = stmt[1..r_end].trim().parse::<u8>() else {
        return;
    };
    let rest = stmt[r_end + 1..].trim();
    let Some((name_raw, rhs)) = rest.split_once("<--") else {
        return;
    };
    let mut deps = Vec::new();
    if let Some(arr_start) = rhs.find('[')
        && let Some(rel_end) = rhs[arr_start..].find(']')
    {
        extract_quoted_items(&rhs[arr_start..=arr_start + rel_end], &mut deps);
    }
    let name = name_raw.trim();
    if !name.is_empty() {
        prof.observed_layers.push((name.to_string(), rank, deps));
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.3: Live @body_contract Honesty Cross-Check & Classifier
// -----------------------------------------------------------------------------

fn verify_body_contract_consistency(
    pre_block3_lines: &[&str],
    kind: MetadataFileKind,
    rules: &RuleSet,
    prof: &mut BodyContractProfile,
) {
    let decl = &prof.declared_contract;
    if let Some(arch) = decl.get("archetype")
        && !rules.body_archetypes.iter().any(|a| a == arch)
    {
        prof.contradictions.push(format!(
            "@body_contract declares unknown archetype '{arch}' (allowed: {:?})",
            rules.body_archetypes
        ));
    }

    if decl.get("no_leak").map(String::as_str) == Some("true")
        && !prof.leakage_violations.is_empty()
    {
        prof.contradictions.push(
            "@body_contract claims no_leak=true while Block 2/4/5 sections leaked into Block 3"
                .into(),
        );
    }

    if decl.get("acyclic_dag").map(String::as_str) == Some("true") {
        if prof.observed_layers.is_empty() {
            prof.contradictions.push(
                "@body_contract claims acyclic_dag=true but zero [[layers]] entries were found"
                    .into(),
            );
        } else {
            let rank_map: BTreeMap<&str, u8> = prof
                .observed_layers
                .iter()
                .map(|(n, r, _)| (n.as_str(), *r))
                .collect();
            for (layer, rank, deps) in &prof.observed_layers {
                for dep in deps {
                    if dep == layer {
                        prof.contradictions.push(format!(
                            "@body_contract acyclic_dag violated: layer '{layer}' depends on self"
                        ));
                    } else if let Some(&dep_rank) = rank_map.get(dep.as_str()) {
                        if dep_rank > *rank {
                            prof.contradictions.push(format!(
                                "@body_contract acyclic_dag violated: '{layer}' (rank {rank}) \
                                 depends upward on '{dep}' (rank {dep_rank})"
                            ));
                        }
                    } else {
                        prof.contradictions.push(format!(
                            "@body_contract acyclic_dag violated: '{layer}' references unknown \
                             layer '{dep}'"
                        ));
                    }
                }
            }
        }
    }

    if kind != MetadataFileKind::Adoc {
        check_exact_count_claim(
            decl,
            "layers",
            prof.observed_layers.len(),
            &mut prof.contradictions,
        );
        check_exact_count_claim(decl, "surfaces", prof.observed_surfaces, &mut prof.contradictions);
        check_exact_count_claim(decl, "lib", prof.observed_lib, &mut prof.contradictions);
        check_exact_count_claim(decl, "tests", prof.observed_tests, &mut prof.contradictions);
        check_exact_count_claim(decl, "bins", prof.observed_bins, &mut prof.contradictions);
        check_exact_count_claim(
            decl,
            "records",
            prof.observed_records,
            &mut prof.contradictions,
        );
        check_exact_count_claim(decl, "tiers", prof.observed_tiers, &mut prof.contradictions);
        check_exact_count_claim(
            decl,
            "subsystems",
            prof.rooms_found.len(),
            &mut prof.contradictions,
        );
    }

    if decl.get("strict_lints").map(String::as_str) == Some("true") && !prof.observed_strict_lints
    {
        prof.contradictions.push(
            "@body_contract claims strict_lints=true without [lints.rust]+[lints.clippy]".into(),
        );
    }

    if decl.get("strict_link").map(String::as_str) == Some("true") {
        let pre_has_strict = pre_block3_lines
            .iter()
            .any(|l| l.contains("OMNI_BEDROCK_STRICT_FLAGS") || l.contains("strict_flags"));
        if !prof.observed_strict_link && !pre_has_strict {
            prof.contradictions.push(
                "@body_contract claims strict_link=true without OMNI_BEDROCK_STRICT_FLAGS wiring"
                    .into(),
            );
        }
    }

    if let Some(factory) = decl.get("factory")
        && !prof.observed_factories.iter().any(|f| f == factory)
    {
        prof.contradictions.push(format!(
            "@body_contract claims factory={factory} but no matching function/cog was declared"
        ));
    }

    if decl.get("zero_heap").map(String::as_str) == Some("true") && prof.observed_has_heap_alloc {
        prof.contradictions.push(
            "@body_contract claims zero_heap=true while heap allocator call was detected".into(),
        );
    }

    if kind == MetadataFileKind::C
        && decl.get("archetype").map(String::as_str) == Some("facade_umbrella")
        && prof.observed_c_inline_fns > 0
    {
        prof.contradictions.push(
            "@body_contract claims archetype=facade_umbrella while Block 3 defines inline C \
             functions"
                .into(),
        );
    }
}

fn check_exact_count_claim(
    decl: &BTreeMap<String, String>,
    key: &str,
    observed: usize,
    contradictions: &mut Vec<String>,
) {
    if let Some(raw) = decl.get(key) {
        match raw.parse::<usize>() {
            Ok(expected) if expected != observed => contradictions.push(format!(
                "@body_contract claims {key}={expected} while Block 3 declares {observed}"
            )),
            Err(_) => contradictions.push(format!(
                "@body_contract key '{key}={raw}' is not a valid unsigned integer"
            )),
            _ => {}
        }
    }
}

fn parse_kv_pipe_tokens(raw: &str, out: &mut BTreeMap<String, String>) {
    for part in raw.split(['|', ' ', '\t']) {
        let p = part
            .trim()
            .trim_start_matches(':')
            .trim_end_matches(':')
            .trim();
        if let Some((k, v)) = p.split_once('=') {
            let kl = k.trim().to_ascii_lowercase();
            let vl = v.trim().trim_end_matches(',').to_ascii_lowercase();
            if !kl.is_empty() && !vl.is_empty() {
                out.insert(kl, vl);
            }
        }
    }
}

fn unquote_scalar(s: &str) -> String {
    let t = s.trim().trim_end_matches(',');
    if t.len() >= 2 && t.starts_with('"') && t.ends_with('"') {
        t[1..t.len() - 1].to_string()
    } else {
        t.to_string()
    }
}

fn extract_quoted_items(raw: &str, out: &mut Vec<String>) {
    let bytes = raw.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            i += 1;
            let start = i;
            while i < bytes.len() && bytes[i] != b'"' {
                i += 1;
            }
            if i < bytes.len() {
                let item = &raw[start..i];
                if !item.is_empty() {
                    out.push(item.to_string());
                }
                i += 1;
            }
        } else {
            i += 1;
        }
    }
}

fn count_quoted_items(raw: &str) -> usize {
    let mut tmp = Vec::new();
    extract_quoted_items(raw, &mut tmp);
    tmp.len()
}

/// Audits Block 3 Metabolism for one file, pushing hard errors on `FAILED`
/// violations and recording `[BODY]` tier counters cleanly on `report`.
pub fn audit_body_with_rules(
    path: &Path,
    text: &str,
    kind: MetadataFileKind,
    rules: &RuleSet,
    report: &mut CheckReport,
) -> BodyAssessment {
    let profile = extract_body_profile_with_rules(text, kind, rules);
    let mut hard_errors: Vec<(Option<usize>, String)> = Vec::new();
    let mut gaps: Vec<String> = Vec::new();

    if rules.require_5block && rules.body_require_block3 && !profile.has_block3_banner {
        hard_errors.push((None, "Missing BLOCK 3: BODY BLOCK envelope banner".into()));
    }

    for (line_no, msg) in &profile.frame_geometry_errors {
        hard_errors.push((Some(*line_no), msg.clone()));
    }

    let enforce_leak = profile.has_140_frame
        || profile
            .declared_contract
            .get("no_leak")
            .map(String::as_str)
            == Some("true");
    if rules.body_forbid_block_leakage && enforce_leak {
        for (line_no, msg) in &profile.leakage_violations {
            hard_errors.push((Some(*line_no), msg.clone()));
        }
    }

    if rules.body_require_contract_honesty {
        for c in &profile.contradictions {
            hard_errors.push((None, c.clone()));
        }
    }

    if kind.supports_vault_140() {
        if rules.body_require_frame_140 && !profile.has_140_frame {
            gaps.push(format!("frame-{} (missing 140-col Block 3 Card)", rules.vault_cols));
        }
        if rules.body_require_org_chart && !profile.has_org_chart {
            gaps.push("org-chart-b0 (missing B.0 navigation map)".into());
        }
        if rules.body_require_non_empty && (profile.rooms_found.is_empty() || !profile.has_content)
        {
            gaps.push("rooms-b1-bk (missing monotonic B.1..B.K cogs)".into());
        }
        for z in &rules.meta_z_markers {
            if !profile.z_markers_found.contains(z) {
                gaps.push(format!("z-relief:{z}"));
            }
        }
        if rules.body_require_flow_gate && !profile.has_flow_gate {
            gaps.push("flow-gate (EXEC / BODY --> AUDIT)".into());
        }
        if rules.body_require_dual_audience && !profile.has_dual_audience {
            gaps.push("dual-audience-body (Everyday + Systems WHY)".into());
        }
        if rules.body_require_contract && profile.declared_contract.is_empty() {
            gaps.push("body-contract (@body_contract declaration)".into());
        }
        if profile.has_140_frame && !gaps.is_empty() {
            hard_errors.push((
                None,
                format!("Incomplete 140-col Body Image missing: {}", gaps.join(", ")),
            ));
        }
    } else if rules.body_require_contract && profile.declared_contract.is_empty() {
        gaps.push("body-contract (@body_contract declaration)".into());
    }

    let tier = if !hard_errors.is_empty() {
        for (line_no, msg) in hard_errors {
            report.push_error(path, line_no, msg);
        }
        BodyTier::Misaligned
    } else if gaps.is_empty() {
        BodyTier::Standard
    } else {
        BodyTier::AlignedOutdated
    };
    report.record_body_tier(tier);
    BodyAssessment {
        tier,
        profile,
        gaps,
    }
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Pure In-Memory Self-Audit Probe & Four-Section Ontological Unit Tests )
// =============================================================================

/// Executes O(1) in-memory verification of Block 3 3-tier classification,
/// downward DAG checks, and `@body_contract` contradiction catching.
///
/// # Errors
/// Returns a static diagnostic string if classification or honesty gates drift.
pub fn body_self_audit() -> Result<(), &'static str> {
    let rules = RuleSet::builtin_rev5();
    let legacy = "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n[lib]\n# BLOCK 4:\n# BLOCK 5:\n";
    let mut r_leg = CheckReport::default();
    let a_leg = audit_body_with_rules(
        Path::new("leg.toml"),
        legacy,
        MetadataFileKind::Toml,
        &rules,
        &mut r_leg,
    );
    if a_leg.tier != BodyTier::AlignedOutdated || r_leg.error_count() != 0 {
        return Err("body self-audit failed: clean legacy did not yield PASSED_OUTDATED");
    }

    let bad_dag = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n",
        "# @body_contract archetype=operational | acyclic_dag=true\n",
        "[[layers]]\nname = \"data\"\nrank = 0\nallowed_dependencies = [\"hal\"]\n",
        "[[layers]]\nname = \"hal\"\nrank = 2\nallowed_dependencies = []\n",
        "# BLOCK 4:\n# BLOCK 5:\n",
    );
    let mut r_bad = CheckReport::default();
    let a_bad = audit_body_with_rules(
        Path::new("upward_dag.toml"),
        bad_dag,
        MetadataFileKind::Toml,
        &rules,
        &mut r_bad,
    );
    if a_bad.tier != BodyTier::Misaligned || r_bad.error_count() == 0 {
        return Err("body self-audit failed: upward layer dependency escaped detection");
    }

    let bad_c_umbrella = concat!(
        "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n",
        "// @body_contract archetype=facade_umbrella|no_leak=true|zero_heap=true\n",
        "static inline int drift(void) { return 1; }\n",
        "// BLOCK 4:\n// BLOCK 5:\n",
    );
    let mut r_c_bad = CheckReport::default();
    let a_c_bad = audit_body_with_rules(
        Path::new("bad_umbrella.h"),
        bad_c_umbrella,
        MetadataFileKind::C,
        &rules,
        &mut r_c_bad,
    );
    if a_c_bad.tier != BodyTier::Misaligned || r_c_bad.error_count() == 0 {
        return Err("body self-audit failed: C facade_umbrella inline drift escaped detection");
    }

    Ok(())
}

#[cfg(test)]
#[allow(clippy::items_after_test_module)]
mod tests {
    use super::*;
    use crate::core::T4Verdict;

    fn sample_standard_body_c(archetype: &str, code_line: &str) -> String {
        let cap = format!("// +{}+{}+", "=".repeat(115), "=".repeat(19));
        let row = |left: &str, right: &str| -> String {
            let lpad = format!("{left:<113}");
            let rpad = format!("{right:<16}");
            format!("// || {lpad}|| {rpad}||")
        };
        let box_roof = |title: &str, right: &str| -> String {
            let head = format!("+---[ {title} ]");
            let dashes = "-".repeat(111usize.saturating_sub(head.len()));
            row(&format!("{head}{dashes}+"), right)
        };
        let box_floor = |right: &str| -> String {
            row(&format!("+{}+", "-".repeat(110)), right)
        };
        let code = |src: &str, right: &str| -> String {
            let lpad = format!("{src:<114}");
            let rpad = format!("{right:<16}");
            format!("{lpad}// | || {rpad}||")
        };
        let aside_roof = |title: &str, right: &str| -> String {
            let head = format!("  + - [ {title} ] ");
            let dashes = "-".repeat(110usize.saturating_sub(head.len()));
            row(&format!("{head}{dashes}+"), right)
        };
        let aside_floor = |right: &str| -> String {
            let body = " -".repeat(52);
            row(&format!("  +{body} - +"), right)
        };
        let mut out = vec![
            "// BLOCK 1: METADATA".to_string(),
            "// BLOCK 2: OPENING".to_string(),
            "".to_string(),
            cap.clone(),
            row(
                "BLOCK 3: BODY BLOCK | [EXEC] SYNTYNE | BODY --> AUDIT | C Header Body",
                "[Z:+1] BODY",
            ),
            cap.clone(),
            box_roof("B.0: Internal Org Chart | Z=0 HEAD", "[B.0] ORG CHART"),
            row("| Room [B.1] Header Contract", "[B.0] MAP"),
            box_floor("[B.0] END"),
            box_roof("B.1: Header Contract | Z=0 COGS", "[B.1] Z=0 BOX"),
        ];
        if !code_line.is_empty() {
            out.push(code(code_line, "[B.1] CODE"));
        } else {
            out.push(row("| Pure delegation surface with zero inline bodies.", "[B.1] MAP"));
        }
        out.extend([
            box_floor("[B.1] END"),
            aside_roof("WHY: Dual-Audience Rationale | Z=-1 SANCTUARY", "[Z:-1] WHY"),
            row("  : For Everyday Builders: Keeps C rules clear.", "[Z:-1] HUMAN"),
            row(
                "  : For Systems Programmers & Architects: Zero-heap freestanding C.",
                "[Z:-1] ENGINE",
            ),
            aside_floor("[Z:-1] FLOOR"),
            aside_roof("Contract & Block 4 Handoff | Z=-1 SANCTUARY", "[Z:-1] CONTRACT"),
            row(
                &format!(
                    "  : @body_contract archetype={archetype}|subsystems=1|\
                     no_leak=true|zero_heap=true"
                ),
                "[Z:-1] PROMISE",
            ),
            row("  : BODY --> AUDIT staged cleanly without Block 2/4/5 leaks.", "[Z:-1] READY"),
            aside_floor("[Z:-1] FLOOR"),
            cap,
            "// BLOCK 4: AUDIT".to_string(),
            "// BLOCK 5: CLOSING".to_string(),
        ]);
        out.join("\n")
    }

    fn sample_standard_body_toml() -> String {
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
            "# BLOCK 2: OPENING".to_string(),
            "".to_string(),
            cap.clone(),
            row(
                "BLOCK 3: BODY BLOCK | [EXEC] SYNTYNE | BODY --> AUDIT | Composable Cogs",
                "[Z:+1] BODY",
            ),
            cap.clone(),
            box_roof("B.0: Internal Org Chart | Z=0 HEAD", "[B.0] ORG CHART"),
            row("| Room [B.1] Downward Layer DAG (0..2) -> [B.2] Surfaces", "[B.0] MAP"),
            box_floor("[B.0] END"),
            box_roof("B.1: Downward Layer DAG | Z=0 COGS", "[B.1] Z=0 BOX"),
            code("[[layers]]", "[B.1] LAYER"),
            code("name = \"data\"", "[B.1] NAME"),
            code("rank = 0", "[B.1] RANK"),
            code("allowed_dependencies = []", "[B.1] DEPS"),
            code("[[layers]]", "[B.1] LAYER"),
            code("name = \"bedrock\"", "[B.1] NAME"),
            code("rank = 1", "[B.1] RANK"),
            code("allowed_dependencies = [\"data\"]", "[B.1] DEPS"),
            box_floor("[B.1] END"),
            box_roof("B.2: Elastic Surfaces | Z=0 CONTRACT", "[B.2] Z=0 BOX"),
            code("[surfaces]", "[B.2] SURFACES"),
            code("required = [\"clock_entropy\", \"display\"]", "[B.2] REQ"),
            box_floor("[B.2] END"),
            aside_roof("WHY: Dual-Audience Rationale | Z=-1 SANCTUARY", "[Z:-1] WHY"),
            row("  : For Everyday Builders: Lower ranks stay simple foundations.", "[Z:-1] HUMAN"),
            row(
                "  : For Systems Programmers & Architects: Acyclic downward layer DAG.",
                "[Z:-1] ENGINE",
            ),
            aside_floor("[Z:-1] FLOOR"),
            aside_roof("Contract & Block 4 Handoff | Z=-1 SANCTUARY", "[Z:-1] CONTRACT"),
            row(
                concat!(
                    "  : @body_contract archetype=operational|layers=2",
                    "|surfaces=2|acyclic_dag=true|no_leak=true",
                ),
                "[Z:-1] PROMISE",
            ),
            row("  : BODY --> AUDIT staged cleanly without Block 2/4/5 leaks.", "[Z:-1] READY"),
            aside_floor("[Z:-1] FLOOR"),
            cap,
            "# BLOCK 4: AUDIT".to_string(),
            "# BLOCK 5: CLOSING".to_string(),
        ];
        out.join("\n")
    }

    // -------------------------------------------------------------------------
    // Section 1: Always Pass (Full 140-Col STANDARD Body Terminal Image)
    // -------------------------------------------------------------------------

    #[test]
    fn test_body_sec1_always_pass_standard_body_image() {
        let rules = RuleSet::builtin_rev5();
        let src = sample_standard_body_toml();
        let mut r = CheckReport::default();
        let a = audit_body_with_rules(
            Path::new("std.toml"),
            &src,
            MetadataFileKind::Toml,
            &rules,
            &mut r,
        );
        assert_eq!(r.verdict(), T4Verdict::Proceed, "{:?}", r.issues);
        assert_eq!(a.tier, BodyTier::Standard, "gaps: {:?}", a.gaps);
        assert_eq!(r.body_standard, 1);
        assert_eq!(a.profile.observed_layers.len(), 2);
        assert_eq!(a.profile.observed_surfaces, 2);

        let c_fac = sample_standard_body_c("facade_umbrella", "");
        let mut r_cf = CheckReport::default();
        let a_cf = audit_body_with_rules(
            Path::new("facade.h"),
            &c_fac,
            MetadataFileKind::C,
            &rules,
            &mut r_cf,
        );
        assert_eq!(r_cf.verdict(), T4Verdict::Proceed, "{:?}", r_cf.issues);
        assert_eq!(a_cf.tier, BodyTier::Standard, "gaps: {:?}", a_cf.gaps);

        let c_op = sample_standard_body_c(
            "operational",
            "static inline int ok(void) { return 0; }",
        );
        let mut r_co = CheckReport::default();
        let a_co = audit_body_with_rules(
            Path::new("op.h"),
            &c_op,
            MetadataFileKind::C,
            &rules,
            &mut r_co,
        );
        assert_eq!(r_co.verdict(), T4Verdict::Proceed, "{:?}", r_co.issues);
        assert_eq!(a_co.tier, BodyTier::Standard, "gaps: {:?}", a_co.gaps);
        assert_eq!(a_co.profile.observed_c_inline_fns, 1);
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fractured Frame, Leaks, DAG Cycle, Reorder, >100)
    // -------------------------------------------------------------------------

    #[test]
    fn test_body_sec2_never_fail_rejects_leaks_dag_and_geometry() {
        let rules = RuleSet::builtin_rev5();
        let upward = sample_standard_body_toml().replacen(
            "allowed_dependencies = []",
            "allowed_dependencies = [\"bedrock\"]",
            1,
        );
        let mut r1 = CheckReport::default();
        let a1 = audit_body_with_rules(
            Path::new("upward.toml"),
            &upward,
            MetadataFileKind::Toml,
            &rules,
            &mut r1,
        );
        assert_eq!(a1.tier, BodyTier::Misaligned);
        assert!(!a1.profile.contradictions.is_empty());

        let leak_row = format!(
            "[dev-dependencies]{}# | || [B.2] LEAK       ||",
            " ".repeat(97)
        );
        let leaked: String = sample_standard_body_toml()
            .lines()
            .map(|l| {
                if l.contains("[surfaces]") {
                    leak_row.as_str()
                } else {
                    l
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        let mut r2 = CheckReport::default();
        let a2 = audit_body_with_rules(
            Path::new("leak.toml"),
            &leaked,
            MetadataFileKind::Toml,
            &rules,
            &mut r2,
        );
        assert_eq!(a2.tier, BodyTier::Misaligned);
        assert!(!a2.profile.leakage_violations.is_empty());

        let unclosed: String = sample_standard_body_toml()
            .lines()
            .filter(|l| !l.contains("[B.1] END"))
            .collect::<Vec<_>>()
            .join("\n");
        let mut r3 = CheckReport::default();
        let a3 = audit_body_with_rules(
            Path::new("openbox.toml"),
            &unclosed,
            MetadataFileKind::Toml,
            &rules,
            &mut r3,
        );
        assert_eq!(a3.tier, BodyTier::Misaligned);

        let swapped = sample_standard_body_toml()
            .replacen("B.1: Downward", "B.9_TMP", 1)
            .replacen("B.2: Elastic", "B.1: Downward", 1)
            .replacen("B.9_TMP", "B.2: Elastic", 1);
        let mut r4 = CheckReport::default();
        let a4 = audit_body_with_rules(
            Path::new("swap.toml"),
            &swapped,
            MetadataFileKind::Toml,
            &rules,
            &mut r4,
        );
        assert_eq!(a4.tier, BodyTier::Misaligned);

        let long_code = format!(
            "name = \"{}\"{}# | || [B.1] LONG      ||",
            "x".repeat(95),
            " ".repeat(11)
        );
        assert_eq!(long_code.len(), 140);
        let over100: String = sample_standard_body_toml()
            .lines()
            .map(|l| if l.contains("name = \"data\"") { long_code.as_str() } else { l })
            .collect::<Vec<_>>()
            .join("\n");
        let mut r5 = CheckReport::default();
        let a5 = audit_body_with_rules(
            Path::new("over100.toml"),
            &over100,
            MetadataFileKind::Toml,
            &rules,
            &mut r5,
        );
        assert_eq!(a5.tier, BodyTier::Misaligned);

        for (tag, arch, bad_line) in [
            ("c_stdio.h", "operational", "#include <stdio.h>"),
            ("c_heap.h", "operational", "void *p = malloc(8U);"),
            ("c_assert.h", "operational", "OMNI_STATIC_ASSERT(1, x, \"leak\");"),
            ("c_echo.h", "operational", "// @scripture_web_echo John 1:1"),
            ("c_umbrella.h", "facade_umbrella", "static inline int x(void) { return 1; }"),
        ] {
            let bad = sample_standard_body_c(arch, bad_line);
            let mut rc = CheckReport::default();
            let ac = audit_body_with_rules(
                Path::new(tag),
                &bad,
                MetadataFileKind::C,
                &rules,
                &mut rc,
            );
            assert_eq!(ac.tier, BodyTier::Misaligned, "missed {tag}");
            assert!(rc.error_count() > 0, "expected error for {tag}");
        }
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Legacy Rev 5 Passes Outdated Zero Errors)
    // -------------------------------------------------------------------------

    #[test]
    fn test_body_sec3_invariants_legacy_rev5_outdated_zero_errors() {
        let rules = RuleSet::builtin_rev5();
        let legacy = "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n[lib]\n# BLOCK 4:\n# BLOCK 5:\n";
        let mut r = CheckReport::default();
        let a = audit_body_with_rules(
            Path::new("legacy.toml"),
            legacy,
            MetadataFileKind::Toml,
            &rules,
            &mut r,
        );
        assert_eq!(a.tier, BodyTier::AlignedOutdated);
        assert_eq!(r.verdict(), T4Verdict::Proceed);
        assert!(a.gaps.iter().any(|g| g.contains("frame-140")));
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (Self-Audit Readiness Synthesis)
    // -------------------------------------------------------------------------

    #[test]
    fn test_body_sec4_emergence_readiness() {
        assert!(body_self_audit().is_ok());
        assert!(is_body_auditor_ready());
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

/// Returns `true` when [`body_self_audit`] succeeds cleanly.
pub fn is_body_auditor_ready() -> bool {
    body_self_audit().is_ok()
}
