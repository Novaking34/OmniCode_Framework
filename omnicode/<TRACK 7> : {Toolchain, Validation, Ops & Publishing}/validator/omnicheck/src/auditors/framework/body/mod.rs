// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Fractal Body Block Auditor: Engine of Cogs, DAG & Contract Truth )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/framework/body/mod.rs
// @id            omnicode.track7.validator.omnicheck.auditors.body
// @layer         Track 7: Automated Toolchain - Fractal Block 3 Body Auditor
// @archetype     operational | sovereign_body_validator
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-22
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck`)
// @role          Classify Block 3 Conformance, Verify DAG & Block Leakage
// @maturity      Option A Active | Quad-State T4 & Open-Ended B.0..B.N Parser
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N + L^2) single-pass Block 3 scanner & layer DAG verifier
// @seams         in: core + rules + metadata | out: all format auditors + cli
// @invariants    1. Universal 5-Block Lifecycle Protocol (Option A 143+1 LF).
//                2. Quad-State Block 3 classification: +1:STANDARD, 0:MINIMAL,
//                   -1:OUTDATED ([EXEC]/140/legacy), or NULL:ERROR without
//                   breaking clean legacy Rev 5 or minimal skeleton buffers.
//                3. Verifies B.0 -> B.1..B.N order/shapes and @body_contract
//                   honesty (DAGs, target counts, no_inline, zero leaks).
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Validates Block 3 (`BODY BLOCK` -- `HOW & WHY`) as a composable engine of
//   protocols and functional rooms across manifests, CMake recipes, C/Rust,
//   and manuals using `B.0` ordered lists and open-ended `B.1..B.N` chambers.
//
//   ### For Everyday Builders & Non-Programmers:
//   Checks the main workshop room of each file to confirm there is a clear
//   ordered index (`B.0`), tagged cog/protocol rooms (`B.1..B.N`), plain
//   rationale notes, and zero setup or verification/closing clutter inside.
//
//   ### For Systems Programmers & Validator Architects:
//   Reuses `core::find_body_frame_span` and `metadata::inspect_framed_image_span`,
//   cross-checks `B.0` `[Square]`/`<Triangle>`/`{Circle}` manifests against
//   `B.1..B.N` rooms, enforces Quad-State T4 (`+1`/`0`/`-1`/`NULL`), and
//   rejects any contradiction against declared `@body_contract` promises.
// =============================================================================

//! Fractal Block 3 (`BODY BLOCK`) engine-of-cogs & contract honesty auditor.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Auditor Identifier, Body Contract Profile & Three-Tier Assessment )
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
use crate::auditors::opening::{
    has_c_call_token, has_rust_heap_alloc, has_rust_std_import, has_standalone_c_ident,
    has_standalone_rust_ident, scan_go_import_line,
};
use crate::common::lex::{strip_c_comments_on_line, strip_rust_comments_on_line};
use crate::common::paths::{
    is_cargo_config_toml_path, is_cargo_manifest_toml_path, is_cargo_strict_toml_path,
    is_cmake_module_path,
};
use crate::core::{
    AuditScope, BodyTier, CheckReport, GroupCoord, SubsectionCoord,
    audit_subsection_group_hierarchy, find_body_card_spans, find_open_border_adoc_span,
    is_block_banner_line, is_open_border_beam, is_supported_vault_width, strip_unquoted_hash,
    strip_vault_comment_prefix, vault_pillar_idx_for_width, vault_room_right_idx_for_width,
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
    /// True when `BLOCK 3:` opens a wide Sovereign Body Terminal-Image Card (`140` or `143` cols).
    pub has_140_frame: bool,
    /// Detected width of the Body Card (`143`, `140`, or `0`).
    pub detected_vault_cols: usize,
    /// True when `[B.0]` / `B.0:` Internal Org Chart navigation map appears.
    pub has_org_chart: bool,
    /// Ordered `(room_idx, shape_class)` pairs parsed from `B.0` (e.g. `B.1..B.N`).
    pub org_chart_rooms: Vec<(usize, Option<String>)>,
    /// Detected ordered room indices (`1..=N`) declared via `B.1..B.N` below `B.0`.
    pub rooms_found: Vec<usize>,
    /// Working `Z=0` subsystem rooms (`B.1..B.K-1`) excluding the `Z=-1` Sanctuary room.
    pub working_rooms: Vec<usize>,
    /// Shape classifications observed directly on `B.1..B.N` headings below `B.0`.
    pub room_shapes: BTreeMap<usize, Option<String>>,
    /// Ordered two-level subsection indices `(section, subsection)` seen below `B.0`.
    pub subsections_found: Vec<(usize, usize)>,
    /// Extracted 3-level `Subsection` coordinates (`---[ B.y.z: ... ]---`) inside Block 3.
    pub hierarchy_subsections_found: Vec<SubsectionCoord>,
    /// Extracted 4-level `Group` coordinates (`- - [ Group B.y.z.<g>: ... ] - -`) inside Block 3.
    pub groups_found: Vec<GroupCoord>,
    /// `Z=0` working rooms missing complete `DOC: WHAT / WHY / HOW` co-located triads.
    pub working_rooms_missing_doc: Vec<usize>,
    /// `Z=0` working rooms containing zero `B.x.y` internal subsections.
    pub working_rooms_missing_subsections: Vec<usize>,
    /// Line numbers carrying forbidden blank right-hand outer gutters (`||                 ||`).
    pub blank_gutter_lines: Vec<usize>,
    /// Non-Cargo tables placed inside Cargo-strict Block 3 (`class=cargo_body`).
    pub cargo_body_forbidden_tables: Vec<(usize, String)>,
    /// Detected `Z=+1`, `Z=0`, `Z=-1` markers inside Block 3.
    pub z_markers_found: Vec<String>,
    /// True when canonical `[PROTO]` + `BODY --> AUDIT` flow gate appears.
    pub has_proto_flow: bool,
    /// True when legacy `[EXEC]` + `BODY --> AUDIT` flow marker appears without `[PROTO]`.
    pub has_legacy_exec_flow: bool,
    /// True when either canonical `[PROTO]` or legacy `[EXEC]` `BODY --> AUDIT` gate appears.
    pub has_flow_gate: bool,
    /// True when minimal/skeleton marker (`@archetype skeleton` / `@body_skeleton`) appears.
    pub has_skeleton_marker: bool,
    /// True when unframed Block 3 holds active legacy code/tables or `Sub-Assembly 3.x`.
    pub has_legacy_active_code: bool,
    /// True when dual-audience Block 3 rationale (`Everyday` + `Systems`/`Architect`) appears.
    pub has_dual_audience: bool,
    /// True when tri-audience Block 3 rationale (`Everyday` + `Intermediate` + `Senior`) appears.
    pub has_tri_audience: bool,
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
    /// Observed `[alias]` entries inside Cargo config Block 3 (`portable_aliases`).
    pub observed_aliases: usize,
    /// True when strict Rust / Clippy lint tables appear inside Cargo/slate Block 3.
    pub observed_strict_lints: bool,
    /// True when strict `-Werror` / `OMNI_BEDROCK_STRICT_FLAGS` wiring appears in Block 3.
    pub observed_strict_link: bool,
    /// CMake `function(...)` or `.slate` `[ [cmake.cogs] ]` cog identifiers seen in Block 3.
    pub observed_factories: Vec<String>,
    /// True when heap allocator calls (`malloc`, `free`, etc.) appear in Block 3.
    pub observed_has_heap_alloc: bool,
    /// True when active Block 3 C code uses raw `NULL` instead of `OMNI_NULL`.
    pub observed_c_raw_null: bool,
    /// Count of `static inline` C/C++ definitions found directly in Block 3.
    pub observed_c_inline_fns: usize,
    /// True when Block 3 C/C++ active code performs `#include` or `_MASK`/`_NEED_` routing.
    pub observed_c_include_or_mask: bool,
    /// Count of `pub fn` / `pub const fn` Rust definitions found directly in Block 3.
    pub observed_rust_pub_fns: usize,
    /// True when active Block 3 Rust code imports `std::` / `alloc::`.
    pub observed_rust_std_import: bool,
    /// True when active Block 3 Rust code uses standalone `unsafe`.
    pub observed_rust_unsafe: bool,
    /// True when active Block 3 Go code imports `"C"` (CGO).
    pub observed_go_cgo: bool,
    /// True when active Block 3 Go code imports an external dotted module path.
    pub observed_go_external_import: bool,
    /// Jurisdiction leakage findings (Block 2/4/5 sections placed inside Block 3).
    pub leakage_violations: Vec<(usize, String)>,
    /// Hard geometry or monotonic ordering errors on a declared `140`-col Body Image.
    pub frame_geometry_errors: Vec<(usize, String)>,
    /// Direct contradictions between declared `@body_contract` and live Block 3 code.
    pub contradictions: Vec<String>,
    /// True when Block 3 uses modern `100`-col tagged open-border ceilings/floors.
    pub is_open_border_doc: bool,
    /// True when Block 3 contains legacy floating `+ - [ DOC: ... ] - +` sub-boxes.
    pub has_detached_doc_subbox: bool,
    /// Count of non-trivial bare numeric magic literals detected inside C/C++ Block 3 code.
    pub observed_c_magic_literals: usize,
}

/// Complete quad-state Block 3 assessment outcome for a single audited file.
#[derive(Debug, Clone)]
pub struct BodyAssessment {
    /// Final quad-state classification (`Standard`, `Minimal`, `AlignedOutdated`, `Misaligned`).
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
    extract_body_profile_inner(None, text, kind, rules, AuditScope::WholeFile)
}

fn extract_body_profile_inner(
    path: Option<&Path>,
    text: &str,
    kind: MetadataFileKind,
    rules: &RuleSet,
    scope: AuditScope,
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
        && (strip_vault_comment_prefix(lines[block3_idx - 1]).starts_with("+===")
            || (kind == MetadataFileKind::Adoc
                && is_open_border_beam(lines[block3_idx - 1], rules.adoc_ceiling_cols))
            || (kind == MetadataFileKind::Md
                && crate::core::is_tagged_open_border_md_open(
                    lines[block3_idx - 1],
                    rules.md_ceiling_cols,
                )))
    {
        block3_idx - 1
    } else {
        block3_idx
    };

    if lines[..block3_idx].iter().any(|l| {
        let lower = l.to_ascii_lowercase();
        lower.contains("@archetype") && lower.contains("skeleton")
            || lower.contains("@body_skeleton")
    }) {
        prof.has_skeleton_marker = true;
    }

    let cargo_strict =
        kind == MetadataFileKind::Toml && path.is_some_and(is_cargo_strict_toml_path);
    let cmake_module = (kind == MetadataFileKind::Cmake)
        .then(|| path.map(is_cmake_module_path))
        .flatten();
    let block3_lines = &lines[scan_start..block4_idx];
    let (h_subs, h_grps, h_errs) =
        audit_subsection_group_hierarchy('B', block3_lines, scan_start + 1);
    prof.hierarchy_subsections_found = h_subs;
    prof.groups_found = h_grps;
    prof.frame_geometry_errors.extend(h_errs);
    scan_block3_cogs_and_wiring(
        block3_lines,
        scan_start + 1,
        path,
        kind,
        cargo_strict,
        rules,
        &mut prof,
    );
    verify_body_contract_consistency(
        &lines[..block3_idx],
        path,
        kind,
        cargo_strict,
        cmake_module,
        scope,
        rules,
        &mut prof,
    );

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
    let spans = find_body_card_spans(
        text,
        block3_line,
        block4_line,
        rules.max_line_cols,
        rules.vault_cols,
    );
    if !spans.is_empty() {
        prof.has_140_frame = true;
        let first = spans[0];
        prof.detected_vault_cols = lines
            .get(first.0.saturating_sub(1))
            .copied()
            .map_or(rules.vault_cols, str::len);
        for (start_ln, end_ln) in spans {
            let span = &lines[start_ln - 1..end_ln];
            let errs = inspect_framed_image_span(
                span,
                start_ln,
                "Body Image",
                kind == MetadataFileKind::Frame,
                rules,
            );
            prof.frame_geometry_errors.extend(errs);
        }
        return;
    }

    if kind == MetadataFileKind::Adoc {
        if let Some((start_ln, end_ln)) = find_open_border_adoc_span(
            lines,
            block3_line,
            block4_line,
            rules.adoc_ceiling_cols,
        ) {
            prof.has_140_frame = true;
            let span = &lines[start_ln - 1..end_ln];
            let first_len = span.first().copied().map_or(rules.adoc_ceiling_cols, str::len);
            prof.detected_vault_cols = first_len;
            prof.is_open_border_doc = crate::core::is_tagged_open_border_adoc_open(
                lines[start_ln - 1],
                rules.adoc_ceiling_cols,
            );
            let max_cols = if prof.is_open_border_doc {
                rules.adoc_max_line_cols
            } else {
                crate::core::effective_adoc_max_line_cols(text, rules)
            };
            prof.frame_geometry_errors.extend(inspect_open_border_adoc_span(
                span,
                start_ln,
                "Body Image",
                rules.adoc_ceiling_cols,
                max_cols,
            ));
            return;
        }
        let lo = block3_line.saturating_sub(2);
        let hi = (block3_line + 1).min(lines.len()).min(block4_line - 1);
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
                "Block 3 Open-Border Body opens without closing `===...===` floor".into(),
            ));
            return;
        }
    } else if kind == MetadataFileKind::Md {
        if let Some((start_ln, end_ln)) = crate::core::find_open_border_md_span(
            lines,
            block3_line,
            block4_line,
            rules.md_ceiling_cols,
        ) {
            prof.has_140_frame = true;
            prof.is_open_border_doc = true;
            let span = &lines[start_ln - 1..end_ln];
            prof.detected_vault_cols = span
                .first()
                .copied()
                .map_or(rules.md_ceiling_cols, str::len);
            prof.frame_geometry_errors.extend(
                crate::auditors::metadata::inspect_open_border_md_span(
                    span,
                    start_ln,
                    "Body Image",
                    rules.md_ceiling_cols,
                    rules.md_max_line_cols,
                ),
            );
            return;
        }
        if block3_line >= 1
            && block3_line <= lines.len()
            && crate::core::is_tagged_open_border_md_open(
                lines[block3_line - 1],
                rules.md_ceiling_cols,
            )
        {
            prof.has_140_frame = true;
            prof.is_open_border_doc = true;
            prof.frame_geometry_errors.push((
                block3_line,
                "Block 3 Open-Border Body opens without closing HTML floor".into(),
            ));
            return;
        }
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
    in_c_macro_def: bool,
    rust_block_depth: usize,
    in_go_block_comment: bool,
    in_go_import_block: bool,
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

fn extract_shape_tag(clean: &str) -> Option<String> {
    let lower = clean.to_ascii_lowercase();
    if lower.contains("[square]") || lower.contains("{square}") {
        Some("square".to_string())
    } else if lower.contains("<triangle>") || lower.contains("[triangle]") {
        Some("triangle".to_string())
    } else if lower.contains("{circle}") || lower.contains("[circle]") {
        Some("circle".to_string())
    } else {
        None
    }
}

fn extract_b_numbers(s: &str, accept_brackets: bool) -> Vec<usize> {
    let mut nums = Vec::new();
    let bytes = s.as_bytes();
    let mut i = 0usize;
    while i + 2 < bytes.len() {
        if bytes[i] == b'B' && bytes[i + 1] == b'.' {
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
                        || (accept_brackets && bytes[j] == b']'));
                if next_ok
                    && let Ok(n) = s[i + 2..j].parse::<usize>()
                    && n >= 1
                    && !nums.contains(&n)
                {
                    nums.push(n);
                }
            }
            i = j;
        } else {
            i += 1;
        }
    }
    nums
}

fn detect_room_decl_and_shape(clean: &str) -> Option<(usize, Option<String>)> {
    if clean.contains("BLOCK 3:") || clean.contains("SYNTYNE") {
        return None;
    }
    let nums = extract_b_numbers(clean, false);
    nums.first().map(|&n| (n, extract_shape_tag(clean)))
}

