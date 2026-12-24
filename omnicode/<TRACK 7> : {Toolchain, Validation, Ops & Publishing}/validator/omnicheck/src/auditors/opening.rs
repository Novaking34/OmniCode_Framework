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
// @role          Classify Block 2 Conformance, Audit O.1..O.K & Verify Posture
// @maturity      Rev 5 5-Block Hardened | Quad-State Fractal Mini-Machine Auditor
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) single-pass Block 2 intake, preamble & posture analyzer
// @seams         in: core + rules + metadata | out: all format auditors + cli
// @invariants    1. Universal 5-Block Protocol (Rev 5, [80, 100] cols).
//                2. Classifies Block 2 cleanly into NULL:ERROR, -1:OUTDATED,
//                   0:MINIMAL, or +1:STANDARD without breaking clean Rev 5.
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
    MetadataFileKind, contains_z_compact, inspect_framed_image_span,
    inspect_open_border_adoc_span, strip_metadata_line_decor,
};
use crate::core::{
    AuditScope, CheckReport, GroupCoord, OpeningTier, SubsectionCoord,
    audit_subsection_group_hierarchy, find_open_border_adoc_span, find_opening_vestibule_span,
    is_block_banner_line, is_open_border_beam, is_supported_vault_width, strip_unquoted_hash,
    strip_vault_comment_prefix, vault_pillar_idx_for_width, vault_room_right_idx_for_width,
};
use crate::rules::RuleSet;

/// Canonical module identifier registered inside `ACTIVE_AUDITORS`.
pub const OPENING_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.opening";

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Deterministic Intake Behavioral Profile & Assessment
// -----------------------------------------------------------------------------

/// Returns `true` when `path` targets a Cargo crate manifest (`Cargo.toml` or
/// `*_block_cargo.toml`) governed by `cargo_<blk>.manifest`.
pub fn is_cargo_manifest_toml_path(path: &Path) -> bool {
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
    name.eq_ignore_ascii_case("Cargo.toml")
        || name.eq_ignore_ascii_case("opening_block_cargo.toml")
        || name.eq_ignore_ascii_case("body_block_cargo.toml")
        || name.eq_ignore_ascii_case("audit_block_cargo.toml")
        || name.eq_ignore_ascii_case("closing_block_cargo.toml")
}

/// Returns `true` when `path` targets a Cargo workspace configuration
/// (`.cargo/config.toml` or `*_block_cargo_config.toml`) governed by `cargo_<blk>.config`.
pub fn is_cargo_config_toml_path(path: &Path) -> bool {
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
    if name.eq_ignore_ascii_case("opening_block_cargo_config.toml")
        || name.eq_ignore_ascii_case("body_block_cargo_config.toml")
        || name.eq_ignore_ascii_case("audit_block_cargo_config.toml")
        || name.eq_ignore_ascii_case("closing_block_cargo_config.toml")
    {
        return true;
    }
    name.eq_ignore_ascii_case("config.toml")
        && path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str())
            == Some(".cargo")
}

/// Returns `true` when `path` uses Cargo-strict manifest or config syntax
/// (`Cargo.toml`, `.cargo/config.toml`, or their `*_block_cargo*.toml` templates)
/// where custom `[opening.*]` or non-Cargo Block 3/4 root tables are forbidden.
pub fn is_cargo_strict_toml_path(path: &Path) -> bool {
    is_cargo_manifest_toml_path(path) || is_cargo_config_toml_path(path)
}

/// Returns `true` when `path` targets a reusable CMake module (`*.cmake`)
/// rather than a root `CMakeLists.txt` orchestrator, `cmake.slate`, or orchestrator template.
pub fn is_cmake_module_path(path: &Path) -> bool {
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
    if name.eq_ignore_ascii_case("CMakeLists.txt")
        || name.eq_ignore_ascii_case("cmake.slate")
        || name.eq_ignore_ascii_case("metadata_block.cmake")
        || name.eq_ignore_ascii_case("opening_block.cmake")
        || name.eq_ignore_ascii_case("body_block.cmake")
        || name.eq_ignore_ascii_case("audit_block.cmake")
        || name.eq_ignore_ascii_case("closing_block.cmake")
    {
        return false;
    }
    path.extension()
        .and_then(|s| s.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("cmake"))
}

/// Returns `true` when `path` or `text` represents a Class B root Makefile forwarder
/// (`*_forwarder.mk` or declaring `makefile_*.forwarder` / `gnu_makefile_forwarder`).
pub fn is_makefile_forwarder_path(path: &Path, text: &str) -> bool {
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
    name.to_ascii_lowercase().contains("forwarder")
        || text.contains("makefile_opening.forwarder")
        || text.contains("makefile_body.forwarder")
        || text.contains("makefile_audit.forwarder")
        || text.contains("makefile_closing.forwarder")
        || text.contains("gnu_makefile_forwarder")
}

/// Returns `true` when `path` or `text` represents a Class B C/C++ split-guard
/// sub-orchestrator (`*_sub_orchestrator.{h,hpp}` or declaring `*.sub_orchestrator`).
pub fn is_c_sub_orchestrator_path(path: &Path, text: &str) -> bool {
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
    let low = name.to_ascii_lowercase();
    low.contains("_sub_orchestrator.")
        || text.contains("c_opening.sub_orchestrator")
        || text.contains("c_body.sub_orchestrator")
        || text.contains("c_audit.sub_orchestrator")
        || text.contains("c_closing.sub_orchestrator")
        || text.contains("cpp_opening.sub_orchestrator")
        || text.contains("cpp_body.sub_orchestrator")
        || text.contains("cpp_audit.sub_orchestrator")
        || text.contains("cpp_closing.sub_orchestrator")
        || text.contains("class=c_sub_orchestrator")
        || text.contains("class=cpp_sub_orchestrator")
}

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
    /// Observed `[opening.policy].wx_safe` setting when declared.
    pub observed_policy_wx_safe: Option<bool>,
    /// Observed `[opening.policy].zero_deps` setting when declared.
    pub observed_policy_zero_deps: Option<bool>,
    /// First custom `[opening]` or `[opening.*]` table encountered in TOML.
    pub observed_cargo_forbidden_opening_table: Option<String>,
    /// First Cargo crate-manifest Opening table (`package`/`workspace`/`dependencies`/`features`).
    pub observed_cargo_manifest_open_table: Option<String>,
    /// First Cargo workspace-config Opening table (`build`/`net`/`http`/`registries.*`).
    pub observed_cargo_config_open_table: Option<String>,
    /// True when CMake/Clang strict warning walls (`-Werror` / `/WX`) appear.
    pub observed_strict_warnings: bool,
    /// Count of active non-comment preamble lines stranded before `BLOCK 2:`.
    pub orphan_preamble_lines: usize,
    /// True when `O.0` Opening Index & Axiom Map appears inside Block 2.
    pub has_opening_index: bool,
    /// Detected `O.1..O.K` chamber markers inside Block 2.
    pub chambers_found: Vec<String>,
    /// Ordered countable `O.1..O.K` chamber numbers extracted in Block 2.
    pub chamber_numbers: Vec<usize>,
    /// Explicitly omitted non-core chambers (`omit=O.x` or `O.x: [OMITTED]`).
    pub omitted_chambers: Vec<String>,
    /// Detected `Z=+1`, `Z=0`, `Z=-1` markers inside Block 2.
    pub z_markers_found: Vec<String>,
    /// True when `BLOCK 2:` opens a wide Sovereign Opening Vestibule (`140` or `143` cols).
    pub has_140_vestibule: bool,
    /// Detected column width of the Opening Vestibule (`143`, `140`, or `0`).
    pub detected_vault_cols: usize,
    /// True when Vestibule flow gate markers (`V-SPACE`, `OPENING`, `BODY`, `-->`) appear.
    pub has_flow_gate: bool,
    /// True when dual-audience Block 2 rationale (`Everyday` + `Systems`/`Architect`) appears.
    pub has_dual_audience: bool,
    /// True when tri-audience (`Everyday` + `Intermediate` + `Senior/Systems/CPI-SI`) appears.
    pub has_tri_audience: bool,
    /// True when Block 2 contains room-welded `DOC:` rows inside `Z=0` chambers.
    pub has_room_connected_doc: bool,
    /// True when Block 2 contains a legacy detached floating `Z=-1` `[ DOC: ... ]` sub-box.
    pub has_detached_doc_subbox: bool,
    /// Hard hull geometry errors on a declared `140`-col Opening Vestibule.
    pub vestibule_geometry_errors: Vec<(usize, String)>,
    /// Direct contradictions between declared `@intake_posture` and live wiring.
    pub contradictions: Vec<String>,
    /// True when active Block 2 C/C++ code exposes an `extern "C"` or `__cplusplus` guard.
    pub observed_has_extern_c: bool,
    /// True when active Block 2 C/C++ code guards C declarations with `__ASSEMBLER__`.
    pub observed_has_asm_guard: bool,
    /// True when active Block 2 C/C++ code includes `<stdio.h>`, `<stdlib.h>`, or `<string.h>`.
    pub observed_has_hosted_c_include: bool,
    /// True when active Block 2 C/C++ code calls `malloc`, `calloc`, `realloc`, or `free`.
    pub observed_has_heap_alloc: bool,
    /// True when active Block 2 Rust code declares `#![no_std]` or `#![cfg_attr(..., no_std)]`.
    pub observed_rust_no_std_attr: bool,
    /// True when active Block 2 Rust code imports `std::` / `alloc::` or `extern crate std`.
    pub observed_rust_std_import: bool,
    /// True when active Block 2 Rust code uses heap containers/macros (`Vec::`, `vec![`, etc.).
    pub observed_rust_heap_alloc: bool,
    /// True when active Block 2 Rust code uses `#[repr(C)]` or `#[repr(u8)]`.
    pub observed_rust_repr_c: bool,
    /// True when active Block 2 Rust code contains standalone `unsafe` tokens.
    pub observed_rust_unsafe: bool,
    /// True when active Block 2 Go code imports `"C"` (CGO).
    pub observed_go_cgo: bool,
    /// True when `BLOCK 2:` banner exists in the buffer.
    pub has_block2_banner: bool,
    /// True when legacy Rev 5 `Sub-Assembly 2.` section headers appear in Block 2.
    pub has_legacy_subassembly: bool,
    /// True when Block 2 explicitly declares skeleton / minimal mode.
    pub has_skeleton_marker: bool,
    /// True when Block 2 uses modern `100`-col tagged open-border ceilings/floors.
    pub is_open_border_doc: bool,
    /// Extracted 3-level `Subsection` coordinates (`O.y.z`) inside Block 2.
    pub subsections_found: Vec<SubsectionCoord>,
    /// Extracted 4-level `Group` coordinates (`O.y.z.<g>`) inside Block 2.
    pub groups_found: Vec<GroupCoord>,
    /// True when active Block 2 Makefile lines declare `.RECIPEPREFIX`.
    pub observed_makefile_recipeprefix: bool,
    /// True when active Block 2 Makefile lines declare `.ONESHELL:`.
    pub observed_makefile_oneshell: bool,
    /// True when any Block 2 Makefile line contains a literal TAB (`\t`).
    pub observed_makefile_has_tab: bool,
}