fn is_b0_header_line(clean: &str) -> bool {
    !clean.contains("Level 2 ")
        && !clean.contains("BLOCK 3:")
        && (clean.contains("B.0:") || clean.contains("[B.0]") || clean.contains("(B.0)"))
}

fn is_b0_closing_boundary(raw_line: &str, clean: &str) -> bool {
    clean.starts_with("+===")
        || (strip_vault_comment_prefix(raw_line).starts_with("|| +---") && !clean.contains('['))
}

fn is_sanctuary_room_header(raw_line: &str, clean: &str) -> bool {
    raw_line.contains("Z=-1")
        || raw_line.contains("[Z:-1]")
        || (!raw_line.contains("Z=0") && clean.to_ascii_uppercase().contains("SANCTUARY"))
        || clean.starts_with("+ - [")
}

fn detect_doc_triad_marker(clean: &str) -> Option<u8> {
    let body = clean.trim_start_matches('|').trim_start();
    if body.starts_with("DOC: WHAT") {
        Some(0)
    } else if body.starts_with("DOC: WHY") {
        Some(1)
    } else if body.starts_with("DOC: HOW") {
        Some(2)
    } else {
        None
    }
}

fn detect_subsection_decl(raw_line: &str, clean: &str) -> Option<(usize, usize)> {
    let body = clean.trim_start_matches('|').trim_start();
    if body.starts_with("DOC:")
        || body.starts_with("For Everyday")
        || body.starts_with("For Intermediate")
        || body.starts_with("For Senior")
        || body.starts_with("For Systems")
        || body.starts_with('@')
        || clean.contains("BLOCK 3:")
        || clean.contains("Level 2 ")
    {
        return None;
    }
    let rt = raw_line.trim_start();
    let is_explicit = body.starts_with("---[")
        || body.starts_with("--- ")
        || body.starts_with("B.")
        || rt.starts_with("# ---[")
        || rt.starts_with("# B.")
        || rt.starts_with("// ---[")
        || rt.starts_with("// B.");
    if !is_explicit {
        return None;
    }
    let bytes = body.as_bytes();
    for i in 0..bytes.len().saturating_sub(4) {
        if bytes[i] == b'B' && bytes[i + 1] == b'.' {
            let prev_ok = i == 0 || matches!(bytes[i - 1], b' ' | b'[' | b'(' | b'-');
            if !prev_ok {
                continue;
            }
            let mut j = i + 2;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            if j == i + 2 || j >= bytes.len() || bytes[j] != b'.' {
                continue;
            }
            let sec_str = &body[i + 2..j];
            let mut k = j + 1;
            while k < bytes.len() && bytes[k].is_ascii_digit() {
                k += 1;
            }
            if k == j + 1 {
                continue;
            }
            let next_ok =
                k >= bytes.len() || matches!(bytes[k], b':' | b']' | b')' | b' ');
            if !next_ok {
                continue;
            }
            if let (Ok(sec), Ok(sub_idx)) =
                (sec_str.parse::<usize>(), body[j + 1..k].parse::<usize>())
                && sec >= 1
                && sub_idx >= 1
            {
                return Some((sec, sub_idx));
            }
        }
    }
    None
}