/// Complete quad-state Block 2 assessment outcome for a single audited file.
#[derive(Debug, Clone)]
pub struct OpeningAssessment {
    /// Final quad-state tier (`Standard`, `Minimal`, `AlignedOutdated`, `Misaligned`).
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
        let prev_line = lines[block2_idx - 1];
        let prev_trim = strip_vault_comment_prefix(prev_line);
        let prev_is_beam = kind == MetadataFileKind::Adoc
            && is_open_border_beam(prev_line, rules.adoc_ceiling_cols);
        let shared_frame_joint = block2_idx >= 2
            && prev_trim.starts_with("+===")
            && strip_vault_comment_prefix(lines[block2_idx - 2]).starts_with("||");
        if shared_frame_joint {
            block2_idx
        } else if prev_trim.starts_with("+===") || prev_is_beam {
            block2_idx - 1
        } else {
            block2_idx
        }
    } else {
        block2_idx
    };
    prof.orphan_preamble_lines = count_orphan_preamble_lines(&lines[..preamble_end], kind, rules);

    let scan_start = if prof.has_140_vestibule
        && block2_idx > 0
        && (strip_vault_comment_prefix(lines[block2_idx - 1]).starts_with("+===")
            || (kind == MetadataFileKind::Adoc
                && is_open_border_beam(lines[block2_idx - 1], rules.adoc_ceiling_cols))
            || (kind == MetadataFileKind::Md
                && crate::core::is_tagged_open_border_md_open(
                    lines[block2_idx - 1],
                    rules.md_ceiling_cols,
                )))
    {
        block2_idx - 1
    } else if prof.is_open_border_doc {
        block2_idx
    } else {
        preamble_end
    };
    let block2_lines = &lines[scan_start..block3_idx];
    let (subs, grps, h_errs) = audit_subsection_group_hierarchy('O', block2_lines, scan_start + 1);
    prof.subsections_found = subs;
    prof.groups_found = grps;
    prof.vestibule_geometry_errors.extend(h_errs);
    if kind == MetadataFileKind::Makefile {
        for raw in block2_lines {
            if raw.contains('\t') {
                prof.observed_makefile_has_tab = true;
            }
            let active = strip_unquoted_hash(raw).trim();
            if active.contains(".RECIPEPREFIX") {
                prof.observed_makefile_recipeprefix = true;
            }
            if active.starts_with(".ONESHELL") || active.contains(".ONESHELL:") {
                prof.observed_makefile_oneshell = true;
            }
        }
    }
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
        prof.detected_vault_cols = span.first().copied().map_or(rules.vault_cols, str::len);
        let errs = inspect_framed_image_span(
            span,
            start_ln,
            "Opening Image",
            matches!(kind, MetadataFileKind::Frame | MetadataFileKind::Tablet),
            rules,
        );
        prof.vestibule_geometry_errors.extend(errs);
        return;
    }

    if kind == MetadataFileKind::Adoc {
        if let Some((start_ln, end_ln)) = find_open_border_adoc_span(
            lines,
            block2_line,
            block3_line,
            rules.adoc_ceiling_cols,
        ) {
            prof.has_140_vestibule = true;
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
            prof.vestibule_geometry_errors.extend(inspect_open_border_adoc_span(
                span,
                start_ln,
                "Opening Image",
                rules.adoc_ceiling_cols,
                max_cols,
            ));
            return;
        }
        let lo = block2_line.saturating_sub(2);
        let hi = (block2_line + 1).min(lines.len()).min(block3_line - 1);
        if let Some((idx, _)) = lines
            .iter()
            .enumerate()
            .take(hi)
            .skip(lo)
            .find(|(_, l)| is_open_border_beam(l, rules.adoc_ceiling_cols))
        {
            prof.has_140_vestibule = true;
            prof.vestibule_geometry_errors.push((
                idx + 1,
                "Block 2 Open-Border Opening opens without closing `===...===` floor".into(),
            ));
            return;
        }
    } else if kind == MetadataFileKind::Md {
        if let Some((start_ln, end_ln)) = crate::core::find_open_border_md_span(
            lines,
            block2_line,
            block3_line,
            rules.md_ceiling_cols,
        ) {
            prof.has_140_vestibule = true;
            prof.is_open_border_doc = true;
            let span = &lines[start_ln - 1..end_ln];
            prof.detected_vault_cols = span
                .first()
                .copied()
                .map_or(rules.md_ceiling_cols, str::len);
            prof.vestibule_geometry_errors.extend(
                crate::auditors::metadata::inspect_open_border_md_span(
                    span,
                    start_ln,
                    "Opening Image",
                    rules.md_ceiling_cols,
                    rules.md_max_line_cols,
                ),
            );
            return;
        }
        if block2_line >= 1
            && block2_line <= lines.len()
            && crate::core::is_tagged_open_border_md_open(
                lines[block2_line - 1],
                rules.md_ceiling_cols,
            )
        {
            prof.has_140_vestibule = true;
            prof.is_open_border_doc = true;
            prof.vestibule_geometry_errors.push((
                block2_line,
                "Block 2 Open-Border Opening opens without closing HTML floor".into(),
            ));
            return;
        }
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
    if matches!(
        kind,
        MetadataFileKind::Tablet | MetadataFileKind::Adoc | MetadataFileKind::Md
    ) {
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

fn extract_o_numbers(clean: &str) -> Vec<usize> {
    if clean.contains("BLOCK 2:")
        || clean.contains("V-SPACE")
        || clean.contains("Level 2 ")
        || clean.contains("Chambers:")
    {
        return Vec::new();
    }
    let mut nums = Vec::new();
    let bytes = clean.as_bytes();
    let mut i = 0usize;
    while i + 2 < bytes.len() {
        if bytes[i] == b'O' && bytes[i + 1] == b'.' {
            let prev_ok = i == 0
                || !(bytes[i - 1].is_ascii_alphanumeric()
                    || bytes[i - 1] == b'.'
                    || bytes[i - 1] == b'/'
                    || bytes[i - 1] == b'_');
            let mut j = i + 2;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            if prev_ok && j > i + 2 {
                let is_range = j + 1 < bytes.len() && bytes[j] == b'.' && bytes[j + 1] == b'.';
                let is_subchamber =
                    j + 1 < bytes.len() && bytes[j] == b'.' && bytes[j + 1].is_ascii_digit();
                let next_ok = !is_range
                    && j < bytes.len()
                    && (bytes[j] == b':'
                        || bytes[j] == b')'
                        || (bytes[j] == b'`' && j + 1 < bytes.len() && bytes[j + 1] == b')')
                        || (i > 0 && bytes[i - 1] == b'[' && bytes[j] == b']')
                        || is_subchamber);
                if next_ok
                    && let Ok(n) = clean[i + 2..j].parse::<usize>()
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

fn extract_omitted_chambers_on_line(
    raw_line: &str,
    clean: &str,
    kind: MetadataFileKind,
    allow_open_adoc: bool,
) -> Vec<String> {
    let upper = clean.to_ascii_uppercase();
    if !upper.contains("[OMITTED]") {
        return Vec::new();
    }
    let trim = raw_line.trim_start();
    if kind == MetadataFileKind::Adoc && !trim.starts_with("||") && !allow_open_adoc {
        return Vec::new();
    }
    let mut out = Vec::new();
    let bytes = upper.as_bytes();
    let mut i = 0usize;
    while i + 2 < bytes.len() {
        if bytes[i] == b'O' && bytes[i + 1] == b'.' && bytes[i + 2].is_ascii_digit() {
            let prev_ok = i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
            let mut j = i + 2;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            if prev_ok {
                let rest = upper[j..].trim_start();
                let is_box_header = clean.starts_with("+---[") || clean.starts_with("+ - [");
                let explicit_omit = rest.starts_with("[OMITTED]")
                    || rest.starts_with(": [OMITTED]")
                    || rest.starts_with("] [OMITTED]")
                    || (is_box_header && extract_o_numbers(clean).len() == 1);
                if explicit_omit
                    && let Ok(n) = upper[i + 2..j].parse::<usize>()
                {
                    let tag = format!("O.{n}");
                    if !out.contains(&tag) {
                        out.push(tag);
                    }
                }
            }
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

fn scan_block2_chambers_and_wiring(
    block2_lines: &[&str],
    scan_start_ln: usize,
    kind: MetadataFileKind,
    rules: &RuleSet,
    prof: &mut IntakeBehavioralProfile,
) {
    let mut has_everyday = false;
    let mut has_intermediate = false;
    let mut has_systems = false;
    let mut has_vspace = false;
    let mut has_flow_arrow = false;
    let mut in_deps_section = false;
    let mut active_toml_sec = String::new();
    let mut active_frame_sec = String::new();
    let mut last_chamber = 0usize;
    let mut combined_range: Option<(usize, usize)> = None;
    let mut in_adoc_fence = false;
    let mut in_c_block_comment = false;
    let mut in_go_block_comment = false;
    let mut in_go_import_block = false;
    let mut rust_block_depth = 0usize;
    let mut in_adoc_comment = false;
    let mut in_o0_index_box = false;

    for (rel_idx, raw_line) in block2_lines.iter().enumerate() {
        let line_no = scan_start_ln + rel_idx;
        if kind == MetadataFileKind::Adoc {
            let trim = raw_line.trim();
            if trim == "////" {
                in_adoc_comment = !in_adoc_comment;
                last_chamber = 0;
                combined_range = None;
                in_o0_index_box = false;
                continue;
            }
            if trim == "----" {
                in_adoc_fence = !in_adoc_fence;
                continue;
            }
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
        if is_open_seam && raw_line.contains(" end::") {
            in_o0_index_box = false;
        }
        if !in_adoc_fence
            && ((clean.starts_with("+---") && !clean.starts_with("+---["))
                || clean.starts_with("+ - -"))
        {
            in_o0_index_box = false;
        }
        if !in_o0_index_box && (!prof.is_open_border_doc || is_open_seam) {
            for c in &rules.open_standard_chambers {
                if contains_chamber_token(&clean, c) && !prof.chambers_found.contains(c) {
                    prof.chambers_found.push(c.clone());
                }
            }
        }
        if !in_adoc_fence {
            let allow_open_adoc = prof.has_140_vestibule && in_adoc_comment;
            for tag in extract_omitted_chambers_on_line(raw_line, &clean, kind, allow_open_adoc) {
                if !prof.omitted_chambers.contains(&tag) {
                    prof.omitted_chambers.push(tag);
                }
            }
            if clean.starts_with("+ - -") || clean.starts_with("+---") {
                combined_range = None;
            }
            if contains_chamber_token(&clean, "O.0") && (!prof.is_open_border_doc || is_open_seam) {
                prof.has_opening_index = true;
                if clean.starts_with("+---[") || clean.starts_with("+ - [") || is_open_seam {
                    in_o0_index_box = true;
                    if prof.has_140_vestibule && last_chamber > 0 {
                        prof.vestibule_geometry_errors.push((
                            line_no,
                            format!(
                                "Out-of-order Block 2 chambers: O.0 must precede O.{last_chamber}"
                            ),
                        ));
                    }
                }
            }
            if !in_o0_index_box && (!prof.is_open_border_doc || is_open_seam) {
                let nums = extract_o_numbers(&clean);
                let is_combined_roof = (clean.starts_with("+ - [") || clean.starts_with("+---["))
                    && nums.len() >= 2
                    && nums.windows(2).all(|w| w[0] <= w[1]);
                for &n in &nums {
                    let tag = format!("O.{n}");
                    if !prof.chambers_found.contains(&tag) {
                        prof.chambers_found.push(tag);
                    }
                    if !prof.chamber_numbers.contains(&n) {
                        prof.chamber_numbers.push(n);
                    }
                    if prof.has_140_vestibule {
                        let in_open_combo =
                            combined_range.is_some_and(|(lo, hi)| n >= lo && n <= hi);
                        if n < last_chamber && !in_open_combo {
                            prof.vestibule_geometry_errors.push((
                                line_no,
                                format!(
                                    "Out-of-order Block 2 chambers: O.{last_chamber} before O.{n}"
                                ),
                            ));
                        } else if n > last_chamber {
                            last_chamber = n;
                        }
                    }
                }
                if is_combined_roof
                    && let (Some(&lo), Some(&hi)) = (nums.first(), nums.last())
                {
                    combined_range = Some((lo, hi));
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
        if raw_line.contains("V-SPACE") || raw_line.contains("0 SHALEM") {
            has_vspace = true;
        }
        if raw_line.contains("Sub-Assembly 2.") {
            prof.has_legacy_subassembly = true;
        }
        if raw_line.contains("SKELETON") || raw_line.contains("MINIMAL SKELETON") {
            prof.has_skeleton_marker = true;
        }
        if raw_line.contains("-->") && raw_line.contains("OPENING") && raw_line.contains("BODY") {
            has_flow_arrow = true;
        }
        if clean.starts_with("DOC:") || clean.starts_with("| DOC:") {
            prof.has_room_connected_doc = true;
        }
        if clean.starts_with("+ - [ DOC:") || clean.starts_with("+ - [DOC:") {
            prof.has_detached_doc_subbox = true;
        }
        let raw_low = raw_line.to_ascii_lowercase();
        if raw_low.contains("for everyday")
            || raw_low.contains("layman")
            || clean.contains("Everyday:")
        {
            has_everyday = true;
        }
        if raw_low.contains("for intermediate") || clean.contains("Intermediate:") {
            has_intermediate = true;
        }
        if raw_low.contains("for systems")
            || raw_low.contains("for senior")
            || raw_low.contains("cpi-si")
            || raw_low.contains("engine architects")
            || raw_low.contains("systems architects")
            || raw_low.contains("expert")
            || raw_low.contains("architect")
            || clean.contains("Systems:")
            || clean.contains("Systems :")
        {
            has_systems = true;
        }
        if let Some(after) = strip_posture_directive(&clean, raw_line) {
            parse_posture_tokens(after, &mut prof.declared_posture);
        }
        if let Some(omit_val) = prof.declared_posture.get("omit").cloned() {
            for item in omit_val.split(',') {
                let norm = item.trim().to_ascii_uppercase();
                if norm.starts_with("O.") && !prof.omitted_chambers.contains(&norm) {
                    prof.omitted_chambers.push(norm);
                }
            }
        }
        if prof
            .declared_posture
            .get("skeleton")
            .map(String::as_str)
            == Some("true")
        {
            prof.has_skeleton_marker = true;
        }

        if raw_line.contains("OMNI_BEDROCK_STRICT_FLAGS")
            || raw_line.contains("OMNI_BASE_STRICT_FLAGS")
            || raw_line.contains("OMNI_STRICT_WARNING_FLAGS")
            || raw_line.contains("strict_flags")
            || raw_line.contains("-Werror")
            || raw_line.contains("/WX")
        {
            prof.observed_strict_warnings = true;
        }

        if kind == MetadataFileKind::C {
            let active_c = strip_c_comments_on_line(raw_line, &mut in_c_block_comment);
            inspect_c_wiring_line(&active_c, rules, prof);
        } else if kind == MetadataFileKind::Rust {
            let active_rs = strip_rust_comments_on_line(raw_line, &mut rust_block_depth);
            inspect_rust_wiring_line(&active_rs, prof);
        } else if kind == MetadataFileKind::Go {
            let active_go = strip_c_comments_on_line(raw_line, &mut in_go_block_comment);
            let (saw_cgo, saw_ext) = scan_go_import_line(&active_go, &mut in_go_import_block);
            prof.observed_go_cgo |= saw_cgo;
            prof.observed_has_external_deps |= saw_ext;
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
    prof.has_tri_audience = has_everyday && has_intermediate && has_systems;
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
        if is_supported_vault_width(raw_line.len(), vault_cols)
            && raw_line.starts_with("|| | ")
        {
            let p = vault_pillar_idx_for_width(raw_line.len());
            let r = vault_room_right_idx_for_width(raw_line.len());
            if raw_line.get(p..p + 2) == Some("||")
                && let Some(court) = raw_line.get(4..r).map(str::trim)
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
        let court = if is_supported_vault_width(raw_line.len(), vault_cols) {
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
        let body = court.strip_prefix('|').unwrap_or(court).trim();
        let unwrapped = body
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .map_or(body, str::trim);
        for seg in unwrapped.split("::") {
            for part in seg.split("&!") {
                let clause = part
                    .trim()
                    .trim_matches(|c| matches!(c, '[' | ']' | '<' | '>' | '{' | '}' | ' '));
                if let Some((lhs, rhs)) = clause.split_once(":=") {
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
        let _ = active_frame_sec;
        return;
    }

    let active = strip_unquoted_hash(raw_line).trim();
    if active.is_empty() {
        return;
    }
    if kind == MetadataFileKind::Slate {
        if active.starts_with('[')
            && active.ends_with(']')
            && !active.contains(":=")
            && !active.contains("=>")
            && !active.contains("=:")
        {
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
            if (sec == "opening" || sec.starts_with("opening."))
                && prof.observed_cargo_forbidden_opening_table.is_none()
            {
                prof.observed_cargo_forbidden_opening_table = Some(sec.to_string());
            }
            if (matches!(
                sec,
                "package" | "workspace" | "dependencies" | "features" | "badges"
            ) || sec.starts_with("package.")
                || sec.starts_with("workspace."))
                && prof.observed_cargo_manifest_open_table.is_none()
            {
                prof.observed_cargo_manifest_open_table = Some(sec.to_string());
            }
            if (matches!(sec, "build" | "net" | "http" | "cargo-new")
                || sec.starts_with("registries.")
                || sec.starts_with("source."))
                && prof.observed_cargo_config_open_table.is_none()
            {
                prof.observed_cargo_config_open_table = Some(sec.to_string());
            }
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
                "zero_brick_probes" | "zero_brick_read_only_probes" => {
                    prof.observed_read_only_probes = parse_bool_prefix(rhs);
                }
                "wx_safe" if *active_toml_sec == "opening.policy" => {
                    prof.observed_policy_wx_safe = parse_bool_prefix(rhs);
                }
                "zero_deps" if *active_toml_sec == "opening.policy" => {
                    prof.observed_policy_zero_deps = parse_bool_prefix(rhs);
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

pub(crate) fn has_standalone_c_ident(code: &str, ident: &str) -> bool {
    let bytes = code.as_bytes();
    let target = ident.as_bytes();
    let mut in_string = false;
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'"' {
            let escaped = i > 0 && bytes[i - 1] == b'\\';
            if !escaped {
                in_string = !in_string;
            }
            i += 1;
            continue;
        }
        if !in_string && i + target.len() <= bytes.len() && &bytes[i..i + target.len()] == target
        {
            let left_ok = i == 0
                || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
            let end = i + target.len();
            let right_ok = end == bytes.len()
                || !(bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_');
            if left_ok && right_ok {
                return true;
            }
        }
        i += 1;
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
    if trimmed.contains("__ASSEMBLER__") {
        prof.observed_has_asm_guard = true;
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

/// Strips `//` and nested `/* ... */` Rust comments on one line outside string literals.
pub(crate) fn strip_rust_comments_on_line(line: &str, block_depth: &mut usize) -> String {
    let bytes = line.as_bytes();
    let mut out = String::new();
    let mut in_string = false;
    let mut i = 0usize;

    while i < bytes.len() {
        let b = bytes[i];
        if *block_depth > 0 {
            if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
                *block_depth += 1;
                i += 2;
            } else if b == b'*' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
                *block_depth -= 1;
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
                *block_depth += 1;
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

/// Searches `code` for `pat` outside double-quoted strings with optional ident boundaries.
fn find_unquoted_rust_token(code: &str, pat: &str, left_bound: bool, right_bound: bool) -> bool {
    let bytes = code.as_bytes();
    let target = pat.as_bytes();
    if target.is_empty() || target.len() > bytes.len() {
        return false;
    }
    let mut in_string = false;
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'"' {
            let escaped = i > 0 && bytes[i - 1] == b'\\';
            if !escaped {
                in_string = !in_string;
            }
            i += 1;
            continue;
        }
        if !in_string && i + target.len() <= bytes.len() && &bytes[i..i + target.len()] == target
        {
            let left_ok = !left_bound
                || i == 0
                || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
            let end = i + target.len();
            let right_ok = !right_bound
                || end == bytes.len()
                || !(bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_');
            if left_ok && right_ok {
                return true;
            }
        }
        i += 1;
    }
    false
}

/// Returns `true` when standalone identifier `ident` appears outside Rust strings.
pub(crate) fn has_standalone_rust_ident(code: &str, ident: &str) -> bool {
    find_unquoted_rust_token(code, ident, true, true)
}

/// Returns `true` when hosted `std::` or `alloc::` imports/paths appear outside Rust strings.
pub(crate) fn has_rust_std_import(code: &str) -> bool {
    find_unquoted_rust_token(code, "use std::", true, false)
        || find_unquoted_rust_token(code, "use alloc::", true, false)
        || find_unquoted_rust_token(code, "extern crate std", true, true)
        || find_unquoted_rust_token(code, "extern crate alloc", true, true)
        || find_unquoted_rust_token(code, "std::", true, false)
}

/// Returns `true` when dynamic heap types or macros appear outside Rust strings.
pub(crate) fn has_rust_heap_alloc(code: &str) -> bool {
    find_unquoted_rust_token(code, "Vec::", true, false)
        || find_unquoted_rust_token(code, "String::", true, false)
        || find_unquoted_rust_token(code, "Box::", true, false)
        || find_unquoted_rust_token(code, "BTreeMap::", true, false)
        || find_unquoted_rust_token(code, "HashMap::", true, false)
        || find_unquoted_rust_token(code, "vec![", true, false)
        || find_unquoted_rust_token(code, "format!(", true, false)
}

fn inspect_rust_wiring_line(active: &str, prof: &mut IntakeBehavioralProfile) {
    let trimmed = active.trim();
    if trimmed.is_empty() {
        return;
    }
    if trimmed.contains("#![no_std]")
        || (trimmed.contains("#![cfg_attr(") && trimmed.contains("no_std"))
    {
        prof.observed_rust_no_std_attr = true;
    }
    if trimmed.contains("#[repr(C)]") || trimmed.contains("#[repr(u8)]") {
        prof.observed_rust_repr_c = true;
    }
    if has_rust_std_import(trimmed) {
        prof.observed_rust_std_import = true;
    }
    if has_rust_heap_alloc(trimmed) {
        prof.observed_rust_heap_alloc = true;
    }
    if has_standalone_rust_ident(trimmed, "unsafe") {
        prof.observed_rust_unsafe = true;
    }
}

/// Inspects a comment-stripped Go line for `import` statements, returning
/// `(saw_cgo, saw_external_module)` without false-positiving on stdlib or
/// internal workspace package imports.
pub(crate) fn scan_go_import_line(active: &str, in_import_block: &mut bool) -> (bool, bool) {
    let trimmed = active.trim();
    if trimmed.is_empty() {
        return (false, false);
    }
    let starts_import = trimmed == "import"
        || trimmed.starts_with("import ")
        || trimmed.starts_with("import(")
        || trimmed.starts_with("import\t");
    if starts_import && trimmed.contains('(') && !trimmed.contains(')') {
        *in_import_block = true;
    } else if !starts_import && !*in_import_block {
        return (false, false);
    }

    let mut saw_cgo = false;
    let mut saw_ext = false;
    let bytes = trimmed.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            i += 1;
            let start = i;
            while i < bytes.len() {
                if bytes[i] == b'"' && bytes[i - 1] != b'\\' {
                    break;
                }
                i += 1;
            }
            if i < bytes.len() {
                let path = &trimmed[start..i];
                if path == "C" {
                    saw_cgo = true;
                } else {
                    let first_seg = path.split('/').next().unwrap_or("");
                    if !first_seg.is_empty()
                        && first_seg != "."
                        && first_seg != ".."
                        && first_seg.contains('.')
                    {
                        saw_ext = true;
                    }
                }
                i += 1;
            }
        } else {
            i += 1;
        }
    }

    if *in_import_block && trimmed.contains(')') {
        *in_import_block = false;
    }
    (saw_cgo, saw_ext)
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

fn strip_posture_directive<'a>(clean: &'a str, raw_line: &'a str) -> Option<&'a str> {
    let trim = raw_line
        .trim()
        .strip_suffix("-->")
        .unwrap_or(raw_line.trim())
        .trim();
    let hash_s = trim.strip_prefix("# ").unwrap_or("");
    let slash_s = trim.strip_prefix("// ").unwrap_or("");
    let html_s = trim.strip_prefix("<!-- ").unwrap_or("");
    for s in [clean, trim, hash_s, slash_s, html_s] {
        for pfx in [
            "@intake_posture+",
            "@intake_posture",
            ":intake-posture:",
            ":intake_posture:",
        ] {
            if let Some(after) = s.strip_prefix(pfx) {
                return Some(after);
            }
        }
    }
    None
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
    if decl.get("wx_safe").map(String::as_str) == Some("true")
        && (!prof.observed_wx_passive || prof.observed_policy_wx_safe == Some(false))
    {
        prof.contradictions.push(
            "@intake_posture claims wx_safe=true but executable `#!` or wx_safe=false detected"
                .into(),
        );
    }
    if decl.get("zero_deps").map(String::as_str) == Some("true")
        && (prof.observed_has_external_deps || prof.observed_policy_zero_deps == Some(false))
    {
        prof.contradictions.push(
            "@intake_posture claims zero_deps=true while external deps or zero_deps=false detected"
                .into(),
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
    if decl.get("zero_heap").map(String::as_str) == Some("true")
        && (prof.observed_has_heap_alloc || prof.observed_rust_heap_alloc)
    {
        prof.contradictions.push(
            "@intake_posture claims zero_heap=true while heap allocator call detected".into(),
        );
    }
    if decl.get("no_std").map(String::as_str) == Some("true") && prof.observed_rust_std_import {
        prof.contradictions.push(
            "@intake_posture claims no_std=true while hosted std::/alloc:: import appeared".into(),
        );
    }
    if decl.get("no_std_crate").map(String::as_str) == Some("true")
        && (!prof.observed_rust_no_std_attr || prof.observed_rust_std_import)
    {
        prof.contradictions.push(
            "@intake_posture claims no_std_crate=true without #![no_std]/no_std gate".into(),
        );
    }
    if decl.get("repr_c").map(String::as_str) == Some("true") && !prof.observed_rust_repr_c {
        prof.contradictions.push(
            "@intake_posture claims repr_c=true without #[repr(C)]/#[repr(u8)] declaration".into(),
        );
    }
    if decl.get("zero_unsafe").map(String::as_str) == Some("true") && prof.observed_rust_unsafe {
        prof.contradictions.push(
            "@intake_posture claims zero_unsafe=true while unsafe keyword appeared".into(),
        );
    }
    if decl.get("extern_c").map(String::as_str) == Some("true") && !prof.observed_has_extern_c {
        prof.contradictions.push(
            "@intake_posture claims extern_c=true without __cplusplus extern \"C\" guard".into(),
        );
    }
    if decl.get("asm_safe").map(String::as_str) == Some("true") && !prof.observed_has_asm_guard {
        prof.contradictions.push(
            "@intake_posture claims asm_safe=true without __ASSEMBLER__ guard".into(),
        );
    }
    if decl.get("cgo").map(String::as_str) == Some("false") && prof.observed_go_cgo {
        prof.contradictions.push(
            "@intake_posture claims cgo=false while import \"C\" (CGO) was detected".into(),
        );
    }
    if let Some(aud) = decl.get("audience").map(String::as_str) {
        if aud == "tri" && !prof.has_tri_audience {
            prof.contradictions.push(
                "@intake_posture claims audience=tri without Everyday + Intermediate + \
                 Senior/Systems prose in Block 2"
                    .into(),
            );
        } else if !matches!(aud, "dual" | "tri") {
            prof.contradictions.push(format!(
                "@intake_posture declares unknown audience='{aud}' (expected dual|tri)"
            ));
        }
    }
    if let Some(tier) = decl.get("schema_tier").map(String::as_str)
        && !crate::core::is_valid_schema_tier(tier)
    {
        prof.contradictions.push(format!(
            "@intake_posture declares unknown schema_tier='{tier}' \
             (minimum|standard|extended|template_schema)"
        ));
    }
    if let Some(raw_sub) = decl.get("subsections") {
        match raw_sub.parse::<usize>() {
            Ok(expected) if expected != prof.subsections_found.len() => {
                prof.contradictions.push(format!(
                    "@intake_posture claims subsections={expected} while Block 2 declares {}",
                    prof.subsections_found.len()
                ));
            }
            Err(_) => prof.contradictions.push(format!(
                "@intake_posture subsections='{raw_sub}' must be a non-negative integer"
            )),
            _ => {}
        }
    }
    if let Some(raw_grp) = decl.get("groups") {
        match raw_grp.parse::<usize>() {
            Ok(expected) if expected != prof.groups_found.len() => {
                prof.contradictions.push(format!(
                    "@intake_posture claims groups={expected} while Block 2 declares {}",
                    prof.groups_found.len()
                ));
            }
            Err(_) => prof.contradictions.push(format!(
                "@intake_posture groups='{raw_grp}' must be a non-negative integer"
            )),
            _ => {}
        }
    }
    if decl.get("zero_tab").map(String::as_str) == Some("true") && prof.observed_makefile_has_tab {
        prof.contradictions.push(
            "@intake_posture claims zero_tab=true while literal TAB byte appeared in Block 2"
                .into(),
        );
    }
    if decl.get("recipeprefix").map(String::as_str) == Some("true")
        && !prof.observed_makefile_recipeprefix
    {
        prof.contradictions.push(
            "@intake_posture claims recipeprefix=true without `.RECIPEPREFIX` in Block 2".into(),
        );
    }
    if decl.get("oneshell").map(String::as_str) == Some("true") && !prof.observed_makefile_oneshell
    {
        prof.contradictions
            .push("@intake_posture claims oneshell=true without `.ONESHELL:` in Block 2".into());
    }
    for core in ["O.0", "O.1", "O.3"] {
        if prof.omitted_chambers.iter().any(|c| c == core) {
            prof.contradictions.push(format!(
                "Load-bearing Block 2 core chamber {core} cannot be omitted via [OMITTED]/omit="
            ));
        }
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Quad-State Opening Classifier
// -----------------------------------------------------------------------------

/// Audits Block 2 Opening Intake for one file, pushing hard errors on
/// `NULL:ERROR` violations and recording `[OPEN]` tier counters cleanly on `report`.
pub fn audit_opening_with_rules(
    path: &Path,
    text: &str,
    kind: MetadataFileKind,
    rules: &RuleSet,
    report: &mut CheckReport,
) -> OpeningAssessment {
    audit_opening_scoped(path, text, kind, rules, AuditScope::WholeFile, report)
}

/// Audits Block 2 Opening Intake with explicit whole-file vs block-unit [`AuditScope`].
pub fn audit_opening_scoped(
    path: &Path,
    text: &str,
    kind: MetadataFileKind,
    rules: &RuleSet,
    _scope: AuditScope,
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
    if kind == MetadataFileKind::Toml {
        let cargo_manifest = is_cargo_manifest_toml_path(path);
        let cargo_config = is_cargo_config_toml_path(path);
        let cargo_strict = cargo_manifest || cargo_config;
        let fname = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if cargo_strict
            && let Some(ref tbl) = profile.observed_cargo_forbidden_opening_table
        {
            hard_errors.push((
                None,
                format!(
                    "Cargo-strict TOML forbids custom [{tbl}] root table (use cargo_opening class)"
                ),
            ));
        }
        if cargo_manifest
            && let Some(ref tbl) = profile.observed_cargo_config_open_table
        {
            hard_errors.push((
                None,
                format!(
                    "Cargo crate manifest Block 2 forbids workspace-config table [{tbl}] \
                     (belongs in .cargo/config.toml)"
                ),
            ));
        }
        if cargo_config
            && let Some(ref tbl) = profile.observed_cargo_manifest_open_table
        {
            hard_errors.push((
                None,
                format!(
                    "Cargo workspace config Block 2 forbids crate-manifest table [{tbl}] \
                     (belongs in Cargo.toml)"
                ),
            ));
        }
        if let Some(cls) = profile.declared_posture.get("class").map(String::as_str) {
            match crate::core::split_class_and_subclass(cls) {
                Err(msg) => hard_errors.push((None, format!("@intake_posture {msg}"))),
                Ok((root, sub)) => {
                    if !rules.open_toml_classes.is_empty()
                        && !rules.open_toml_classes.iter().any(|c| c == root)
                    {
                        hard_errors.push((
                            None,
                            format!("Unknown @intake_posture TOML Opening class '{cls}'"),
                        ));
                    } else if root == "toml_opening" {
                        if cargo_strict {
                            hard_errors.push((
                                None,
                                format!(
                                    "@intake_posture class={cls} conflicts with Cargo-strict TOML \
                                     (expected class=cargo_opening.{})",
                                    if cargo_config { "config" } else { "manifest" }
                                ),
                            ));
                        } else if let Some(s) = sub {
                            if !rules.open_toml_subclasses.iter().any(|c| c == s) {
                                hard_errors.push((
                                    None,
                                    format!(
                                        "Unknown @intake_posture TOML Opening subclass '{s}' \
                                         (allowed: {:?})",
                                        rules.open_toml_subclasses
                                    ),
                                ));
                            } else if fname.eq_ignore_ascii_case("track.toml") && s != "track" {
                                hard_errors.push((
                                    None,
                                    format!(
                                        "@intake_posture class={cls} conflicts with track.toml \
                                         (expected class=toml_opening.track)"
                                    ),
                                ));
                            } else if fname.eq_ignore_ascii_case("scripture_hash_ledger.toml")
                                && s != "ledger"
                            {
                                hard_errors.push((
                                    None,
                                    format!(
                                        "@intake_posture class={cls} conflicts with hash ledger \
                                         (expected class=toml_opening.ledger)"
                                    ),
                                ));
                            }
                        }
                    } else if root == "cargo_opening" {
                        if !cargo_strict {
                            hard_errors.push((
                                None,
                                format!(
                                    "@intake_posture class={cls} used on non-Cargo TOML \
                                     (expected class=toml_opening)"
                                ),
                            ));
                        } else if let Some(s) = sub {
                            if !rules.open_cargo_subclasses.iter().any(|c| c == s) {
                                hard_errors.push((
                                    None,
                                    format!(
                                        "Unknown @intake_posture Cargo Opening subclass '{s}' \
                                         (allowed: {:?})",
                                        rules.open_cargo_subclasses
                                    ),
                                ));
                            } else if cargo_manifest && s != "manifest" {
                                hard_errors.push((
                                    None,
                                    format!(
                                        "@intake_posture class={cls} conflicts with Cargo.toml \
                                         (expected class=cargo_opening.manifest)"
                                    ),
                                ));
                            } else if cargo_config && s != "config" {
                                hard_errors.push((
                                    None,
                                    format!(
                                        "@intake_posture class={cls} conflicts with \
                                         .cargo/config.toml (expected class=cargo_opening.config)"
                                    ),
                                ));
                            }
                        }
                    }
                }
            }
        }
    } else if kind == MetadataFileKind::Slate
        && let Some(cls) = profile.declared_posture.get("class").map(String::as_str)
    {
        let fname = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        match crate::core::split_class_and_subclass(cls) {
            Err(msg) => hard_errors.push((None, format!("@intake_posture {msg}"))),
            Ok((root, sub)) => {
                if rules.open_slate_classes.iter().any(|c| c == root) {
                    if let Some(s) = sub {
                        if !rules.open_slate_subclasses.iter().any(|c| c == s) {
                            hard_errors.push((
                                None,
                                format!(
                                    "Unknown @intake_posture Slate Opening subclass '{s}' \
                                     (allowed: {:?})",
                                    rules.open_slate_subclasses
                                ),
                            ));
                        } else if fname.eq_ignore_ascii_case("cargo.slate")
                            && s != "cargo_manifest"
                        {
                            hard_errors.push((
                                None,
                                format!(
                                    "@intake_posture class={cls} conflicts with cargo.slate \
                                     (expected class=slate_opening.cargo_manifest)"
                                ),
                            ));
                        } else if fname.eq_ignore_ascii_case("config.slate") && s != "cargo_config"
                        {
                            hard_errors.push((
                                None,
                                format!(
                                    "@intake_posture class={cls} conflicts with config.slate \
                                     (expected class=slate_opening.cargo_config)"
                                ),
                            ));
                        } else if fname.eq_ignore_ascii_case("cmake.slate") && s != "cmake" {
                            hard_errors.push((
                                None,
                                format!(
                                    "@intake_posture class={cls} conflicts with cmake.slate \
                                     (expected class=slate_opening.cmake)"
                                ),
                            ));
                        }
                    }
                } else if rules.open_toml_classes.iter().any(|c| c == root) {
                    let allowed_subs = if root == "cargo_opening" {
                        &rules.open_cargo_subclasses
                    } else {
                        &rules.open_toml_subclasses
                    };
                    if let Some(s) = sub
                        && !allowed_subs.iter().any(|c| c == s)
                    {
                        hard_errors.push((
                            None,
                            format!(
                                "Unknown @intake_posture subclass '{s}' for '{root}' \
                                 (allowed: {allowed_subs:?})"
                            ),
                        ));
                    }
                } else {
                    hard_errors.push((
                        None,
                        format!("Unknown @intake_posture Slate Opening class '{cls}'"),
                    ));
                }
            }
        }
    } else if kind == MetadataFileKind::Frame
        && let Some(cls) = profile.declared_posture.get("class").map(String::as_str)
    {
        const FRAME_SUBS: &[&str] = &["track", "module", "house"];
        let fname = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        match crate::core::split_class_and_subclass(cls) {
            Err(msg) => hard_errors.push((None, format!("@intake_posture {msg}"))),
            Ok((root, sub)) => {
                if root == "frame_opening" {
                    if let Some(s) = sub {
                        if !FRAME_SUBS.contains(&s) {
                            hard_errors.push((
                                None,
                                format!(
                                    "Unknown @intake_posture Frame Opening subclass '{s}' \
                                     (allowed: {FRAME_SUBS:?})"
                                ),
                            ));
                        } else if fname.eq_ignore_ascii_case("track.frame") && s != "track" {
                            hard_errors.push((
                                None,
                                format!(
                                    "@intake_posture class={cls} conflicts with track.frame \
                                     (expected class=frame_opening.track)"
                                ),
                            ));
                        }
                    }
                } else {
                    hard_errors.push((
                        None,
                        format!(
                            "Unknown @intake_posture Frame Opening class '{cls}' \
                             (expected frame_opening.<track|module|house>)"
                        ),
                    ));
                }
            }
        }
    } else if kind == MetadataFileKind::Tablet
        && let Some(cls) = profile.declared_posture.get("class").map(String::as_str)
    {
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
            Err(msg) => hard_errors.push((None, format!("@intake_posture {msg}"))),
            Ok((root, sub)) => {
                if root == "tablet_opening" {
                    if let Some(s) = sub
                        && !TABLET_SUBS.contains(&s)
                    {
                        hard_errors.push((
                            None,
                            format!(
                                "Unknown @intake_posture Tablet Opening subclass '{s}' \
                                 (allowed: {TABLET_SUBS:?})"
                            ),
                        ));
                    }
                } else if root == "toml_opening" {
                    if let Some(s) = sub
                        && !rules.open_toml_subclasses.iter().any(|c| c == s)
                    {
                        hard_errors.push((
                            None,
                            format!(
                                "Unknown @intake_posture legacy Tablet subclass '{s}' \
                                 (allowed: {:?})",
                                rules.open_toml_subclasses
                            ),
                        ));
                    }
                } else {
                    hard_errors.push((
                        None,
                        format!(
                            "Unknown @intake_posture Tablet Opening class '{cls}' \
                             (expected tablet_opening.<subclass>)"
                        ),
                    ));
                }
            }
        }
    } else if kind == MetadataFileKind::Cmake {
        let cmake_module = is_cmake_module_path(path);
        if let Some(cls) = profile.declared_posture.get("class").map(String::as_str) {
            const CMAKE_SUBS: &[&str] = &["orchestrator", "module"];
            match crate::core::split_class_and_subclass(cls) {
                Err(msg) => hard_errors.push((None, format!("@intake_posture {msg}"))),
                Ok((root, sub)) => {
                    if !rules.open_cmake_classes.is_empty()
                        && !rules.open_cmake_classes.iter().any(|c| c == root)
                    {
                        hard_errors.push((
                            None,
                            format!("Unknown @intake_posture CMake Opening class '{cls}'"),
                        ));
                    } else if root == "cmake_opening" {
                        if let Some(s) = sub {
                            if !CMAKE_SUBS.contains(&s) {
                                hard_errors.push((
                                    None,
                                    format!(
                                        "Unknown @intake_posture CMake Opening subclass '{s}' \
                                         (allowed: {CMAKE_SUBS:?})"
                                    ),
                                ));
                            } else if cmake_module && s != "module" {
                                hard_errors.push((
                                    None,
                                    format!(
                                        "@intake_posture class={cls} used on CMake module \
                                         (*.cmake) (expected class=cmake_opening.module or \
                                         legacy class=cmake_module)"
                                    ),
                                ));
                            } else if !cmake_module && s != "orchestrator" {
                                hard_errors.push((
                                    None,
                                    format!(
                                        "@intake_posture class={cls} used on CMakeLists.txt \
                                         orchestrator (expected class=cmake_opening.orchestrator \
                                         or legacy class=cmake_orchestrator)"
                                    ),
                                ));
                            }
                        }
                    } else if sub.is_some() {
                        hard_errors.push((
                            None,
                            format!(
                                "@intake_posture legacy class={cls} cannot take subclass \
                                 (use class=cmake_opening.<orchestrator|module>)"
                            ),
                        ));
                    } else if cmake_module && root == "cmake_orchestrator" {
                        hard_errors.push((
                            None,
                            "@intake_posture class=cmake_orchestrator used on CMake module \
                             (*.cmake) (expected class=cmake_opening.module or legacy \
                             class=cmake_module)"
                                .into(),
                        ));
                    } else if !cmake_module && root == "cmake_module" {
                        hard_errors.push((
                            None,
                            "@intake_posture class=cmake_module used on CMakeLists.txt \
                             orchestrator (expected class=cmake_opening.orchestrator or \
                             legacy class=cmake_orchestrator)"
                                .into(),
                        ));
                    }
                }
            }
        }
    } else if kind == MetadataFileKind::Makefile {
        if let Some(cls) = profile.declared_posture.get("class").map(String::as_str) {
            let is_fwd_file = path
                .file_name()
                .and_then(|s| s.to_str())
                .is_some_and(|n| n.to_ascii_lowercase().contains("forwarder"));
            match crate::core::split_class_and_subclass(cls) {
                Err(msg) => hard_errors.push((None, format!("@intake_posture {msg}"))),
                Ok((root, sub)) => {
                    if !rules.open_makefile_classes.iter().any(|c| c == root) {
                        hard_errors.push((
                            None,
                            format!(
                                "Unknown @intake_posture Makefile Opening class '{cls}' \
                                 (expected makefile_opening.<hub|forwarder>)"
                            ),
                        ));
                    } else if root == "makefile_opening" {
                        if let Some(s) = sub {
                            if !rules.makefile_subclasses.iter().any(|c| c == s) {
                                hard_errors.push((
                                    None,
                                    format!(
                                        "Unknown @intake_posture Makefile subclass '{s}' \
                                         (allowed: {:?})",
                                        rules.makefile_subclasses
                                    ),
                                ));
                            } else if is_fwd_file && s != "forwarder" {
                                hard_errors.push((
                                    None,
                                    format!(
                                        "@intake_posture class={cls} conflicts with forwarder \
                                         template (expected class=makefile_opening.forwarder)"
                                    ),
                                ));
                            }
                        }
                    } else if sub.is_some() {
                        hard_errors.push((
                            None,
                            format!(
                                "@intake_posture legacy class={cls} cannot take subclass \
                                 (use makefile_opening.<hub|forwarder>)"
                            ),
                        ));
                    }
                }
            }
        }
    } else if kind == MetadataFileKind::C
        && let Some(cls) = profile.declared_posture.get("class").map(String::as_str)
    {
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
        let fname_low = path
            .file_name()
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
            Err(msg) => hard_errors.push((None, format!("@intake_posture {msg}"))),
            Ok((root, sub)) => {
                if !rules.open_c_classes.is_empty()
                    && !rules.open_c_classes.iter().any(|c| c == root)
                {
                    hard_errors.push((
                        None,
                        format!("Unknown @intake_posture C/C++ Opening class '{cls}'"),
                    ));
                } else if root == "c_opening" {
                    if is_cpp_header || is_cpp_unit {
                        hard_errors.push((
                            None,
                            format!(
                                "@intake_posture class={cls} conflicts with C++ file (.{ext}) \
                                 (expected class=cpp_opening.<subclass>)"
                            ),
                        ));
                    } else if let Some(s) = sub {
                        if !rules.c_subclasses.iter().any(|c| c == s) {
                            hard_errors.push((
                                None,
                                format!(
                                    "Unknown @intake_posture C Opening subclass '{s}' \
                                     (allowed: {:?})",
                                    rules.c_subclasses
                                ),
                            ));
                        } else if is_sub_orch_tmpl && s != "sub_orchestrator" {
                            hard_errors.push((
                                None,
                                format!(
                                    "@intake_posture class={cls} conflicts with sub-orchestrator \
                                     template (expected class=c_opening.sub_orchestrator)"
                                ),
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
                            hard_errors.push((
                                None,
                                format!(
                                    "@intake_posture class={cls} conflicts with C header (.h) \
                                     (expected base|header|sub_orchestrator|orchestrator|\
                                     reader|abi)"
                                ),
                            ));
                        } else if is_c_unit && !matches!(s, "unit" | "entry" | "probe") {
                            hard_errors.push((
                                None,
                                format!(
                                    "@intake_posture class={cls} conflicts with C unit (.c) \
                                     (expected class=c_opening.unit, c_opening.entry, or \
                                     c_opening.probe)"
                                ),
                            ));
                        }
                    }
                } else if root == "cpp_opening" {
                    if is_c_header || is_c_unit {
                        hard_errors.push((
                            None,
                            format!(
                                "@intake_posture class={cls} conflicts with C file (.{ext}) \
                                 (expected class=c_opening.<subclass>)"
                            ),
                        ));
                    } else if let Some(s) = sub {
                        if !rules.c_subclasses.iter().any(|c| c == s) {
                            hard_errors.push((
                                None,
                                format!(
                                    "Unknown @intake_posture C++ Opening subclass '{s}' \
                                     (allowed: {:?})",
                                    rules.c_subclasses
                                ),
                            ));
                        } else if is_sub_orch_tmpl && s != "sub_orchestrator" {
                            hard_errors.push((
                                None,
                                format!(
                                    "@intake_posture class={cls} conflicts with sub-orchestrator \
                                     template (expected class=cpp_opening.sub_orchestrator)"
                                ),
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
                            hard_errors.push((
                                None,
                                format!(
                                    "@intake_posture class={cls} conflicts with C++ header (.hpp) \
                                     (expected base|header|sub_orchestrator|orchestrator|\
                                     reader|abi)"
                                ),
                            ));
                        } else if is_cpp_unit && !matches!(s, "unit" | "entry" | "probe") {
                            hard_errors.push((
                                None,
                                format!(
                                    "@intake_posture class={cls} conflicts with C++ unit (.cpp) \
                                     (expected class=cpp_opening.unit, cpp_opening.entry, or \
                                     cpp_opening.probe)"
                                ),
                            ));
                        }
                    }
                } else if sub.is_some() {
                    hard_errors.push((
                        None,
                        format!(
                            "@intake_posture legacy class={cls} cannot take subclass \
                             (use c_opening.<subclass> or cpp_opening.<subclass>)"
                        ),
                    ));
                } else if is_c_header && !matches!(root, "c_header" | "c_sub_orchestrator") {
                    hard_errors.push((
                        None,
                        format!(
                            "@intake_posture class={cls} conflicts with C header (.h) \
                             (expected class=c_opening.<header|sub_orchestrator|orchestrator> \
                             or legacy c_header/c_sub_orchestrator)"
                        ),
                    ));
                } else if is_cpp_header && !matches!(root, "cpp_header" | "cpp_sub_orchestrator") {
                    hard_errors.push((
                        None,
                        format!(
                            "@intake_posture class={cls} conflicts with C++ header (.hpp) \
                             (expected class=cpp_opening.<header|sub_orchestrator|orchestrator> \
                             or legacy cpp_header/cpp_sub_orchestrator)"
                        ),
                    ));
                } else if is_c_unit && !matches!(root, "c_unit" | "c_probe") {
                    hard_errors.push((
                        None,
                        format!(
                            "@intake_posture class={cls} conflicts with C unit (.c) \
                             (expected class=c_opening.<unit|probe> or legacy c_unit/c_probe)"
                        ),
                    ));
                } else if is_cpp_unit && !matches!(root, "cpp_unit" | "cpp_probe") {
                    hard_errors.push((
                        None,
                        format!(
                            "@intake_posture class={cls} conflicts with C++ unit (.cpp) \
                             (expected class=cpp_opening.<unit|probe> or legacy cpp_unit/cpp_probe)"
                        ),
                    ));
                }
            }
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
            if !profile.chambers_found.contains(c) && !profile.omitted_chambers.contains(c) {
                gaps.push(format!("chamber:{c}"));
            }
        }
        if !profile.is_open_border_doc {
            for z in &rules.meta_z_markers {
                if !profile.z_markers_found.contains(z) {
                    gaps.push(format!("z-relief:{z}"));
                }
            }
            if rules.open_require_flow_gate && !profile.has_flow_gate {
                gaps.push("flow-gate (V-SPACE / OPENING --> BODY)".into());
            }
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
                    "Incomplete {}-col Opening Vestibule missing: {}",
                    profile.detected_vault_cols,
                    gaps.join(", ")
                ),
            ));
        }
        if rules.open_require_index_o0 && !profile.has_opening_index {
            gaps.push("index:O.0 (upgrade Block 2 to include O.0 Opening Index)".into());
        }
        if rules.open_require_room_doc
            && profile.has_140_vestibule
            && matches!(
                kind,
                MetadataFileKind::Toml
                    | MetadataFileKind::Cmake
                    | MetadataFileKind::Makefile
                    | MetadataFileKind::C
                    | MetadataFileKind::Rust
                    | MetadataFileKind::Go
            )
            && (!profile.has_room_connected_doc || profile.has_detached_doc_subbox)
        {
            gaps.push(
                "room-doc (weld DOC: WHAT/WHY/HOW inside Z=0 chambers; avoid detached Z=-1 \
                 [ DOC: ] sub-boxes)"
                    .into(),
            );
        }
        let open_ceiling_cols = if kind == MetadataFileKind::Md {
            rules.md_ceiling_cols
        } else {
            rules.adoc_ceiling_cols
        };
        let is_matched_open_border =
            profile.is_open_border_doc && profile.detected_vault_cols == open_ceiling_cols;
        if profile.has_140_vestibule
            && !is_matched_open_border
            && profile.detected_vault_cols != 0
            && profile.detected_vault_cols != rules.vault_cols
            && hard_errors.is_empty()
        {
            gaps.push(format!(
                "vestibule-{} (transitional {}-col hull; upgrade to Option A {}+1 LF = {} B)",
                rules.vault_cols,
                profile.detected_vault_cols,
                rules.vault_cols,
                rules.vault_cols + 1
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
        ) && profile.has_140_vestibule
            && hard_errors.is_empty()
        {
            match profile.declared_posture.get("class").map(String::as_str) {
                Some(cls)
                    if kind == MetadataFileKind::Tablet
                        && !cls.starts_with("tablet_opening.") =>
                {
                    gaps.push(format!(
                        "legacy:v0.2-tablet-class (upgrade class={cls} to \
                         tablet_opening.<subclass>)"
                    ));
                }
                Some(cls)
                    if kind == MetadataFileKind::Makefile
                        && !cls.starts_with("makefile_opening.") =>
                {
                    gaps.push(format!(
                        "legacy:v0.2-makefile-class (upgrade class={cls} to \
                         makefile_opening.<hub|forwarder>)"
                    ));
                }
                Some(cls) if !cls.contains('.') => gaps.push(format!(
                    "legacy:v0.2-subclass (upgrade bare class={cls} to dotted <root>.<subclass>)"
                )),
                None => gaps.push(
                    "legacy:v0.2-subclass (declare dotted class=<root>.<subclass> in \
                     @intake_posture)"
                        .into(),
                ),
                Some(_) => {}
            }
            let schema_tier = profile
                .declared_posture
                .get("schema_tier")
                .map(|v| v.to_ascii_lowercase());
            match schema_tier.as_deref() {
                None => gaps.push(
                    "legacy:v0.2-schema-tier (declare schema_tier=minimum|standard|extended \
                     in @intake_posture)"
                        .into(),
                ),
                Some("minimum") => gaps.push(
                    "minimal:schema-tier-minimum (explicit v0.2.0 minimum schema tier)".into(),
                ),
                Some(_) => {}
            }
            let audience = profile
                .declared_posture
                .get("audience")
                .map(|v| v.to_ascii_lowercase());
            if schema_tier.as_deref() != Some("minimum")
                && (audience.as_deref() != Some("tri") || !profile.has_tri_audience)
            {
                gaps.push(
                    "legacy:v0.2-tri-audience (upgrade O.5 & @intake_posture to audience=tri)"
                        .into(),
                );
            }
        }
    } else if rules.open_require_intake_posture && profile.declared_posture.is_empty() {
        gaps.push("intake-posture (@intake_posture t=0 declaration)".into());
    }

    let open_ceiling_cols = if kind == MetadataFileKind::Md {
        rules.md_ceiling_cols
    } else {
        rules.adoc_ceiling_cols
    };
    let is_matched_open_border =
        profile.is_open_border_doc && profile.detected_vault_cols == open_ceiling_cols;
    let is_transitional_140 = profile.has_140_vestibule
        && !is_matched_open_border
        && profile.detected_vault_cols != 0
        && profile.detected_vault_cols != rules.vault_cols;
    let is_legacy_rev5 = !profile.has_skeleton_marker
        && (profile.orphan_preamble_lines > 0 || profile.has_legacy_subassembly);
    let has_non_minimal_gap = gaps.iter().any(|g| !g.starts_with("minimal:"));
    let has_framed_upgrade_debt = profile.has_140_vestibule && has_non_minimal_gap;

    let tier = if !hard_errors.is_empty() {
        for (line_no, msg) in hard_errors {
            report.push_error(path, line_no, msg);
        }
        OpeningTier::Misaligned
    } else if gaps.is_empty() {
        OpeningTier::Standard
    } else if !rules.open_allow_minimal_skeleton
        || is_transitional_140
        || is_legacy_rev5
        || has_framed_upgrade_debt
    {
        OpeningTier::AlignedOutdated
    } else {
        OpeningTier::Minimal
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

/// Executes O(1) in-memory verification of Block 2 4-tier classification
/// (`+1:STANDARD`, `0:MINIMAL`, `-1:OUTDATED`, `NULL:ERROR`) and posture checks.
///
/// # Errors
/// Returns a static diagnostic string if classification or honesty gates drift.
pub fn opening_self_audit() -> Result<(), &'static str> {
    let rules = RuleSet::builtin_rev5();
    let skeleton = "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n";
    let mut r_skel = CheckReport::default();
    let a_skel = audit_opening_with_rules(
        Path::new("skel.toml"),
        skeleton,
        MetadataFileKind::Toml,
        &rules,
        &mut r_skel,
    );
    if a_skel.tier != OpeningTier::Minimal || r_skel.error_count() != 0 {
        return Err("opening self-audit failed: clean skeleton did not yield 0:MINIMAL");
    }

    let legacy = "# BLOCK 1:\n# BLOCK 2:\n# Sub-Assembly 2.1: Legacy Intake\n\
                  # BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n";
    let mut r_leg = CheckReport::default();
    let a_leg = audit_opening_with_rules(
        Path::new("leg.toml"),
        legacy,
        MetadataFileKind::Toml,
        &rules,
        &mut r_leg,
    );
    if a_leg.tier != OpeningTier::AlignedOutdated || r_leg.error_count() != 0 {
        return Err("opening self-audit failed: clean legacy did not yield -1:OUTDATED");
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
            "".to_string(),
            cap.clone(),
            row(
                "BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | O.0..O.6",
                "[Z:+1] OPENING",
            ),
            cap.clone(),
            box_roof("O.0: Opening Index & Axiom Map | Z=0 INDEX", "[REQ] O.0 INDEX"),
            row(
                "  | O.1 Anchor | O.2 Firewall | O.3 Bounds | O.4 Switches | O.5..O.6 Gate",
                "[O.0] MAP",
            ),
            box_floor("[O.0] END"),
            box_roof("O.1: Threshold & Toolchain", "[O.1] Z=0 BOX"),
            row(
                "  | DOC: WHAT - Locks sample intake identity before Body probes.",
                "[O.1] DOC_WHAT",
            ),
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
            aside_roof("O.5: Tri-Audience Mental Model | Z=-1 SANCTUARY", "[O.5] Z=-1 BOX"),
            row("  : For Everyday Builders: Plain checklist before running probes.", "[O.5] HUMAN"),
            row(
                "  : For Intermediate Developers: Maps [track] & [features] keys.",
                "[O.5] MID",
            ),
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
                "  : @intake_posture class=toml_opening.data | wx_safe=true | zero_deps=true | \
                 python=false",
                "[O.6] PROMISE",
            ),
            row(
                "  : @intake_posture+ audience=tri | schema_tier=standard",
                "[O.6] PROMISE+",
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

    #[test]
    fn test_opening_sec1_always_pass_compact_dual_audience_and_minimal_skeleton() {
        let rules = RuleSet::builtin_rev5();
        let skeleton = "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n";
        let mut r_skel = CheckReport::default();
        let a_skel = audit_opening_with_rules(
            Path::new("skel.toml"),
            skeleton,
            MetadataFileKind::Toml,
            &rules,
            &mut r_skel,
        );
        assert_eq!(a_skel.tier, OpeningTier::Minimal);
        assert_eq!(r_skel.opening_minimal, 1);
        assert_eq!(r_skel.verdict(), T4Verdict::Proceed);

        let compact = sample_standard_opening_toml()
            .replace(
                "  : For Everyday Builders: Plain checklist before running probes.",
                "  : Everyday: Plain checklist before running probes.             ",
            )
            .replace(
                "  : For Systems Programmers & Architects: Fixed bounds + zero external deps.",
                "  : Systems : Fixed bounds + zero external deps.                            ",
            );
        let mut r_cmp = CheckReport::default();
        let a_cmp = audit_opening_with_rules(
            Path::new("compact.toml"),
            &compact,
            MetadataFileKind::Toml,
            &rules,
            &mut r_cmp,
        );
        assert_eq!(a_cmp.tier, OpeningTier::Standard, "gaps: {:?}", a_cmp.gaps);
        assert!(a_cmp.profile.has_dual_audience);

        let expanded = sample_standard_opening_toml()
            .replace(
                "O.5: Tri-Audience Mental Model | Z=-1 SANCTUARY",
                "O.7: Tri-Audience Mental Model | Z=-1 SANCTUARY",
            )
            .replace(
                "O.6: Pre-Body Equilibrium & Intake Posture | Z=-1 SANCTUARY",
                "O.8: Pre-Body Equilibrium & Intake Posture | Z=-1 SANCTUARY",
            )
            .replace("[O.5]", "[O.7]")
            .replace("[O.6]", "[O.8]");
        let row_line = format!(
            "# || {:<117}|| {:<16}||",
            "  : @intake_posture+ audience=tri | schema_tier=standard | omit=O.5,O.6",
            "[O.8] PROMISE+"
        );
        let orig_line = format!(
            "# || {:<117}|| {:<16}||",
            "  : @intake_posture+ audience=tri | schema_tier=standard",
            "[O.8] PROMISE+"
        );
        let expanded_ok = expanded.replacen(&orig_line, &row_line, 1);
        let mut r_exp = CheckReport::default();
        let a_exp = audit_opening_with_rules(
            Path::new("expanded_o8.toml"),
            &expanded_ok,
            MetadataFileKind::Toml,
            &rules,
            &mut r_exp,
        );
        assert_eq!(
            a_exp.tier,
            OpeningTier::Standard,
            "gaps: {:?}, issues: {:?}",
            a_exp.gaps,
            r_exp.issues
        );
        assert_eq!(a_exp.profile.chamber_numbers, vec![1, 2, 3, 4, 7, 8]);
        assert!(a_exp.profile.omitted_chambers.contains(&"O.5".to_string()));
        assert!(a_exp.profile.omitted_chambers.contains(&"O.6".to_string()));

        // v0.1.3 bare class + dual-only + no schema_tier -> -1:OUTDATED, 0 errors, PROCEED.
        let v013 = sample_standard_opening_toml()
            .replace(
                "  : For Intermediate Developers: Maps [track] & [features] keys.",
                "  : Context note inside O.5 chamber.                            ",
            )
            .replace("class=toml_opening.data", "class=toml_opening     ")
            .replace(
                "  : @intake_posture+ audience=tri | schema_tier=standard",
                "  : Dual-audience legacy posture check.                 ",
            );
        let mut r_leg = CheckReport::default();
        let a_leg = audit_opening_with_rules(
            Path::new("v013_open.toml"),
            &v013,
            MetadataFileKind::Toml,
            &rules,
            &mut r_leg,
        );
        assert_eq!(r_leg.verdict(), T4Verdict::Proceed, "{:?}", r_leg.issues);
        assert_eq!(r_leg.error_count(), 0);
        assert_eq!(a_leg.tier, OpeningTier::AlignedOutdated, "gaps: {:?}", a_leg.gaps);
        assert!(a_leg.gaps.iter().any(|g| g.starts_with("legacy:v0.2-subclass")));
        assert!(a_leg.gaps.iter().any(|g| g.starts_with("legacy:v0.2-schema-tier")));
        assert!(a_leg.gaps.iter().any(|g| g.starts_with("legacy:v0.2-tri-audience")));

        // v0.2.0 explicit schema_tier=minimum with dotted subclass -> 0:MINIMAL, 0 errors.
        let v020_min = sample_standard_opening_toml()
            .replace(
                "  : For Intermediate Developers: Maps [track] & [features] keys.",
                "  : Compact v0.2.0 minimum O.5 note.                            ",
            )
            .replace(
                "  : @intake_posture+ audience=tri | schema_tier=standard",
                "  : @intake_posture+ schema_tier=minimum                ",
            );
        let mut r_min = CheckReport::default();
        let a_min = audit_opening_with_rules(
            Path::new("v020_min_open.toml"),
            &v020_min,
            MetadataFileKind::Toml,
            &rules,
            &mut r_min,
        );
        assert_eq!(r_min.verdict(), T4Verdict::Proceed, "{:?}", r_min.issues);
        assert_eq!(r_min.error_count(), 0);
        assert_eq!(a_min.tier, OpeningTier::Minimal, "gaps: {:?}", a_min.gaps);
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
            " ".repeat(13)
        );
        assert_eq!(long_code.len(), 143);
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

        let asm_ok = "// BLOCK 1:\n// BLOCK 2:\n#ifndef __ASSEMBLER__\n\
                      #ifdef __cplusplus\nextern \"C\" {\n#endif\n#endif\n\
                      // @intake_posture asm_safe=true|extern_c=true\n\
                      // BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n";
        let mut r6 = CheckReport::default();
        let a6 = audit_opening_with_rules(
            Path::new("asm_ok.h"),
            asm_ok,
            MetadataFileKind::C,
            &rules,
            &mut r6,
        );
        assert!(a6.profile.observed_has_asm_guard);
        assert!(a6.profile.contradictions.is_empty());

        let asm_bad = asm_ok.replace("#ifndef __ASSEMBLER__\n", "");
        let mut r7 = CheckReport::default();
        let a7 = audit_opening_with_rules(
            Path::new("asm_bad.h"),
            &asm_bad,
            MetadataFileKind::C,
            &rules,
            &mut r7,
        );
        assert_eq!(a7.tier, OpeningTier::Misaligned);
        assert!(a7.profile.contradictions.iter().any(|c| c.contains("asm_safe")));

        let rs_ok = concat!(
            "// BLOCK 1:\n// BLOCK 2:\n#![cfg_attr(not(feature = \"std\"), no_std)]\n",
            "#[repr(C)]\npub struct S(u8);\n",
            "// @",
            "intake_posture no_std_crate=true|zero_heap=true|repr_c=true|zero_unsafe=true\n",
            "// BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n",
        );
        let mut r8 = CheckReport::default();
        let a8 = audit_opening_with_rules(
            Path::new("ok.rs"),
            rs_ok,
            MetadataFileKind::Rust,
            &rules,
            &mut r8,
        );
        assert!(a8.profile.observed_rust_no_std_attr);
        assert!(a8.profile.observed_rust_repr_c);
        assert!(a8.profile.contradictions.is_empty(), "{:?}", a8.profile.contradictions);

        let rs_bad = rs_ok.replace("pub struct S(u8);", "use std::vec::Vec;\nunsafe fn u() {}");
        let mut r9 = CheckReport::default();
        let a9 = audit_opening_with_rules(
            Path::new("bad.rs"),
            &rs_bad,
            MetadataFileKind::Rust,
            &rules,
            &mut r9,
        );
        assert_eq!(a9.tier, OpeningTier::Misaligned);
        assert!(a9.profile.contradictions.len() >= 2);

        let old_p = format!(
            "# || {:<117}|| {:<16}||",
            "  : @intake_posture+ audience=tri | schema_tier=standard",
            "[O.6] PROMISE+"
        );
        let new_p = format!(
            "# || {:<117}|| {:<16}||",
            "  : @intake_posture+ audience=tri | schema_tier=standard | omit=O.3",
            "[O.6] PROMISE+"
        );
        let core_omit_ok = sample_standard_opening_toml().replacen(&old_p, &new_p, 1);
        let mut r10 = CheckReport::default();
        let a10 = audit_opening_with_rules(
            Path::new("omit_core.toml"),
            &core_omit_ok,
            MetadataFileKind::Toml,
            &rules,
            &mut r10,
        );
        assert_eq!(a10.tier, OpeningTier::Misaligned);
        assert!(a10.profile.contradictions.iter().any(|c| c.contains("O.3")));

        let o8_o7_bad = sample_standard_opening_toml()
            .replace("O.5: Tri-Audience", "O.8: Tri-Audience")
            .replace("O.6: Pre-Body", "O.7: Pre-Body");
        let mut r11 = CheckReport::default();
        let a11 = audit_opening_with_rules(
            Path::new("o8_o7.toml"),
            &o8_o7_bad,
            MetadataFileKind::Toml,
            &rules,
            &mut r11,
        );
        assert_eq!(a11.tier, OpeningTier::Misaligned);

        let no_o0: String = sample_standard_opening_toml()
            .replace("O.0..O.6", "O.1..O.6")
            .lines()
            .filter(|l| !l.contains("O.0"))
            .collect::<Vec<_>>()
            .join("\n");
        let mut r_leg_143 = CheckReport::default();
        let a_leg_143 = audit_opening_with_rules(
            Path::new("legacy_no_o0.toml"),
            &no_o0,
            MetadataFileKind::Toml,
            &rules,
            &mut r_leg_143,
        );
        assert_eq!(a_leg_143.tier, OpeningTier::AlignedOutdated);
        assert_eq!(r_leg_143.error_count(), 0);

        let new_omit0 = format!(
            "# || {:<117}|| {:<16}||",
            "  : @intake_posture+ audience=tri | schema_tier=standard | omit=O.0",
            "[O.6] PROMISE+"
        );
        let omit_o0 = sample_standard_opening_toml().replacen(&old_p, &new_omit0, 1);
        let mut r_omit0 = CheckReport::default();
        let a_omit0 = audit_opening_with_rules(
            Path::new("omit_o0.toml"),
            &omit_o0,
            MetadataFileKind::Toml,
            &rules,
            &mut r_omit0,
        );
        assert_eq!(a_omit0.tier, OpeningTier::Misaligned);
        assert!(a_omit0.profile.contradictions.iter().any(|c| c.contains("O.0")));

        let cargo_bad_tbl = sample_standard_opening_toml().replacen(
            "id = \"sample\"",
            "[opening.policy]\npython_allowed = false",
            1,
        );
        let mut r_cargo_tbl = CheckReport::default();
        let a_cargo_tbl = audit_opening_with_rules(
            Path::new("Cargo.toml"),
            &cargo_bad_tbl,
            MetadataFileKind::Toml,
            &rules,
            &mut r_cargo_tbl,
        );
        assert_eq!(a_cargo_tbl.tier, OpeningTier::Misaligned);

        let cargo_bad_cls = sample_standard_opening_toml().replacen(
            "@intake_posture wx_safe=true | zero_deps=true | python=false",
            "@intake_posture class=toml_opening|wx_safe=true|zero_deps=true",
            1,
        );
        let mut r_cargo_cls = CheckReport::default();
        let a_cargo_cls = audit_opening_with_rules(
            Path::new(".cargo/config.toml"),
            &cargo_bad_cls,
            MetadataFileKind::Toml,
            &rules,
            &mut r_cargo_cls,
        );
        assert_eq!(a_cargo_cls.tier, OpeningTier::Misaligned);

        let policy_lie = sample_standard_opening_toml().replacen(
            "id = \"sample\"",
            "[opening.policy]\nwx_safe = false",
            1,
        );
        let mut r_pol = CheckReport::default();
        let a_pol = audit_opening_with_rules(
            Path::new("pol_lie.toml"),
            &policy_lie,
            MetadataFileKind::Toml,
            &rules,
            &mut r_pol,
        );
        assert_eq!(a_pol.tier, OpeningTier::Misaligned);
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
        assert!(a.gaps.iter().any(|g| g.contains("vestibule-143")));
    }

    #[test]
    fn test_opening_sec2_cmake_class_orchestrator_vs_module() {
        let rules = RuleSet::builtin_rev5();
        assert!(is_cmake_module_path(Path::new("cmake/toolchain.cmake")));
        assert!(is_cmake_module_path(Path::new("opening_block_module.cmake")));
        assert!(!is_cmake_module_path(Path::new("CMakeLists.txt")));
        assert!(!is_cmake_module_path(Path::new("cmake.slate")));
        assert!(!is_cmake_module_path(Path::new("opening_block.cmake")));

        let mod_claim_orch = concat!(
            "# BLOCK 1:\n# BLOCK 2:\n",
            "# @intake_posture class=cmake_orchestrator | wx_safe=true | zero_deps=true\n",
            "# BLOCK 3:\n",
        );
        let mut r1 = CheckReport::default();
        let a1 = audit_opening_with_rules(
            Path::new("cmake/toolchain.cmake"),
            mod_claim_orch,
            MetadataFileKind::Cmake,
            &rules,
            &mut r1,
        );
        assert_eq!(a1.tier, OpeningTier::Misaligned);
        assert!(
            r1.issues
                .iter()
                .any(|i| i.message.contains("expected class=cmake_opening.module")),
            "{:?}",
            r1.issues
        );

        let root_claim_mod = mod_claim_orch.replacen(
            "class=cmake_orchestrator",
            "class=cmake_module",
            1,
        );
        let mut r2 = CheckReport::default();
        let a2 = audit_opening_with_rules(
            Path::new("CMakeLists.txt"),
            &root_claim_mod,
            MetadataFileKind::Cmake,
            &rules,
            &mut r2,
        );
        assert_eq!(a2.tier, OpeningTier::Misaligned);
        assert!(
            r2.issues
                .iter()
                .any(|i| i.message.contains("expected class=cmake_opening.orchestrator")),
            "{:?}",
            r2.issues
        );

        let v02_mod = include_str!("../../../templates/cmake/opening_block_module.cmake");
        let mut r3 = CheckReport::default();
        let a3 = audit_opening_with_rules(
            Path::new("cmake/toolchain.cmake"),
            &format!("# BLOCK 1:\n{v02_mod}\n# BLOCK 3:\n"),
            MetadataFileKind::Cmake,
            &rules,
            &mut r3,
        );
        assert_eq!(r3.error_count(), 0, "{:?}", r3.issues);
        assert_eq!(a3.tier, OpeningTier::Standard, "{:?}", a3.gaps);

        let legacy_mod = v02_mod
            .replace("class=cmake_opening.module", "class=cmake_module        ")
            .replace(
                "audience=tri | schema_tier=template_schema",
                "no_leak=true                              ",
            );
        let mut r4 = CheckReport::default();
        let a4 = audit_opening_with_rules(
            Path::new("cmake/toolchain.cmake"),
            &format!("# BLOCK 1:\n{legacy_mod}\n# BLOCK 3:\n"),
            MetadataFileKind::Cmake,
            &rules,
            &mut r4,
        );
        assert_eq!(r4.error_count(), 0, "{:?}", r4.issues);
        assert_eq!(a4.tier, OpeningTier::AlignedOutdated, "{:?}", a4.gaps);
    }

    #[test]
    fn test_opening_sec2_c_opening_template_standard_and_class_guards() {
        let rules = RuleSet::builtin_rev5();
        for (fname, src) in [
            ("opening_block.h", include_str!("../../../templates/c/opening_block.h")),
            (
                "opening_block_sub_orchestrator.h",
                include_str!("../../../templates/c/opening_block_sub_orchestrator.h"),
            ),
            ("opening_block.c", include_str!("../../../templates/c/opening_block.c")),
            ("opening_block.hpp", include_str!("../../../templates/c/opening_block.hpp")),
            ("opening_block.cpp", include_str!("../../../templates/c/opening_block.cpp")),
        ] {
            let mut r_ok = CheckReport::default();
            let a_ok = audit_opening_with_rules(
                Path::new(fname),
                src,
                MetadataFileKind::C,
                &rules,
                &mut r_ok,
            );
            assert_eq!(r_ok.verdict(), T4Verdict::Proceed, "{fname}: {:?}", r_ok.issues);
            assert_eq!(a_ok.tier, OpeningTier::Standard, "{fname} gaps: {:?}", a_ok.gaps);
            assert!(a_ok.profile.has_opening_index, "{fname} missing O.0");
            assert!(a_ok.profile.has_room_connected_doc, "{fname} missing DOC:");
            assert!(!a_ok.profile.has_detached_doc_subbox, "{fname} detached DOC:");
        }
        let tmpl = include_str!("../../../templates/c/opening_block.h");

        let header_claim_unit = concat!(
            "/* BLOCK 1: */\n/* BLOCK 2: */\n",
            "// @intake_posture class=c_unit | wx_safe=true | zero_deps=true\n",
            "/* BLOCK 3: */\n",
        );
        for (fname, cls, needle) in [
            ("bad_hdr.h", "c_unit", "conflicts with C header (.h)"),
            ("bad_hdr_cpp.h", "cpp_header", "conflicts with C header (.h)"),
            ("bad_unit.c", "c_header", "conflicts with C unit (.c)"),
            ("bad_unit_cpp.c", "cpp_unit", "conflicts with C unit (.c)"),
            ("bad_hpp.hpp", "c_header", "conflicts with C++ header (.hpp)"),
            ("bad_hpp_u.hpp", "cpp_unit", "conflicts with C++ header (.hpp)"),
            ("bad_cpp.cpp", "c_unit", "conflicts with C++ unit (.cpp)"),
            ("bad_cpp_h.cpp", "cpp_header", "conflicts with C++ unit (.cpp)"),
        ] {
            let buf = header_claim_unit.replacen("class=c_unit", &format!("class={cls}"), 1);
            let mut rep = CheckReport::default();
            let res = audit_opening_with_rules(
                Path::new(fname),
                &buf,
                MetadataFileKind::C,
                &rules,
                &mut rep,
            );
            assert_eq!(res.tier, OpeningTier::Misaligned, "{fname}/{cls}");
            assert!(
                rep.issues.iter().any(|i| i.message.contains(needle)),
                "{fname}/{cls}: {:?}",
                rep.issues
            );
        }

        let bogus_cls = header_claim_unit.replacen("class=c_unit", "class=c_bogus", 1);
        let mut r_bg = CheckReport::default();
        let a_bg = audit_opening_with_rules(
            Path::new("bogus.h"),
            &bogus_cls,
            MetadataFileKind::C,
            &rules,
            &mut r_bg,
        );
        assert_eq!(a_bg.tier, OpeningTier::Misaligned);
        assert!(r_bg.issues.iter().any(|i| i.message.contains("Unknown @intake_posture C/C++")));

        let target_doc = tmpl
            .lines()
            .find(|l| l.contains("[O.1] DOC_WHAT"))
            .expect("O.1 DOC_WHAT row must exist");
        let det_top = format!(
            "// ||   + - [ DOC: Detached ]{} + || [O.1] DOC_WHAT  ||",
            " -".repeat(45)
        );
        let det_bot = format!("// ||   +{} + || [O.1] DOC_END   ||", " -".repeat(55));
        let detached = tmpl.replacen(target_doc, &format!("{det_top}\n{det_bot}"), 1);
        let mut r_det = CheckReport::default();
        let a_det = audit_opening_with_rules(
            Path::new("detached.h"),
            &detached,
            MetadataFileKind::C,
            &rules,
            &mut r_det,
        );
        assert_eq!(r_det.error_count(), 0, "{:?}", r_det.issues);
        assert_eq!(a_det.tier, OpeningTier::AlignedOutdated);
        assert!(a_det.profile.has_detached_doc_subbox);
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