fn verify_b0_room_contract(scan_start_ln: usize, prof: &mut BodyContractProfile) {
    let mut prev_b0 = 0usize;
    for (idx, (n, decl_shape)) in prof.org_chart_rooms.iter().enumerate() {
        if idx > 0 && *n <= prev_b0 {
            prof.frame_geometry_errors.push((
                scan_start_ln,
                format!(
                    "Block 3 B.0 org chart lists B.{n} out of monotonic order after B.{prev_b0}"
                ),
            ));
        }
        prev_b0 = *n;

        if !prof.rooms_found.contains(n) {
            prof.frame_geometry_errors.push((
                scan_start_ln,
                format!(
                    "Block 3 B.0 org chart lists B.{n}, which has no matching B.{n} chamber below"
                ),
            ));
            continue;
        }

        if let Some(ds) = decl_shape
            && let Some(Some(rs)) = prof.room_shapes.get(n)
            && ds != rs
        {
            prof.frame_geometry_errors.push((
                scan_start_ln,
                format!(
                    "Block 3 room B.{n} shape mismatch: B.0 declares {ds} while B.{n} declares {rs}"
                ),
            ));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn scan_block3_cogs_and_wiring(
    block3_lines: &[&str],
    scan_start_ln: usize,
    path: Option<&Path>,
    kind: MetadataFileKind,
    cargo_strict: bool,
    rules: &RuleSet,
    prof: &mut BodyContractProfile,
) {
    let mut has_everyday = false;
    let mut has_intermediate = false;
    let mut has_systems = false;
    let mut has_proto = false;
    let mut has_exec = false;
    let mut has_flow_arrow = false;
    let mut in_b0_box = false;
    let mut in_sanctuary_aside = false;
    let mut working_rooms: Vec<usize> = Vec::new();
    let mut sanctuary_rooms: BTreeSet<usize> = BTreeSet::new();
    let mut room_doc_flags: BTreeMap<usize, (bool, bool, bool)> = BTreeMap::new();
    let mut room_last_sub: BTreeMap<usize, usize> = BTreeMap::new();
    let mut room_sub_count: BTreeMap<usize, usize> = BTreeMap::new();
    let mut st = BodyScanState::default();

    for (rel_idx, &raw_line) in block3_lines.iter().enumerate() {
        let line_no = scan_start_ln + rel_idx;
        if kind == MetadataFileKind::Adoc && raw_line.trim() == "////" {
            st.last_room = 0;
            in_b0_box = false;
            in_sanctuary_aside = false;
            continue;
        }
        if matches!(
            kind,
            MetadataFileKind::Toml | MetadataFileKind::Cmake | MetadataFileKind::C
        ) && is_supported_vault_width(raw_line.len(), rules.vault_cols)
            && raw_line.ends_with("||                 ||")
        {
            prof.blank_gutter_lines.push(line_no);
        }
        let is_open_seam = prof.is_open_border_doc
            && ((kind == MetadataFileKind::Adoc
                && crate::core::is_tagged_open_border_adoc_seam(raw_line, rules.adoc_ceiling_cols))
                || (kind == MetadataFileKind::Md
                    && crate::core::is_tagged_open_border_md_seam(
                        raw_line,
                        rules.md_ceiling_cols,
                    )));
        let clean = strip_metadata_line_decor(raw_line, rules.vault_cols);
        if clean.starts_with("+ - [ DOC:") || clean.starts_with("+ - [DOC:") {
            prof.has_detached_doc_subbox = true;
        }
        if clean.contains("@body_skeleton")
            || clean.to_ascii_lowercase().contains("archetype=skeleton")
        {
            prof.has_skeleton_marker = true;
        }
        if clean.contains("Sub-Assembly 3.") || clean.contains("Sub-Cog") {
            prof.has_legacy_active_code = true;
        }
        if is_open_seam && raw_line.contains(" end::") {
            in_b0_box = false;
        }
        if clean.contains("B.0:")
            || clean.contains("[B.0]")
            || clean.contains("(B.0)")
            || (is_open_seam && clean.contains("T.0:"))
        {
            prof.has_org_chart = true;
        }

        if is_b0_header_line(&clean) || (is_open_seam && clean.contains("T.0:")) {
            in_b0_box = true;
            in_sanctuary_aside = false;
        } else if in_b0_box {
            if is_b0_closing_boundary(raw_line, &clean)
                || detect_room_decl_and_shape(&clean).is_some()
            {
                in_b0_box = false;
            } else {
                let b0_nums = extract_b_numbers(&clean, true);
                let shape = extract_shape_tag(&clean);
                for n in b0_nums {
                    if let Some(entry) = prof.org_chart_rooms.iter_mut().find(|(num, _)| *num == n)
                    {
                        if entry.1.is_none() && shape.is_some() {
                            entry.1 = shape.clone();
                        }
                    } else {
                        prof.org_chart_rooms.push((n, shape.clone()));
                    }
                }
            }
        }

        if !in_b0_box && prof.is_open_border_doc {
            if is_open_seam
                && let Some(t_pos) = raw_line.find("[ T.")
                && let Some(colon_rel) = raw_line[t_pos + 4..].find(':')
                && let Ok(n) = raw_line[t_pos + 4..t_pos + 4 + colon_rel].trim().parse::<usize>()
                && n >= 1
            {
                if !prof.rooms_found.contains(&n) {
                    prof.rooms_found.push(n);
                }
                if n < st.last_room {
                    let last = st.last_room;
                    let msg = format!(
                        "Out-of-order Block 3 chambers: T.{last} declared before T.{n}"
                    );
                    prof.frame_geometry_errors.push((line_no, msg));
                } else {
                    st.last_room = n;
                }
            }
        } else if !in_b0_box {
            if let Some((n, shape)) = detect_room_decl_and_shape(&clean)
                && n >= 1
            {
                if !prof.rooms_found.contains(&n) {
                    prof.rooms_found.push(n);
                }
                let entry = prof.room_shapes.entry(n).or_insert(None);
                if entry.is_none() {
                    *entry = shape;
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
                if is_sanctuary_room_header(raw_line, &clean) {
                    in_sanctuary_aside = true;
                    sanctuary_rooms.insert(n);
                    working_rooms.retain(|&w| w != n);
                } else {
                    in_sanctuary_aside = false;
                    if !sanctuary_rooms.contains(&n) && !working_rooms.contains(&n) {
                        working_rooms.push(n);
                    }
                }
            } else if is_sanctuary_room_header(raw_line, &clean) {
                in_sanctuary_aside = true;
            }

            if let Some((sec, sub_idx)) = detect_subsection_decl(raw_line, &clean) {
                prof.subsections_found.push((sec, sub_idx));
                if st.last_room == 0 || sec != st.last_room {
                    prof.frame_geometry_errors.push((
                        line_no,
                        format!(
                            "Block 3 subsection B.{sec}.{sub_idx} declared outside parent section \
                             B.{sec} (active: B.{})",
                            st.last_room
                        ),
                    ));
                } else {
                    let prev_sub = room_last_sub.get(&sec).copied().unwrap_or(0);
                    if sub_idx <= prev_sub {
                        prof.frame_geometry_errors.push((
                            line_no,
                            format!(
                                "Out-of-order Block 3 subsection: B.{sec}.{sub_idx} declared \
                                 after B.{sec}.{prev_sub}"
                            ),
                        ));
                    } else {
                        room_last_sub.insert(sec, sub_idx);
                        *room_sub_count.entry(sec).or_insert(0) += 1;
                    }
                }
            }

            if !in_sanctuary_aside
                && st.last_room > 0
                && !sanctuary_rooms.contains(&st.last_room)
                && let Some(slot) = detect_doc_triad_marker(&clean)
            {
                let entry = room_doc_flags
                    .entry(st.last_room)
                    .or_insert((false, false, false));
                match slot {
                    0 => entry.0 = true,
                    1 => entry.1 = true,
                    2 => entry.2 = true,
                    _ => {}
                }
            }
        }
        for z in &rules.meta_z_markers {
            if (raw_line.contains(z.as_str()) || contains_z_compact(raw_line, z))
                && !prof.z_markers_found.contains(z)
            {
                prof.z_markers_found.push(z.clone());
            }
        }
        if is_block_banner_line(raw_line, "BLOCK 3:")
            || raw_line.contains("SYNTYNE")
            || (raw_line.contains("BODY") && raw_line.contains("AUDIT"))
        {
            if raw_line.contains("[PROTO]") || raw_line.contains("PROTO") {
                has_proto = true;
            }
            if raw_line.contains("[EXEC]") || raw_line.contains("EXEC") {
                has_exec = true;
            }
            if raw_line.contains("-->") && raw_line.contains("BODY") && raw_line.contains("AUDIT") {
                has_flow_arrow = true;
            }
        }
        let raw_low = raw_line.to_ascii_lowercase();
        if raw_low.contains("for everyday")
            || raw_low.contains("everyday:")
            || raw_low.contains("layman")
            || raw_low.contains("plain prose")
        {
            has_everyday = true;
        }
        if raw_low.contains("for intermediate") || raw_low.contains("intermediate:") {
            has_intermediate = true;
        }
        if raw_low.contains("for systems")
            || raw_low.contains("systems :")
            || raw_low.contains("for senior")
            || raw_low.contains("cpi-si")
            || raw_low.contains("engine architects")
            || raw_low.contains("systems architects")
            || raw_low.contains("expert")
            || raw_low.contains("architect")
        {
            has_systems = true;
        }
        let body_trim = raw_line
            .trim()
            .strip_suffix("-->")
            .unwrap_or(raw_line.trim())
            .trim();
        let body_html = body_trim.strip_prefix("<!-- ").unwrap_or("");
        if let Some(after) = clean.strip_prefix("@body_contract+") {
            parse_kv_pipe_tokens(after, &mut prof.declared_contract);
        } else if let Some(after) = body_trim.strip_prefix("# @body_contract+") {
            parse_kv_pipe_tokens(after, &mut prof.declared_contract);
        } else if let Some(after) = body_trim.strip_prefix("// @body_contract+") {
            parse_kv_pipe_tokens(after, &mut prof.declared_contract);
        } else if let Some(after) = clean.strip_prefix("@body_contract") {
            parse_kv_pipe_tokens(after, &mut prof.declared_contract);
        } else if let Some(after) = body_trim.strip_prefix("# @body_contract") {
            parse_kv_pipe_tokens(after, &mut prof.declared_contract);
        } else if let Some(after) = body_trim.strip_prefix("// @body_contract") {
            parse_kv_pipe_tokens(after, &mut prof.declared_contract);
        } else if let Some(after) = body_trim.strip_prefix("// :body-contract:") {
            parse_kv_pipe_tokens(after, &mut prof.declared_contract);
        } else if let Some(after) = body_html.strip_prefix(":body-contract:") {
            parse_kv_pipe_tokens(after, &mut prof.declared_contract);
        } else if let Some(after) = body_html.strip_prefix("@body_contract:") {
            parse_kv_pipe_tokens(after, &mut prof.declared_contract);
        }

        if !clean.is_empty() && !is_block_banner_line(raw_line, "BLOCK 3:") {
            prof.has_content = true;
        }

        inspect_block3_active_line(
            raw_line,
            line_no,
            path,
            kind,
            cargo_strict,
            rules,
            &mut st,
            prof,
        );
    }

    prof.working_rooms = working_rooms.clone();
    for r in working_rooms {
        if sanctuary_rooms.contains(&r) {
            continue;
        }
        if room_doc_flags.get(&r).copied() != Some((true, true, true)) {
            prof.working_rooms_missing_doc.push(r);
        }
        if room_sub_count.get(&r).copied().unwrap_or(0) == 0 {
            prof.working_rooms_missing_subsections.push(r);
        }
    }

    st.flush_layer(prof);
    if kind == MetadataFileKind::Frame && !st.pending_frame_layer.is_empty() {
        parse_frame_layer_stmt(&st.pending_frame_layer, prof);
    }
    if st.saw_rust_lint && st.saw_clippy_lint {
        prof.observed_strict_lints = true;
    }
    prof.has_dual_audience = has_everyday && has_systems;
    prof.has_tri_audience = has_everyday && has_intermediate && has_systems;
    prof.has_proto_flow = has_proto && has_flow_arrow;
    prof.has_legacy_exec_flow = !has_proto && has_exec && has_flow_arrow;
    prof.has_flow_gate = prof.has_proto_flow || prof.has_legacy_exec_flow;

    if prof.has_140_frame && prof.has_proto_flow && !prof.is_open_border_doc
        && kind != MetadataFileKind::Adoc
    {
        verify_b0_room_contract(scan_start_ln, prof);
    }
}

#[allow(clippy::too_many_arguments)]
fn inspect_block3_active_line(
    raw_line: &str,
    line_no: usize,
    path: Option<&Path>,
    kind: MetadataFileKind,
    cargo_strict: bool,
    rules: &RuleSet,
    st: &mut BodyScanState,
    prof: &mut BodyContractProfile,
) {
    if matches!(kind, MetadataFileKind::Adoc | MetadataFileKind::Md) {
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
        inspect_c_block3_line(raw_line, line_no, path, rules, st, prof);
        return;
    }
    if kind == MetadataFileKind::Rust {
        inspect_rust_block3_line(raw_line, line_no, path, rules, st, prof);
        return;
    }
    if kind == MetadataFileKind::Go {
        inspect_go_block3_line(raw_line, line_no, st, prof);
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
        if !prof.has_140_frame {
            prof.has_legacy_active_code = true;
        }
        inspect_cmake_block3_line(active, line_no, prof);
        return;
    }
    if kind == MetadataFileKind::Slate {
        if !prof.has_140_frame {
            prof.has_legacy_active_code = true;
        }
        inspect_slate_block3_line(active, line_no, st, prof);
        return;
    }
    if kind == MetadataFileKind::Toml {
        if !prof.has_140_frame {
            prof.has_legacy_active_code = true;
        }
        inspect_toml_block3_line(active, line_no, path, cargo_strict, st, prof);
    }
}

fn inspect_tablet_block3_line(
    raw_line: &str,
    vault_cols: usize,
    prof: &mut BodyContractProfile,
) {
    if !is_supported_vault_width(raw_line.len(), vault_cols) || !raw_line.starts_with("|| ") {
        return;
    }
    let p = vault_pillar_idx_for_width(raw_line.len());
    let r = vault_room_right_idx_for_width(raw_line.len());
    if let Some(gutter) = raw_line
        .get(p + 3..raw_line.len().saturating_sub(2))
        .map(str::trim)
    {
        if gutter.contains("[TIER ") {
            prof.observed_tiers += 1;
        }
        if gutter.contains("[SURF ") {
            prof.observed_surfaces += 1;
        }
    }
    if raw_line.starts_with("|| | ")
        && raw_line.get(p..p + 2) == Some("||")
        && let Some(court) = raw_line.get(4..r).map(str::trim)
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

/// Counts bare non-trivial numeric magic literals (outside `{-2, -1, 0, 1}`) on one C/C++ line.
fn count_c_magic_literals(code: &str) -> usize {
    let trimmed = code.trim_start();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return 0;
    }
    let bytes = code.as_bytes();
    let mut count = 0usize;
    let mut in_str = false;
    let mut in_chr = false;
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if in_str {
            if b == b'\\' {
                i += 2;
                continue;
            }
            if b == b'"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        if in_chr {
            if b == b'\\' {
                i += 2;
                continue;
            }
            if b == b'\'' {
                in_chr = false;
            }
            i += 1;
            continue;
        }
        if b == b'"' {
            in_str = true;
            i += 1;
            continue;
        }
        if b == b'\'' {
            in_chr = true;
            i += 1;
            continue;
        }
        let prev_ident = i > 0
            && (bytes[i - 1].is_ascii_alphanumeric()
                || bytes[i - 1] == b'_'
                || bytes[i - 1] == b'.');
        if b.is_ascii_digit() && !prev_ident {
            let start = i;
            if b == b'0'
                && i + 1 < bytes.len()
                && matches!(bytes[i + 1], b'x' | b'X' | b'b' | b'B')
            {
                i += 2;
                while i < bytes.len() && (bytes[i].is_ascii_hexdigit() || bytes[i] == b'\'') {
                    i += 1;
                }
            } else {
                while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'\'') {
                    i += 1;
                }
            }
            let num_slice = &code[start..i];
            while i < bytes.len() && matches!(bytes[i], b'u' | b'U' | b'l' | b'L') {
                i += 1;
            }
            let val_opt = if let Some(hex) = num_slice
                .strip_prefix("0x")
                .or_else(|| num_slice.strip_prefix("0X"))
            {
                u64::from_str_radix(&hex.replace('\'', ""), 16).ok()
            } else if let Some(bin) = num_slice
                .strip_prefix("0b")
                .or_else(|| num_slice.strip_prefix("0B"))
            {
                u64::from_str_radix(&bin.replace('\'', ""), 2).ok()
            } else {
                num_slice.replace('\'', "").parse::<u64>().ok()
            };
            let prev_minus = code[..start].trim_end().ends_with('-');
            let is_trivial = matches!(val_opt, Some(0 | 1)) || (prev_minus && val_opt == Some(2));
            if !is_trivial {
                count += 1;
            }
            continue;
        }
        i += 1;
    }
    count
}

fn inspect_c_block3_line(
    raw_line: &str,
    line_no: usize,
    path: Option<&Path>,
    rules: &RuleSet,
    st: &mut BodyScanState,
    prof: &mut BodyContractProfile,
) {
    if raw_line.contains("@scripture_web_echo") {
        prof.leakage_violations.push((
            line_no,
            "Block 3 contains Block 5 `@scripture_web_echo` marker".into(),
        ));
    } else if raw_line.contains("@scripture_third_key") {
        prof.leakage_violations.push((
            line_no,
            "Block 3 contains Block 5 `@scripture_third_key` marker".into(),
        ));
    }
    let code = strip_c_comments_on_line(raw_line, &mut st.in_c_block_comment);
    let active = code.trim();
    if active.is_empty() {
        return;
    }
    prof.has_legacy_active_code = true;
    check_c_include_and_alloc_leak(active, line_no, rules, prof);
    let starts_sa_macro = active.starts_with("#define")
        && (active.contains("OMNI_STATIC_ASSERT") || active.contains("OMNI_TRIPWIRE"));
    let inside_sa_macro = st.in_c_macro_def || starts_sa_macro;
    st.in_c_macro_def = inside_sa_macro && active.ends_with('\\');
    if !inside_sa_macro
        && (has_c_call_token(active, "OMNI_STATIC_ASSERT")
            || has_c_call_token(active, "OMNI_TRIPWIRE")
            || has_c_call_token(active, "static_assert")
            || has_c_call_token(active, "_Static_assert"))
    {
        prof.leakage_violations.push((
            line_no,
            "Compile-time assertion belongs in Block 4 (AUDIT), not Block 3 (BODY)".into(),
        ));
    }
    if has_c_call_token(active, "main") {
        prof.leakage_violations.push((
            line_no,
            "Execution entrypoint `main` belongs in Block 5 (CLOSING), not Block 3 (BODY)".into(),
        ));
    }
    let is_cpp_ext = path
        .and_then(|p| p.extension())
        .and_then(|s| s.to_str())
        .is_some_and(|e| {
            e.eq_ignore_ascii_case("hpp")
                || e.eq_ignore_ascii_case("hh")
                || e.eq_ignore_ascii_case("cpp")
                || e.eq_ignore_ascii_case("cc")
                || e.eq_ignore_ascii_case("cxx")
        });
    if active.trim_start().starts_with("#include")
        || active.contains("_MASK")
        || active.contains("_NEED_")
    {
        prof.observed_c_include_or_mask = true;
    }
    if active.contains("static inline")
        || (is_cpp_ext
            && (has_standalone_c_ident(active, "constexpr")
                || has_standalone_c_ident(active, "inline"))
            && active.contains('(')
            && !active.trim_end().ends_with(';'))
    {
        prof.observed_c_inline_fns += 1;
    }
    if is_cpp_ext {
        for kw in ["throw", "try", "catch"] {
            if has_standalone_c_ident(active, kw) {
                prof.leakage_violations.push((
                    line_no,
                    format!("C++ exception keyword `{kw}` forbidden under -fno-exceptions Block 3"),
                ));
            }
        }
        for kw in ["dynamic_cast", "typeid"] {
            if has_standalone_c_ident(active, kw) {
                prof.leakage_violations.push((
                    line_no,
                    format!("C++ RTTI operator `{kw}` forbidden under -fno-rtti Block 3"),
                ));
            }
        }
    }
    if has_standalone_c_ident(active, "NULL") {
        prof.observed_c_raw_null = true;
    }
    prof.observed_c_magic_literals += count_c_magic_literals(active);
}

fn is_zero_heap_rust_path(path: Option<&Path>, rules: &RuleSet) -> bool {
    let Some(p) = path else {
        return false;
    };
    let mut saw_zero_heap = false;
    let mut saw_exempt = false;
    for comp in p.components() {
        let s = comp.as_os_str().to_string_lossy();
        if rules.zero_heap_layers.iter().any(|l| l == s.as_ref()) {
            saw_zero_heap = true;
        }
        if rules.test_exempt_dirs.iter().any(|t| t == s.as_ref()) {
            saw_exempt = true;
        }
    }
    saw_zero_heap && !saw_exempt
}

fn inspect_rust_block3_line(
    raw_line: &str,
    line_no: usize,
    path: Option<&Path>,
    rules: &RuleSet,
    st: &mut BodyScanState,
    prof: &mut BodyContractProfile,
) {
    let trimmed_raw = raw_line.trim_start();
    if (trimmed_raw.starts_with("//") || trimmed_raw.starts_with("/*") || st.rust_block_depth > 0)
        && raw_line.contains("@scripture_web_echo")
    {
        prof.leakage_violations.push((
            line_no,
            "Block 3 contains Block 5 `@scripture_web_echo` marker".into(),
        ));
    } else if (trimmed_raw.starts_with("//")
        || trimmed_raw.starts_with("/*")
        || st.rust_block_depth > 0)
        && raw_line.contains("@scripture_third_key")
    {
        prof.leakage_violations.push((
            line_no,
            "Block 3 contains Block 5 `@scripture_third_key` marker".into(),
        ));
    }
    let code = strip_rust_comments_on_line(raw_line, &mut st.rust_block_depth);
    let active = code.trim();
    if active.is_empty() {
        return;
    }
    prof.has_legacy_active_code = true;
    if active.contains("#[cfg(test)]") || active.contains("#[test]") {
        prof.leakage_violations.push((
            line_no,
            "Block 3 contains `#[cfg(test)]` / `#[test]` leaked from Block 4".into(),
        ));
    }
    if active.contains("const _: () = assert!(") {
        prof.leakage_violations.push((
            line_no,
            "Compile-time `const _: () = assert!` belongs in Block 4 (AUDIT), not Block 3 (BODY)"
                .into(),
        ));
    }
    if active.starts_with("fn main(") || active.contains(" fn main(") {
        prof.leakage_violations.push((
            line_no,
            "Execution entrypoint `fn main` belongs in Block 5 (CLOSING), not Block 3 (BODY)"
                .into(),
        ));
    }
    if has_rust_heap_alloc(active) {
        prof.observed_has_heap_alloc = true;
        if is_zero_heap_rust_path(path, rules) {
            prof.leakage_violations.push((
                line_no,
                "Heap allocation violates zero-heap freestanding Rust Block 3".into(),
            ));
        }
    }
    if has_rust_std_import(active) {
        prof.observed_rust_std_import = true;
    }
    if has_standalone_rust_ident(active, "unsafe") {
        prof.observed_rust_unsafe = true;
    }
    if active.starts_with("pub fn ")
        || active.starts_with("pub const fn ")
        || active.contains(" pub fn ")
        || active.contains(" pub const fn ")
    {
        prof.observed_rust_pub_fns += 1;
    }
}

fn inspect_go_block3_line(
    raw_line: &str,
    line_no: usize,
    st: &mut BodyScanState,
    prof: &mut BodyContractProfile,
) {
    let trimmed_raw = raw_line.trim_start();
    let in_comment = trimmed_raw.starts_with("//")
        || trimmed_raw.starts_with("/*")
        || st.in_go_block_comment;
    if in_comment && raw_line.contains("@scripture_web_echo") {
        prof.leakage_violations.push((
            line_no,
            "Block 3 contains Block 5 `@scripture_web_echo` marker".into(),
        ));
    } else if in_comment && raw_line.contains("@scripture_third_key") {
        prof.leakage_violations.push((
            line_no,
            "Block 3 contains Block 5 `@scripture_third_key` marker".into(),
        ));
    }
    let code = strip_c_comments_on_line(raw_line, &mut st.in_go_block_comment);
    let active = code.trim();
    if active.is_empty() {
        return;
    }
    prof.has_legacy_active_code = true;
    let (saw_cgo, saw_ext) = scan_go_import_line(active, &mut st.in_go_import_block);
    prof.observed_go_cgo |= saw_cgo;
    prof.observed_go_external_import |= saw_ext;
    if active.starts_with("func Test") || active.contains(" func Test") {
        prof.leakage_violations.push((
            line_no,
            "Block 3 contains Go `Test*` unit test leaked from Block 4 or tests/".into(),
        ));
    }
    if active.starts_with("func main(") || active.contains(" func main(") {
        prof.leakage_violations.push((
            line_no,
            "Execution entrypoint `func main` belongs in Block 5 (CLOSING), not Block 3 (BODY)"
                .into(),
        ));
    }
}

fn is_cargo_manifest_body_table(sec: &str) -> bool {
    matches!(
        sec,
        "lib" | "bin" | "test" | "bench" | "example" | "lints" | "badges"
    ) || sec.starts_with("lints.")
        || sec.starts_with("patch.")
        || sec.starts_with("replace.")
}

fn is_cargo_config_body_table(sec: &str) -> bool {
    matches!(sec, "alias" | "env" | "doc" | "future-incompat-report")
        || sec.starts_with("target.")
        || sec.starts_with("registries.")
        || sec.starts_with("source.")
}

fn is_cargo_body_table(sec: &str) -> bool {
    is_cargo_manifest_body_table(sec)
        || is_cargo_config_body_table(sec)
        || matches!(sec, "build" | "net" | "term" | "cargo-new" | "http")
}

fn check_section_leakage(
    sec: &str,
    line_no: usize,
    path: Option<&Path>,
    is_toml: bool,
    cargo_strict: bool,
    prof: &mut BodyContractProfile,
) {
    let common_leaked = sec == "dependencies"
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
    let block2_axiom_leaked = is_toml
        && (sec == "package"
            || sec.starts_with("package.")
            || sec == "workspace"
            || sec.starts_with("workspace.")
            || sec == "features"
            || sec == "track"
            || sec == "ledger"
            || sec == "opening"
            || sec.starts_with("opening."));
    if common_leaked || block2_axiom_leaked {
        prof.leakage_violations.push((
            line_no,
            format!("Section `[{sec}]` belongs in Block 2/4/5, not Block 3"),
        ));
    } else if cargo_strict {
        let is_manifest = path.is_some_and(is_cargo_manifest_toml_path);
        let is_config = path.is_some_and(is_cargo_config_toml_path);
        if is_manifest && !is_cargo_manifest_body_table(sec) {
            prof.cargo_body_forbidden_tables.push((
                line_no,
                format!(
                    "Cargo crate manifest Block 3 forbids table `[{sec}]`; only Cargo \
                     manifest target/lint tables are valid under class=cargo_body.manifest"
                ),
            ));
        } else if is_config && !is_cargo_config_body_table(sec) {
            prof.cargo_body_forbidden_tables.push((
                line_no,
                format!(
                    "Cargo workspace config Block 3 forbids table `[{sec}]`; only Cargo \
                     config [alias]/[env]/[target.*] tables are valid under class=cargo_body.config"
                ),
            ));
        } else if !is_manifest && !is_config && !is_cargo_body_table(sec) {
            prof.cargo_body_forbidden_tables.push((
                line_no,
                format!(
                    "Cargo-strict Block 3 forbids custom table `[{sec}]`; only Cargo \
                     manifest/config tables are valid under class=cargo_body"
                ),
            ));
        }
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
    if active.contains("OMNI_BEDROCK_STRICT_FLAGS")
        || active.contains("OMNI_BASE_STRICT_FLAGS")
        || active.contains("OMNI_STRICT_WARNING_FLAGS")
        || active.contains("target_compile_options")
    {
        prof.observed_strict_link = true;
    }
}

fn inspect_slate_block3_line(
    active: &str,
    line_no: usize,
    st: &mut BodyScanState,
    prof: &mut BodyContractProfile,
) {
    if active.starts_with('[')
        && active.ends_with(']')
        && !active.contains(":=")
        && !active.contains("=>")
        && !active.contains("=:")
    {
        let sec = active.trim_matches(|c| c == '[' || c == ']' || c == ' ');
        check_section_leakage(sec, line_no, None, false, false, prof);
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
    } else if st.sec == "alias"
        && (active.starts_with(". ") || active.contains(":=") || active.contains("=>"))
    {
        prof.observed_aliases += 1;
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
    path: Option<&Path>,
    cargo_strict: bool,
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
        check_section_leakage(sec, line_no, path, true, cargo_strict, prof);
        st.sec = sec.to_string();
        st.in_surfaces_array = false;
        if active.starts_with("[[test]]") {
            prof.observed_tests += 1;
        } else if active.starts_with("[[bin]]") {
            prof.observed_bins += 1;
        } else if active.starts_with("[[registers]]")
            || active.starts_with("[[sentinels]]")
            || active.starts_with("[[seals]]")
        {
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
        } else if st.sec == "alias" && !key.is_empty() {
            prof.observed_aliases += 1;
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
            check_section_leakage(sec, line_no, None, false, false, prof);
            st.sec = sec.to_string();
        }
        st.in_crate_array = false;
        return;
    }
    if trim.starts_with("+==") || trim.starts_with("+--") || trim.starts_with("||") {
        return;
    }
    let room = if is_supported_vault_width(raw_line.len(), vault_cols) {
        let p = vault_pillar_idx_for_width(raw_line.len());
        let r = vault_room_right_idx_for_width(raw_line.len());
        if raw_line.get(p..p + 2) == Some("||") {
            raw_line[..=r]
                .trim_end()
                .strip_suffix('|')
                .unwrap_or(&raw_line[..r])
                .trim()
        } else {
            trim
        }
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
        } else {
            let unwrapped = body
                .strip_prefix('[')
                .and_then(|s| s.strip_suffix(']'))
                .map_or(body, str::trim);
            for seg in unwrapped.split("::") {
                let s = seg.trim();
                if let Some((lhs, rhs)) = s.split_once(":=")
                    && lhs.trim() == "required"
                {
                    prof.observed_surfaces += count_quoted_items(rhs);
                    if rhs.trim().starts_with('[') && !rhs.contains(']') {
                        st.in_surfaces_array = true;
                    }
                }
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

#[allow(clippy::too_many_arguments)]
fn verify_body_contract_consistency(
    pre_block3_lines: &[&str],
    path: Option<&Path>,
    kind: MetadataFileKind,
    cargo_strict: bool,
    cmake_module: Option<bool>,
    scope: AuditScope,
    rules: &RuleSet,
    prof: &mut BodyContractProfile,
) {
    let decl = &prof.declared_contract;
    if decl.contains_key("binaries") {
        prof.contradictions.push(
            "@body_contract uses deprecated key 'binaries='; use canonical 'bins=' instead".into(),
        );
    }
    if let Some(cls) = decl.get("class") {
        if kind == MetadataFileKind::Cmake {
            const CMAKE_SUBS: &[&str] = &["orchestrator", "module"];
            match crate::core::split_class_and_subclass(cls) {
                Err(msg) => prof.contradictions.push(format!("@body_contract {msg}")),
                Ok((root, sub)) => {
                    if !rules.body_cmake_classes.is_empty()
                        && !rules.body_cmake_classes.iter().any(|c| c == root)
                    {
                        prof.contradictions.push(format!(
                            "@body_contract declares unknown CMake class '{cls}' (allowed: {:?})",
                            rules.body_cmake_classes
                        ));
                    } else if root == "cmake_body" {
                        if let Some(s) = sub {
                            if !CMAKE_SUBS.contains(&s) {
                                prof.contradictions.push(format!(
                                    "@body_contract declares unknown CMake subclass '{s}' \
                                     (allowed: {CMAKE_SUBS:?})"
                                ));
                            } else if cmake_module == Some(true) && s != "module" {
                                prof.contradictions.push(format!(
                                    "@body_contract declares class={cls} on CMake module \
                                     (*.cmake); expected class=cmake_body.module or legacy \
                                     class=cmake_module"
                                ));
                            } else if cmake_module == Some(false) && s != "orchestrator" {
                                prof.contradictions.push(format!(
                                    "@body_contract declares class={cls} on CMakeLists.txt; \
                                     expected class=cmake_body.orchestrator or legacy \
                                     class=cmake_orchestrator"
                                ));
                            }
                        }
                    } else if sub.is_some() {
                        prof.contradictions.push(format!(
                            "@body_contract legacy class={cls} cannot take subclass \
                             (use class=cmake_body.<orchestrator|module>)"
                        ));
                    } else if cmake_module == Some(true) && root != "cmake_module" {
                        prof.contradictions.push(format!(
                            "@body_contract declares class={cls} on CMake module (*.cmake); \
                             expected class=cmake_body.module or legacy class=cmake_module"
                        ));
                    } else if cmake_module == Some(false) && root != "cmake_orchestrator" {
                        prof.contradictions.push(format!(
                            "@body_contract declares class={cls} on CMakeLists.txt; expected \
                             class=cmake_body.orchestrator or legacy class=cmake_orchestrator"
                        ));
                    }
                }
            }
        } else if kind == MetadataFileKind::Makefile {
            let is_fwd_file = path
                .and_then(|p| p.file_name())
                .and_then(|s| s.to_str())
                .is_some_and(|n| n.to_ascii_lowercase().contains("forwarder"));
            match crate::core::split_class_and_subclass(cls) {
                Err(msg) => prof.contradictions.push(format!("@body_contract {msg}")),
                Ok((root, sub)) => {
                    if !rules.body_makefile_classes.iter().any(|c| c == root) {
                        prof.contradictions.push(format!(
                            "@body_contract declares unknown Makefile class '{cls}' \
                             (expected makefile_body.<hub|forwarder>)"
                        ));
                    } else if root == "makefile_body" {
                        if let Some(s) = sub {
                            if !rules.makefile_subclasses.iter().any(|c| c == s) {
                                prof.contradictions.push(format!(
                                    "@body_contract declares unknown Makefile subclass '{s}' \
                                     (allowed: {:?})",
                                    rules.makefile_subclasses
                                ));
                            } else if is_fwd_file && s != "forwarder" {
                                prof.contradictions.push(format!(
                                    "@body_contract class={cls} conflicts with forwarder template \
                                     (expected class=makefile_body.forwarder)"
                                ));
                            }
                        }
                    } else if sub.is_some() {
                        prof.contradictions.push(format!(
                            "@body_contract legacy class={cls} cannot take subclass \
                             (use makefile_body.<hub|forwarder>)"
                        ));
                    }
                }
            }
        } else if kind == MetadataFileKind::C {
            let ext = path
                .and_then(|p| p.extension())
                .and_then(|s| s.to_str())
                .unwrap_or("");
            let fname_low = path
                .and_then(|p| p.file_name())
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            let is_sub_orch_tmpl = fname_low.contains("_sub_orchestrator.");
            let is_c_header = ext.eq_ignore_ascii_case("h");
            let is_cpp_header = ext.eq_ignore_ascii_case("hpp") || ext.eq_ignore_ascii_case("hh");
            let is_c_unit = ext.eq_ignore_ascii_case("c");
            let is_cpp_unit = ext.eq_ignore_ascii_case("cpp")
                || ext.eq_ignore_ascii_case("cc")
                || ext.eq_ignore_ascii_case("cxx");
            match crate::core::split_class_and_subclass(cls) {
                Err(msg) => prof.contradictions.push(format!("@body_contract {msg}")),
                Ok((root, sub)) => {
                    if !rules.body_c_classes.is_empty()
                        && !rules.body_c_classes.iter().any(|c| c == root)
                    {
                        prof.contradictions.push(format!(
                            "@body_contract declares unknown C/C++ class '{cls}' (allowed: {:?})",
                            rules.body_c_classes
                        ));
                    } else if root == "c_body" {
                        if is_cpp_header || is_cpp_unit {
                            prof.contradictions.push(format!(
                                "@body_contract class={cls} conflicts with C++ file (.{ext}) \
                                 (expected class=cpp_body.<subclass>)"
                            ));
                        } else if let Some(s) = sub {
                            if !rules.c_subclasses.iter().any(|c| c == s) {
                                prof.contradictions.push(format!(
                                    "@body_contract declares unknown C subclass '{s}' \
                                     (allowed: {:?})",
                                    rules.c_subclasses
                                ));
                            } else if is_sub_orch_tmpl && s != "sub_orchestrator" {
                                prof.contradictions.push(format!(
                                    "@body_contract class={cls} conflicts with sub-orchestrator \
                                     template (expected class=c_body.sub_orchestrator)"
                                ));
                            } else if is_c_header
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
                                    "@body_contract class={cls} conflicts with C header (.h) \
                                     (expected base|header|sub_orchestrator|orchestrator|\
                                     reader|abi)"
                                ));
                            } else if is_c_unit && !matches!(s, "unit" | "entry" | "probe") {
                                prof.contradictions.push(format!(
                                    "@body_contract class={cls} conflicts with C unit (.c) \
                                     (expected class=c_body.unit, c_body.entry, or c_body.probe)"
                                ));
                            }
                        }
                    } else if root == "cpp_body" {
                        if is_c_header || is_c_unit {
                            prof.contradictions.push(format!(
                                "@body_contract class={cls} conflicts with C file (.{ext}) \
                                 (expected class=c_body.<subclass>)"
                            ));
                        } else if let Some(s) = sub {
                            if !rules.c_subclasses.iter().any(|c| c == s) {
                                prof.contradictions.push(format!(
                                    "@body_contract declares unknown C++ subclass '{s}' \
                                     (allowed: {:?})",
                                    rules.c_subclasses
                                ));
                            } else if is_sub_orch_tmpl && s != "sub_orchestrator" {
                                prof.contradictions.push(format!(
                                    "@body_contract class={cls} conflicts with sub-orchestrator \
                                     template (expected class=cpp_body.sub_orchestrator)"
                                ));
                            } else if is_cpp_header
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
                                    "@body_contract class={cls} conflicts with C++ header (.hpp) \
                                     (expected base|header|sub_orchestrator|orchestrator|\
                                     reader|abi)"
                                ));
                            } else if is_cpp_unit && !matches!(s, "unit" | "entry" | "probe") {
                                prof.contradictions.push(format!(
                                    "@body_contract class={cls} conflicts with C++ unit (.cpp) \
                                     (expected class=cpp_body.unit, cpp_body.entry, or \
                                     cpp_body.probe)"
                                ));
                            }
                        }
                    } else if sub.is_some() {
                        prof.contradictions.push(format!(
                            "@body_contract legacy class={cls} cannot take subclass \
                             (use c_body.<subclass> or cpp_body.<subclass>)"
                        ));
                    } else if is_c_header && !matches!(root, "c_header" | "c_sub_orchestrator") {
                        prof.contradictions.push(format!(
                            "@body_contract class={cls} conflicts with C header (.h) \
                             (expected class=c_body.<header|sub_orchestrator|orchestrator> or \
                             legacy c_header/c_sub_orchestrator)"
                        ));
                    } else if is_cpp_header
                        && !matches!(root, "cpp_header" | "cpp_sub_orchestrator")
                    {
                        prof.contradictions.push(format!(
                            "@body_contract class={cls} conflicts with C++ header (.hpp) \
                             (expected class=cpp_body.<header|sub_orchestrator|orchestrator> or \
                             legacy cpp_header/cpp_sub_orchestrator)"
                        ));
                    } else if is_c_unit && !matches!(root, "c_unit" | "c_probe") {
                        prof.contradictions.push(format!(
                            "@body_contract class={cls} conflicts with C unit (.c) \
                             (expected class=c_body.<unit|probe> or legacy c_unit/c_probe)"
                        ));
                    } else if is_cpp_unit && !matches!(root, "cpp_unit" | "cpp_probe") {
                        prof.contradictions.push(format!(
                            "@body_contract class={cls} conflicts with C++ unit (.cpp) \
                             (expected class=cpp_body.<unit|probe> or legacy cpp_unit/cpp_probe)"
                        ));
                    }
                }
            }
        } else if kind == MetadataFileKind::Rust {
            match crate::core::split_class_and_subclass(cls) {
                Err(msg) => prof.contradictions.push(format!("@body_contract {msg}")),
                Ok((root, sub)) => {
                    if !rules.body_rust_classes.is_empty()
                        && !rules.body_rust_classes.iter().any(|c| c == root)
                    {
                        prof.contradictions.push(format!(
                            "@body_contract declares unknown Rust class '{cls}' (allowed: {:?})",
                            rules.body_rust_classes
                        ));
                    } else if root == "rust_body" {
                        if let Some(s) = sub
                            && !rules.rust_subclasses.iter().any(|c| c == s)
                        {
                            prof.contradictions.push(format!(
                                "@body_contract declares unknown Rust subclass '{s}' \
                                 (allowed: {:?})",
                                rules.rust_subclasses
                            ));
                        }
                    } else if sub.is_some() {
                        prof.contradictions.push(format!(
                            "@body_contract legacy class={cls} cannot take subclass \
                             (use rust_body.<subclass>)"
                        ));
                    }
                }
            }
        } else if kind == MetadataFileKind::Go {
            match crate::core::split_class_and_subclass(cls) {
                Err(msg) => prof.contradictions.push(format!("@body_contract {msg}")),
                Ok((root, sub)) => {
                    if !rules.body_go_classes.is_empty()
                        && !rules.body_go_classes.iter().any(|c| c == root)
                    {
                        prof.contradictions.push(format!(
                            "@body_contract declares unknown Go class '{cls}' (allowed: {:?})",
                            rules.body_go_classes
                        ));
                    } else if root == "go_body" {
                        if let Some(s) = sub
                            && !rules.go_subclasses.iter().any(|c| c == s)
                        {
                            prof.contradictions.push(format!(
                                "@body_contract declares unknown Go subclass '{s}' \
                                 (allowed: {:?})",
                                rules.go_subclasses
                            ));
                        }
                    } else if sub.is_some() {
                        prof.contradictions.push(format!(
                            "@body_contract legacy class={cls} cannot take subclass \
                             (use go_body.<subclass>)"
                        ));
                    }
                }
            }
        } else if kind == MetadataFileKind::Slate {
            let fname = path
                .and_then(|p| p.file_name())
                .and_then(|s| s.to_str())
                .unwrap_or("");
            match crate::core::split_class_and_subclass(cls) {
                Err(msg) => prof.contradictions.push(format!("@body_contract {msg}")),
                Ok((root, sub)) => {
                    if rules.body_slate_classes.iter().any(|c| c == root) {
                        if let Some(s) = sub {
                            if !rules.body_slate_subclasses.iter().any(|c| c == s) {
                                prof.contradictions.push(format!(
                                    "@body_contract declares unknown Slate subclass '{s}' \
                                     (allowed: {:?})",
                                    rules.body_slate_subclasses
                                ));
                            } else if fname.eq_ignore_ascii_case("cargo.slate")
                                && s != "cargo_manifest"
                            {
                                prof.contradictions.push(format!(
                                    "@body_contract class={cls} conflicts with cargo.slate \
                                     (expected class=slate_body.cargo_manifest)"
                                ));
                            } else if fname.eq_ignore_ascii_case("config.slate")
                                && s != "cargo_config"
                            {
                                prof.contradictions.push(format!(
                                    "@body_contract class={cls} conflicts with config.slate \
                                     (expected class=slate_body.cargo_config)"
                                ));
                            } else if fname.eq_ignore_ascii_case("cmake.slate") && s != "cmake" {
                                prof.contradictions.push(format!(
                                    "@body_contract class={cls} conflicts with cmake.slate \
                                     (expected class=slate_body.cmake)"
                                ));
                            }
                        }
                    } else if rules.body_toml_classes.iter().any(|c| c == root) {
                        let allowed_subs = if root == "cargo_body" {
                            &rules.body_cargo_subclasses
                        } else {
                            &rules.body_toml_subclasses
                        };
                        if let Some(s) = sub
                            && !allowed_subs.iter().any(|c| c == s)
                        {
                            prof.contradictions.push(format!(
                                "@body_contract declares unknown subclass '{s}' for '{root}' \
                                 (allowed: {allowed_subs:?})"
                            ));
                        }
                    } else {
                        prof.contradictions.push(format!(
                            "@body_contract declares unknown Slate class '{cls}' \
                             (allowed: {:?} or {:?})",
                            rules.body_slate_classes, rules.body_toml_classes
                        ));
                    }
                }
            }
        } else if kind == MetadataFileKind::Frame {
            const FRAME_SUBS: &[&str] = &["track", "module", "house"];
            let fname = path
                .and_then(|p| p.file_name())
                .and_then(|s| s.to_str())
                .unwrap_or("");
            match crate::core::split_class_and_subclass(cls) {
                Err(msg) => prof.contradictions.push(format!("@body_contract {msg}")),
                Ok((root, sub)) => {
                    if root == "frame_body" {
                        if let Some(s) = sub {
                            if !FRAME_SUBS.contains(&s) {
                                prof.contradictions.push(format!(
                                    "@body_contract declares unknown Frame subclass '{s}' \
                                     (allowed: {FRAME_SUBS:?})"
                                ));
                            } else if fname.eq_ignore_ascii_case("track.frame") && s != "track" {
                                prof.contradictions.push(format!(
                                    "@body_contract class={cls} conflicts with track.frame \
                                     (expected class=frame_body.track)"
                                ));
                            }
                        }
                    } else {
                        prof.contradictions.push(format!(
                            "@body_contract declares unknown Frame class '{cls}' \
                             (expected frame_body.<track|module|house>)"
                        ));
                    }
                }
            }
        } else if kind == MetadataFileKind::Tablet {
            const TABLET_SUBS: &[&str] = &[
                "abi",
                "data",
                "error_codes",
                "profile",
                "config",
                "rules",
                "rule",
            ];
            match crate::core::split_class_and_subclass(cls) {
                Err(msg) => prof.contradictions.push(format!("@body_contract {msg}")),
                Ok((root, sub)) => {
                    if root == "tablet_body" {
                        if let Some(s) = sub
                            && !TABLET_SUBS.contains(&s)
                        {
                            prof.contradictions.push(format!(
                                "@body_contract declares unknown Tablet subclass '{s}' \
                                 (allowed: {TABLET_SUBS:?})"
                            ));
                        }
                    } else if root == "toml_body" {
                        if let Some(s) = sub
                            && !rules.body_toml_subclasses.iter().any(|c| c == s)
                        {
                            prof.contradictions.push(format!(
                                "@body_contract declares unknown legacy Tablet subclass '{s}' \
                                 (allowed: {:?})",
                                rules.body_toml_subclasses
                            ));
                        }
                    } else {
                        prof.contradictions.push(format!(
                            "@body_contract declares unknown Tablet class '{cls}' \
                             (expected tablet_body.<subclass>)"
                        ));
                    }
                }
            }
        } else {
            let cargo_manifest = path.is_some_and(is_cargo_manifest_toml_path);
            let cargo_config = path.is_some_and(is_cargo_config_toml_path);
            let fname = path
                .and_then(|p| p.file_name())
                .and_then(|s| s.to_str())
                .unwrap_or("");
            match crate::core::split_class_and_subclass(cls) {
                Err(msg) => prof.contradictions.push(format!("@body_contract {msg}")),
                Ok((root, sub)) => {
                    if !rules.body_toml_classes.iter().any(|c| c == root) {
                        prof.contradictions.push(format!(
                            "@body_contract declares unknown class '{cls}' (allowed: {:?})",
                            rules.body_toml_classes
                        ));
                    } else if root == "toml_body" {
                        if kind == MetadataFileKind::Toml && cargo_strict {
                            prof.contradictions.push(format!(
                                "@body_contract declares class={cls} on Cargo-strict TOML; \
                                 expected class=cargo_body.{}",
                                if cargo_config { "config" } else { "manifest" }
                            ));
                        } else if let Some(s) = sub {
                            if !rules.body_toml_subclasses.iter().any(|c| c == s) {
                                prof.contradictions.push(format!(
                                    "@body_contract declares unknown TOML subclass '{s}' \
                                     (allowed: {:?})",
                                    rules.body_toml_subclasses
                                ));
                            } else if fname.eq_ignore_ascii_case("track.toml") && s != "track" {
                                prof.contradictions.push(format!(
                                    "@body_contract class={cls} conflicts with track.toml \
                                     (expected class=toml_body.track)"
                                ));
                            } else if fname.eq_ignore_ascii_case("scripture_hash_ledger.toml")
                                && s != "ledger"
                            {
                                prof.contradictions.push(format!(
                                    "@body_contract class={cls} conflicts with hash ledger \
                                     (expected class=toml_body.ledger)"
                                ));
                            }
                        }
                    } else if root == "cargo_body" {
                        if kind == MetadataFileKind::Toml && path.is_some() && !cargo_strict {
                            prof.contradictions.push(format!(
                                "@body_contract declares class={cls} on non-Cargo TOML; \
                                 expected class=toml_body"
                            ));
                        } else if let Some(s) = sub {
                            if !rules.body_cargo_subclasses.iter().any(|c| c == s) {
                                prof.contradictions.push(format!(
                                    "@body_contract declares unknown Cargo subclass '{s}' \
                                     (allowed: {:?})",
                                    rules.body_cargo_subclasses
                                ));
                            } else if cargo_manifest && s != "manifest" {
                                prof.contradictions.push(format!(
                                    "@body_contract class={cls} conflicts with Cargo.toml \
                                     (expected class=cargo_body.manifest)"
                                ));
                            } else if cargo_config && s != "config" {
                                prof.contradictions.push(format!(
                                    "@body_contract class={cls} conflicts with .cargo/config.toml \
                                     (expected class=cargo_body.config)"
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    if let Some(arch) = decl.get("archetype")
        && !is_valid_body_archetype(arch, &rules.body_archetypes)
    {
        prof.contradictions.push(format!(
            "@body_contract declares unknown archetype '{arch}' \
             (allowed <root>[.<sub_category>]: {:?})",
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
            "portable_aliases",
            prof.observed_aliases,
            &mut prof.contradictions,
        );
        check_exact_count_claim(
            decl,
            "records",
            prof.observed_records,
            &mut prof.contradictions,
        );
        check_exact_count_claim(decl, "tiers", prof.observed_tiers, &mut prof.contradictions);
        let obs_subs = if !prof.hierarchy_subsections_found.is_empty() {
            prof.hierarchy_subsections_found.len()
        } else {
            prof.subsections_found.len()
        };
        check_exact_count_claim(decl, "subsections", obs_subs, &mut prof.contradictions);
        check_exact_count_claim(
            decl,
            "groups",
            prof.groups_found.len(),
            &mut prof.contradictions,
        );
        let strict_working =
            kind == MetadataFileKind::Toml || !prof.subsections_found.is_empty();
        let working_cnt = if prof.working_rooms.is_empty() {
            prof.rooms_found.len()
        } else {
            prof.working_rooms.len()
        };
        if strict_working {
            check_exact_count_claim(decl, "subsystems", working_cnt, &mut prof.contradictions);
        } else if let Some(raw) = decl.get("subsystems") {
            match raw.parse::<usize>() {
                Ok(claimed)
                    if claimed == working_cnt || claimed == prof.rooms_found.len() => {}
                Ok(claimed) => prof.contradictions.push(format!(
                    "@body_contract claims subsystems={claimed} while Block 3 declares \
                     {working_cnt}"
                )),
                Err(_) => prof.contradictions.push(format!(
                    "@body_contract subsystems='{raw}' must be a non-negative integer"
                )),
            }
        }
    }

    if decl.get("strict_lints").map(String::as_str) == Some("true") && !prof.observed_strict_lints
    {
        prof.contradictions.push(
            "@body_contract claims strict_lints=true without [lints.rust]+[lints.clippy]".into(),
        );
    }

    if decl.get("strict_link").map(String::as_str) == Some("true") && scope.has_block(2) {
        let pre_has_strict = pre_block3_lines.iter().any(|l| {
            l.contains("OMNI_BEDROCK_STRICT_FLAGS")
                || l.contains("OMNI_BASE_STRICT_FLAGS")
                || l.contains("OMNI_STRICT_WARNING_FLAGS")
                || l.contains("strict_flags")
        });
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

    let arch = decl.get("archetype").map(String::as_str);
    let arch_root = arch.map(|a| a.split('.').next().unwrap_or(a));
    let forbid_inline = matches!(
        arch_root,
        Some("facade_umbrella") | Some("protocol_prelude")
    ) || decl.get("no_inline").map(String::as_str) == Some("true");

    if kind == MetadataFileKind::C && forbid_inline && prof.observed_c_inline_fns > 0 {
        let tag = arch.unwrap_or("no_inline=true");
        prof.contradictions.push(format!(
            "@body_contract declares {tag} while Block 3 defines inline C functions"
        ));
    }

    if kind == MetadataFileKind::C
        && matches!(
            arch_root,
            Some("split_orchestrator") | Some("capstone_orchestrator")
        )
        && !prof.observed_c_include_or_mask
    {
        let tag = arch.unwrap_or("split_orchestrator");
        prof.contradictions.push(format!(
            "@body_contract declares {tag} without #include or mask orchestration in Block 3"
        ));
    }

    if kind == MetadataFileKind::C
        && decl.get("omni_null").map(String::as_str) == Some("true")
        && prof.observed_c_raw_null
    {
        prof.contradictions.push(
            "@body_contract claims omni_null=true while raw NULL token appeared in Block 3"
                .into(),
        );
    }

    if kind == MetadataFileKind::Rust {
        if decl.get("no_std").map(String::as_str) == Some("true")
            && prof.observed_rust_std_import
        {
            prof.contradictions.push(
                "@body_contract claims no_std=true while std::/alloc:: import appeared in Block 3"
                    .into(),
            );
        }
        if decl.get("no_std").map(String::as_str) == Some("true") && prof.observed_has_heap_alloc {
            prof.contradictions.push(
                "@body_contract claims no_std=true while heap container or format! macro appeared \
                 in Block 3"
                    .into(),
            );
        }
        if decl.get("zero_unsafe").map(String::as_str) == Some("true")
            && prof.observed_rust_unsafe
        {
            prof.contradictions.push(
                "@body_contract claims zero_unsafe=true while unsafe appeared in Block 3".into(),
            );
        }
        if forbid_inline && prof.observed_rust_pub_fns > 0 {
            let tag = arch.unwrap_or("no_inline=true");
            prof.contradictions.push(format!(
                "@body_contract declares {tag} while Block 3 defines pub fns"
            ));
        }
    }

    if kind == MetadataFileKind::Go {
        if decl.get("cgo").map(String::as_str) == Some("false") && prof.observed_go_cgo {
            prof.contradictions.push(
                "@body_contract claims cgo=false while Block 3 imports CGO \"C\"".into(),
            );
        }
        if decl.get("zero_deps").map(String::as_str) == Some("true")
            && prof.observed_go_external_import
        {
            prof.contradictions.push(
                "@body_contract claims zero_deps=true while external Go import appeared".into(),
            );
        }
    }

    if let Some(aud) = decl.get("audience") {
        if aud == "tri" && !prof.has_tri_audience {
            prof.contradictions.push(
                "@body_contract claims audience=tri without Everyday + Intermediate + \
                 Senior/Systems WHY prose in Block 3"
                    .into(),
            );
        } else if !matches!(aud.as_str(), "dual" | "tri") {
            prof.contradictions.push(format!(
                "@body_contract declares unknown audience='{aud}' (expected dual|tri)"
            ));
        }
    }

    if let Some(tier) = decl.get("schema_tier")
        && !crate::core::is_valid_schema_tier(tier)
    {
        prof.contradictions.push(format!(
            "@body_contract declares unknown schema_tier='{tier}' \
             (minimum|standard|extended|template_schema)"
        ));
    }
}

fn is_valid_body_archetype(arch: &str, allowed_roots: &[String]) -> bool {
    let mut parts = arch.split('.');
    let Some(root) = parts.next() else {
        return false;
    };
    if !allowed_roots.iter().any(|a| a == root) {
        return false;
    }
    parts.all(|sub| {
        let mut bytes = sub.bytes();
        bytes.next().is_some_and(|b| b.is_ascii_lowercase())
            && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    })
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
    if t.len() >= 2
        && ((t.starts_with('"') && t.ends_with('"')) || (t.starts_with('\'') && t.ends_with('\'')))
    {
        t[1..t.len() - 1].to_string()
    } else {
        t.to_string()
    }
}

fn extract_quoted_items(raw: &str, out: &mut Vec<String>) {
    let bytes = raw.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'"' || bytes[i] == b'\'' {
            let quote = bytes[i];
            i += 1;
            let start = i;
            while i < bytes.len() {
                if bytes[i] == quote && (quote == b'\'' || bytes[i - 1] != b'\\') {
                    break;
                }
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
    audit_body_scoped(path, text, kind, rules, AuditScope::WholeFile, report)
}

/// Audits Block 3 Metabolism with explicit whole-file vs block-unit [`AuditScope`].
pub fn audit_body_scoped(
    path: &Path,
    text: &str,
    kind: MetadataFileKind,
    rules: &RuleSet,
    scope: AuditScope,
    report: &mut CheckReport,
) -> BodyAssessment {
    let profile = extract_body_profile_inner(Some(path), text, kind, rules, scope);
    let mut hard_errors: Vec<(Option<usize>, String)> = Vec::new();
    let mut gaps: Vec<String> = Vec::new();

    if rules.require_5block && rules.body_require_block3 && !profile.has_block3_banner {
        hard_errors.push((None, "Missing BLOCK 3: BODY BLOCK envelope banner".into()));
    }

    for (line_no, msg) in &profile.frame_geometry_errors {
        hard_errors.push((Some(*line_no), msg.clone()));
    }
    for (line_no, msg) in &profile.cargo_body_forbidden_tables {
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
            gaps.push(format!(
                "frame-{} (missing Option A {}-col Block 3 Card)",
                rules.vault_cols, rules.vault_cols
            ));
        }
        if rules.body_require_org_chart && !profile.has_org_chart {
            gaps.push("org-chart-b0 (missing B.0 navigation map)".into());
        }
        if rules.body_require_non_empty && (profile.rooms_found.is_empty() || !profile.has_content)
        {
            gaps.push("rooms-b1-bn (missing monotonic B.1..B.N cogs)".into());
        }
        if !profile.is_open_border_doc {
            for z in &rules.meta_z_markers {
                if !profile.z_markers_found.contains(z) {
                    gaps.push(format!("z-relief:{z}"));
                }
            }
            if rules.body_require_flow_gate && !profile.has_flow_gate {
                gaps.push("flow-gate (PROTO / BODY --> AUDIT)".into());
            }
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
                format!(
                    "Incomplete {}-col Body Image missing: {}",
                    profile.detected_vault_cols,
                    gaps.join(", ")
                ),
            ));
        }
        let open_ceiling_cols = if kind == MetadataFileKind::Md {
            rules.md_ceiling_cols
        } else {
            rules.adoc_ceiling_cols
        };
        let is_matched_open_border =
            profile.is_open_border_doc && profile.detected_vault_cols == open_ceiling_cols;
        if profile.has_140_frame && hard_errors.is_empty() {
            if !is_matched_open_border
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
            if !profile.is_open_border_doc
                && profile.has_legacy_exec_flow
                && !profile.has_proto_flow
            {
                gaps.push(
                    "flow-proto (legacy [EXEC] flow marker; upgrade to [PROTO] SYNTYNE)".into(),
                );
            }
            if kind != MetadataFileKind::Adoc
                && !profile.is_open_border_doc
                && !profile.org_chart_rooms.is_empty()
                && profile.org_chart_rooms.iter().all(|(_, s)| s.is_none())
            {
                gaps.push(
                    "org-chart-shapes (legacy B.0 missing [Square]/<Triangle>/{Circle} tags)"
                        .into(),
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
            ) {
                if !profile.declared_contract.contains_key("class") {
                    gaps.push("body-class (missing class=... in @body_contract)".into());
                }
                if rules.body_require_colocated_doc
                    && !profile.working_rooms_missing_doc.is_empty()
                {
                    gaps.push(format!(
                        "colocated-doc (rooms {:?} missing DOC: WHAT/WHY/HOW)",
                        profile.working_rooms_missing_doc
                    ));
                }
                if rules.body_require_colocated_doc && profile.has_detached_doc_subbox {
                    gaps.push(
                        "detached-doc (legacy floating `+ - [ DOC: ... ] - +` sub-box; weld \
                         DOC: WHAT/WHY/HOW inside Z=0 room)"
                            .into(),
                    );
                }
                let skip_sub = matches!(
                    profile.declared_contract.get("archetype").map(String::as_str),
                    Some("pure_types" | "documentation")
                );
                if rules.body_require_subsections
                    && !skip_sub
                    && !profile.working_rooms_missing_subsections.is_empty()
                {
                    gaps.push(format!(
                        "minimal:subsections (working rooms {:?} missing B.x.y subsections)",
                        profile.working_rooms_missing_subsections
                    ));
                }
                if !profile.blank_gutter_lines.is_empty() {
                    gaps.push(format!(
                        "blank-gutter ({} line(s) carry empty `||                 ||` right \
                         gutters)",
                        profile.blank_gutter_lines.len()
                    ));
                }
            }
            if kind == MetadataFileKind::C && profile.observed_c_magic_literals > 0 {
                gaps.push(format!(
                    "magic-literals ({} bare numeric literal(s) in Block 3; hoist hard constants \
                     into Block 2)",
                    profile.observed_c_magic_literals
                ));
            }
            if matches!(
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
            ) {
                if let Some(cls) = profile.declared_contract.get("class").map(String::as_str) {
                    if kind == MetadataFileKind::Tablet && !cls.starts_with("tablet_body.") {
                        gaps.push(format!(
                            "legacy:v0.2-tablet-class (upgrade class={cls} to \
                             tablet_body.<subclass>)"
                        ));
                    } else if kind == MetadataFileKind::Makefile
                        && !cls.starts_with("makefile_body.")
                    {
                        gaps.push(format!(
                            "legacy:v0.2-makefile-class (upgrade class={cls} to \
                             makefile_body.<hub|forwarder>)"
                        ));
                    } else if !cls.contains('.') {
                        gaps.push(format!(
                            "legacy:v0.2-subclass (upgrade bare class={cls} to dotted \
                             <root>.<subclass>)"
                        ));
                    }
                } else if matches!(
                    kind,
                    MetadataFileKind::Slate | MetadataFileKind::Frame | MetadataFileKind::Tablet
                ) {
                    gaps.push(
                        "legacy:v0.2-subclass (declare dotted class=<root>.<subclass> in \
                         @body_contract)"
                            .into(),
                    );
                }
                let schema_tier = profile
                    .declared_contract
                    .get("schema_tier")
                    .map(|v| v.to_ascii_lowercase());
                match schema_tier.as_deref() {
                    None => gaps.push(
                        "legacy:v0.2-schema-tier (declare schema_tier=minimum|standard|extended \
                         in @body_contract)"
                            .into(),
                    ),
                    Some("minimum") => gaps.push(
                        "minimal:schema-tier-minimum (explicit v0.2.0 minimum schema tier)".into(),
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
                        "legacy:v0.2-tri-audience (upgrade Block 3 WHY & @body_contract to \
                         audience=tri)"
                            .into(),
                    );
                }
            }
        }
    } else if rules.body_require_contract && profile.declared_contract.is_empty() {
        gaps.push("body-contract (@body_contract declaration)".into());
    }

    let open_ceiling_cols = if kind == MetadataFileKind::Md {
        rules.md_ceiling_cols
    } else {
        rules.adoc_ceiling_cols
    };
    let is_matched_open_border =
        profile.is_open_border_doc && profile.detected_vault_cols == open_ceiling_cols;
    let is_transitional_140 = profile.has_140_frame
        && !is_matched_open_border
        && profile.detected_vault_cols != 0
        && profile.detected_vault_cols != rules.vault_cols;
    let has_non_minimal_gap = gaps.iter().any(|g| !g.starts_with("minimal:"));
    let is_legacy_rev5 = !profile.has_skeleton_marker
        && (profile.has_legacy_exec_flow
            || profile.has_legacy_active_code
            || (profile.has_140_frame && has_non_minimal_gap));

    let tier = if !hard_errors.is_empty() {
        for (line_no, msg) in hard_errors {
            report.push_error(path, line_no, msg);
        }
        BodyTier::Misaligned
    } else if gaps.is_empty() {
        BodyTier::Standard
    } else if !rules.body_allow_minimal_skeleton || is_transitional_140 || is_legacy_rev5 {
        BodyTier::AlignedOutdated
    } else {
        BodyTier::Minimal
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

/// Executes O(1) in-memory verification of Block 3 4-tier classification
/// (`+1:STANDARD`, `0:MINIMAL`, `-1:OUTDATED`, `NULL:ERROR`), `B.0 -> B.1..B.N`
/// contracts, downward DAGs, and `@body_contract` contradiction catching.
///
/// # Errors
/// Returns a static diagnostic string if classification or honesty gates drift.
pub fn body_self_audit() -> Result<(), &'static str> {
    let rules = RuleSet::builtin_rev5();
    let skeleton = "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n";
    let mut r_skel = CheckReport::default();
    let a_skel = audit_body_with_rules(
        Path::new("skel.toml"),
        skeleton,
        MetadataFileKind::Toml,
        &rules,
        &mut r_skel,
    );
    if a_skel.tier != BodyTier::Minimal || r_skel.error_count() != 0 {
        return Err("body self-audit failed: clean skeleton did not yield 0:MINIMAL");
    }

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
        return Err("body self-audit failed: clean legacy did not yield -1:OUTDATED");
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
        "// @body_contract archetype=protocol_prelude|no_leak=true|zero_heap=true\n",
        "static inline int drift(void) { return 1; }\n",
        "// BLOCK 4:\n// BLOCK 5:\n",
    );
    let mut r_c_bad = CheckReport::default();
    let a_c_bad = audit_body_with_rules(
        Path::new("bad_prelude.h"),
        bad_c_umbrella,
        MetadataFileKind::C,
        &rules,
        &mut r_c_bad,
    );
    if a_c_bad.tier != BodyTier::Misaligned || r_c_bad.error_count() == 0 {
        return Err("body self-audit failed: C protocol_prelude inline drift escaped detection");
    }

    Ok(())
}

#[cfg(test)]
#[allow(clippy::items_after_test_module)]
mod tests {
    use super::*;
    use crate::core::T4Verdict;

    fn sample_standard_body_c(archetype: &str, code_line: &str) -> String {
        let cap = format!("// +{}+{}+", "=".repeat(118), "=".repeat(19));
        let row = |left: &str, right: &str| -> String {
            let lpad = format!("{left:<116}");
            let rpad = format!("{right:<16}");
            format!("// || {lpad}|| {rpad}||")
        };
        let box_roof = |title: &str, right: &str| -> String {
            let head = format!("+---[ {title} ]");
            let dashes = "-".repeat(114usize.saturating_sub(head.len()));
            row(&format!("{head}{dashes}+"), right)
        };
        let box_floor = |right: &str| -> String {
            row(&format!("+{}+", "-".repeat(113)), right)
        };
        let code = |src: &str, right: &str| -> String {
            let lpad = format!("{src:<117}");
            let rpad = format!("{right:<16}");
            format!("{lpad}// | || {rpad}||")
        };
        let aside_roof = |title: &str, right: &str| -> String {
            let head = format!("  + - [ {title} ] ");
            let dashes = "-".repeat(113usize.saturating_sub(head.len()));
            row(&format!("{head}{dashes}+"), right)
        };
        let aside_floor = |right: &str| -> String {
            let body = " -".repeat(53);
            row(&format!("  +{body} - +"), right)
        };
        let mut out = vec![
            "// BLOCK 1: METADATA".to_string(),
            "// BLOCK 2: OPENING".to_string(),
            "".to_string(),
            cap.clone(),
            row(
                "BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | C Header Body",
                "[Z:+1] BODY",
            ),
            cap.clone(),
            box_roof("B.0: Internal Org Chart | Z=0 HEAD", "[B.0] ORG CHART"),
            row("| - [B.1] [Square] Header Contract", "[B.0] MAP"),
            box_floor("[B.0] END"),
            box_roof("B.1: [Square] Header Contract | Z=0 COGS", "[B.1] Z=0 BOX"),
            row("| DOC: WHAT - Validates header contract invariants.", "[B.1] DOC_WHAT"),
            row("| DOC: WHY  - Keeps Y-Space pure and verifiable.", "[B.1] DOC_WHY"),
            row("| DOC: HOW  - Isolates B.1.1 inside the room.", "[B.1] DOC_HOW"),
            row(
                &format!("| ---[ B.1.1: Core Contract Surface ]{} |", "-".repeat(74)),
                "[B.1.1] SUB",
            ),
        ];
        if !code_line.is_empty() {
            out.push(code(code_line, "[B.1] CODE"));
        } else {
            out.push(row("| Pure delegation surface with zero inline bodies.", "[B.1] MAP"));
        }
        out.extend([
            box_floor("[B.1] END"),
            aside_roof("WHY: Tri-Audience Rationale | Z=-1 SANCTUARY", "[Z:-1] WHY"),
            row("  : For Everyday Builders: Keeps C rules clear.", "[Z:-1] HUMAN"),
            row("  : For Intermediate Developers: Maps B.1.1 contract.", "[Z:-1] MID"),
            row(
                "  : For Systems Programmers & Architects: Zero-heap freestanding C.",
                "[Z:-1] ENGINE",
            ),
            aside_floor("[Z:-1] FLOOR"),
            aside_roof("Contract & Block 4 Handoff | Z=-1 SANCTUARY", "[Z:-1] CONTRACT"),
            row(
                &format!(
                    "  : @body_contract class=c_body.header|archetype={archetype}|subsystems=1|\
                     no_leak=true|zero_heap=true"
                ),
                "[Z:-1] PROMISE",
            ),
            row(
                "  : @body_contract+ audience=tri|schema_tier=standard",
                "[Z:-1] PROMISE+",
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
        let cap = format!("# +{}+{}+", "=".repeat(119), "=".repeat(19));
        let row = |left: &str, right: &str| -> String {
            let lpad = format!("{left:<117}");
            let rpad = format!("{right:<16}");
            format!("# || {lpad}|| {rpad}||")
        };
        let box_roof = |title: &str, right: &str| -> String {
            let head = format!("+---[ {title} ]");
            let dashes = "-".repeat(115usize.saturating_sub(head.len()));
            row(&format!("{head}{dashes}+"), right)
        };
        let box_floor = |right: &str| -> String {
            row(&format!("+{}+", "-".repeat(114)), right)
        };
        let code = |src: &str, right: &str| -> String {
            let lpad = format!("{src:<118}");
            let rpad = format!("{right:<16}");
            format!("{lpad}# | || {rpad}||")
        };
        let sub_rail = |title: &str, right: &str| -> String {
            let head = format!("| ---[ {title} ]");
            let dashes = "-".repeat(114usize.saturating_sub(head.len()));
            row(&format!("{head}{dashes} |"), right)
        };
        let aside_roof = |title: &str, right: &str| -> String {
            let head = format!("  + - [ {title} ] ");
            let dashes = "-".repeat(114usize.saturating_sub(head.len()));
            row(&format!("{head}{dashes}+"), right)
        };
        let aside_floor = |right: &str| -> String {
            let body = " -".repeat(54);
            row(&format!("  +{body} - +"), right)
        };
        let out = vec![
            "# BLOCK 1: METADATA".to_string(),
            "# BLOCK 2: OPENING".to_string(),
            "".to_string(),
            cap.clone(),
            row(
                "BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Composable Cogs",
                "[Z:+1] BODY",
            ),
            cap.clone(),
            box_roof("B.0: Internal Org Chart | Z=0 HEAD", "[B.0] ORG CHART"),
            row("| - [B.1] [Square]   Downward Layer DAG (0..2)", "[B.0] MAP_1"),
            row("| - [B.2] <Triangle> Elastic Surfaces Contract", "[B.0] MAP_2"),
            box_floor("[B.0] END"),
            box_roof("B.1: [Square] Downward Layer DAG | Z=0 COGS", "[B.1] Z=0 BOX"),
            row(
                "| DOC: WHAT - Defines ordered architectural layers from bedrock up.",
                "[B.1] DOC_WHAT",
            ),
            row(
                "| DOC: WHY  - Enforces strict downward dependencies cleanly.",
                "[B.1] DOC_WHY",
            ),
            row(
                "| DOC: HOW  - Evaluated linearly by omnicheck DAG verification.",
                "[B.1] DOC_HOW",
            ),
            sub_rail("B.1.1: Downward Layer Records", "[B.1.1] LAYERS"),
            code("[[layers]]", "[B.1.1] LAYER"),
            code("name = \"data\"", "[B.1.1] NAME"),
            code("rank = 0", "[B.1.1] RANK"),
            code("allowed_dependencies = []", "[B.1.1] DEPS"),
            sub_rail("B.1.2: Bedrock Layer Record", "[B.1.2] BEDROCK"),
            code("[[layers]]", "[B.1.2] LAYER"),
            code("name = \"bedrock\"", "[B.1.2] NAME"),
            code("rank = 1", "[B.1.2] RANK"),
            code("allowed_dependencies = [\"data\"]", "[B.1.2] DEPS"),
            box_floor("[B.1] END"),
            box_roof("B.2: <Triangle> Elastic Surfaces | Z=0 CONTRACT", "[B.2] Z=0 BOX"),
            row(
                "| DOC: WHAT - Declares required elastic runtime surfaces.",
                "[B.2] DOC_WHAT",
            ),
            row(
                "| DOC: WHY  - Separates platform contracts from layer topology.",
                "[B.2] DOC_WHY",
            ),
            row(
                "| DOC: HOW  - Checked by Block 4 host parity guards before launch.",
                "[B.2] DOC_HOW",
            ),
            sub_rail("B.2.1: Required Elastic Surfaces", "[B.2.1] SURFACES"),
            code("[surfaces]", "[B.2.1] SURFS"),
            code("required = [\"clock_entropy\", \"display\"]", "[B.2.1] REQ"),
            box_floor("[B.2] END"),
            aside_roof("WHY: Tri-Audience Rationale | Z=-1 SANCTUARY", "[Z:-1] WHY"),
            row("  : For Everyday Builders: Lower ranks stay simple foundations.", "[Z:-1] HUMAN"),
            row(
                "  : For Intermediate Developers: Maps [[layers]] DAG ranks cleanly.",
                "[Z:-1] MID",
            ),
            row(
                "  : For Systems Programmers & Architects: Acyclic downward layer DAG.",
                "[Z:-1] ENGINE",
            ),
            aside_floor("[Z:-1] FLOOR"),
            aside_roof("Contract & Block 4 Handoff | Z=-1 SANCTUARY", "[Z:-1] CONTRACT"),
            row(
                "  : @body_contract class=toml_body.data|audience=tri|schema_tier=standard",
                "[Z:-1] PROMISE",
            ),
            row(
                concat!(
                    "  : @body_contract+ archetype=operational|layers=2",
                    "|surfaces=2|acyclic_dag=true|no_leak=true",
                ),
                "[Z:-1] PROMISE+",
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
            "static inline bool ok(const void *p) { return p == OMNI_NULL; }",
        )
        .replacen(
            "zero_heap=true               ",
            "zero_heap=true|omni_null=true",
            1,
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
        assert!(!a_co.profile.observed_c_raw_null);

        let c_proto = sample_standard_body_c(
            "protocol_prelude",
            "#define OMNI_STATIC_ASSERT(c, u, m) static_assert((c), m)",
        );
        let mut r_cp = CheckReport::default();
        let a_cp = audit_body_with_rules(
            Path::new("prelude_proto.h"),
            &c_proto,
            MetadataFileKind::C,
            &rules,
            &mut r_cp,
        );
        assert_eq!(r_cp.verdict(), T4Verdict::Proceed, "{:?}", r_cp.issues);
        assert_eq!(a_cp.tier, BodyTier::Standard, "gaps: {:?}", a_cp.gaps);

        let tail_row = format!(
            "# || {:<117}|| {:<16}||",
            "| - [B.10] {Circle} Tail Extension", "[B.0] MAP_10"
        );
        let b10_head = "+---[ B.10: {Circle} Tail Extension | Z=0 EXT ]";
        let b10_hdr = format!(
            "# || {:<117}|| {:<16}||",
            format!("{b10_head}{}+", "-".repeat(114usize.saturating_sub(b10_head.len()))),
            "[B.10] Z=0 BOX"
        );
        let b10_dw = format!(
            "# || {:<117}|| {:<16}||",
            "| DOC: WHAT - Tail room probe.", "[B.10] DOC_WHAT"
        );
        let b10_dy = format!(
            "# || {:<117}|| {:<16}||",
            "| DOC: WHY  - Open-ended scaling.", "[B.10] DOC_WHY"
        );
        let b10_dh = format!(
            "# || {:<117}|| {:<16}||",
            "| DOC: HOW  - Static B.10 marker.", "[B.10] DOC_HOW"
        );
        let b10_shead = "| ---[ B.10.1: Tail Markers ]";
        let b10_sub = format!(
            "# || {:<117}|| {:<16}||",
            format!("{b10_shead}{} |", "-".repeat(114usize.saturating_sub(b10_shead.len()))),
            "[B.10.1] SUB"
        );
        let b10_row = format!("# || {:<117}|| {:<16}||", "| Pure B.10 marker.", "[B.10] INFO");
        let b10_floor = format!("+{}+", "-".repeat(114));
        let b10_end = format!("# || {:<117}|| {:<16}||", b10_floor, "[B.10] END");
        let end_b0 = format!("# || {:<117}|| {:<16}||", b10_floor, "[B.0] END");
        let end_b2 = format!("# || {:<117}|| {:<16}||", b10_floor, "[B.2] END");
        let b10_block = format!(
            "{end_b2}\n{b10_hdr}\n{b10_dw}\n{b10_dy}\n{b10_dh}\n{b10_sub}\n{b10_row}\n{b10_end}"
        );
        let open_ended = sample_standard_body_toml()
            .replacen(&end_b0, &format!("{tail_row}\n{end_b0}"), 1)
            .replacen(&end_b2, &b10_block, 1);
        let mut r_ext = CheckReport::default();
        let a_ext = audit_body_with_rules(
            Path::new("b10.toml"),
            &open_ended,
            MetadataFileKind::Toml,
            &rules,
            &mut r_ext,
        );
        assert_eq!(r_ext.verdict(), T4Verdict::Proceed, "{:?}", r_ext.issues);
        assert_eq!(a_ext.tier, BodyTier::Standard, "gaps: {:?}", a_ext.gaps);
        assert_eq!(a_ext.profile.rooms_found, vec![1, 2, 10]);
        assert!(a_ext.profile.subsections_found.contains(&(10, 1)));

        // v0.1.3 bare class + dual-only + no schema_tier -> -1:OUTDATED, 0 errors, PROCEED.
        let v013_body = sample_standard_body_toml()
            .replace(
                "  : For Intermediate Developers: Maps [[layers]] DAG ranks cleanly.",
                "  : Context note inside Block 3 WHY box.                           ",
            )
            .replace(
                "  : @body_contract class=toml_body.data|audience=tri|schema_tier=standard",
                "  : @body_contract class=toml_body                                       ",
            );
        let mut r_leg = CheckReport::default();
        let a_leg = audit_body_with_rules(
            Path::new("v013_body.toml"),
            &v013_body,
            MetadataFileKind::Toml,
            &rules,
            &mut r_leg,
        );
        assert_eq!(r_leg.verdict(), T4Verdict::Proceed, "{:?}", r_leg.issues);
        assert_eq!(r_leg.error_count(), 0);
        assert_eq!(a_leg.tier, BodyTier::AlignedOutdated, "gaps: {:?}", a_leg.gaps);
        assert!(a_leg.gaps.iter().any(|g| g.starts_with("legacy:v0.2-subclass")));
        assert!(a_leg.gaps.iter().any(|g| g.starts_with("legacy:v0.2-schema-tier")));
        assert!(a_leg.gaps.iter().any(|g| g.starts_with("legacy:v0.2-tri-audience")));

        // v0.2.0 explicit schema_tier=minimum with dotted subclass -> 0:MINIMAL, 0 errors.
        let v020_min = sample_standard_body_toml()
            .replace(
                "  : For Intermediate Developers: Maps [[layers]] DAG ranks cleanly.",
                "  : Compact v0.2.0 minimum Block 3 note.                           ",
            )
            .replace(
                "  : @body_contract class=toml_body.data|audience=tri|schema_tier=standard",
                "  : @body_contract class=toml_body.data|schema_tier=minimum              ",
            );
        let mut r_min = CheckReport::default();
        let a_min = audit_body_with_rules(
            Path::new("v020_min_body.toml"),
            &v020_min,
            MetadataFileKind::Toml,
            &rules,
            &mut r_min,
        );
        assert_eq!(r_min.verdict(), T4Verdict::Proceed, "{:?}", r_min.issues);
        assert_eq!(r_min.error_count(), 0);
        assert_eq!(a_min.tier, BodyTier::Minimal, "gaps: {:?}", a_min.gaps);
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
            " ".repeat(100)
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
            .replacen("B.1: [Square] Downward", "B.9_TMP", 1)
            .replacen("B.2: <Triangle> Elastic", "B.1: [Square] Downward", 1)
            .replacen("B.9_TMP", "B.2: <Triangle> Elastic", 1);
        let mut r4 = CheckReport::default();
        let a4 = audit_body_with_rules(
            Path::new("swap.toml"),
            &swapped,
            MetadataFileKind::Toml,
            &rules,
            &mut r4,
        );
        assert_eq!(a4.tier, BodyTier::Misaligned);

        let shape_drift = sample_standard_body_toml()
            .replacen("B.1: [Square] Downward", "B.1: <Triangle> Downward", 1);
        let mut r_sd = CheckReport::default();
        let a_sd = audit_body_with_rules(
            Path::new("shape_drift.toml"),
            &shape_drift,
            MetadataFileKind::Toml,
            &rules,
            &mut r_sd,
        );
        assert_eq!(a_sd.tier, BodyTier::Misaligned);
        assert!(r_sd.error_count() > 0);

        let missing_room = sample_standard_body_toml().replacen(
            "| - [B.2] <Triangle> Elastic Surfaces Contract",
            "| - [B.3] <Triangle> Missing Room Contract  ",
            1,
        );
        let mut r_mr = CheckReport::default();
        let a_mr = audit_body_with_rules(
            Path::new("missing_b3.toml"),
            &missing_room,
            MetadataFileKind::Toml,
            &rules,
            &mut r_mr,
        );
        assert_eq!(a_mr.tier, BodyTier::Misaligned);
        assert!(r_mr.error_count() > 0);

        let long_code = format!(
            "name = \"{}\"{}# | || [B.1] LONG      ||",
            "x".repeat(95),
            " ".repeat(14)
        );
        assert_eq!(long_code.len(), 143);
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
            ("c_tripwire.h", "operational", "OMNI_TRIPWIRE(1, x, \"leak\");"),
            ("c_main.h", "operational", "int main(void) { return 0; }"),
            ("c_echo.h", "operational", "// @scripture_web_echo John 1:1"),
            ("c_third.h", "operational", "// @scripture_third_key John 1:1"),
            ("c_umbrella.h", "facade_umbrella", "static inline int x(void) { return 1; }"),
            ("c_prelude.h", "protocol_prelude", "static inline int y(void) { return 2; }"),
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

        let bad_null = sample_standard_body_c(
            "operational",
            "static inline bool bad(const void *p) { return p == NULL; }",
        )
        .replacen(
            "zero_heap=true               ",
            "zero_heap=true|omni_null=true",
            1,
        );
        let mut r_null = CheckReport::default();
        let a_null = audit_body_with_rules(
            Path::new("c_null.h"),
            &bad_null,
            MetadataFileKind::C,
            &rules,
            &mut r_null,
        );
        assert_eq!(a_null.tier, BodyTier::Misaligned);
        assert!(a_null.profile.observed_c_raw_null);

        let rs_bad = concat!(
            "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n",
            "// @",
            "body_contract archetype=operational|no_std=true|zero_heap=true|zero_unsafe=true\n",
            "use std::vec::Vec;\nunsafe fn x() { let _ = Vec::<u8>::new(); }\n",
            "// BLOCK 4:\n// BLOCK 5:\n",
        );
        let mut rs_r = CheckReport::default();
        let rs_a = audit_body_with_rules(
            Path::new("bad.rs"),
            rs_bad,
            MetadataFileKind::Rust,
            &rules,
            &mut rs_r,
        );
        assert_eq!(rs_a.tier, BodyTier::Misaligned);
        assert!(rs_a.profile.observed_rust_std_import);
        assert!(rs_a.profile.observed_rust_unsafe);
        assert!(rs_a.profile.observed_has_heap_alloc);
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Quad-State 0:MINIMAL & -1:OUTDATED Pass 0 Errors)
    // -------------------------------------------------------------------------

    #[test]
    fn test_body_sec3_invariants_legacy_rev5_outdated_and_minimal_zero_errors() {
        let rules = RuleSet::builtin_rev5();
        let skeleton = concat!(
            "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n",
            "# (skeleton stub)\n# BLOCK 4:\n# BLOCK 5:\n",
        );
        let mut r_skel = CheckReport::default();
        let a_skel = audit_body_with_rules(
            Path::new("skeleton.toml"),
            skeleton,
            MetadataFileKind::Toml,
            &rules,
            &mut r_skel,
        );
        assert_eq!(a_skel.tier, BodyTier::Minimal);
        assert_eq!(a_skel.tier.as_token(), "0:MINIMAL");
        assert_eq!(r_skel.body_minimal, 1);
        assert_eq!(r_skel.error_count(), 0);
        assert_eq!(r_skel.verdict(), T4Verdict::Proceed);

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
        assert_eq!(a.tier.as_token(), "-1:OUTDATED");
        assert_eq!(r.verdict(), T4Verdict::Proceed);
        assert!(a.gaps.iter().any(|g| g.contains("frame-143")));

        let legacy_exec = sample_standard_body_c("operational", "")
            .replacen("[PROTO] SYNTYNE", "[EXEC] SYNTYNE ", 1);
        let mut r_ex = CheckReport::default();
        let a_ex = audit_body_with_rules(
            Path::new("legacy_exec.h"),
            &legacy_exec,
            MetadataFileKind::C,
            &rules,
            &mut r_ex,
        );
        assert_eq!(a_ex.tier, BodyTier::AlignedOutdated);
        assert_eq!(r_ex.error_count(), 0);
        assert!(a_ex.gaps.iter().any(|g| g.contains("flow-proto")));
    }

    #[test]
    fn test_body_subsections_classes_b0_diagram_and_debt_gaps() {
        let rules = RuleSet::builtin_rev5();
        let row = |left: &str, right: &str| format!("# || {left:<117}|| {right:<16}||");
        let end_b0 = format!("# || +{}+ || [B.0] END        ||", "-".repeat(114));

        // 1. Embedded ASCII diagram inside B.0 stays bounded within B.0.
        let diagram_rows = [
            row("|  +--- 512B SECTOR / TEST BOX ---+", "[B.0] DIAGRAM"),
            row("|  | B.90=IGNORE_ME               |", "[B.0] DIAG_ROW"),
            row("|  +------------------------------+", "[B.0] DIAG_END"),
        ]
        .join("\n");
        let with_diagram = sample_standard_body_toml()
            .replacen(&end_b0, &format!("{diagram_rows}\n{end_b0}"), 1);
        let mut r_diag = CheckReport::default();
        let a_diag = audit_body_with_rules(
            Path::new("registers.toml"),
            &with_diagram,
            MetadataFileKind::Toml,
            &rules,
            &mut r_diag,
        );
        assert_eq!(
            a_diag.tier,
            BodyTier::Standard,
            "gaps: {:?}, issues: {:?}",
            a_diag.gaps,
            r_diag.issues
        );
        assert_eq!(a_diag.profile.rooms_found, vec![1, 2]);
        assert!(!a_diag.profile.rooms_found.contains(&90));

        // 2. Wrong-parent and out-of-order subsections fail hard.
        let wrong_parent = sample_standard_body_toml()
            .replacen("B.1.2: Bedrock Layer Record", "B.2.1: Wrong Parent Record ", 1);
        let mut r_wp = CheckReport::default();
        let a_wp = audit_body_with_rules(
            Path::new("wrong_parent.toml"),
            &wrong_parent,
            MetadataFileKind::Toml,
            &rules,
            &mut r_wp,
        );
        assert_eq!(a_wp.tier, BodyTier::Misaligned);
        assert!(r_wp.issues.iter().any(|i| i.message.contains("outside parent section")));

        let out_of_order_sub = sample_standard_body_toml()
            .replacen("B.1.2: Bedrock Layer Record", "B.1.1: Duplicate Reorder  ", 1);
        let mut r_oo = CheckReport::default();
        let a_oo = audit_body_with_rules(
            Path::new("ooo_sub.toml"),
            &out_of_order_sub,
            MetadataFileKind::Toml,
            &rules,
            &mut r_oo,
        );
        assert_eq!(a_oo.tier, BodyTier::Misaligned);
        assert!(r_oo.issues.iter().any(|i| i.message.contains("Out-of-order Block 3 subsection")));

        // 3. Cargo-strict firewall: forbidden tables & class mismatches fail hard.
        let cargo_template = include_str!("../../../../../templates/toml/body_block_cargo.toml");
        let full_cargo = format!(
            "# BLOCK 1: METADATA\n# BLOCK 2: OPENING\n\n{cargo_template}\n# BLOCK 4: AUDIT\n\
             # BLOCK 5: CLOSING\n"
        );
        let mut r_cg = CheckReport::default();
        let a_cg = audit_body_with_rules(
            Path::new("Cargo.toml"),
            &full_cargo,
            MetadataFileKind::Toml,
            &rules,
            &mut r_cg,
        );
        assert_eq!(
            a_cg.tier,
            BodyTier::Standard,
            "gaps: {:?}, issues: {:?}",
            a_cg.gaps,
            r_cg.issues
        );
        assert_eq!(
            a_cg.profile.declared_contract.get("class").map(String::as_str),
            Some("cargo_body.manifest")
        );
        assert!(a_cg.profile.subsections_found.contains(&(1, 1)));
        assert!(a_cg.profile.subsections_found.contains(&(4, 2)));

        let cargo_wrong_class =
            full_cargo.replace("class=cargo_body.manifest", "class=toml_body.data     ");
        let mut r_cwc = CheckReport::default();
        let a_cwc = audit_body_with_rules(
            Path::new("Cargo.toml"),
            &cargo_wrong_class,
            MetadataFileKind::Toml,
            &rules,
            &mut r_cwc,
        );
        assert_eq!(a_cwc.tier, BodyTier::Misaligned);

        let toml_wrong_class = sample_standard_body_toml()
            .replacen("class=toml_body.data", "class=cargo_body    ", 1);
        let mut r_twc = CheckReport::default();
        let a_twc = audit_body_with_rules(
            Path::new("registry.toml"),
            &toml_wrong_class,
            MetadataFileKind::Toml,
            &rules,
            &mut r_twc,
        );
        assert_eq!(a_twc.tier, BodyTier::Misaligned);

        let cargo_forbidden_table = full_cargo.replacen("\n[lib]", "\n[tiers]", 1);
        let mut r_cft = CheckReport::default();
        let a_cft = audit_body_with_rules(
            Path::new("Cargo.toml"),
            &cargo_forbidden_table,
            MetadataFileKind::Toml,
            &rules,
            &mut r_cft,
        );
        assert_eq!(a_cft.tier, BodyTier::Misaligned);
        assert!(!a_cft.profile.cargo_body_forbidden_tables.is_empty());

        let cargo_block2_leak = full_cargo.replacen("\n[lib]", "\n[package]", 1);
        let mut r_cbl = CheckReport::default();
        let a_cbl = audit_body_with_rules(
            Path::new("Cargo.toml"),
            &cargo_block2_leak,
            MetadataFileKind::Toml,
            &rules,
            &mut r_cbl,
        );
        assert_eq!(a_cbl.tier, BodyTier::Misaligned);
        assert!(!a_cbl.profile.leakage_violations.is_empty());

        // 4. Deprecated binaries= rejected, [[seals]] counted, @body_contract+ merged.
        let binaries_dep = full_cargo.replacen("bins=1", "binaries=1", 1);
        let mut r_bin = CheckReport::default();
        let a_bin = audit_body_with_rules(
            Path::new("Cargo.toml"),
            &binaries_dep,
            MetadataFileKind::Toml,
            &rules,
            &mut r_bin,
        );
        assert_eq!(a_bin.tier, BodyTier::Misaligned);
        assert!(r_bin.issues.iter().any(|i| i.message.contains("binaries=")));

        let seals_cont = sample_standard_body_toml()
            .replacen("[[layers]]", "[[seals]] ", 1)
            .replacen("[[layers]]", "[[seals]] ", 1)
            .replacen(
                "| DOC: WHY  - Enforces strict downward dependencies cleanly.",
                "| DOC: WHY  - Enforces seal record ordering cleanly.        ",
                1,
            )
            .replacen("allowed_dependencies = []", "seq = 1                  ", 1)
            .replacen("allowed_dependencies = [\"data\"]", "seq = 2                        ", 1)
            .replacen(
                "archetype=operational|layers=2|surfaces=2|acyclic_dag=true|no_leak=true",
                "archetype=data_contract|surfaces=2|no_leak=true                        ",
                1,
            )
            .replacen(
                "BODY --> AUDIT staged cleanly without Block 2/4/5 leaks.",
                "@body_contract+ records=2                               ",
                1,
            );
        let mut r_sc = CheckReport::default();
        let a_sc = audit_body_with_rules(
            Path::new("seals.toml"),
            &seals_cont,
            MetadataFileKind::Toml,
            &rules,
            &mut r_sc,
        );
        assert_eq!(
            a_sc.tier,
            BodyTier::Standard,
            "gaps: {:?}, issues: {:?}",
            a_sc.gaps,
            r_sc.issues
        );
        assert_eq!(a_sc.profile.observed_records, 2);

        // 5. Missing DOC / subsection / blank gutter -> -1:OUTDATED, 0 errors.
        let missing_sub_and_doc = sample_standard_body_toml()
            .replacen("DOC: WHY", "NOTE_WHY", 1)
            .replacen("B.2.1: Required Elastic Surfaces", "TOPIC_NOTE: Elastic Surfaces    ", 1)
            .replacen("[B.2] Z=0 BOX   ", "                ", 1);
        let mut r_debt = CheckReport::default();
        let a_debt = audit_body_with_rules(
            Path::new("debt.toml"),
            &missing_sub_and_doc,
            MetadataFileKind::Toml,
            &rules,
            &mut r_debt,
        );
        assert_eq!(a_debt.tier, BodyTier::AlignedOutdated, "issues: {:?}", r_debt.issues);
        assert_eq!(r_debt.error_count(), 0);
        assert!(a_debt.gaps.iter().any(|g| g.contains("colocated-doc")));
        assert!(a_debt.gaps.iter().any(|g| g.contains("subsections")));
        assert!(a_debt.gaps.iter().any(|g| g.contains("blank-gutter")));

        // 6. Strict TOML subsystems=working_rooms vs legacy non-TOML rooms_found compat.
        let toml_strict_sub = seals_cont
            .replacen("records=2", "subsystems=2", 1)
            .replacen("Contract & Block 4 Handoff", "B.3: Contract & Block 4", 1);
        let mut r_ts_ok = CheckReport::default();
        let a_ts_ok = audit_body_with_rules(
            Path::new("sub_ok.toml"),
            &toml_strict_sub,
            MetadataFileKind::Toml,
            &rules,
            &mut r_ts_ok,
        );
        assert!(a_ts_ok.profile.contradictions.is_empty(), "{:?}", a_ts_ok.profile.contradictions);
        let toml_strict_bad = toml_strict_sub.replacen("subsystems=2", "subsystems=3", 1);
        let mut r_ts_bad = CheckReport::default();
        let a_ts_bad = audit_body_with_rules(
            Path::new("sub_bad.toml"),
            &toml_strict_bad,
            MetadataFileKind::Toml,
            &rules,
            &mut r_ts_bad,
        );
        assert_eq!(a_ts_bad.tier, BodyTier::Misaligned);

        let c_legacy = sample_standard_body_c("facade_umbrella", "")
            .replacen("| ---[ B.1.1: Core Contract Surface ]", "| Legacy note:", 1)
            .replacen("Contract & Block 4 Handoff", "B.2: Contract & Block 4", 1)
            .replacen("subsystems=1", "subsystems=2", 1);
        let mut r_c_ok = CheckReport::default();
        let a_c_ok = audit_body_with_rules(
            Path::new("legacy.h"),
            &c_legacy,
            MetadataFileKind::C,
            &rules,
            &mut r_c_ok,
        );
        assert!(a_c_ok.profile.contradictions.is_empty(), "{:?}", a_c_ok.profile.contradictions);
        let c_legacy_bad = c_legacy.replacen("subsystems=2", "subsystems=9", 1);
        let mut r_c_bad = CheckReport::default();
        let a_c_bad = audit_body_with_rules(
            Path::new("legacy_bad.h"),
            &c_legacy_bad,
            MetadataFileKind::C,
            &rules,
            &mut r_c_bad,
        );
        assert_eq!(a_c_bad.tier, BodyTier::Misaligned);
    }

    #[test]
    fn test_cargo_body_enforces_portable_aliases_count() {
        let rules = RuleSet::builtin_rev5();
        let cfg_template =
            include_str!("../../../../../templates/toml/body_block_cargo_config.toml");
        let with_aliases = format!(
            "# BLOCK 1: METADATA\n# BLOCK 2: OPENING\n\n{cfg_template}\n\
             # BLOCK 4: AUDIT\n# BLOCK 5: CLOSING\n"
        );
        assert!(with_aliases.contains("portable_aliases=3"));

        let mut r_ok = CheckReport::default();
        let a_ok = audit_body_with_rules(
            Path::new(".cargo/config.toml"),
            &with_aliases,
            MetadataFileKind::Toml,
            &rules,
            &mut r_ok,
        );
        assert_eq!(
            a_ok.tier,
            BodyTier::Standard,
            "gaps: {:?}, issues: {:?}",
            a_ok.gaps,
            r_ok.issues
        );
        assert_eq!(a_ok.profile.observed_aliases, 3);
        assert!(a_ok.profile.contradictions.is_empty(), "{:?}", a_ok.profile.contradictions);

        let bad_count = with_aliases.replace("portable_aliases=3", "portable_aliases=5");
        let mut r_bad = CheckReport::default();
        let a_bad = audit_body_with_rules(
            Path::new(".cargo/config.toml"),
            &bad_count,
            MetadataFileKind::Toml,
            &rules,
            &mut r_bad,
        );
        assert_eq!(a_bad.tier, BodyTier::Misaligned);
        assert!(
            r_bad.issues.iter().any(|i| i.message.contains("portable_aliases")),
            "{:?}",
            r_bad.issues
        );
    }

    #[test]
    fn test_body_sec2_cmake_class_orchestrator_vs_module() {
        let rules = RuleSet::builtin_rev5();
        let orch_body = concat!(
            "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n",
            "# @body_contract class=cmake_orchestrator | zero_deps=true | no_leak=true\n",
            "include(probe_factory)\n",
            "# BLOCK 4:\n",
        );
        let mut r_ok = CheckReport::default();
        audit_body_with_rules(
            Path::new("CMakeLists.txt"),
            orch_body,
            MetadataFileKind::Cmake,
            &rules,
            &mut r_ok,
        );
        assert_eq!(r_ok.error_count(), 0, "{:?}", r_ok.issues);

        let mut r_bad = CheckReport::default();
        let a_bad = audit_body_with_rules(
            Path::new("cmake/probe_factory.cmake"),
            orch_body,
            MetadataFileKind::Cmake,
            &rules,
            &mut r_bad,
        );
        assert_eq!(a_bad.tier, BodyTier::Misaligned);
        assert!(
            r_bad
                .issues
                .iter()
                .any(|i| i.message.contains("expected class=cmake_body.module")),
            "{:?}",
            r_bad.issues
        );
    }

    #[test]
    fn test_body_sec2_b0_flow_before_legend_backfills_shapes() {
        let rules = RuleSet::builtin_rev5();
        let src = concat!(
            "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n",
            "# | B.0: [B.1] -> [B.2]\n",
            "# | - [B.1] [Square] Foundation : First room\n",
            "# | - [B.2] <Triangle> Leaf : Second room\n",
            "# +---[ B.1: [Square] Foundation ]---+\n",
            "# | DOC: WHAT - Floor 0.\n",
            "# | DOC: WHY - Why.\n",
            "# | DOC: HOW - How.\n",
            "# +---[ B.2: <Triangle> Leaf ]---+\n",
            "# | DOC: WHAT - Floor 1.\n",
            "# | DOC: WHY - Why.\n",
            "# | DOC: HOW - How.\n",
            "# @body_contract class=cmake_module | zero_deps=true | no_leak=true\n",
            "# BLOCK 4:\n",
        );
        let mut r = CheckReport::default();
        let a = audit_body_with_rules(
            Path::new("cmake/toolchain.cmake"),
            src,
            MetadataFileKind::Cmake,
            &rules,
            &mut r,
        );
        assert!(
            !a.gaps.iter().any(|g| g.contains("org-chart-shapes")),
            "expected legend shapes to backfill flow-line None entries: {:?}",
            a.gaps
        );
    }

    #[test]
    fn test_body_sec2_archetype_subcategories_and_rejections() {
        let rules = RuleSet::builtin_rev5();
        for valid in ["documentation.theorem", "operational.verification"] {
            let doc = sample_standard_body_c(valid, "");
            let mut rep = CheckReport::default();
            let res = audit_body_with_rules(
                Path::new("valid.h"),
                &doc,
                MetadataFileKind::C,
                &rules,
                &mut rep,
            );
            assert_eq!(res.tier, BodyTier::Standard, "{valid} -> {:?}", rep.issues);
        }
        let facade = sample_standard_body_c(
            "facade_umbrella.sub",
            "static inline int f(void) { return 0; }",
        );
        let mut f_rep = CheckReport::default();
        let f_res = audit_body_with_rules(
            Path::new("facade.h"),
            &facade,
            MetadataFileKind::C,
            &rules,
            &mut f_rep,
        );
        assert_eq!(f_res.tier, BodyTier::Misaligned);
        for bad in [
            "md_theorem",
            "bogus.theorem",
            "documentation.",
            "documentation..theorem",
        ] {
            let doc = sample_standard_body_c(bad, "");
            let mut rep = CheckReport::default();
            let res = audit_body_with_rules(
                Path::new("bad.h"),
                &doc,
                MetadataFileKind::C,
                &rules,
                &mut rep,
            );
            assert_eq!(res.tier, BodyTier::Misaligned, "{bad} should fail");
        }
    }

    #[test]
    fn test_body_sec2_c_and_cpp_templates_standard_and_negative_gates() {
        let rules = RuleSet::builtin_rev5();
        for (fname, src) in [
            ("body_block.h", include_str!("../../../../../templates/c/body_block.h")),
            (
                "body_block_sub_orchestrator.h",
                include_str!("../../../../../templates/c/body_block_sub_orchestrator.h"),
            ),
            ("body_block.c", include_str!("../../../../../templates/c/body_block.c")),
            ("body_block.hpp", include_str!("../../../../../templates/c/body_block.hpp")),
            ("body_block.cpp", include_str!("../../../../../templates/c/body_block.cpp")),
        ] {
            let full = format!(
                "// BLOCK 1: METADATA\n// BLOCK 2: OPENING\n\
                 {src}// BLOCK 4: AUDIT\n// BLOCK 5: CLOSING\n"
            );
            let mut rep = CheckReport::default();
            let assess = audit_body_with_rules(
                Path::new(fname),
                &full,
                MetadataFileKind::C,
                &rules,
                &mut rep,
            );
            assert_eq!(rep.verdict(), T4Verdict::Proceed, "{fname} -> {:?}", rep.issues);
            assert_eq!(
                assess.tier,
                BodyTier::Standard,
                "{fname} expected Standard, gaps={:?}",
                assess.gaps
            );
            assert_eq!(assess.profile.observed_c_magic_literals, 0, "{fname} magic literals");
        }

        // Class mismatch across .h / .c / .hpp / .cpp must fail with Misaligned.
        let hdr_tmpl = format!(
            "// BLOCK 1: METADATA\n// BLOCK 2: OPENING\n{}// BLOCK 4: AUDIT\n// BLOCK 5: CLOSING\n",
            include_str!("../../../../../templates/c/body_block.h")
        );
        let mut r_cls = CheckReport::default();
        let a_cls = audit_body_with_rules(
            Path::new("wrong_unit.c"),
            &hdr_tmpl,
            MetadataFileKind::C,
            &rules,
            &mut r_cls,
        );
        assert_eq!(a_cls.tier, BodyTier::Misaligned);
        assert!(
            r_cls.issues.iter().any(|i| i.message.contains("c_body.unit")),
            "{:?}",
            r_cls.issues
        );

        let hpp_tmpl = format!(
            "// BLOCK 1: METADATA\n// BLOCK 2: OPENING\n{}// BLOCK 4: AUDIT\n// BLOCK 5: CLOSING\n",
            include_str!("../../../../../templates/c/body_block.hpp")
        );
        let mut r_cpp_cls = CheckReport::default();
        let a_cpp_cls = audit_body_with_rules(
            Path::new("wrong_unit.cpp"),
            &hpp_tmpl,
            MetadataFileKind::C,
            &rules,
            &mut r_cpp_cls,
        );
        assert_eq!(a_cpp_cls.tier, BodyTier::Misaligned);
        assert!(
            r_cpp_cls.issues.iter().any(|i| i.message.contains("cpp_body.unit")),
            "{:?}",
            r_cpp_cls.issues
        );

        // C++ -fno-exceptions and -fno-rtti rejection in Block 3.
        let cpp_bad = concat!(
            "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n",
            "// @body_contract class=cpp_header | archetype=operational \
             | zero_heap=true | no_leak=true\n",
            "inline int bad_exc(int x) { if (x < 0) { throw x; } return x; }\n",
            "inline void* bad_rtti(void* p) { return dynamic_cast<void*>(p); }\n",
            "// BLOCK 4:\n// BLOCK 5:\n",
        );
        let mut r_noexc = CheckReport::default();
        let a_noexc = audit_body_with_rules(
            Path::new("bad_cpp.hpp"),
            cpp_bad,
            MetadataFileKind::C,
            &rules,
            &mut r_noexc,
        );
        assert_eq!(a_noexc.tier, BodyTier::Misaligned);
        assert!(
            r_noexc.issues.iter().any(|i| i.message.contains("-fno-exceptions")),
            "{:?}",
            r_noexc.issues
        );
        assert!(
            r_noexc.issues.iter().any(|i| i.message.contains("-fno-rtti")),
            "{:?}",
            r_noexc.issues
        );

        // Non-trivial bare numeric literal in Block 3 triggers non-breaking magic-literals gap.
        let magic_c = sample_standard_body_c(
            "operational",
            "static inline uint32_t bad_cap(uint32_t n) { return (n > 64U) ? 64U : n; }",
        );
        let mut r_mag = CheckReport::default();
        let a_mag = audit_body_with_rules(
            Path::new("magic.h"),
            &magic_c,
            MetadataFileKind::C,
            &rules,
            &mut r_mag,
        );
        assert_eq!(r_mag.error_count(), 0, "{:?}", r_mag.issues);
        assert_eq!(a_mag.tier, BodyTier::AlignedOutdated);
        assert!(
            a_mag.gaps.iter().any(|g| g.contains("magic-literals")),
            "expected magic-literals gap, got {:?}",
            a_mag.gaps
        );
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
