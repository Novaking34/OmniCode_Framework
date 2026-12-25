// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Fractal Audit Auditor: Quad-State T4, A.0..A.N & DAR Cell Bench )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/framework/audit/mod.rs
// @id            omnicode.track7.validator.omnicheck.auditors.audit
// @layer         Track 7: Automated Toolchain - Fractal Block 4 Audit Auditor
// @archetype     operational | sovereign_audit_validator
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-22
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck`)
// @role          Classify Block 4 T4 Conformance, A.0..A.N & DAR Cell Honesty
// @maturity      Option A Active | Quad-State T4 & Open-Ended A.0..A.N Parser
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) single-pass Block 4 QA extractor, V&V & DAR truth oracle
// @seams         in: core + rules + metadata | out: all format auditors + cli
// @invariants    1. Universal 5-Block Lifecycle Protocol (Option A 143+1 LF).
//                2. Quad-State Block 4 classification: +1:STANDARD, 0:MINIMAL,
//                   -1:OUTDATED, or NULL:ERROR without breaking clean legacy.
//                3. Enforces Non-Destructive QA, open-ended A.0 -> A.1..A.N
//                   class contracts, zero leaks, and honest @audit_contract.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Validates Block 4 (`AUDIT BLOCK`) as each file's cell-level DAR sensory
//   membrane and pre-flight QA interlock (`A.0 -> A.1..A.N`: pass, fail,
//   min/max bounds, and emergence probes) before `AUDIT --> CLOSING`.
//
//   ### For Everyday Builders & Non-Programmers:
//   Checks each file's inspection bench (`A.0..A.N`) so checks stay safe,
//   never erase files, state clear pass/fail limits, and tell the truth.
//
//   ### For Systems Programmers & Validator Architects:
//   Reuses `core::find_audit_frame_span` and `metadata::inspect_framed_image_span`
//   to verify Option A `143`-col Audit Frames, cross-checks `A.0` room classes
//   (`[VERIFY]`/`[VALIDATE]`/`[TRIAD]`/`[EMERGE]`) against `A.1..A.N`, audits
//   legacy split directives (`@audit_layers`/`@audit_guarantees`), and verifies
//   all 10 `@audit_contract` keys (including `bounds_checked` & `dar_cell`).
// =============================================================================

//! Fractal Block 4 (`AUDIT BLOCK`) Quad-State DAR Bench & contract auditor.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Auditor Identifier, Audit Contract Profile & Quad-State Assessment )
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
    has_c_call_token, has_rust_heap_alloc, has_standalone_c_ident,
};
use crate::common::lex::{strip_c_comments_on_line, strip_rust_comments_on_line};
use crate::common::paths::{
    is_cargo_config_toml_path, is_cargo_manifest_toml_path, is_cargo_strict_toml_path,
    is_cmake_module_path,
};
use crate::core::{
    AuditScope, AuditTier, CheckReport, GroupCoord, SubsectionCoord,
    audit_subsection_group_hierarchy, find_audit_frame_span, find_open_border_adoc_span,
    is_block_banner_line, is_open_border_beam, is_supported_vault_width, strip_unquoted_hash,
    vault_pillar_idx_for_width, vault_room_right_idx_for_width,
};
use crate::rules::RuleSet;

/// Canonical module identifier registered inside `ACTIVE_AUDITORS`.
pub const AUDIT_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.audit";

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Deterministic Audit Contract Profile & Assessment
// -----------------------------------------------------------------------------

/// Deterministic Block 4 QA vector extracted from `A.0..A.N` rooms and active
/// verification/validation definitions for `@audit_contract` honesty checks.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AuditContractProfile {
    /// Declared `@audit_contract` key-value promises (lowercased keys).
    pub declared_contract: BTreeMap<String, String>,
    /// Ordered `(room_idx, class_tag)` pairs declared inside `A.0` QA Index.
    pub qa_index_rooms: Vec<(usize, Option<String>)>,
    /// Ordered `A.1..A.N` chamber indices detected below `A.0`.
    pub room_numbers: Vec<usize>,
    /// Observed room classification tags (`VERIFY`, `VALIDATE`, `TRIAD`, `EMERGE`, `WHY`).
    pub room_classes: BTreeMap<usize, Option<String>>,
    /// Detected `A.1..A.N` QA room declarations (`"A.1"`, etc.) inside Block 4.
    pub rooms_found: Vec<String>,
    /// Detected `Z=+1`, `Z=0`, `Z=-1` structural relief markers inside Block 4.
    pub z_markers_found: Vec<String>,
    /// True when a `BLOCK 4:` banner line exists in the buffer.
    pub has_block4_banner: bool,
    /// True when Block 4 opens a wide Sovereign Audit Frame (`140` or `143` cols).
    pub has_140_frame: bool,
    /// Detected width of the Block 4 Audit Frame (`143`, `140`, or `0`).
    pub detected_vault_cols: usize,
    /// True when Block 4 declares `A.0` (`QA Index`) inside its top atrium.
    pub has_qa_map: bool,
    /// True when `A.0` entries carry explicit class tags (`[VERIFY]`..`[EMERGE]`).
    pub has_qa_class_tags: bool,
    /// True when legacy split directives (`@audit_layers` / `@audit_guarantees`) appear.
    pub has_legacy_split_directives: bool,
    /// True when minimal/skeleton marker (`@archetype skeleton` / `@audit_skeleton`) appears.
    pub has_skeleton_marker: bool,
    /// True when unframed Block 4 carries active legacy code/tables or `Sub-Assembly 4.x`.
    pub has_legacy_active_code: bool,
    /// True when Block 4 contains non-empty QA rooms or active test code.
    pub has_content: bool,
    /// True when Block 4 flow-handoff markers (`AUDIT`, `CLOSING`, `T4`, `-->`) appear.
    pub has_flow_gate: bool,
    /// True when dual-audience Block 4 WHY rationale appears (`Everyday` + `Systems`).
    pub has_dual_audience: bool,
    /// True when tri-audience (`Everyday` + `Intermediate` + `Senior/Systems/CPI-SI`) appears.
    pub has_tri_audience: bool,
    /// True when Block 2, Block 3, or Block 5 sections leaked into Block 4.
    pub has_block_leakage: bool,
    /// True when active destructive cleanup commands (`rm -rf`, `file(REMOVE`) appear.
    pub has_destructive_ops: bool,
    /// True when `[dev-dependencies]` / `[ [dev-dependencies] ]` appears in Block 4.
    pub dev_deps_declared: bool,
    /// True when `[dev-dependencies]` contains zero dependency entries.
    pub dev_deps_empty: bool,
    /// True when `[package.metadata.audit*]` appears in Block 4.
    pub has_pkg_audit_table: bool,
    /// Active TOML table headers `(line_no, section)` found inside Block 4.
    pub observed_active_toml_tables: Vec<(usize, String)>,
    /// Observed count of CTest targets computed from loops/rosters when present.
    pub observed_ctest_targets: Option<usize>,
    /// Expected CTest total from `if(NOT ... EQUAL N)` parity guard when present.
    pub cmake_expected_total: Option<usize>,
    /// True when Block 4 delegates probe registration via `include(*probe*|*matrix*)`.
    pub cmake_delegates_probe_include: bool,
    /// True when `T4` tripwire grammar (`+1`, `0`, `-1`, `NULL` / `t4_halt_conditions`) appears.
    pub has_t4_tripwires: bool,
    /// True when both Verification (`verify`) and Validation (`validate`) signals appear.
    pub has_v_and_v_separation: bool,
    /// True when explicit min/max/parity/static_assert bounds appear in Block 4.
    pub observed_bounds_checked: bool,
    /// Count of compile-time `OMNI_STATIC_ASSERT` / `static_assert` pins in C Block 4.
    pub observed_c_static_asserts: usize,
    /// True when active C Block 4 defines a `_self_audit` fn or `PREFLIGHT_OK` probe.
    pub observed_c_self_audit: bool,
    /// True when Block 4 labels distinguish Catch, Throw, and Tripwire signal tiers.
    pub observed_signal_triad: bool,
    /// True when active C Block 4 executes `OMNI_CATCH_OR`/`OMNI_THROW_IF`/`OMNI_TRIPWIRE`.
    pub observed_c_triad_code: bool,
    /// True when Block 4 labels distinguish all 4 Quad states (Clear/Catch/Throw/Tripwire).
    pub observed_signal_quad: bool,
    /// True when active C Block 4 executes Clear + Catch + Throw + Tripwire macros.
    pub observed_c_quad_code: bool,
    /// True when forbidden heap allocator calls appear in active Block 4 C code.
    pub observed_has_heap_alloc: bool,
    /// True when active Block 4 C code uses raw `NULL` instead of `OMNI_NULL`.
    pub observed_c_raw_null: bool,
    /// Count of compile-time `const _: () = assert!` pins in Rust Block 4.
    pub observed_rust_const_asserts: usize,
    /// True when active Rust Block 4 defines a `_self_audit(` fn.
    pub observed_rust_self_audit: bool,
    /// Count of `#[test]` items inside Rust Block 4.
    pub observed_rust_unit_tests: usize,
    /// True when Block 4 declares Sections 1..4 (Always Pass..Emergence).
    pub observed_rust_four_sections: bool,
    /// True when active Go Block 4 defines a `Preflight*` or `*SelfAudit(` probe.
    pub observed_go_self_audit: bool,
    /// Count of `func Test*` / `func Benchmark*` items inside Go Block 4.
    pub observed_go_unit_tests: usize,
    /// True when Block 4 covers all 4 epistemic proof sections (Always Pass,
    /// Never Fail, Live Assertions, Emergence).
    pub observed_four_proof_sections: bool,
    /// True when Block 4 contains a live relational assertions section/table.
    pub observed_live_assertions: bool,
    /// True when Block 4 declares a `[audit.dar]` / DAR localization table.
    pub observed_dar_table: bool,
    /// True when Block 4 declares a `[audit.proof_sheet]` / Valid+Sound Proof Sheet.
    pub observed_proof_sheet: bool,
    /// Ordered `(room, subsection)` tags (`A.1.1`, `A.4.3`) inside Block 4 rooms.
    pub subsections_found: Vec<(usize, usize)>,
    /// Extracted 3-level `Subsection` coordinates (`---[ A.y.z: ... ]---`) inside Block 4.
    pub hierarchy_subsections_found: Vec<SubsectionCoord>,
    /// Extracted 4-level `Group` coordinates (`- - [ Group A.y.z.<g>: ... ] - -`) inside Block 4.
    pub groups_found: Vec<GroupCoord>,
    /// Working rooms `A.1..A.5` (excluding `A.0` and `[WHY]`) missing `DOC: WHAT/WHY/HOW`.
    pub working_rooms_missing_doc: Vec<usize>,
    /// True when a working room carries a detached `+ - [ DOC:` sub-box instead of welded `DOC:`.
    pub has_detached_doc_subbox: bool,
    /// Proof rooms `A.1..A.4` missing any `A.x.y:` subsection divider.
    pub working_rooms_missing_subsections: Vec<usize>,
    /// Block 4 lines carrying empty `||                 ||` right gutters.
    pub blank_gutter_lines: Vec<usize>,
    /// Uncommented root `[audit.*]` tables found inside a Cargo-strict manifest.
    pub cargo_audit_forbidden_tables: Vec<(usize, String)>,
    /// C++ `-fno-exceptions` or `-fno-rtti` violations detected in active Block 4 code.
    pub cpp_forbidden_errors: Vec<(usize, String)>,
    /// Hard geometry or monotonic/class errors observed inside Block 4.
    pub frame_geometry_errors: Vec<(usize, String)>,
    /// Direct contradictions between declared `@audit_contract` and live Block 4 QA.
    pub contradictions: Vec<String>,
    /// True when Block 4 uses modern `100`-col tagged open-border ceilings/floors.
    pub is_open_border_doc: bool,
    /// Optional `domain:<tag>` extracted from Block 1 `@tags` when present.
    pub observed_block1_domain: Option<String>,
    /// Optional `subsystems=<N>` extracted from Block 3 `@body_contract` when present.
    pub observed_body_subsystems: Option<usize>,
    /// Proof rooms (`1..=4`) carrying complete 4-state `T4_COND` discernment rules.
    pub rooms_with_t4_conditions: Vec<usize>,
}

/// Complete quad-state Block 4 assessment outcome for a single audited file.
#[derive(Debug, Clone)]
pub struct AuditAssessment {
    /// Final quad-state classification (`Standard`, `Minimal`, `AlignedOutdated`, `Misaligned`).
    pub tier: AuditTier,
    /// Extracted Block 4 QA rooms, V&V counters, and contract honesty profile.
    pub profile: AuditContractProfile,
    /// Itemized upgrade debt gaps when `tier != Standard`.
    pub gaps: Vec<String>,
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Extraction, CTest/Dep/Destructive Inspection, Honesty Check & Classifier )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Format-Aware Block 4 Frame & Active QA Extractor
// -----------------------------------------------------------------------------

/// Extracts Block 4 QA Bench chambers, `140`-col frame geometry, non-destructive
/// safety signals, and [`AuditContractProfile`] truth values across formats.
pub fn extract_audit_profile_with_rules(
    text: &str,
    kind: MetadataFileKind,
    rules: &RuleSet,
) -> AuditContractProfile {
    extract_audit_profile_inner(None, text, kind, rules)
}

fn extract_audit_profile_inner(
    path: Option<&Path>,
    text: &str,
    kind: MetadataFileKind,
    rules: &RuleSet,
) -> AuditContractProfile {
    let mut prof = AuditContractProfile::default();
    let lines: Vec<&str> = text.lines().collect();

    let mut block4_idx = None;
    for (i, line) in lines.iter().enumerate() {
        if is_block_banner_line(line, "BLOCK 4:") {
            block4_idx = Some(i);
            break;
        }
    }

    let Some(b4_idx) = block4_idx else {
        return prof;
    };
    let block5_idx = lines
        .iter()
        .enumerate()
        .skip(b4_idx + 1)
        .rfind(|(_, line)| is_block_banner_line(line, "BLOCK 5:"))
        .map_or(lines.len(), |(i, _)| i);
    prof.has_block4_banner = true;
    let b4_line = b4_idx + 1;
    let b5_line = block5_idx + 1;

    if kind.supports_vault_140() {
        if let Some((start_ln, end_ln)) = find_audit_frame_span(
            text,
            b4_line,
            b5_line,
            rules.max_line_cols,
            rules.vault_cols,
        ) {
            prof.has_140_frame = true;
            let span = &lines[start_ln.saturating_sub(1)..end_ln.min(lines.len())];
            prof.detected_vault_cols = span.first().copied().map_or(rules.vault_cols, str::len);
            prof.frame_geometry_errors = inspect_framed_image_span(
                span,
                start_ln,
                "BLOCK 4 (Audit Frame)",
                matches!(kind, MetadataFileKind::Frame | MetadataFileKind::Tablet),
                rules,
            );
        } else if kind == MetadataFileKind::Adoc {
            if let Some((start_ln, end_ln)) = find_open_border_adoc_span(
                &lines,
                b4_line,
                b5_line,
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
                    "BLOCK 4 (Audit Frame)",
                    rules.adoc_ceiling_cols,
                    max_cols,
                );
            } else {
                let lo = b4_line.saturating_sub(2);
                let hi = (b4_line + 1).min(lines.len()).min(b5_line.saturating_sub(1));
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
                        "Block 4 Open-Border Audit opens without closing `===...===` floor".into(),
                    ));
                }
            }
        } else if kind == MetadataFileKind::Md {
            if let Some((start_ln, end_ln)) = crate::core::find_open_border_md_span(
                &lines,
                b4_line,
                b5_line,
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
                        "BLOCK 4 (Audit Frame)",
                        rules.md_ceiling_cols,
                        rules.md_max_line_cols,
                    );
            } else if b4_line >= 1
                && b4_line <= lines.len()
                && crate::core::is_tagged_open_border_md_open(
                    lines[b4_line - 1],
                    rules.md_ceiling_cols,
                )
            {
                prof.has_140_frame = true;
                prof.is_open_border_doc = true;
                prof.frame_geometry_errors.push((
                    b4_line,
                    "Block 4 Open-Border Audit opens without closing HTML floor".into(),
                ));
            }
        }
    }

    for l in &lines[..b4_idx] {
        let lower = l.to_ascii_lowercase();
        if (lower.contains("@archetype") && lower.contains("skeleton"))
            || lower.contains("@audit_skeleton")
        {
            prof.has_skeleton_marker = true;
        }
        let clean_pre = strip_metadata_line_decor(l, rules.vault_cols);
        if prof.observed_block1_domain.is_none() && clean_pre.contains("@tags") {
            for tok in clean_pre.split_whitespace() {
                if let Some(rest) = tok.strip_prefix("domain:") {
                    let dom = rest
                        .trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                        .to_ascii_lowercase();
                    if !dom.is_empty() {
                        prof.observed_block1_domain = Some(dom);
                        break;
                    }
                }
            }
        }
        if prof.observed_body_subsystems.is_none() && clean_pre.contains("@body_contract") {
            for part in clean_pre.split(['|', ' ', '\t']) {
                if let Some(raw_n) = part.trim().strip_prefix("subsystems=") {
                    let digits = raw_n.trim_matches(|c: char| !c.is_ascii_digit());
                    if let Ok(n) = digits.parse::<usize>() {
                        prof.observed_body_subsystems = Some(n);
                        break;
                    }
                }
            }
        }
    }

    let cargo_strict =
        kind == MetadataFileKind::Toml && path.is_some_and(is_cargo_strict_toml_path);
    let cmake_module = (kind == MetadataFileKind::Cmake)
        .then(|| path.map(is_cmake_module_path))
        .flatten();
    let block_slice = &lines[b4_idx..block5_idx.min(lines.len())];
    let (h_subs, h_grps, h_errs) = audit_subsection_group_hierarchy('A', block_slice, b4_line);
    prof.hierarchy_subsections_found = h_subs;
    prof.groups_found = h_grps;
    prof.frame_geometry_errors.extend(h_errs);
    scan_block4_slice(
        block_slice,
        b4_line,
        path,
        kind,
        cargo_strict,
        rules,
        &mut prof,
    );
    verify_audit_contract_consistency(
        block_slice,
        path,
        kind,
        cargo_strict,
        cmake_module,
        rules,
        &mut prof,
    );
    prof
}

fn detect_audit_doc_triad_marker(clean: &str) -> Option<u8> {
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

fn detect_audit_subsection_decl(raw_line: &str, clean: &str) -> Option<(usize, usize)> {
    if raw_line.contains("DOC:")
        || raw_line.contains("For Everyday")
        || raw_line.contains("For Intermediate")
        || raw_line.contains("For Senior")
        || raw_line.contains("For Systems")
        || raw_line.contains("For Verifiers")
        || raw_line.contains("@audit_contract")
        || clean.contains("BLOCK 4:")
        || clean.contains("Level 2 ")
    {
        return None;
    }
    let body = clean.trim_start_matches('|').trim_start();
    let rt = raw_line.trim_start();
    let is_explicit = body.starts_with("---[")
        || body.starts_with("--- ")
        || body.starts_with("A.")
        || rt.starts_with("# ---[")
        || rt.starts_with("# A.")
        || rt.starts_with("// ---[")
        || rt.starts_with("// A.");
    if !is_explicit {
        return None;
    }
    let bytes = body.as_bytes();
    for i in 0..bytes.len().saturating_sub(4) {
        if bytes[i] == b'A' && bytes[i + 1] == b'.' {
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
            if k == j + 1 || k >= bytes.len() || bytes[k] != b':' {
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

fn strip_frame_chrome_for_t4(upper: &str) -> String {
    let mut s = upper.to_string();
    for pat in [
        "[Z:+1]",
        "[Z:-1]",
        "[Z:0]",
        "Z=+1",
        "Z=-1",
        "Z=0",
        "T4 INTERLOCK",
    ] {
        s = s.replace(pat, " ");
    }
    s
}

/// Scans Block 4 lines for `A.0 -> A.1..A.N` rooms, classes, Z-markers, V&V cues,
/// active code, CTest arity, `[dev-dependencies]`, leaks, and destructive ops.
fn scan_block4_slice(
    block_slice: &[&str],
    scan_start_ln: usize,
    path: Option<&Path>,
    kind: MetadataFileKind,
    cargo_strict: bool,
    rules: &RuleSet,
    prof: &mut AuditContractProfile,
) {
    let mut has_why = false;
    let mut has_everyday = false;
    let mut has_intermediate = false;
    let mut has_systems = false;
    let mut has_arrow = false;
    let mut flow_seen: BTreeSet<String> = BTreeSet::new();
    let mut has_verify_signal = false;
    let mut has_validate_signal = false;
    let mut has_clear = false;
    let mut has_catch = false;
    let mut has_throw = false;
    let mut has_tripwire = false;
    let mut has_bounds_line = false;
    let mut in_c_block_comment = false;
    let mut c_triad = CTriadFlags::default();
    let mut rust_st = RustBlock4State::default();
    let mut in_go_block_comment = false;
    let mut sec1_always_pass = false;
    let mut sec2_never_fail = false;
    let mut sec3_invariants = false;
    let mut sec3_assertions = false;
    let mut sec4_emergence = false;
    let mut has_dar = false;
    let mut has_proof_table = false;
    let mut has_proof_room = false;
    let mut has_ps_validity = false;
    let mut has_ps_soundness = false;
    let mut has_ps_verdict = false;
    let mut t4_tokens: BTreeSet<&'static str> = BTreeSet::new();

    let mut in_dev_deps = false;
    let mut cmake_foreach_stack: Vec<usize> = Vec::new();
    let mut cmake_add_tests: usize = 0;
    let mut last_room: usize = 0;
    let mut in_a0_box = false;
    let mut in_sanctuary_aside = false;
    let mut working_rooms: Vec<usize> = Vec::new();
    let mut sanctuary_rooms: BTreeSet<usize> = BTreeSet::new();
    let mut room_doc_flags: BTreeMap<usize, (bool, bool, bool)> = BTreeMap::new();
    let mut room_last_sub: BTreeMap<usize, usize> = BTreeMap::new();
    let mut room_sub_count: BTreeMap<usize, usize> = BTreeMap::new();
    let mut room_t4_cond: BTreeMap<usize, (bool, bool, bool, bool)> = BTreeMap::new();

    for (rel_idx, &raw_line) in block_slice.iter().enumerate() {
        let line_no = scan_start_ln + rel_idx;
        if kind == MetadataFileKind::Adoc && raw_line.trim() == "////" {
            last_room = 0;
            in_a0_box = false;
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
            in_a0_box = false;
        }
        if prof.has_140_frame && raw_line.ends_with("||                 ||") {
            prof.blank_gutter_lines.push(line_no);
        }
        let clean = strip_metadata_line_decor(raw_line, rules.vault_cols);
        if clean.contains("@audit_skeleton")
            || clean.to_ascii_lowercase().contains("archetype=skeleton")
        {
            prof.has_skeleton_marker = true;
        }
        if clean.contains("Sub-Assembly 4.") {
            prof.has_legacy_active_code = true;
        }
        if parse_audit_contract_directives(raw_line, &clean, &mut prof.declared_contract) {
            prof.has_legacy_split_directives = true;
        }

        for z in ["Z=+1", "Z=0", "Z=-1"] {
            if (raw_line.contains(z) || contains_z_compact(raw_line, z))
                && !prof.z_markers_found.iter().any(|x| x == z)
            {
                prof.z_markers_found.push(z.to_string());
            }
        }

        if prof.is_open_border_doc {
            if is_open_seam && raw_line.contains("P.0:") {
                prof.has_qa_map = true;
                in_a0_box = true;
            } else if !in_a0_box
                && is_open_seam
                && let Some(p_pos) = raw_line.find("[ P.")
                && let Some(colon_rel) = raw_line[p_pos + 4..].find(':')
                && let Ok(n) = raw_line[p_pos + 4..p_pos + 4 + colon_rel].trim().parse::<usize>()
                && n >= 1
            {
                let tag = format!("P.{n}");
                if !prof.rooms_found.contains(&tag) {
                    prof.rooms_found.push(tag.clone());
                }
                if !prof.room_numbers.contains(&n) {
                    prof.room_numbers.push(n);
                }
                if n < last_room {
                    prof.frame_geometry_errors.push((
                        line_no,
                        format!("Out-of-order Block 4 chambers: P.{last_room} before {tag}"),
                    ));
                } else {
                    last_room = n;
                }
                prof.has_content = true;
            }
        } else {
            detect_qa_room_and_markers(&clean, line_no, &mut last_room, &mut in_a0_box, prof);
        }
        if !in_a0_box {
            if let Some((n, cls)) = detect_qa_room_decl(&clean) {
                let is_sanctuary = clean.trim_start().starts_with("+ -")
                    || cls.as_deref() == Some("WHY");
                if is_sanctuary {
                    sanctuary_rooms.insert(n);
                    working_rooms.retain(|&w| w != n);
                    in_sanctuary_aside = true;
                } else {
                    in_sanctuary_aside = false;
                    if !sanctuary_rooms.contains(&n) && !working_rooms.contains(&n) {
                        working_rooms.push(n);
                    }
                }
            } else if clean.trim_start().starts_with("+ - [")
                || clean.to_ascii_uppercase().contains("Z=-1 SANCTUARY")
            {
                if last_room > 0
                    && !sanctuary_rooms.contains(&last_room)
                    && clean.trim_start().starts_with("+ - [ DOC:")
                {
                    prof.has_detached_doc_subbox = true;
                }
                in_sanctuary_aside = true;
            }

            if let Some((sec, sub_idx)) = detect_audit_subsection_decl(raw_line, &clean) {
                prof.subsections_found.push((sec, sub_idx));
                if last_room > 0 && sec == last_room {
                    let prev_sub = room_last_sub.get(&sec).copied().unwrap_or(0);
                    if sub_idx > prev_sub {
                        room_last_sub.insert(sec, sub_idx);
                        *room_sub_count.entry(sec).or_insert(0) += 1;
                    }
                }
            }

            if !in_sanctuary_aside
                && last_room > 0
                && !sanctuary_rooms.contains(&last_room)
                && let Some(slot) = detect_audit_doc_triad_marker(&clean)
            {
                let entry = room_doc_flags
                    .entry(last_room)
                    .or_insert((false, false, false));
                match slot {
                    0 => entry.0 = true,
                    1 => entry.1 = true,
                    2 => entry.2 = true,
                    _ => {}
                }
            }
        }

        let upper = clean.to_ascii_uppercase();
        if !in_a0_box
            && !in_sanctuary_aside
            && (1..=4).contains(&last_room)
            && upper.contains("T4_COND")
        {
            let cond = room_t4_cond
                .entry(last_room)
                .or_insert((false, false, false, false));
            if upper.contains("PROCEED") || upper.contains("+1") {
                cond.0 = true;
            }
            if upper.contains("AWAIT") || upper.contains("0=") || upper.contains("0:") {
                cond.1 = true;
            }
            if upper.contains("ROLLBACK") || upper.contains("-1") {
                cond.2 = true;
            }
            if upper.contains("HALT") || upper.contains("NULL") {
                cond.3 = true;
            }
        }
        let is_contract_directive = clean
            .trim_start_matches('|')
            .trim_start()
            .starts_with("@audit_")
            || raw_line.trim_start().starts_with("# @audit_")
            || raw_line.trim_start().starts_with("// @audit_")
            || raw_line.trim_start().starts_with(": @audit_");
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
            || upper.contains("FOR SENIOR")
            || upper.contains("CPI-SI")
            || upper.contains("ARCHITECT")
            || upper.contains("VERIFIER")
            || upper.contains("EXPERT")
            || upper.contains("ENGINEER")
        {
            has_systems = true;
        }
        if !is_contract_directive {
            if upper.contains("VERIF") {
                has_verify_signal = true;
            }
            if upper.contains("VALID") {
                has_validate_signal = true;
            }
            if upper.contains("ALWAYS PASS") || upper.contains("ALWAYS_PASS") {
                sec1_always_pass = true;
            }
            if upper.contains("NEVER FAIL") || upper.contains("NEVER_FAIL") {
                sec2_never_fail = true;
            }
            if upper.contains("INVARIANT") {
                sec3_invariants = true;
            }
            if upper.contains("ASSERTION")
                || upper.contains("LIVE RELATION")
                || upper.contains("[ASSERT]")
            {
                sec3_assertions = true;
            }
            if upper.contains("EMERGENCE") {
                sec4_emergence = true;
            }
            if upper.contains("[AUDIT.DAR]")
                || upper.contains("[PACKAGE.METADATA.AUDIT.DAR]")
                || upper.contains("DAR_MAP")
                || upper.contains("DAR FAULT")
                || ((upper.contains("SEC=") || upper.contains("SECTION="))
                    && upper.contains("TARGET="))
            {
                has_dar = true;
            }
            if upper.contains("[AUDIT.PROOF_SHEET]")
                || upper.contains("[PACKAGE.METADATA.AUDIT.PROOF_SHEET]")
            {
                has_proof_table = true;
            }
            if upper.contains("[PROOF]") {
                has_proof_room = true;
            }
            if upper.contains("VALIDITY") {
                has_ps_validity = true;
            }
            if upper.contains("SOUNDNESS") {
                has_ps_soundness = true;
            }
            if upper.contains("T4_VERDICT") {
                has_ps_verdict = true;
            }
            if !clean.starts_with("+---") {
                if upper.contains("CLEAR") {
                    has_clear = true;
                }
                if upper.contains("CATCH") {
                    has_catch = true;
                }
                if upper.contains("THROW") {
                    has_throw = true;
                }
                if upper.contains("TRIPWIRE") {
                    has_tripwire = true;
                }
            }
        }
        if clean.contains("-->") || upper.contains("GATE") || upper.contains("HANDOFF") {
            has_arrow = true;
        }
        for marker in &rules.audit_flow_markers {
            if upper.contains(&marker.to_ascii_uppercase()) {
                flow_seen.insert(marker.clone());
            }
        }
        if kind == MetadataFileKind::Toml {
            if !is_contract_directive
                && !(is_block_banner_line(raw_line, "BLOCK 4:")
                    || clean.starts_with("Level 2 "))
            {
                let sig_upper = strip_frame_chrome_for_t4(&upper);
                for tok in ["+1", "-1", "NULL", "TRIPWIRE"] {
                    if sig_upper.contains(tok) {
                        t4_tokens.insert(tok);
                    }
                }
                if sig_upper.contains(" 0")
                    || sig_upper.contains("|0")
                    || sig_upper.contains("[0")
                    || sig_upper.contains("(0")
                    || sig_upper.contains("0:")
                {
                    t4_tokens.insert("0");
                }
            }
        } else {
            for tok in ["+1", "-1", "NULL", "T4"] {
                if upper.contains(tok) {
                    t4_tokens.insert(tok);
                }
            }
            if upper.contains(" 0")
                || upper.contains("|0")
                || upper.contains("[0")
                || upper.contains("(0")
            {
                t4_tokens.insert("0");
            }
        }

        if kind == MetadataFileKind::C {
            inspect_c_block4_line(
                raw_line,
                line_no,
                path,
                rules,
                &mut in_c_block_comment,
                &mut has_bounds_line,
                &mut c_triad,
                prof,
            );
        } else if kind == MetadataFileKind::Rust {
            inspect_rust_block4_line(raw_line, &mut rust_st, &mut has_bounds_line, prof);
        } else if kind == MetadataFileKind::Go {
            inspect_go_block4_line(
                raw_line,
                &mut in_go_block_comment,
                &mut has_bounds_line,
                prof,
            );
        } else if kind == MetadataFileKind::Makefile {
            let low_mk = raw_line.to_ascii_lowercase();
            if low_mk.contains("parity")
                || low_mk.contains("checked=")
                || low_mk.contains("143-col")
                || low_mk.contains("bounds")
            {
                has_bounds_line = true;
            }
        }

        if kind == MetadataFileKind::Frame
            && let Some(rest) = raw_line.trim().strip_prefix("+==[")
            && let Some(end) = rest.find(']')
        {
            let sec_low = rest[..end].trim().to_ascii_lowercase();
            if sec_low == "audit.assertions" {
                sec3_assertions = true;
            } else if sec_low == "audit.dar" {
                has_dar = true;
            } else if sec_low == "audit.proof_sheet" {
                has_proof_table = true;
            }
        }

        let Some(active) = extract_active_code_line(raw_line, kind) else {
            continue;
        };
        if active.is_empty() {
            continue;
        }
        prof.has_content = true;
        if !prof.has_140_frame
            && !active.starts_with("assert")
            && !active.starts_with("fn ")
            && !active.starts_with("func ")
        {
            prof.has_legacy_active_code = true;
        }

        let active_low = active.to_ascii_lowercase();
        if line_has_bounds_signal(&active_low) {
            has_bounds_line = true;
        }
        let is_destructive = if matches!(
            kind,
            MetadataFileKind::Rust | MetadataFileKind::C | MetadataFileKind::Go
        ) {
            let scoped_tmp = active_low.contains("&tmp")
                || active_low.contains("&dir")
                || active_low.contains("self.path")
                || active_low.contains("alias")
                || active_low.contains("temp");
            (active_low.contains("remove_dir_all(") && !scoped_tmp)
                || (active_low.contains("os.removeall(") && !scoped_tmp)
                || active_low.contains("system(")
        } else {
            active_low.contains("rm -rf") || active_low.contains("file(remove")
        };
        if is_destructive {
            prof.has_destructive_ops = true;
        }
        if active_low.contains("t4_halt_conditions") {
            prof.has_t4_tripwires = true;
        }

        if has_block_leak_token(&active_low, kind) {
            prof.has_block_leakage = true;
        }
        if matches!(kind, MetadataFileKind::Toml | MetadataFileKind::Slate) {
            let norm: String = active_low
                .trim()
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect();
            let is_table_hdr = norm.starts_with('[') && norm.ends_with(']') && !norm.contains('=');
            let sec_clean = if is_table_hdr {
                norm.trim_matches(|c| c == '[' || c == ']')
            } else {
                ""
            };
            if kind == MetadataFileKind::Toml && is_table_hdr && !sec_clean.is_empty() {
                prof.observed_active_toml_tables
                    .push((line_no, sec_clean.to_string()));
            }
            if cargo_strict
                && kind == MetadataFileKind::Toml
                && (sec_clean == "audit" || sec_clean.starts_with("audit."))
            {
                prof.cargo_audit_forbidden_tables.push((
                    line_no,
                    "Cargo-strict Block 4 forbids root [audit.*] tables; use \
                     [package.metadata.audit*] or [dev-dependencies]"
                        .to_string(),
                ));
            }
            if sec_clean == "package.metadata.audit"
                || sec_clean.starts_with("package.metadata.audit.")
            {
                prof.has_pkg_audit_table = true;
            }
            if sec_clean == "audit.assertions" || sec_clean == "package.metadata.audit.assertions"
            {
                sec3_assertions = true;
            }
            if sec_clean == "audit.dar" || sec_clean == "package.metadata.audit.dar" {
                has_dar = true;
            }
            if sec_clean == "audit.proof_sheet"
                || sec_clean == "package.metadata.audit.proof_sheet"
            {
                has_proof_table = true;
            }
        }

        scan_dev_deps_and_ctest(
            active,
            &active_low,
            kind,
            &mut in_dev_deps,
            &mut cmake_foreach_stack,
            &mut cmake_add_tests,
            prof,
        );
    }

    for r in working_rooms {
        if sanctuary_rooms.contains(&r) {
            continue;
        }
        if room_doc_flags.get(&r).copied() != Some((true, true, true)) {
            prof.working_rooms_missing_doc.push(r);
        }
        let is_proof_or_why = matches!(
            prof.room_classes.get(&r).and_then(|c| c.as_deref()),
            Some("PROOF" | "WHY")
        );
        if r <= 4 && !is_proof_or_why && room_sub_count.get(&r).copied().unwrap_or(0) == 0 {
            prof.working_rooms_missing_subsections.push(r);
        }
    }
    for r in 1usize..=4 {
        if room_t4_cond.get(&r).copied() == Some((true, true, true, true)) {
            prof.rooms_with_t4_conditions.push(r);
        }
    }

    if cmake_add_tests > 0 {
        prof.observed_ctest_targets = Some(cmake_add_tests);
    }
    prof.has_qa_class_tags = prof.qa_index_rooms.iter().any(|(_, c)| c.is_some());
    if prof.has_140_frame && prof.has_qa_class_tags && kind != MetadataFileKind::Adoc {
        verify_a0_room_contract(scan_start_ln, prof);
    }
    if prof.observed_c_static_asserts > 0 || prof.observed_rust_const_asserts > 0 {
        has_verify_signal = true;
    }
    if prof.observed_c_self_audit
        || prof.observed_rust_self_audit
        || prof.observed_rust_unit_tests > 0
        || prof.observed_go_self_audit
        || prof.observed_go_unit_tests > 0
    {
        has_validate_signal = true;
    }
    prof.has_dual_audience = has_why && has_everyday && has_systems;
    prof.has_tri_audience = has_why && has_everyday && has_intermediate && has_systems;
    prof.has_flow_gate =
        has_arrow && rules.audit_flow_markers.iter().all(|m| flow_seen.contains(m));
    prof.has_v_and_v_separation = has_verify_signal && has_validate_signal;
    prof.observed_signal_triad = has_catch && has_throw && has_tripwire;
    prof.observed_c_triad_code = c_triad.has_catch && c_triad.has_throw && c_triad.has_tripwire;
    prof.observed_signal_quad = has_clear && prof.observed_signal_triad;
    prof.observed_c_quad_code = c_triad.has_clear && prof.observed_c_triad_code;
    prof.observed_bounds_checked = prof.observed_c_static_asserts > 0
        || prof.observed_rust_const_asserts > 0
        || prof.cmake_expected_total.is_some()
        || has_bounds_line;
    prof.observed_rust_four_sections = sec1_always_pass
        && sec2_never_fail
        && (sec3_invariants || sec3_assertions)
        && sec4_emergence;
    prof.observed_four_proof_sections =
        sec1_always_pass && sec2_never_fail && sec3_assertions && sec4_emergence;
    prof.observed_live_assertions = sec3_assertions;
    prof.observed_dar_table = has_dar;
    prof.observed_proof_sheet = has_proof_table
        || (has_proof_room && has_ps_validity && has_ps_soundness && has_ps_verdict);
    if !prof.has_t4_tripwires {
        let third_tok = if kind == MetadataFileKind::Toml {
            t4_tokens.contains("NULL") || t4_tokens.contains("TRIPWIRE")
        } else {
            t4_tokens.contains("NULL") || t4_tokens.contains("T4")
        };
        prof.has_t4_tripwires =
            t4_tokens.contains("+1") && t4_tokens.contains("-1") && third_tok;
    }
    if !prof.rooms_found.is_empty() {
        prof.has_content = true;
    }
}

/// Returns `true` when an active Block 4 line checks min/max/parity/sizeof bounds.
fn line_has_bounds_signal(active_low: &str) -> bool {
    active_low.contains("expected_")
        || active_low.contains("sizeof(")
        || active_low.contains(">=")
        || active_low.contains("<=")
        || active_low.contains("min_")
        || active_low.contains("max_")
        || active_low.contains("_min")
        || active_low.contains("_max")
        || active_low.contains("floor")
        || active_low.contains("ceiling")
        || active_low.contains("bounds")
}

#[derive(Default)]
struct CTriadFlags {
    has_clear: bool,
    has_catch: bool,
    has_throw: bool,
    has_tripwire: bool,
}

/// Inspects a C/C++ Block 4 line for Block 5 leakage (`main`, echo), heap/includes,
/// static pins, bounds checks, `_self_audit` / `PREFLIGHT_OK`, and Catch/Throw/Tripwire.
#[allow(clippy::too_many_arguments)]
fn inspect_c_block4_line(
    raw_line: &str,
    line_no: usize,
    path: Option<&Path>,
    rules: &RuleSet,
    in_c_block_comment: &mut bool,
    has_bounds_line: &mut bool,
    c_triad: &mut CTriadFlags,
    prof: &mut AuditContractProfile,
) {
    if raw_line.contains("@scripture_web_echo") || raw_line.contains("@scripture_third_key") {
        prof.has_block_leakage = true;
    }
    let code = strip_c_comments_on_line(raw_line, in_c_block_comment);
    let active = code.trim();
    if active.is_empty() {
        return;
    }
    prof.has_content = true;
    if line_has_bounds_signal(&active.to_ascii_lowercase()) {
        *has_bounds_line = true;
    }
    if active.starts_with("#include")
        && rules
            .forbidden_includes
            .iter()
            .any(|inc| active.contains(inc.as_str()))
    {
        prof.has_block_leakage = true;
    }
    if has_c_call_token(active, "main") {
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
    if is_cpp_ext {
        for kw in ["throw", "try", "catch"] {
            if has_standalone_c_ident(active, kw) {
                prof.cpp_forbidden_errors.push((
                    line_no,
                    format!(
                        "C++ exception keyword `{kw}` forbidden under -fno-exceptions Block 4"
                    ),
                ));
            }
        }
        for kw in ["dynamic_cast", "typeid"] {
            if has_standalone_c_ident(active, kw) {
                prof.cpp_forbidden_errors.push((
                    line_no,
                    format!("C++ RTTI operator `{kw}` forbidden under -fno-rtti Block 4"),
                ));
            }
        }
    }
    if has_c_call_token(active, "OMNI_STATIC_ASSERT")
        || has_c_call_token(active, "OMNI_TRIPWIRE")
        || has_c_call_token(active, "static_assert")
        || has_c_call_token(active, "_Static_assert")
    {
        prof.observed_c_static_asserts += 1;
    }
    if has_c_call_token(active, "OMNI_CLEAR_IF")
        || has_c_call_token(active, "OMNI_CLEAR")
        || (is_cpp_ext && active.contains("Status::kProceed"))
    {
        c_triad.has_clear = true;
    }
    if has_c_call_token(active, "OMNI_CATCH_OR")
        || has_c_call_token(active, "OMNI_CATCH")
        || (is_cpp_ext
            && (active.contains("Status::kAwait") || active.contains("Status::kProceed")))
    {
        c_triad.has_catch = true;
    }
    if has_c_call_token(active, "OMNI_THROW_IF")
        || has_c_call_token(active, "OMNI_THROW")
        || (is_cpp_ext && active.contains("Status::kRollback"))
    {
        c_triad.has_throw = true;
    }
    if has_c_call_token(active, "OMNI_TRIPWIRE")
        || has_c_call_token(active, "OMNI_TRIPWIRE_GATE")
        || (is_cpp_ext && active.contains("Status::kHalt"))
    {
        c_triad.has_tripwire = true;
    }
    if active.contains("_self_audit")
        || has_c_call_token(active, "self_audit")
        || active.contains("PREFLIGHT_OK")
    {
        prof.observed_c_self_audit = true;
    }
    if has_standalone_c_ident(active, "NULL") {
        prof.observed_c_raw_null = true;
    }
}

#[derive(Default)]
struct RustBlock4State {
    block_depth: usize,
    pending_cfg_test: bool,
    test_brace_depth: usize,
}

/// Inspects a Rust Block 4 line for Block 5 leakage (`fn main`, echo), non-test
/// heap allocations, `const _: () = assert!` pins, `_self_audit(`, and `#[test]`.
fn inspect_rust_block4_line(
    raw_line: &str,
    st: &mut RustBlock4State,
    has_bounds_line: &mut bool,
    prof: &mut AuditContractProfile,
) {
    let in_test_scope = st.test_brace_depth > 0 || st.pending_cfg_test;
    let trimmed_raw = raw_line.trim_start();
    let is_comment_line = trimmed_raw.starts_with("//")
        || trimmed_raw.starts_with("/*")
        || st.block_depth > 0;
    if !in_test_scope
        && is_comment_line
        && (raw_line.contains("@scripture_web_echo") || raw_line.contains("@scripture_third_key"))
    {
        prof.has_block_leakage = true;
    }
    let code = strip_rust_comments_on_line(raw_line, &mut st.block_depth);
    let active = code.trim();
    if active.is_empty() {
        return;
    }
    prof.has_content = true;
    if line_has_bounds_signal(&active.to_ascii_lowercase()) {
        *has_bounds_line = true;
    }

    let in_test = st.test_brace_depth > 0 || st.pending_cfg_test || active.contains("#[cfg(test)]");
    if st.pending_cfg_test || st.test_brace_depth > 0 || active.contains("#[cfg(test)]") {
        if active.contains("#[cfg(test)]") && st.test_brace_depth == 0 {
            st.pending_cfg_test = true;
        }
        let mut in_str = false;
        let bytes = code.as_bytes();
        let mut i = 0usize;
        while i < bytes.len() {
            let b = bytes[i];
            if b == b'"' && (i == 0 || bytes[i - 1] != b'\\') {
                in_str = !in_str;
            } else if !in_str {
                if b == b'{' {
                    st.test_brace_depth += 1;
                    st.pending_cfg_test = false;
                } else if b == b'}' && st.test_brace_depth > 0 {
                    st.test_brace_depth -= 1;
                } else if b == b';' && st.pending_cfg_test && st.test_brace_depth == 0 {
                    st.pending_cfg_test = false;
                }
            }
            i += 1;
        }
    }

    if !in_test && (active.starts_with("fn main(") || active.contains(" fn main(")) {
        prof.has_block_leakage = true;
    }
    if !in_test && has_rust_heap_alloc(active) {
        prof.observed_has_heap_alloc = true;
    }
    if active.contains("const _: () = assert!(") {
        prof.observed_rust_const_asserts += 1;
    }
    if active.contains("fn ") && active.contains("_self_audit(") {
        prof.observed_rust_self_audit = true;
    }
    if active.contains("#[test]") {
        prof.observed_rust_unit_tests += 1;
    }
}

/// Inspects a Go Block 4 line for Block 5 leakage (`func main`, echo), bounds checks,
/// `Preflight*`/`SelfAudit(` probes, and `func Test*` functions.
fn inspect_go_block4_line(
    raw_line: &str,
    in_go_block_comment: &mut bool,
    has_bounds_line: &mut bool,
    prof: &mut AuditContractProfile,
) {
    let trimmed_raw = raw_line.trim_start();
    let is_comment = trimmed_raw.starts_with("//")
        || trimmed_raw.starts_with("/*")
        || *in_go_block_comment;
    if is_comment
        && (raw_line.contains("@scripture_web_echo") || raw_line.contains("@scripture_third_key"))
    {
        prof.has_block_leakage = true;
    }
    let code = strip_c_comments_on_line(raw_line, in_go_block_comment);
    let active = code.trim();
    if active.is_empty() {
        return;
    }
    prof.has_content = true;
    if line_has_bounds_signal(&active.to_ascii_lowercase()) {
        *has_bounds_line = true;
    }
    if active.starts_with("func main(") || active.contains(" func main(") {
        prof.has_block_leakage = true;
    }
    if active.starts_with("func ")
        && (active.contains("Preflight") || active.contains("SelfAudit("))
    {
        prof.observed_go_self_audit = true;
    }
    if active.starts_with("func Test") || active.starts_with("func Benchmark") {
        prof.observed_go_unit_tests += 1;
    }
}

/// Parses `@audit_contract` / `@audit_contract+` and legacy `@audit_layers` /
/// `@audit_guarantees` directives into `out`. Returns `true` when legacy split
/// directives were matched so the classifier marks upgrade debt accurately.
fn parse_audit_contract_directives(
    raw_line: &str,
    clean: &str,
    out: &mut BTreeMap<String, String>,
) -> bool {
    let trimmed = raw_line
        .trim()
        .strip_suffix("-->")
        .unwrap_or(raw_line.trim())
        .trim();
    let html = trimmed.strip_prefix("<!-- ").unwrap_or("");
    let canonical = clean
        .strip_prefix("@audit_contract+")
        .or_else(|| clean.strip_prefix("@audit_contract"))
        .or_else(|| trimmed.strip_prefix("# @audit_contract+"))
        .or_else(|| trimmed.strip_prefix("# @audit_contract"))
        .or_else(|| trimmed.strip_prefix("// @audit_contract+"))
        .or_else(|| trimmed.strip_prefix("// @audit_contract"))
        .or_else(|| trimmed.strip_prefix(": @audit_contract+"))
        .or_else(|| trimmed.strip_prefix(": @audit_contract"))
        .or_else(|| trimmed.strip_prefix("// :audit-contract:"))
        .or_else(|| html.strip_prefix(":audit-contract:"))
        .or_else(|| html.strip_prefix("@audit_contract:"));

    let (is_legacy_split, payload) = if let Some(rest) = canonical {
        (false, Some(rest))
    } else {
        let legacy = clean
            .strip_prefix("@audit_layers")
            .or_else(|| clean.strip_prefix("@audit_guarantees"))
            .or_else(|| trimmed.strip_prefix("# @audit_layers"))
            .or_else(|| trimmed.strip_prefix("# @audit_guarantees"))
            .or_else(|| trimmed.strip_prefix("// @audit_layers"))
            .or_else(|| trimmed.strip_prefix("// @audit_guarantees"))
            .or_else(|| trimmed.strip_prefix(": @audit_layers"))
            .or_else(|| trimmed.strip_prefix(": @audit_guarantees"));
        (legacy.is_some(), legacy)
    };

    let Some(rest) = payload else {
        return false;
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
    is_legacy_split
}

fn extract_audit_room_class(clean: &str) -> Option<String> {
    let upper = clean.to_ascii_uppercase();
    if upper.contains("[VERIFY]") {
        Some("VERIFY".to_string())
    } else if upper.contains("[VALIDATE]") {
        Some("VALIDATE".to_string())
    } else if upper.contains("[ASSERT]") {
        Some("ASSERT".to_string())
    } else if upper.contains("[TRIAD]") {
        Some("TRIAD".to_string())
    } else if upper.contains("[EMERGE]") {
        Some("EMERGE".to_string())
    } else if upper.contains("[PROOF]") {
        Some("PROOF".to_string())
    } else if upper.contains("[WHY]") || clean.to_ascii_lowercase().contains("{circle}") {
        Some("WHY".to_string())
    } else {
        None
    }
}

fn extract_a_number_spans(s: &str, accept_brackets: bool) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    let bytes = s.as_bytes();
    let mut i = 0usize;
    while i + 2 < bytes.len() {
        if bytes[i] == b'A' && bytes[i + 1] == b'.' {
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
                    && !out.iter().any(|&(_, existing)| existing == n)
                {
                    out.push((i, n));
                }
            }
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

fn extract_a_numbers(s: &str, accept_brackets: bool) -> Vec<usize> {
    extract_a_number_spans(s, accept_brackets)
        .into_iter()
        .map(|(_, n)| n)
        .collect()
}

fn detect_qa_room_decl(clean: &str) -> Option<(usize, Option<String>)> {
    if clean.contains("BLOCK 4:") || clean.contains("Level 2 ") {
        return None;
    }
    let nums = extract_a_numbers(clean, false);
    nums.first().map(|&n| (n, extract_audit_room_class(clean)))
}

fn is_a0_header_line(clean: &str) -> bool {
    !clean.contains("BLOCK 4:")
        && !clean.contains("Level 2 ")
        && (clean.contains("A.0:") || clean.contains("[A.0]") || clean.contains("(A.0)"))
}

fn is_a0_closing_boundary(clean: &str) -> bool {
    clean.starts_with("+===")
        || ((clean.starts_with("+---") || clean.starts_with("+-")) && !clean.contains('['))
}

fn verify_a0_room_contract(scan_start_ln: usize, prof: &mut AuditContractProfile) {
    let mut prev_a0 = 0usize;
    for (idx, (n, decl_class)) in prof.qa_index_rooms.iter().enumerate() {
        if idx > 0 && *n <= prev_a0 {
            prof.frame_geometry_errors.push((
                scan_start_ln,
                format!("Block 4 A.0 QA index lists A.{n} out of order after A.{prev_a0}"),
            ));
        }
        prev_a0 = *n;

        if !prof.room_numbers.contains(n) {
            prof.frame_geometry_errors.push((
                scan_start_ln,
                format!("Block 4 A.0 QA index lists A.{n} with no matching A.{n} chamber below"),
            ));
            continue;
        }

        if let Some(dc) = decl_class
            && let Some(Some(rc)) = prof.room_classes.get(n)
            && dc != rc
        {
            prof.frame_geometry_errors.push((
                scan_start_ln,
                format!(
                    "Block 4 room A.{n} class mismatch: A.0 declares [{dc}] while A.{n} has [{rc}]"
                ),
            ));
        }
    }
}

/// Detects `A.0` QA Index and monotonic open-ended `A.1..A.N` room declarations.
fn detect_qa_room_and_markers(
    clean: &str,
    line_no: usize,
    last_room: &mut usize,
    in_a0_box: &mut bool,
    prof: &mut AuditContractProfile,
) {
    if clean.contains("QA INDEX") || clean.contains("QA MAP") {
        prof.has_qa_map = true;
    }
    if is_a0_header_line(clean) {
        prof.has_qa_map = true;
        *in_a0_box = true;
        return;
    }
    if *in_a0_box {
        if is_a0_closing_boundary(clean) || detect_qa_room_decl(clean).is_some() {
            *in_a0_box = false;
        } else if !clean
            .trim_start_matches('|')
            .trim_start()
            .starts_with("@audit_")
            && !clean.starts_with("For ")
        {
            let spans = extract_a_number_spans(clean, true);
            for (idx, &(pos, n)) in spans.iter().enumerate() {
                let end = spans
                    .get(idx + 1)
                    .map_or(clean.len(), |&(next_pos, _)| next_pos);
                let class_tag = extract_audit_room_class(&clean[pos..end]).or_else(|| {
                    (spans.len() == 1)
                        .then(|| extract_audit_room_class(clean))
                        .flatten()
                });
                if !prof.qa_index_rooms.iter().any(|(existing, _)| *existing == n) {
                    prof.qa_index_rooms.push((n, class_tag));
                }
            }
            return;
        } else {
            return;
        }
    }

    if let Some((n, class_tag)) = detect_qa_room_decl(clean) {
        let tag = format!("A.{n}");
        if !prof.rooms_found.iter().any(|r| r == &tag) {
            prof.rooms_found.push(tag.clone());
        }
        if !prof.room_numbers.contains(&n) {
            prof.room_numbers.push(n);
        }
        let entry = prof.room_classes.entry(n).or_insert(None);
        if entry.is_none() {
            *entry = class_tag;
        }
        if prof.has_140_frame && n < *last_room {
            prof.frame_geometry_errors.push((
                line_no,
                format!(
                    "Out-of-order Block 4 chambers: A.{} declared before {tag}",
                    *last_room
                ),
            ));
        } else {
            *last_room = n;
        }
    }
}

/// Extracts active code payload from a Block 4 line while ignoring pure comment/box
/// prose so explanatory examples do not trigger false-positive leakage or `rm -rf`.
fn extract_active_code_line(raw_line: &str, kind: MetadataFileKind) -> Option<&str> {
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

/// Checks if an active Block 4 line illegally redeclares Block 2, Block 3, or Block 5.
fn has_block_leak_token(active_low: &str, kind: MetadataFileKind) -> bool {
    let trimmed = active_low.trim();
    if matches!(kind, MetadataFileKind::Toml | MetadataFileKind::Slate) {
        let norm: String = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
        return norm.starts_with("[package]")
            || norm.starts_with("[dependencies]")
            || norm.starts_with("[features]")
            || norm.starts_with("[lib]")
            || norm.starts_with("[[layers]]")
            || norm.starts_with("[surfaces]")
            || norm.starts_with("[seams]")
            || norm.starts_with("[profile.")
            || norm.starts_with("[closing.")
            || norm.starts_with("[package.metadata.closing]")
            || norm.starts_with("[cmake.closing]")
            || norm.starts_with("[[closing.");
    }
    if kind == MetadataFileKind::Cmake {
        return trimmed.starts_with("project(")
            || trimmed.starts_with("add_library(")
            || trimmed.starts_with("function(");
    }
    false
}

/// Tracks `[dev-dependencies]` emptiness and CMake/Slate CTest target counts.
fn scan_dev_deps_and_ctest(
    active: &str,
    active_low: &str,
    kind: MetadataFileKind,
    in_dev_deps: &mut bool,
    cmake_foreach_stack: &mut Vec<usize>,
    cmake_add_tests: &mut usize,
    prof: &mut AuditContractProfile,
) {
    let trimmed = active_low.trim();
    if matches!(kind, MetadataFileKind::Toml | MetadataFileKind::Slate) {
        let norm: String = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
        if norm == "[dev-dependencies]" || norm == "[[dev-dependencies]]" {
            prof.dev_deps_declared = true;
            if !prof.dev_deps_empty && !*in_dev_deps {
                prof.dev_deps_empty = true;
            }
            *in_dev_deps = true;
            return;
        }
        if norm.starts_with('[') && norm.ends_with(']') {
            *in_dev_deps = false;
        } else if *in_dev_deps && trimmed.contains('=') {
            prof.dev_deps_empty = false;
        }
    }

    if kind == MetadataFileKind::Slate {
        let unwrapped = active
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .map_or(active, str::trim);
        for seg in unwrapped.split("::") {
            if let Some((lhs, rhs)) = seg.split_once(":=")
                && lhs.trim() == "ctest_total"
                && let Ok(n) = rhs.trim().trim_end_matches(']').trim().parse::<usize>()
            {
                prof.observed_ctest_targets = Some(n);
            }
        }
    } else if kind == MetadataFileKind::Cmake {
        if trimmed.starts_with("foreach(") {
            let arity = if let Some(idx) = trimmed.find(" items ") {
                let rest = trimmed[idx + " items ".len()..]
                    .trim_end_matches(')')
                    .trim();
                rest.split_whitespace().count().max(1)
            } else {
                1
            };
            cmake_foreach_stack.push(arity);
        } else if trimmed.starts_with("endforeach(") {
            cmake_foreach_stack.pop();
        } else if trimmed.starts_with("add_test(")
            || (trimmed.starts_with("omnicode_add_") && trimmed.contains("_probe("))
        {
            let product: usize = cmake_foreach_stack.iter().copied().product::<usize>().max(1);
            *cmake_add_tests += product;
        } else if trimmed.starts_with("include(")
            && (trimmed.contains("probe") || trimmed.contains("matrix"))
        {
            prof.cmake_delegates_probe_include = true;
        } else if trimmed.starts_with("if(not ")
            && let Some(idx) = trimmed.find(" equal ")
        {
            let lhs = trimmed["if(not ".len()..idx].trim();
            if lhs == "n"
                || lhs.contains("probe")
                || lhs.contains("test")
                || lhs.contains("total")
            {
                let rhs = trimmed[idx + " equal ".len()..]
                    .trim_end_matches(')')
                    .trim();
                if let Ok(n) = rhs.parse::<usize>() {
                    prof.cmake_expected_total = Some(n);
                }
            }
        }
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Live `@audit_contract` Honesty Cross-Check & Classifier
// -----------------------------------------------------------------------------

/// Verifies every declared `@audit_contract` promise against live Block 4 evidence
/// so fabricated contracts fail deterministically with clear diagnostics.
fn verify_audit_contract_consistency(
    block_slice: &[&str],
    path: Option<&Path>,
    kind: MetadataFileKind,
    cargo_strict: bool,
    cmake_module: Option<bool>,
    rules: &RuleSet,
    prof: &mut AuditContractProfile,
) {
    if prof.declared_contract.is_empty() {
        return;
    }

    if let Some(expected_n) = prof.cmake_expected_total
        && let Some(observed_n) = prof.observed_ctest_targets
        && expected_n != observed_n
    {
        prof.contradictions.push(format!(
            "CMakeLists.txt claims EQUAL {expected_n} probes while add_test loops emit {observed_n}"
        ));
    }

    let _ = block_slice;
    if kind == MetadataFileKind::Toml
        && path.is_some_and(is_cargo_config_toml_path)
        && !prof.observed_active_toml_tables.is_empty()
        && !prof
            .declared_contract
            .get("class")
            .is_some_and(|c| c == "cargo_audit.config")
    {
        let first = &prof.observed_active_toml_tables[0].1;
        prof.contradictions.push(format!(
            "Cargo workspace config Block 4 forbids active TOML table [{first}] \
             (keep Block 4 comment-framed [RESERVED])"
        ));
    }
    for (k, v) in &prof.declared_contract {
        if v.is_empty() {
            prof.contradictions
                .push(format!("@audit_contract key '{k}' has empty value"));
            continue;
        }
        match k.as_str() {
            "class" => {
                if kind == MetadataFileKind::Cmake {
                    const CMAKE_SUBS: &[&str] = &["orchestrator", "module"];
                    match crate::core::split_class_and_subclass(v) {
                        Err(msg) => prof.contradictions.push(format!("@audit_contract {msg}")),
                        Ok((root, sub)) => {
                            if !rules.audit_cmake_classes.iter().any(|c| c == root) {
                                prof.contradictions.push(format!(
                                    "@audit_contract declares unknown CMake class '{v}' \
                                     (allowed: {:?})",
                                    rules.audit_cmake_classes
                                ));
                            } else if root == "cmake_audit" {
                                if let Some(s) = sub {
                                    if !CMAKE_SUBS.contains(&s) {
                                        prof.contradictions.push(format!(
                                            "@audit_contract declares unknown CMake subclass '{s}' \
                                             (allowed: {CMAKE_SUBS:?})"
                                        ));
                                    } else if cmake_module == Some(true) && s != "module" {
                                        prof.contradictions.push(format!(
                                            "@audit_contract declares class={v} on CMake module \
                                             (*.cmake); expected class=cmake_audit.module or \
                                             legacy class=cmake_module"
                                        ));
                                    } else if cmake_module == Some(false) && s != "orchestrator" {
                                        prof.contradictions.push(format!(
                                            "@audit_contract declares class={v} on CMakeLists.txt; \
                                             expected class=cmake_audit.orchestrator or legacy \
                                             class=cmake_orchestrator"
                                        ));
                                    }
                                }
                            } else if sub.is_some() {
                                prof.contradictions.push(format!(
                                    "@audit_contract legacy class={v} cannot take subclass \
                                     (use class=cmake_audit.<orchestrator|module>)"
                                ));
                            } else if cmake_module == Some(true) && root != "cmake_module" {
                                prof.contradictions.push(format!(
                                    "@audit_contract declares class={v} on CMake module (*.cmake); \
                                     expected class=cmake_audit.module or legacy class=cmake_module"
                                ));
                            } else if cmake_module == Some(false) && root != "cmake_orchestrator" {
                                prof.contradictions.push(format!(
                                    "@audit_contract declares class={v} on CMakeLists.txt; \
                                     expected class=cmake_audit.orchestrator or legacy \
                                     class=cmake_orchestrator"
                                ));
                            }
                        }
                    }
                } else if kind == MetadataFileKind::Makefile {
                    let is_fwd_file = path
                        .and_then(|p| p.file_name())
                        .and_then(|s| s.to_str())
                        .is_some_and(|n| n.to_ascii_lowercase().contains("forwarder"));
                    match crate::core::split_class_and_subclass(v) {
                        Err(msg) => prof.contradictions.push(format!("@audit_contract {msg}")),
                        Ok((root, sub)) => {
                            if !rules.audit_makefile_classes.iter().any(|c| c == root) {
                                prof.contradictions.push(format!(
                                    "@audit_contract declares unknown Makefile class '{v}' \
                                     (expected makefile_audit.<hub|forwarder>)"
                                ));
                            } else if root == "makefile_audit" {
                                if let Some(s) = sub {
                                    if !rules.makefile_subclasses.iter().any(|c| c == s) {
                                        prof.contradictions.push(format!(
                                            "@audit_contract declares unknown Makefile subclass \
                                             '{s}' (allowed: {:?})",
                                            rules.makefile_subclasses
                                        ));
                                    } else if is_fwd_file && s != "forwarder" {
                                        prof.contradictions.push(format!(
                                            "@audit_contract class={v} conflicts with forwarder \
                                             template (expected class=makefile_audit.forwarder)"
                                        ));
                                    }
                                }
                            } else if sub.is_some() {
                                prof.contradictions.push(format!(
                                    "@audit_contract legacy class={v} cannot take subclass \
                                     (use makefile_audit.<hub|forwarder>)"
                                ));
                            }
                        }
                    }
                } else if kind == MetadataFileKind::C {
                    let ext_low = path
                        .and_then(|p| p.extension())
                        .and_then(|s| s.to_str())
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    let fname_low = path
                        .and_then(|p| p.file_name())
                        .and_then(|s| s.to_str())
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    let is_sub_orch_tmpl = fname_low.contains("_sub_orchestrator.");
                    match crate::core::split_class_and_subclass(v) {
                        Err(msg) => prof.contradictions.push(format!("@audit_contract {msg}")),
                        Ok((root, sub)) => {
                            if !rules.audit_c_classes.iter().any(|c| c == root) {
                                prof.contradictions.push(format!(
                                    "@audit_contract declares unknown C/C++ class '{v}' \
                                     (allowed: {:?})",
                                    rules.audit_c_classes
                                ));
                            } else if root == "c_audit" {
                                if matches!(ext_low.as_str(), "hpp" | "hh" | "cpp" | "cc" | "cxx") {
                                    prof.contradictions.push(format!(
                                        "@audit_contract class={v} conflicts with .{ext_low} file \
                                         (expected class=cpp_audit.<subclass>)"
                                    ));
                                } else if let Some(s) = sub {
                                    if !rules.c_subclasses.iter().any(|c| c == s) {
                                        prof.contradictions.push(format!(
                                            "@audit_contract declares unknown C subclass '{s}' \
                                             (allowed: {:?})",
                                            rules.c_subclasses
                                        ));
                                    } else if is_sub_orch_tmpl && s != "sub_orchestrator" {
                                        prof.contradictions.push(format!(
                                            "@audit_contract class={v} conflicts with \
                                             sub-orchestrator template (expected \
                                             class=c_audit.sub_orchestrator)"
                                        ));
                                    } else if ext_low == "h"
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
                                            "@audit_contract declares class={v} on .h file; \
                                             expected base|header|sub_orchestrator|\
                                             orchestrator|reader|abi"
                                        ));
                                    } else if ext_low == "c"
                                        && !matches!(s, "unit" | "entry" | "probe")
                                    {
                                        prof.contradictions.push(format!(
                                            "@audit_contract declares class={v} on .c file; \
                                             expected unit|entry|probe"
                                        ));
                                    }
                                }
                            } else if root == "cpp_audit" {
                                if matches!(ext_low.as_str(), "h" | "c") {
                                    prof.contradictions.push(format!(
                                        "@audit_contract class={v} conflicts with .{ext_low} file \
                                         (expected class=c_audit.<subclass>)"
                                    ));
                                } else if let Some(s) = sub {
                                    if !rules.c_subclasses.iter().any(|c| c == s) {
                                        prof.contradictions.push(format!(
                                            "@audit_contract declares unknown C++ subclass '{s}' \
                                             (allowed: {:?})",
                                            rules.c_subclasses
                                        ));
                                    } else if is_sub_orch_tmpl && s != "sub_orchestrator" {
                                        prof.contradictions.push(format!(
                                            "@audit_contract class={v} conflicts with \
                                             sub-orchestrator template (expected \
                                             class=cpp_audit.sub_orchestrator)"
                                        ));
                                    } else if matches!(ext_low.as_str(), "hpp" | "hh")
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
                                            "@audit_contract declares class={v} on .{ext_low} \
                                             file; expected base|header|sub_orchestrator|\
                                             orchestrator|reader|abi"
                                        ));
                                    } else if matches!(ext_low.as_str(), "cpp" | "cc" | "cxx")
                                        && !matches!(s, "unit" | "entry" | "probe")
                                    {
                                        prof.contradictions.push(format!(
                                            "@audit_contract declares class={v} on .{ext_low} \
                                             file; expected unit|entry|probe"
                                        ));
                                    }
                                }
                            } else if sub.is_some() {
                                prof.contradictions.push(format!(
                                    "@audit_contract legacy class={v} cannot take subclass \
                                     (use c_audit.<subclass> or cpp_audit.<subclass>)"
                                ));
                            } else if !ext_low.is_empty() {
                                let expected_ok = match ext_low.as_str() {
                                    "h" => matches!(root, "c_header" | "c_sub_orchestrator"),
                                    "c" => matches!(root, "c_unit" | "c_probe"),
                                    "hpp" | "hh" => {
                                        matches!(root, "cpp_header" | "cpp_sub_orchestrator")
                                    }
                                    "cpp" | "cc" | "cxx" => {
                                        matches!(root, "cpp_unit" | "cpp_probe")
                                    }
                                    _ => true,
                                };
                                if !expected_ok {
                                    prof.contradictions.push(format!(
                                        "@audit_contract declares class={v} on .{ext_low} file; \
                                         expected matching {ext_low} audit class"
                                    ));
                                }
                            }
                        }
                    }
                } else if kind == MetadataFileKind::Rust {
                    match crate::core::split_class_and_subclass(v) {
                        Err(msg) => prof.contradictions.push(format!("@audit_contract {msg}")),
                        Ok((root, sub)) => {
                            if !rules.audit_rust_classes.iter().any(|c| c == root) {
                                prof.contradictions.push(format!(
                                    "@audit_contract declares unknown Rust class '{v}' \
                                     (allowed: {:?})",
                                    rules.audit_rust_classes
                                ));
                            } else if root == "rust_audit" {
                                if let Some(s) = sub
                                    && !rules.rust_subclasses.iter().any(|c| c == s)
                                {
                                    prof.contradictions.push(format!(
                                        "@audit_contract declares unknown Rust subclass '{s}' \
                                         (allowed: {:?})",
                                        rules.rust_subclasses
                                    ));
                                }
                            } else if sub.is_some() {
                                prof.contradictions.push(format!(
                                    "@audit_contract legacy class={v} cannot take subclass \
                                     (use rust_audit.<subclass>)"
                                ));
                            }
                        }
                    }
                } else if kind == MetadataFileKind::Go {
                    match crate::core::split_class_and_subclass(v) {
                        Err(msg) => prof.contradictions.push(format!("@audit_contract {msg}")),
                        Ok((root, sub)) => {
                            if !rules.audit_go_classes.iter().any(|c| c == root) {
                                prof.contradictions.push(format!(
                                    "@audit_contract declares unknown Go class '{v}' \
                                     (allowed: {:?})",
                                    rules.audit_go_classes
                                ));
                            } else if root == "go_audit" {
                                if let Some(s) = sub
                                    && !rules.go_subclasses.iter().any(|c| c == s)
                                {
                                    prof.contradictions.push(format!(
                                        "@audit_contract declares unknown Go subclass '{s}' \
                                         (allowed: {:?})",
                                        rules.go_subclasses
                                    ));
                                }
                            } else if sub.is_some() {
                                prof.contradictions.push(format!(
                                    "@audit_contract legacy class={v} cannot take subclass \
                                     (use go_audit.<subclass>)"
                                ));
                            }
                        }
                    }
                } else if kind == MetadataFileKind::Slate {
                    let fname = path
                        .and_then(|p| p.file_name())
                        .and_then(|s| s.to_str())
                        .unwrap_or("");
                    match crate::core::split_class_and_subclass(v) {
                        Err(msg) => prof.contradictions.push(format!("@audit_contract {msg}")),
                        Ok((root, sub)) => {
                            if rules.audit_slate_classes.iter().any(|c| c == root) {
                                if let Some(s) = sub {
                                    if !rules.audit_slate_subclasses.iter().any(|c| c == s) {
                                        prof.contradictions.push(format!(
                                            "@audit_contract declares unknown Slate subclass \
                                             '{s}' (allowed: {:?})",
                                            rules.audit_slate_subclasses
                                        ));
                                    } else if fname.eq_ignore_ascii_case("cargo.slate")
                                        && s != "cargo_manifest"
                                    {
                                        prof.contradictions.push(format!(
                                            "@audit_contract class={v} conflicts with cargo.slate \
                                             (expected class=slate_audit.cargo_manifest)"
                                        ));
                                    } else if fname.eq_ignore_ascii_case("config.slate")
                                        && s != "cargo_config"
                                    {
                                        prof.contradictions.push(format!(
                                            "@audit_contract class={v} conflicts with \
                                             config.slate (expected class=slate_audit.cargo_config)"
                                        ));
                                    } else if fname.eq_ignore_ascii_case("cmake.slate")
                                        && s != "cmake"
                                    {
                                        prof.contradictions.push(format!(
                                            "@audit_contract class={v} conflicts with cmake.slate \
                                             (expected class=slate_audit.cmake)"
                                        ));
                                    }
                                }
                            } else if rules.audit_toml_classes.iter().any(|c| c == root) {
                                let allowed_subs = if root == "cargo_audit" {
                                    &rules.audit_cargo_subclasses
                                } else {
                                    &rules.audit_toml_subclasses
                                };
                                if let Some(s) = sub
                                    && !allowed_subs.iter().any(|c| c == s)
                                {
                                    prof.contradictions.push(format!(
                                        "@audit_contract declares unknown subclass '{s}' for \
                                         '{root}' (allowed: {allowed_subs:?})"
                                    ));
                                }
                            } else {
                                prof.contradictions.push(format!(
                                    "@audit_contract declares unknown Slate class '{v}' \
                                     (allowed: {:?} or {:?})",
                                    rules.audit_slate_classes, rules.audit_toml_classes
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
                    match crate::core::split_class_and_subclass(v) {
                        Err(msg) => prof.contradictions.push(format!("@audit_contract {msg}")),
                        Ok((root, sub)) => {
                            if root == "frame_audit" {
                                if let Some(s) = sub {
                                    if !FRAME_SUBS.contains(&s) {
                                        prof.contradictions.push(format!(
                                            "@audit_contract declares unknown Frame subclass \
                                             '{s}' (allowed: {FRAME_SUBS:?})"
                                        ));
                                    } else if fname.eq_ignore_ascii_case("track.frame")
                                        && s != "track"
                                    {
                                        prof.contradictions.push(format!(
                                            "@audit_contract class={v} conflicts with track.frame \
                                             (expected class=frame_audit.track)"
                                        ));
                                    }
                                }
                            } else {
                                prof.contradictions.push(format!(
                                    "@audit_contract declares unknown Frame class '{v}' \
                                     (expected frame_audit.<track|module|house>)"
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
                    match crate::core::split_class_and_subclass(v) {
                        Err(msg) => prof.contradictions.push(format!("@audit_contract {msg}")),
                        Ok((root, sub)) => {
                            if root == "tablet_audit" {
                                if let Some(s) = sub
                                    && !TABLET_SUBS.contains(&s)
                                {
                                    prof.contradictions.push(format!(
                                        "@audit_contract declares unknown Tablet subclass \
                                         '{s}' (allowed: {TABLET_SUBS:?})"
                                    ));
                                }
                            } else if root == "toml_audit" {
                                if let Some(s) = sub
                                    && !rules.audit_toml_subclasses.iter().any(|c| c == s)
                                {
                                    prof.contradictions.push(format!(
                                        "@audit_contract declares unknown legacy Tablet \
                                         subclass '{s}' (allowed: {:?})",
                                        rules.audit_toml_subclasses
                                    ));
                                }
                            } else {
                                prof.contradictions.push(format!(
                                    "@audit_contract declares unknown Tablet class '{v}' \
                                     (expected tablet_audit.<subclass>)"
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
                    match crate::core::split_class_and_subclass(v) {
                        Err(msg) => prof.contradictions.push(format!("@audit_contract {msg}")),
                        Ok((root, sub)) => {
                            if !rules.audit_toml_classes.iter().any(|c| c == root) {
                                prof.contradictions.push(format!(
                                    "@audit_contract declares unknown class '{v}' (allowed: {:?})",
                                    rules.audit_toml_classes
                                ));
                            } else if root == "toml_audit" {
                                if kind == MetadataFileKind::Toml && cargo_strict {
                                    prof.contradictions.push(format!(
                                        "@audit_contract declares class={v} on Cargo-strict \
                                         TOML; expected class=cargo_audit.{}",
                                        if cargo_config { "config" } else { "manifest" }
                                    ));
                                } else if let Some(s) = sub {
                                    if !rules.audit_toml_subclasses.iter().any(|c| c == s) {
                                        prof.contradictions.push(format!(
                                            "@audit_contract declares unknown TOML subclass '{s}' \
                                             (allowed: {:?})",
                                            rules.audit_toml_subclasses
                                        ));
                                    } else if fname.eq_ignore_ascii_case("track.toml")
                                        && s != "track"
                                    {
                                        prof.contradictions.push(format!(
                                            "@audit_contract class={v} conflicts with track.toml \
                                             (expected class=toml_audit.track)"
                                        ));
                                    } else if fname
                                        .eq_ignore_ascii_case("scripture_hash_ledger.toml")
                                        && s != "ledger"
                                    {
                                        prof.contradictions.push(format!(
                                            "@audit_contract class={v} conflicts with hash ledger \
                                             (expected class=toml_audit.ledger)"
                                        ));
                                    }
                                }
                            } else if root == "cargo_audit" {
                                if kind == MetadataFileKind::Toml
                                    && path.is_some()
                                    && !cargo_strict
                                {
                                    prof.contradictions.push(format!(
                                        "@audit_contract declares class={v} on non-Cargo TOML; \
                                         expected class=toml_audit"
                                    ));
                                } else if let Some(s) = sub {
                                    if !rules.audit_cargo_subclasses.iter().any(|c| c == s) {
                                        prof.contradictions.push(format!(
                                            "@audit_contract declares unknown Cargo subclass \
                                             '{s}' (allowed: {:?})",
                                            rules.audit_cargo_subclasses
                                        ));
                                    } else if cargo_manifest && s != "manifest" {
                                        prof.contradictions.push(format!(
                                            "@audit_contract class={v} conflicts with Cargo.toml \
                                             (expected class=cargo_audit.manifest)"
                                        ));
                                    } else if cargo_config && s != "config" {
                                        prof.contradictions.push(format!(
                                            "@audit_contract class={v} conflicts with \
                                             .cargo/config.toml (expected class=cargo_audit.config)"
                                        ));
                                    } else if kind == MetadataFileKind::Toml
                                        && s == "manifest"
                                        && !prof.dev_deps_declared
                                        && !prof.has_pkg_audit_table
                                    {
                                        prof.contradictions.push(
                                            "@audit_contract claims class=cargo_audit.manifest \
                                             without [dev-dependencies] or [package.metadata.audit]"
                                                .to_string(),
                                        );
                                    } else if kind == MetadataFileKind::Toml
                                        && s == "config"
                                        && !prof.observed_active_toml_tables.is_empty()
                                    {
                                        let first = &prof.observed_active_toml_tables[0].1;
                                        prof.contradictions.push(format!(
                                            "@audit_contract class=cargo_audit.config forbids \
                                             active Block 4 TOML table [{first}] (keep Block 4 \
                                             comment-framed [RESERVED])"
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
            }
            "archetype" => {
                let is_v020_c = kind == MetadataFileKind::C
                    && (prof.declared_contract.contains_key("schema_tier")
                        || prof
                            .declared_contract
                            .get("class")
                            .is_some_and(|c| c.contains('.')));
                if is_v020_c
                    && !rules.audit_c_archetypes.is_empty()
                    && !rules.audit_c_archetypes.iter().any(|a| a == v)
                {
                    prof.contradictions.push(format!(
                        "@audit_contract declares unknown v0.2.0 C/C++ archetype '{v}' \
                         (allowed: {:?})",
                        rules.audit_c_archetypes
                    ));
                }
                let is_v020_rust = kind == MetadataFileKind::Rust
                    && (prof.declared_contract.contains_key("schema_tier")
                        || prof
                            .declared_contract
                            .get("class")
                            .is_some_and(|c| c.contains('.')));
                if is_v020_rust
                    && !rules.audit_rust_archetypes.is_empty()
                    && !rules.audit_rust_archetypes.iter().any(|a| a == v)
                {
                    prof.contradictions.push(format!(
                        "@audit_contract declares unknown v0.2.0 Rust archetype '{v}' \
                         (allowed: {:?})",
                        rules.audit_rust_archetypes
                    ));
                }
                let is_v020_go = kind == MetadataFileKind::Go
                    && (prof.declared_contract.contains_key("schema_tier")
                        || prof
                            .declared_contract
                            .get("class")
                            .is_some_and(|c| c.contains('.')));
                if is_v020_go
                    && !rules.audit_go_archetypes.is_empty()
                    && !rules.audit_go_archetypes.iter().any(|a| a == v)
                {
                    prof.contradictions.push(format!(
                        "@audit_contract declares unknown v0.2.0 Go archetype '{v}' \
                         (allowed: {:?})",
                        rules.audit_go_archetypes
                    ));
                }
            }
            "no_leak" if v == "true" && prof.has_block_leakage => {
                prof.contradictions.push(
                    "@audit_contract claims no_leak=true while Block 2/3/5 leaked into Block 4"
                        .to_string(),
                );
            }
            "non_destructive" if v == "true" && prof.has_destructive_ops => {
                prof.contradictions.push(
                    "@audit_contract claims non_destructive=true while destructive op appeared"
                        .to_string(),
                );
            }
            "dev_deps_empty" if v == "true" => {
                if !prof.dev_deps_declared || !prof.dev_deps_empty {
                    prof.contradictions.push(
                        "@audit_contract claims dev_deps_empty=true with non-empty/missing \
                         [dev-dependencies]"
                            .to_string(),
                    );
                }
            }
            "dev_deps_empty" if v == "false" && prof.dev_deps_declared && prof.dev_deps_empty => {
                prof.contradictions.push(
                    "@audit_contract claims dev_deps_empty=false while [dev-dependencies] is empty"
                        .to_string(),
                );
            }
            "ctest_targets" => match v.parse::<usize>() {
                Ok(expected) => match prof.observed_ctest_targets {
                    Some(observed) if observed != expected => {
                        prof.contradictions.push(format!(
                            "@audit_contract claims ctest_targets={expected}, found {observed}"
                        ));
                    }
                    None if matches!(kind, MetadataFileKind::Cmake | MetadataFileKind::Slate)
                        && !(kind == MetadataFileKind::Cmake
                            && prof.cmake_delegates_probe_include
                            && cmake_module == Some(false)) =>
                    {
                        prof.contradictions.push(format!(
                            "@audit_contract claims ctest_targets={expected}, found 0 CTest targets"
                        ));
                    }
                    _ => {}
                },
                Err(_) => prof.contradictions.push(format!(
                    "@audit_contract key 'ctest_targets={v}' is not a valid unsigned integer"
                )),
            },
            "t4_tripwires"
                if v == "true"
                    && !prof.has_t4_tripwires
                    && !(prof.has_legacy_split_directives && prof.observed_signal_triad) =>
            {
                prof.contradictions.push(
                    "@audit_contract claims t4_tripwires=true without +1/0/-1/NULL tripwires"
                        .to_string(),
                );
            }
            "verify" | "validate" if v != "false" && !prof.has_v_and_v_separation => {
                prof.contradictions.push(format!(
                    "@audit_contract claims {k}={v} without Verification + Validation lanes"
                ));
            }
            "static_asserts" => match v.parse::<usize>() {
                Ok(expected)
                    if kind == MetadataFileKind::C
                        && prof.observed_c_static_asserts != expected =>
                {
                    prof.contradictions.push(format!(
                        "@audit_contract claims static_asserts={expected}, found {}",
                        prof.observed_c_static_asserts
                    ));
                }
                Ok(expected)
                    if kind == MetadataFileKind::Rust
                        && prof.observed_rust_const_asserts != expected =>
                {
                    prof.contradictions.push(format!(
                        "@audit_contract claims static_asserts={expected}, found {}",
                        prof.observed_rust_const_asserts
                    ));
                }
                Ok(_) => {}
                Err(_) => prof.contradictions.push(format!(
                    "@audit_contract key 'static_asserts={v}' is not a valid uint"
                )),
            },
            "self_audit"
                if v == "true"
                    && ((kind == MetadataFileKind::C && !prof.observed_c_self_audit)
                        || (kind == MetadataFileKind::Rust && !prof.observed_rust_self_audit)
                        || (kind == MetadataFileKind::Go && !prof.observed_go_self_audit)) =>
            {
                prof.contradictions.push(
                    "@audit_contract claims self_audit=true without _self_audit/Preflight"
                        .to_string(),
                );
            }
            "unit_tests" => match v.parse::<usize>() {
                Ok(expected)
                    if (kind == MetadataFileKind::Rust
                        && prof.observed_rust_unit_tests != expected)
                        || (kind == MetadataFileKind::Go
                            && prof.observed_go_unit_tests != expected) =>
                {
                    let found = if kind == MetadataFileKind::Go {
                        prof.observed_go_unit_tests
                    } else {
                        prof.observed_rust_unit_tests
                    };
                    prof.contradictions.push(format!(
                        "@audit_contract claims unit_tests={expected}, found {found}"
                    ));
                }
                Ok(_) => {}
                Err(_) => prof.contradictions.push(format!(
                    "@audit_contract key 'unit_tests={v}' is not a valid uint"
                )),
            },
            "four_sections" if v == "true" => {
                let ok = if matches!(
                    kind,
                    MetadataFileKind::Rust | MetadataFileKind::C | MetadataFileKind::Go
                ) {
                    prof.observed_rust_four_sections
                } else {
                    prof.observed_four_proof_sections
                };
                if !ok {
                    prof.contradictions.push(
                        "@audit_contract claims four_sections=true without Always Pass..Emergence"
                            .to_string(),
                    );
                }
            }
            "live_assertions" if v == "true" && !prof.observed_live_assertions => {
                prof.contradictions.push(
                    "@audit_contract claims live_assertions=true without [ASSERT] / \
                     [audit.assertions]"
                        .to_string(),
                );
            }
            "dar_table" if v == "true" && !prof.observed_dar_table => {
                prof.contradictions.push(
                    "@audit_contract claims dar_table=true without [audit.dar] / DAR_MAP"
                        .to_string(),
                );
            }
            "proof_sheet" if v == "true" && !prof.observed_proof_sheet => {
                prof.contradictions.push(
                    "@audit_contract claims proof_sheet=true without [PROOF] / \
                     [audit.proof_sheet]"
                        .to_string(),
                );
            }
            "signal_triad" if v == "true" && !prof.observed_signal_triad => {
                prof.contradictions.push(
                    "@audit_contract claims signal_triad=true without Catch/Throw/Tripwire"
                        .to_string(),
                );
            }
            "signal_quad" if v == "true" => {
                if !prof.observed_signal_quad {
                    prof.contradictions.push(
                        "@audit_contract claims signal_quad=true without \
                         Clear/Catch/Throw/Tripwire"
                            .to_string(),
                    );
                } else if kind == MetadataFileKind::C
                    && prof.has_140_frame
                    && !prof.observed_c_quad_code
                {
                    prof.contradictions.push(
                        "@audit_contract claims signal_quad=true without active \
                         OMNI_CLEAR_IF / OMNI_CATCH_OR / OMNI_THROW_IF / OMNI_TRIPWIRE code"
                            .to_string(),
                    );
                }
            }
            "bounds_checked" if v == "true" && !prof.observed_bounds_checked => {
                prof.contradictions.push(
                    "@audit_contract claims bounds_checked=true without min/max/parity checks"
                        .to_string(),
                );
            }
            "dar_cell" if v == "true" => {
                let code_sensor = match kind {
                    MetadataFileKind::C => prof.observed_c_self_audit,
                    MetadataFileKind::Rust => {
                        prof.observed_rust_self_audit || prof.observed_rust_unit_tests > 0
                    }
                    MetadataFileKind::Go => {
                        prof.observed_go_self_audit || prof.observed_go_unit_tests > 0
                    }
                    _ => true,
                };
                if prof.has_destructive_ops
                    || prof.has_block_leakage
                    || !(prof.has_t4_tripwires || prof.observed_signal_triad)
                    || !prof.observed_bounds_checked
                    || !code_sensor
                {
                    prof.contradictions.push(
                        "@audit_contract claims dar_cell=true without full non-destructive \
                         tripwire/bounds/self_audit coverage"
                            .to_string(),
                    );
                }
            }
            "zero_heap" if v == "true" && prof.observed_has_heap_alloc => {
                prof.contradictions.push(
                    "@audit_contract claims zero_heap=true while heap allocator appeared"
                        .to_string(),
                );
            }
            "omni_null" if v == "true" && kind == MetadataFileKind::C && prof.observed_c_raw_null =>
            {
                prof.contradictions.push(
                    "@audit_contract claims omni_null=true while raw NULL appeared in Block 4"
                        .to_string(),
                );
            }
            "domain" => {
                let dom = v.strip_prefix("domain:").unwrap_or(v).trim().to_ascii_lowercase();
                if !rules.audit_domain_tags.iter().any(|d| d == &dom) {
                    prof.contradictions.push(format!(
                        "@audit_contract declares unknown domain '{dom}' (allowed: {:?})",
                        rules.audit_domain_tags
                    ));
                } else if let Some(ref b1_dom) = prof.observed_block1_domain
                    && b1_dom != &dom
                {
                    prof.contradictions.push(format!(
                        "@audit_contract declares domain={dom} while Block 1 @tags \
                         declares domain:{b1_dom}"
                    ));
                }
            }
            "subsystems" => match v.parse::<usize>() {
                Ok(expected) => {
                    if let Some(body_subs) = prof.observed_body_subsystems
                        && body_subs != expected
                    {
                        prof.contradictions.push(format!(
                            "@audit_contract claims subsystems={expected} while Block 3 \
                             body contract declares subsystems={body_subs}"
                        ));
                    }
                }
                Err(_) => prof.contradictions.push(format!(
                    "@audit_contract key 'subsystems={v}' is not a valid uint"
                )),
            },
            "t4_conditions" if v == "true" => {
                let missing: Vec<usize> = (1usize..=4)
                    .filter(|r| !prof.rooms_with_t4_conditions.contains(r))
                    .collect();
                if !missing.is_empty() {
                    prof.contradictions.push(format!(
                        "@audit_contract claims t4_conditions=true while proof rooms {missing:?} \
                         lack 4-state T4_COND (+1/0/-1/NULL) rules"
                    ));
                }
            }
            "audience" => {
                if v == "tri" && !prof.has_tri_audience {
                    prof.contradictions.push(
                        "@audit_contract claims audience=tri without WHY + Everyday + \
                         Intermediate + Senior/Systems prose in Block 4"
                            .to_string(),
                    );
                } else if !matches!(v.as_str(), "dual" | "tri") {
                    prof.contradictions.push(format!(
                        "@audit_contract declares unknown audience='{v}' (expected dual|tri)"
                    ));
                }
            }
            "schema_tier" if !crate::core::is_valid_schema_tier(v) => {
                prof.contradictions.push(format!(
                    "@audit_contract declares unknown schema_tier='{v}' \
                     (minimum|standard|extended|template_schema)"
                ));
            }
            "subsections" => {
                let obs = if !prof.hierarchy_subsections_found.is_empty() {
                    prof.hierarchy_subsections_found.len()
                } else {
                    prof.subsections_found.len()
                };
                match v.parse::<usize>() {
                    Ok(expected) if expected != obs => prof.contradictions.push(format!(
                        "@audit_contract claims subsections={expected} while Block 4 declares {obs}"
                    )),
                    Err(_) => prof.contradictions.push(format!(
                        "@audit_contract key 'subsections={v}' is not a valid uint"
                    )),
                    _ => {}
                }
            }
            "groups" => match v.parse::<usize>() {
                Ok(expected) if expected != prof.groups_found.len() => {
                    prof.contradictions.push(format!(
                        "@audit_contract claims groups={expected} while Block 4 declares {}",
                        prof.groups_found.len()
                    ));
                }
                Err(_) => prof.contradictions.push(format!(
                    "@audit_contract key 'groups={v}' is not a valid uint"
                )),
                _ => {}
            },
            _ => {}
        }
    }
}

/// Audits Block 4 QA Bench for one file, pushing blocking errors on `FAILED`
/// violations and recording `[AUDIT]` quad-state counters cleanly on `report`.
pub fn audit_audit_with_rules(
    path: &Path,
    text: &str,
    kind: MetadataFileKind,
    rules: &RuleSet,
    report: &mut CheckReport,
) -> AuditAssessment {
    audit_audit_scoped(path, text, kind, rules, AuditScope::WholeFile, report)
}

/// Audits Block 4 QA Bench with explicit whole-file vs block-unit [`AuditScope`].
pub fn audit_audit_scoped(
    path: &Path,
    text: &str,
    kind: MetadataFileKind,
    rules: &RuleSet,
    _scope: AuditScope,
    report: &mut CheckReport,
) -> AuditAssessment {
    let profile = extract_audit_profile_inner(Some(path), text, kind, rules);
    let mut hard_failed = false;
    let mut gaps = Vec::new();

    if rules.require_5block && rules.audit_require_block4 && !profile.has_block4_banner {
        hard_failed = true;
        report.push_error(
            path,
            None,
            "BLOCK 4 (`AUDIT BLOCK`) missing under strict 5-Block standard",
        );
    }

    for &(ln, ref msg) in &profile.frame_geometry_errors {
        hard_failed = true;
        report.push_error(path, Some(ln), msg.clone());
    }
    for &(ln, ref msg) in &profile.cargo_audit_forbidden_tables {
        hard_failed = true;
        report.push_error(path, Some(ln), msg.clone());
    }
    for &(ln, ref msg) in &profile.cpp_forbidden_errors {
        hard_failed = true;
        report.push_error(path, Some(ln), msg.clone());
    }

    let enforce_guard = !matches!(kind, MetadataFileKind::Adoc | MetadataFileKind::Md);
    if rules.audit_forbid_block_leakage && enforce_guard && profile.has_block_leakage {
        hard_failed = true;
        report.push_error(
            path,
            None,
            "Block leakage in BLOCK 4: Block 2/3/5 tables, main(), or build defs in AUDIT BLOCK",
        );
    }

    if rules.audit_require_non_destructive && enforce_guard && profile.has_destructive_ops {
        hard_failed = true;
        report.push_error(
            path,
            None,
            "Non-destructive violation in BLOCK 4: active rm -rf or file(REMOVE forbidden",
        );
    }

    if rules.audit_require_contract_honesty {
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
    if kind.supports_vault_140() && rules.audit_require_frame_140 && !profile.has_140_frame {
        gaps.push(format!(
            "frame-{} (missing {}-col Block 4 QA Frame)",
            rules.vault_cols, rules.vault_cols
        ));
    } else if kind.supports_vault_140()
        && rules.audit_require_frame_140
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

    if kind.supports_vault_140() && !profile.is_open_border_doc {
        for z in &rules.meta_z_markers {
            if !profile.z_markers_found.contains(z) {
                gaps.push(format!("z-relief:{z}"));
            }
        }
    }
    if rules.audit_require_qa_map && !profile.has_qa_map {
        gaps.push("qa-map (missing A.0: QA Index)".to_string());
    }
    if rules.audit_require_non_empty && (profile.rooms_found.is_empty() || !profile.has_content) {
        gaps.push("rooms-content (missing A.1..A.N chambers or QA body)".to_string());
    }
    if !profile.is_open_border_doc && rules.audit_require_flow_gate && !profile.has_flow_gate {
        gaps.push("flow-gate (missing AUDIT --> CLOSING & T4 gate)".to_string());
    }
    if rules.audit_require_dual_audience && !profile.has_dual_audience {
        gaps.push("dual-audience (missing WHY Everyday + Systems rationale)".to_string());
    }
    if rules.audit_require_contract && profile.declared_contract.is_empty() {
        gaps.push("audit-contract (missing @audit_contract declaration)".to_string());
    }
    if profile.has_legacy_split_directives {
        gaps.push(
            "legacy-audit-directives (consolidate @audit_layers/@audit_guarantees into \
             @audit_contract)"
                .to_string(),
        );
    }
    if kind.supports_vault_140()
        && kind != MetadataFileKind::Adoc
        && profile.has_140_frame
        && !profile.qa_index_rooms.is_empty()
        && !profile.has_qa_class_tags
    {
        gaps.push(
            "qa-class-tags (A.0 missing [VERIFY]/[VALIDATE]/[ASSERT]/[EMERGE]/[PROOF] tags)"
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
    ) && profile.has_140_frame
    {
        if !profile.declared_contract.contains_key("class") {
            gaps.push("audit-class (missing class=... in @audit_contract)".to_string());
        }
        if !profile.working_rooms_missing_doc.is_empty() {
            gaps.push(format!(
                "colocated-doc (rooms {:?} missing DOC: WHAT/WHY/HOW)",
                profile.working_rooms_missing_doc
            ));
        }
        if profile.has_detached_doc_subbox {
            gaps.push(
                "detached-doc (replace `+ - [ DOC:` sub-box with welded room DOC: WHAT/WHY/HOW)"
                    .to_string(),
            );
        }
        if !profile.working_rooms_missing_subsections.is_empty() {
            gaps.push(format!(
                "minimal:subsections (proof rooms {:?} missing A.x.y subsections)",
                profile.working_rooms_missing_subsections
            ));
        }
        if !profile.observed_four_proof_sections {
            gaps.push(
                "four-sections (missing 4x4 Always Pass..Never Fail..Assertions..Emergence)"
                    .to_string(),
            );
        }
        if !profile.observed_dar_table {
            gaps.push("dar-table (missing [audit.dar] / DAR_MAP fault pointers)".to_string());
        }
        if !profile.observed_proof_sheet {
            gaps.push(
                "proof-sheet (missing [audit.proof_sheet] / [PROOF] Valid/Sound verdict)"
                    .to_string(),
            );
        }
        if !profile.blank_gutter_lines.is_empty() {
            gaps.push(format!(
                "blank-gutter ({} line(s) carry empty `||                 ||` right gutters)",
                profile.blank_gutter_lines.len()
            ));
        }
    }
    if kind == MetadataFileKind::C && profile.has_140_frame {
        let is_pure_types = matches!(
            profile.declared_contract.get("archetype").map(String::as_str),
            Some("pure_types" | "documentation")
        );
        if !is_pure_types {
            if !profile.declared_contract.contains_key("domain") {
                gaps.push(
                    "minimal:domain-tag (declare domain=<domain> in @audit_contract for \
                     +1:STANDARD)"
                        .to_string(),
                );
            }
            if !profile.declared_contract.contains_key("subsystems") {
                gaps.push(
                    "minimal:subsystems-count (declare subsystems=<N> in @audit_contract for \
                     +1:STANDARD)"
                        .to_string(),
                );
            }
            if profile.declared_contract.get("t4_conditions").map(String::as_str) != Some("true") {
                gaps.push(
                    "minimal:t4-conditions (declare t4_conditions=true + per-room T4_COND \
                     A.1..A.4 for +1:STANDARD)"
                        .to_string(),
                );
            }
        }
    }
    if kind == MetadataFileKind::C
        && profile.has_140_frame
        && profile.declared_contract.get("signal_triad").map(String::as_str) == Some("true")
        && !profile.observed_c_triad_code
    {
        gaps.push(
            "triad-code (C Block 4 A.3 declares signal_triad=true without active \
             OMNI_CATCH_OR / OMNI_THROW_IF / OMNI_TRIPWIRE code)"
                .to_string(),
        );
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
            if kind == MetadataFileKind::Tablet && !cls.starts_with("tablet_audit.") {
                gaps.push(format!(
                    "legacy:v0.2-tablet-class (upgrade class={cls} to tablet_audit.<subclass>)"
                ));
            } else if kind == MetadataFileKind::Makefile && !cls.starts_with("makefile_audit.") {
                gaps.push(format!(
                    "legacy:v0.2-makefile-class (upgrade class={cls} to \
                     makefile_audit.<hub|forwarder>)"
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
                "legacy:v0.2-subclass (declare dotted class=<root>.<subclass> in @audit_contract)"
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
                 in @audit_contract)"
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
                "legacy:v0.2-tri-audience (upgrade Block 4 WHY & @audit_contract to audience=tri)"
                    .to_string(),
            );
        }
        if kind == MetadataFileKind::Tablet && schema_tier.as_deref() != Some("minimum") {
            if !profile.observed_four_proof_sections {
                gaps.push(
                    "legacy:v0.2-four-sections (upgrade Block 4 to 4x4 Always Pass..Emergence)"
                        .to_string(),
                );
            }
            if !profile.observed_dar_table {
                gaps.push(
                    "legacy:v0.2-dar-table (upgrade Block 4 to include DAR_MAP fault pointers)"
                        .to_string(),
                );
            }
            if !profile.observed_proof_sheet {
                gaps.push(
                    "legacy:v0.2-proof-sheet (upgrade Block 4 to include [PROOF] Valid/Sound \
                     verdict)"
                        .to_string(),
                );
            }
        }
    }

    let is_transitional_140 = profile.has_140_frame
        && !is_matched_open_border
        && profile.detected_vault_cols != 0
        && profile.detected_vault_cols != rules.vault_cols;
    let has_non_minimal_gap = gaps.iter().any(|g| !g.starts_with("minimal:"));
    let is_legacy_rev5 = !profile.has_skeleton_marker
        && (profile.has_legacy_split_directives
            || profile.has_legacy_active_code
            || (profile.has_140_frame && has_non_minimal_gap));

    let tier = if hard_failed {
        AuditTier::Misaligned
    } else if gaps.is_empty() {
        AuditTier::Standard
    } else if !rules.audit_allow_minimal_skeleton || is_transitional_140 || is_legacy_rev5 {
        AuditTier::AlignedOutdated
    } else {
        AuditTier::Minimal
    };
    report.record_audit_tier(tier);

    AuditAssessment {
        tier,
        profile,
        gaps,
    }
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Pure In-Memory Self-Audit Probe & Four-Section Ontological Unit Tests )
// =============================================================================

/// Executes O(1) in-memory verification of Block 4 Quad-State T4 classification
/// (`+1:STANDARD`, `0:MINIMAL`, `-1:OUTDATED`, `NULL:ERROR`), `A.0 -> A.1..A.N`
/// contracts, DAR cell honesty, and non-destructive law.
///
/// # Errors
/// Returns a static diagnostic string if classification or honesty gates drift.
pub fn audit_self_audit() -> Result<(), &'static str> {
    let rules = RuleSet::builtin_rev5();
    let skeleton = "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n";
    let mut r_skel = CheckReport::default();
    let a_skel = audit_audit_with_rules(
        Path::new("skel.toml"),
        skeleton,
        MetadataFileKind::Toml,
        &rules,
        &mut r_skel,
    );
    if a_skel.tier != AuditTier::Minimal || r_skel.error_count() != 0 {
        return Err("audit self-audit failed: clean skeleton did not yield 0:MINIMAL");
    }

    let legacy = "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n[dev-dependencies]\n# BLOCK 5:\n";
    let mut r_leg = CheckReport::default();
    let a_leg = audit_audit_with_rules(
        Path::new("leg.toml"),
        legacy,
        MetadataFileKind::Toml,
        &rules,
        &mut r_leg,
    );
    if a_leg.tier != AuditTier::AlignedOutdated || r_leg.error_count() != 0 {
        return Err("audit self-audit failed: clean legacy did not yield -1:OUTDATED");
    }

    let dishonest = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n",
        "# @audit_contract non_destructive=true\n",
        "clean = \"rm -rf target\"\n",
        "# BLOCK 5:\n",
    );
    let mut r_bad = CheckReport::default();
    let a_bad = audit_audit_with_rules(
        Path::new("dishonest.toml"),
        dishonest,
        MetadataFileKind::Toml,
        &rules,
        &mut r_bad,
    );
    if a_bad.tier != AuditTier::Misaligned || r_bad.error_count() == 0 {
        return Err("audit self-audit failed: destructive contradiction escaped detection");
    }

    Ok(())
}

#[cfg(test)]
#[allow(clippy::items_after_test_module)]
mod tests {
    use super::*;
    use crate::core::T4Verdict;

    fn sample_standard_audit_toml() -> String {
        format!(
            "# BLOCK 1: METADATA BLOCK\n# BLOCK 2: OPENING BLOCK\n# BLOCK 3: BODY BLOCK\n\
             {}# BLOCK 5: CLOSING BLOCK\n",
            include_str!("../../../../../templates/toml/audit_block_cargo.toml")
        )
    }

    fn sample_standard_toml_audit() -> String {
        format!(
            "# BLOCK 1: METADATA BLOCK\n# BLOCK 2: OPENING BLOCK\n# BLOCK 3: BODY BLOCK\n\
             {}# BLOCK 5: CLOSING BLOCK\n",
            include_str!("../../../../../templates/toml/audit_block.toml")
        )
    }

    fn sample_standard_c_audit_header() -> String {
        fn row_hull(left: &str, right: &str) -> String {
            format!("// || {left:<116}|| {right:<16}||")
        }
        fn row_code(code: &str, right: &str) -> String {
            format!("{code:<117}// | || {right:<16}||")
        }
        fn doc_ln(txt: &str, right: &str) -> String {
            row_hull(&format!("| {txt:<112}|"), right)
        }
        let cap = format!("// +{}+{}+", "=".repeat(118), "=".repeat(19));
        let box_bot = format!("+{}+", "-".repeat(113));
        [
            "// BLOCK 1: METADATA BLOCK".to_string(),
            "// @tags domain:prelude class:c_header".to_string(),
            "// BLOCK 2: OPENING BLOCK".to_string(),
            "// BLOCK 3: BODY BLOCK".to_string(),
            "// @body_contract class=c_header | subsystems=1".to_string(),
            cap.clone(),
            row_hull(
                "BLOCK 4: AUDIT PROCEDURES BLOCK (Verification, Self-Audit & Triad)",
                "Z=+1 | A.0",
            ),
            row_hull(
                &format!("+---[ A.0: QA INDEX & AUDIT --> CLOSING GATE ] {}+", "-".repeat(68)),
                "Z=0 | [A.0]",
            ),
            row_hull(
                &format!(
                    "| {:<112}|",
                    concat!(
                        "WHY Everyday: Micro-checks gate output. ",
                        "Intermediate: 4x4 pins. Systems: Static+self_audit+T4."
                    )
                ),
                "Z=-1 | WHY",
            ),
            row_hull(
                &format!(
                    "| {:<112}|",
                    "[A.1] [VERIFY] Static | [A.2] [VALIDATE] Audit | [A.3] [TRIAD] T4"
                ),
                "Z=-1 | MAP",
            ),
            row_hull(
                &format!(
                    "| {:<112}|",
                    "[A.4] [EMERGE] Edge | [A.5] [PROOF] Proof Sheet | [A.6] [WHY] Contract"
                ),
                "Z=-1 | MAP2",
            ),
            row_hull(&box_bot, "Z=0 | [/A.0]"),
            row_hull(
                &format!("+---[ A.1: [VERIFY] ALWAYS PASS STATIC PINS ] {}+", "-".repeat(69)),
                "Z=0 | A.1: PINS",
            ),
            doc_ln("DOC: WHAT - Pins ABI size at compile time.", "[A.1] DOC_WHAT"),
            doc_ln("DOC: WHY  - Stops layout drift at t=0.", "[A.1] DOC_WHY"),
            doc_ln("DOC: HOW  - Runs OMNI_STATIC_ASSERT.", "[A.1] DOC_HOW"),
            doc_ln(
                "T4_COND A.1: +1=PROCEED | 0=AWAIT | -1=ROLLBACK | NULL=HALT",
                "[A.1] T4_COND",
            ),
            row_hull(
                &format!("| ---[ A.1.1: Static ABI Pins ]{} |", "-".repeat(81)),
                "[A.1.1] PINS",
            ),
            row_code("OMNI_STATIC_ASSERT(sizeof(int) >= 4U, pin_ok, \"pin\");", "Z=+1 | PIN"),
            row_hull(&box_bot, "Z=0 | [/A.1]"),
            row_hull(
                &format!("+---[ A.2: [VALIDATE] SELF AUDIT NEVER FAIL ] {}+", "-".repeat(69)),
                "Z=0 | A.2: AUDIT",
            ),
            doc_ln("DOC: WHAT - Checks pass and fault paths.", "[A.2] DOC_WHAT"),
            doc_ln("DOC: WHY  - Proves non-destructive rollback.", "[A.2] DOC_WHY"),
            doc_ln("DOC: HOW  - Stack-only self-audit probe.", "[A.2] DOC_HOW"),
            doc_ln(
                "T4_COND A.2: +1=PROCEED | 0=AWAIT | -1=ROLLBACK | NULL=HALT",
                "[A.2] T4_COND",
            ),
            row_hull(
                &format!("| ---[ A.2.1: Non-Destructive Self-Audit ]{} |", "-".repeat(70)),
                "[A.2.1] SELF",
            ),
            row_code("static inline int omni_hdr_self_audit(void) { return 1; }", "Z=0 | SELF"),
            row_hull(&box_bot, "Z=0 | [/A.2]"),
            row_hull(
                &format!(
                    "+---[ A.3: [TRIAD] LIVE ASSERTIONS & CATCH / THROW / TRIPWIRE ] {}+",
                    "-".repeat(51)
                ),
                "Z=0 | A.3: T4",
            ),
            doc_ln("DOC: WHAT - Runs live relational triad gate.", "[A.3] DOC_WHAT"),
            doc_ln("DOC: WHY  - Gates +1/0/-1/-2 honestly.", "[A.3] DOC_WHY"),
            doc_ln("DOC: HOW  - Runs live triad gate order.", "[A.3] DOC_HOW"),
            doc_ln(
                "T4_COND A.3: +1=PROCEED | 0=AWAIT | -1=ROLLBACK | NULL=HALT",
                "[A.3] T4_COND",
            ),
            row_hull(
                &format!("| ---[ A.3.1: Live Signal Triad Gate ]{} |", "-".repeat(74)),
                "[A.3.1] GATE",
            ),
            row_code("OMNI_TRIPWIRE(sizeof(int) >= 4U, t_pin, \"triad_wire\");", "Z=0 | WIRE"),
            row_code("static inline int omni_hdr_triad_gate(int ok) {", "Z=0 | GATE"),
            row_code("  OMNI_TRIPWIRE_GATE(ok >= 0, -2); OMNI_THROW_IF(!ok, -1);", "Z=0 | THROW"),
            row_code("  return OMNI_CATCH_OR(ok > 1, 1, 0); }", "Z=0 | CATCH"),
            row_hull(
                &format!(
                    "| {:<112}|",
                    "Catch=+1 adapt | Throw=0/-1 inspect | Tripwire=-1/NULL brake (+1/0/-1/NULL T4)"
                ),
                "Z=-1 | TRIAD",
            ),
            row_hull(&box_bot, "Z=0 | [/A.3]"),
            row_hull(
                &format!("+---[ A.4: [EMERGE] EMERGENCE & DAR_MAP ] {}+", "-".repeat(73)),
                "Z=0 | A.4: EMR",
            ),
            doc_ln("DOC: WHAT - Maps emergence and DAR targets.", "[A.4] DOC_WHAT"),
            doc_ln("DOC: WHY  - Localizes faults cleanly.", "[A.4] DOC_WHY"),
            doc_ln("DOC: HOW  - Lists DAR_MAP pointers.", "[A.4] DOC_HOW"),
            doc_ln(
                "T4_COND A.4: +1=PROCEED | 0=AWAIT | -1=ROLLBACK | NULL=HALT",
                "[A.4] T4_COND",
            ),
            row_hull(
                &format!("| ---[ A.4.1: DAR Fault Map ]{} |", "-".repeat(83)),
                "[A.4.1] DAR",
            ),
            row_hull(
                &format!("| {:<112}|", "DAR_MAP 1: sec=A.1 | target=abi_pins | res=R20"),
                "[A.4.1] DAR1",
            ),
            row_hull(&box_bot, "Z=0 | [/A.4]"),
            row_hull(
                &format!("+---[ A.5: [PROOF] PROOF SHEET ] {}+", "-".repeat(82)),
                "Z=0 | A.5: PRF",
            ),
            doc_ln("DOC: WHAT - Summarizes Proof Sheet verdict.", "[A.5] DOC_WHAT"),
            doc_ln("DOC: WHY  - Separates Valid from Sound.", "[A.5] DOC_WHY"),
            doc_ln("DOC: HOW  - Emits VALIDITY/SOUNDNESS/T4.", "[A.5] DOC_HOW"),
            row_hull(
                &format!(
                    "| {:<112}|",
                    "PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | T4_VERDICT=+1:PROCEED"
                ),
                "[A.5] PS",
            ),
            row_hull(&box_bot, "Z=0 | [/A.5]"),
            row_hull(
                &format!(
                    "  + - [ A.6: [WHY] DUAL WHY & CONTRACT | Z=-1 SANCTUARY ] {}+",
                    "-".repeat(55)
                ),
                "Z=-1 | A.6",
            ),
            row_hull(
                &format!(
                    "  : {:<110}:",
                    concat!(
                        "@audit_contract class=c_audit.header|domain=prelude|subsystems=1|",
                        "archetype=c_header_abi|verify=true"
                    )
                ),
                "Z=-1 | CONTRACT",
            ),
            row_hull(
                &format!(
                    "  : {:<110}:",
                    concat!(
                        "@audit_contract+ validate=true|static_asserts=2|self_audit=true|",
                        "signal_triad=true|t4_tripwires=true"
                    )
                ),
                "Z=-1 | CONTRACT+",
            ),
            row_hull(
                &format!(
                    "  : {:<110}:",
                    concat!(
                        "@audit_contract+ t4_conditions=true|bounds_checked=true|",
                        "dar_cell=true|zero_heap=true|no_leak=true"
                    )
                ),
                "Z=-1 | DAR_CELL",
            ),
            row_hull(
                &format!("  : {:<110}:", "@audit_contract+ audience=tri|schema_tier=standard"),
                "Z=-1 | TIER",
            ),
            row_hull(&format!("  +{}+", " -".repeat(55)), "Z=-1 | FLOOR"),
            cap,
            "// BLOCK 5: CLOSING BLOCK".to_string(),
        ]
        .join("\n")
    }

    // -------------------------------------------------------------------------
    // Section 1: Always Pass (Full +1:STANDARD 140-Col Block 4 Frame & Contract)
    // -------------------------------------------------------------------------

    #[test]
    fn test_audit_sec1_always_pass_standard_qa_frame() {
        let rules = RuleSet::builtin_rev5();
        let src_cargo = sample_standard_audit_toml();
        let mut r = CheckReport::default();
        let a = audit_audit_with_rules(
            Path::new("Cargo.toml"),
            &src_cargo,
            MetadataFileKind::Toml,
            &rules,
            &mut r,
        );
        assert_eq!(
            a.tier,
            AuditTier::Standard,
            "cargo gaps: {:?}, issues: {:?}",
            a.gaps,
            r.issues
        );
        assert_eq!(r.error_count(), 0);
        assert_eq!(r.audit_standard, 1);
        assert!(a.profile.dev_deps_declared && a.profile.dev_deps_empty);
        assert!(a.profile.has_t4_tripwires && a.profile.has_v_and_v_separation);
        assert!(a.profile.observed_four_proof_sections);
        assert!(a.profile.observed_live_assertions);
        assert!(a.profile.observed_dar_table);
        assert!(a.profile.observed_proof_sheet);

        let src_toml = sample_standard_toml_audit();
        let mut r_t = CheckReport::default();
        let a_t = audit_audit_with_rules(
            Path::new("std.toml"),
            &src_toml,
            MetadataFileKind::Toml,
            &rules,
            &mut r_t,
        );
        assert_eq!(
            a_t.tier,
            AuditTier::Standard,
            "toml gaps: {:?}, issues: {:?}",
            a_t.gaps,
            r_t.issues
        );
        assert_eq!(r_t.error_count(), 0);

        let c_src = sample_standard_c_audit_header();
        let mut r_c = CheckReport::default();
        let a_c = audit_audit_with_rules(
            Path::new("std.h"),
            &c_src,
            MetadataFileKind::C,
            &rules,
            &mut r_c,
        );
        assert_eq!(
            a_c.tier,
            AuditTier::Standard,
            "c gaps: {:?}, issues: {:?}",
            a_c.gaps,
            r_c.issues
        );
        assert_eq!(a_c.profile.observed_c_static_asserts, 2);
        assert!(a_c.profile.observed_c_self_audit);
        assert!(a_c.profile.observed_signal_triad);
        assert!(a_c.profile.observed_c_triad_code);
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Rejects Lies, Leaks, Destructive Ops & Frame Faults)
    // -------------------------------------------------------------------------

    #[test]
    fn test_audit_sec2_never_fail_rejects_lies_leaks_and_destructive_ops() {
        let rules = RuleSet::builtin_rev5();

        let non_empty_deps = sample_standard_audit_toml().replacen(
            "[dev-dependencies]",
            "[dev-dependencies]\nserde = \"1.0\"",
            1,
        );
        let mut r1 = CheckReport::default();
        let a1 = audit_audit_with_rules(
            Path::new("bad_deps/Cargo.toml"),
            &non_empty_deps,
            MetadataFileKind::Toml,
            &rules,
            &mut r1,
        );
        assert_eq!(a1.tier, AuditTier::Misaligned);
        assert!(r1.error_count() >= 1);

        let leaked = sample_standard_audit_toml().replacen(
            "[package.metadata.audit]",
            "[closing.seal]\n[package.metadata.audit]",
            1,
        );
        let mut r2 = CheckReport::default();
        let a2 = audit_audit_with_rules(
            Path::new("leak/Cargo.toml"),
            &leaked,
            MetadataFileKind::Toml,
            &rules,
            &mut r2,
        );
        assert_eq!(a2.tier, AuditTier::Misaligned);
        assert_eq!(r2.verdict(), T4Verdict::Rollback);

        let destructive = sample_standard_audit_toml().replacen(
            "max_dev_dependencies = 0",
            "cmd = \"rm -rf /tmp/build\"",
            1,
        );
        let mut r3 = CheckReport::default();
        let a3 = audit_audit_with_rules(
            Path::new("rm/Cargo.toml"),
            &destructive,
            MetadataFileKind::Toml,
            &rules,
            &mut r3,
        );
        assert_eq!(a3.tier, AuditTier::Misaligned);
        assert!(a3.profile.has_destructive_ops);

        let unclosed = sample_standard_audit_toml()
            .lines()
            .filter(|l| !l.contains("[A.2] END"))
            .collect::<Vec<_>>()
            .join("\n");
        let mut r4 = CheckReport::default();
        let a4 = audit_audit_with_rules(
            Path::new("unclosed/Cargo.toml"),
            &unclosed,
            MetadataFileKind::Toml,
            &rules,
            &mut r4,
        );
        assert_eq!(a4.tier, AuditTier::Misaligned);
        assert!(!a4.profile.frame_geometry_errors.is_empty());

        let cargo_with_root_audit = sample_standard_audit_toml().replacen(
            "\n[package.metadata.audit]",
            "\n[audit.invariants]\n[package.metadata.audit]",
            1,
        );
        let mut r_root = CheckReport::default();
        let a_root = audit_audit_with_rules(
            Path::new("root_leak/Cargo.toml"),
            &cargo_with_root_audit,
            MetadataFileKind::Toml,
            &rules,
            &mut r_root,
        );
        assert_eq!(a_root.tier, AuditTier::Misaligned);
        assert!(!a_root.profile.cargo_audit_forbidden_tables.is_empty());

        let mut r_cls_a = CheckReport::default();
        let a_cls_a = audit_audit_with_rules(
            Path::new("wrong/Cargo.toml"),
            &sample_standard_toml_audit(),
            MetadataFileKind::Toml,
            &rules,
            &mut r_cls_a,
        );
        assert_eq!(a_cls_a.tier, AuditTier::Misaligned);

        let mut r_cls_b = CheckReport::default();
        let a_cls_b = audit_audit_with_rules(
            Path::new("wrong_host.toml"),
            &sample_standard_audit_toml(),
            MetadataFileKind::Toml,
            &rules,
            &mut r_cls_b,
        );
        assert_eq!(a_cls_b.tier, AuditTier::Misaligned);

        let fake_chrome_tripwire = concat!(
            "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n",
            "# BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | [Z:+1]\n",
            "# [A.0] Index Z=0 [Z:-1]\n",
            "# @audit_contract t4_tripwires=true\n",
            "# BLOCK 5:\n",
        );
        let mut r_b1 = CheckReport::default();
        let a_b1 = audit_audit_with_rules(
            Path::new("chrome_only.toml"),
            fake_chrome_tripwire,
            MetadataFileKind::Toml,
            &rules,
            &mut r_b1,
        );
        assert_eq!(a_b1.tier, AuditTier::Misaligned);
        assert!(!a_b1.profile.has_t4_tripwires);

        let fake_dar = concat!(
            "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n",
            "# @audit_contract class=toml_audit | four_sections=true | live_assertions=true | ",
            "dar_table=true | proof_sheet=true\n",
            "[audit.invariants]\n# BLOCK 5:\n",
        );
        let mut r_fdar = CheckReport::default();
        let a_fdar = audit_audit_with_rules(
            Path::new("fake_dar.toml"),
            fake_dar,
            MetadataFileKind::Toml,
            &rules,
            &mut r_fdar,
        );
        assert_eq!(a_fdar.tier, AuditTier::Misaligned);
        assert!(
            a_fdar.profile.contradictions.len() >= 4,
            "contradictions={:?} decl={:?}",
            a_fdar.profile.contradictions,
            a_fdar.profile.declared_contract
        );

        let missing_b4 = "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 5:\n";
        let mut r5 = CheckReport::default();
        let a5 = audit_audit_with_rules(
            Path::new("nob4.toml"),
            missing_b4,
            MetadataFileKind::Toml,
            &rules,
            &mut r5,
        );
        assert_eq!(a5.tier, AuditTier::Misaligned);

        let c_bad_asserts =
            sample_standard_c_audit_header().replacen("static_asserts=2", "static_asserts=4", 1);
        let mut rc1 = CheckReport::default();
        let ac1 = audit_audit_with_rules(
            Path::new("bad_c.h"),
            &c_bad_asserts,
            MetadataFileKind::C,
            &rules,
            &mut rc1,
        );
        assert_eq!(ac1.tier, AuditTier::Misaligned);

        let c_heap = sample_standard_c_audit_header().replacen(
            "static inline int omni_hdr_self_audit(void) { return 1; }",
            "static inline void *omni_hdr_self_audit(void) { return malloc(4); }",
            1,
        );
        let mut rc2 = CheckReport::default();
        let ac2 = audit_audit_with_rules(
            Path::new("heap_c.h"),
            &c_heap,
            MetadataFileKind::C,
            &rules,
            &mut rc2,
        );
        assert_eq!(ac2.tier, AuditTier::Misaligned);
        assert!(ac2.profile.observed_has_heap_alloc);

        let c_no_throw = sample_standard_c_audit_header()
            .replace("Throw=", "Signal=")
            .replace("THROW", "SIGNAL");
        let mut rc3 = CheckReport::default();
        let ac3 = audit_audit_with_rules(
            Path::new("notriad_c.h"),
            &c_no_throw,
            MetadataFileKind::C,
            &rules,
            &mut rc3,
        );
        assert_eq!(ac3.tier, AuditTier::Misaligned);
        assert!(!ac3.profile.observed_signal_triad);

        let c_raw_null = sample_standard_c_audit_header()
            .replacen("no_leak=true", "no_leak=true|omni_null=true", 1)
            .replacen(
                "static inline int omni_hdr_self_audit(void) { return 1; }",
                "static inline int omni_hdr_self_audit(void) { return NULL == NULL; }",
                1,
            );
        let mut rc4 = CheckReport::default();
        let ac4 = audit_audit_with_rules(
            Path::new("null_c.h"),
            &c_raw_null,
            MetadataFileKind::C,
            &rules,
            &mut rc4,
        );
        assert_eq!(ac4.tier, AuditTier::Misaligned);
        assert!(ac4.profile.observed_c_raw_null);

        let rs_bad = concat!(
            "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n// BLOCK 4:\n",
            "// @",
            "audit_contract static_asserts=1|self_audit=true|unit_tests=2|",
            "four_sections=true|zero_heap=true\n",
            "pub fn f_self_audit() -> Result<(), &'static str> { ",
            "let _ = vec![1]; Ok(()) }\n",
            "#[test]\nfn test_sec1_always_pass_x() {}\n// BLOCK 5:\n",
        );
        let mut r_rs = CheckReport::default();
        let a_rs = audit_audit_with_rules(
            Path::new("bad.rs"),
            rs_bad,
            MetadataFileKind::Rust,
            &rules,
            &mut r_rs,
        );
        assert_eq!(a_rs.tier, AuditTier::Misaligned);
        assert!(a_rs.profile.contradictions.len() >= 3);

        let c_class_mismatch = sample_standard_c_audit_header()
            .replacen("A.2: [VALIDATE] SELF AUDIT", "A.2: [EMERGE] SELF AUDIT  ", 1);
        let mut r_mm = CheckReport::default();
        let a_mm = audit_audit_with_rules(
            Path::new("mismatch_c.h"),
            &c_class_mismatch,
            MetadataFileKind::C,
            &rules,
            &mut r_mm,
        );
        assert_eq!(a_mm.tier, AuditTier::Misaligned);
        assert!(
            a_mm.profile
                .frame_geometry_errors
                .iter()
                .any(|(_, m)| m.contains("class mismatch"))
        );

        let c_missing_room = sample_standard_c_audit_header().replacen(
            "[A.3] [TRIAD] T4",
            "[A.3] [TRIAD] [A.9] [EMERGE]",
            1,
        );
        let mut r_mr = CheckReport::default();
        let a_mr = audit_audit_with_rules(
            Path::new("missing_room.h"),
            &c_missing_room,
            MetadataFileKind::C,
            &rules,
            &mut r_mr,
        );
        assert_eq!(a_mr.tier, AuditTier::Misaligned);

        let c_bad_dar = concat!(
            "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n// BLOCK 4:\n",
            "// @audit_contract dar_cell=true|bounds_checked=true\n",
            "int main(void) { return 0; }\n// BLOCK 5:\n",
        );
        let mut r_dar = CheckReport::default();
        let a_dar = audit_audit_with_rules(
            Path::new("bad_dar.h"),
            c_bad_dar,
            MetadataFileKind::C,
            &rules,
            &mut r_dar,
        );
        assert_eq!(a_dar.tier, AuditTier::Misaligned);
        assert!(a_dar.profile.has_block_leakage);
        assert!(a_dar.profile.contradictions.len() >= 2);
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Quad-State 0:MINIMAL, -1:OUTDATED, Open A.1..A.N)
    // -------------------------------------------------------------------------

    #[test]
    fn test_audit_sec3_invariants_quad_state_minimal_outdated_and_open_a_n() {
        let rules = RuleSet::builtin_rev5();

        let skeleton = "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n";
        let mut r_skel = CheckReport::default();
        let a_skel = audit_audit_with_rules(
            Path::new("skel.toml"),
            skeleton,
            MetadataFileKind::Toml,
            &rules,
            &mut r_skel,
        );
        assert_eq!(a_skel.tier, AuditTier::Minimal);
        assert_eq!(r_skel.error_count(), 0);
        assert_eq!(r_skel.audit_minimal, 1);

        let legacy =
            "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n[dev-dependencies]\n# BLOCK 5:\n";
        let mut r_leg = CheckReport::default();
        let a_leg = audit_audit_with_rules(
            Path::new("legacy.toml"),
            legacy,
            MetadataFileKind::Toml,
            &rules,
            &mut r_leg,
        );
        assert_eq!(a_leg.tier, AuditTier::AlignedOutdated);
        assert_eq!(r_leg.error_count(), 0);
        assert_eq!(r_leg.audit_outdated, 1);

        let split_legacy = concat!(
            "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n// BLOCK 4:\n",
            "// @audit_layers static_asserts=1\n",
            "OMNI_STATIC_ASSERT(1 == 1, p, \"p\");\n// BLOCK 5:\n",
        );
        let mut r_sp = CheckReport::default();
        let a_sp = audit_audit_with_rules(
            Path::new("split.h"),
            split_legacy,
            MetadataFileKind::C,
            &rules,
            &mut r_sp,
        );
        assert_eq!(a_sp.tier, AuditTier::AlignedOutdated);
        assert_eq!(r_sp.error_count(), 0);

        let open_an = concat!(
            "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n// BLOCK 4:\n",
            "// A.0: QA INDEX [A.1] [VERIFY] [A.12] [EMERGE]\n",
            "// A.1: [VERIFY] Always Pass / Never Fail / Invariants / Emergence\n",
            "// @audit_contract static_asserts=1|four_sections=true|bounds_checked=true\n",
            "OMNI_STATIC_ASSERT(sizeof(int) >= 4U, ok, \"ok\");\n",
            "// A.12: [EMERGE] Edge Probes\n// BLOCK 5:\n",
        );
        let mut r_an = CheckReport::default();
        let a_an = audit_audit_with_rules(
            Path::new("open_an.h"),
            open_an,
            MetadataFileKind::C,
            &rules,
            &mut r_an,
        );
        assert_eq!(a_an.tier, AuditTier::AlignedOutdated);
        assert_eq!(a_an.profile.room_numbers, vec![1, 12]);
        assert!(a_an.profile.observed_rust_four_sections);
        assert!(a_an.profile.observed_bounds_checked);
        assert_eq!(r_an.error_count(), 0);

        let comment_only_triad = sample_standard_c_audit_header()
            .lines()
            .filter(|l| {
                !l.contains("OMNI_TRIPWIRE")
                    && !l.contains("triad_gate")
                    && !l.contains("OMNI_THROW_IF")
                    && !l.contains("OMNI_CATCH_OR")
            })
            .collect::<Vec<_>>()
            .join("\n")
            .replacen("static_asserts=2", "static_asserts=1", 1);
        let mut r_tr = CheckReport::default();
        let a_tr = audit_audit_with_rules(
            Path::new("comment_only_triad.h"),
            &comment_only_triad,
            MetadataFileKind::C,
            &rules,
            &mut r_tr,
        );
        assert_eq!(a_tr.tier, AuditTier::AlignedOutdated);
        assert_eq!(r_tr.error_count(), 0);
        assert!(!a_tr.profile.observed_c_triad_code);
        assert!(a_tr.gaps.iter().any(|g| g.contains("triad-code")));

        let cap = format!("# +{}+{}+", "=".repeat(119), "=".repeat(19));
        let line_143 = |left: &str, right: &str| format!("# || {left:<117}|| {right:<16}||");
        let box_bot = format!("+{}+", "-".repeat(114));
        let sub_bar = |title: &str| {
            let s = format!("| ---[ {title} ]");
            let dashes = "-".repeat(114usize.saturating_sub(s.len()));
            format!("{s}{dashes}")
        };
        let a0_with_contract_tok = [
            "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:".to_string(),
            cap.clone(),
            line_143(
                "BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] AUDIT --> CLOSING | T4",
                "[Z:+1] AUDIT",
            ),
            line_143("+---[ A.0: QA INDEX (A.0 -> A.1) ]", "[A.0] QA_INDEX"),
            line_143(
                "| - [A.1] Clean room @audit_contract mentioned inline",
                "[A.0] STEP_1",
            ),
            line_143(&box_bot, "[A.0] END"),
            line_143("+---[ A.1: Untitled Check ]", "[A.1] VERIFY"),
            line_143("| DOC: WHAT - standalone", "[A.1] DOC_WHAT"),
            line_143(&box_bot, "[A.1] END"),
            cap.clone(),
            "# BLOCK 5:".to_string(),
        ]
        .join("\n");
        let mut r_b2 = CheckReport::default();
        let a_b2 = audit_audit_with_rules(
            Path::new("bug2.toml"),
            &a0_with_contract_tok,
            MetadataFileKind::Toml,
            &rules,
            &mut r_b2,
        );
        assert!(!a_b2.profile.qa_index_rooms.is_empty());
        assert!(!a_b2.profile.has_qa_class_tags);

        let roof = |title: &str| {
            let s = format!("+---[ {title} ]");
            let dashes = "-".repeat(115usize.saturating_sub(s.len()));
            format!("{s}{dashes}+")
        };
        let aside_bot = format!("  +{}", " -".repeat(56)) + "+";
        let aside_roof = |t: &str| {
            let mut s = format!("  + - [ {t} ]");
            while s.len() + 2 <= 115 {
                s.push_str(" -");
            }
            while s.len() < 115 {
                s.push('-');
            }
            s.push('+');
            s
        };
        let aside_ln = |t: &str| format!("  : {t:<111}:");
        let cargo_cfg = [
            "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:".to_string(),
            cap.clone(),
            line_143(
                "BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | \
                 AUDIT --> CLOSING | [Z:+1] AUDIT",
                "[Z:+1] AUDIT",
            ),
            line_143(
                "Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | \
                 [A.3] Assert | [A.4] Emerge | [A.5] Proof | [A.6] WHY",
                "[Z:0] BLUEPRINT",
            ),
            cap.clone(),
            line_143(
                &roof(
                    "A.0: QA INDEX (class=cargo_audit | A.0 -> A.1..A.6 | \
                     AUDIT --> CLOSING) | Z=0",
                ),
                "[A.0] QA_INDEX",
            ),
            line_143(
                "| - [A.1] [VERIFY] Always Pass [RESERVED] | [A.2] [VALIDATE] \
                 Never Fail | [A.3] [ASSERT] Live",
                "[A.0] MAP_1",
            ),
            line_143(
                "| - [A.4] [EMERGE] 1-Layer Up & DAR | [A.5] [PROOF] Proof Sheet | \
                 [A.6] [WHY] WHY/Contract",
                "[A.0] MAP_2",
            ),
            line_143(&box_bot, "[A.0] END"),
            line_143(
                &roof("A.1: [VERIFY] Section 1 - Always Pass (Comment-Only [RESERVED])"),
                "[A.1] VERIFY",
            ),
            line_143(
                "| DOC: WHAT - Clean-room Cargo workspace verification gates.",
                "[A.1] DOC_WHAT",
            ),
            line_143(
                "| DOC: WHY  - Keeps .cargo/config.toml free of invalid tables.",
                "[A.1] DOC_WHY",
            ),
            line_143(
                "| DOC: HOW  - Runs cargo clippy/test externally across crates.",
                "[A.1] DOC_HOW",
            ),
            line_143(&sub_bar("A.1.1: Reserved Workspace Lanes"), "[A.1.1] LANES"),
            line_143(&box_bot, "[A.1] END"),
            line_143(
                &roof("A.2: [VALIDATE] Section 2 - Never Fail (Adversarial Faults)"),
                "[A.2] VALIDATE",
            ),
            line_143(
                "| DOC: WHAT - Rejects hostile local host paths and non-Cargo keys.",
                "[A.2] DOC_WHAT",
            ),
            line_143(
                "| DOC: WHY  - Fail-closed guarantees prevent workspace pollution.",
                "[A.2] DOC_WHY",
            ),
            line_143(
                "| DOC: HOW  - Tested via clippy and omnicheck toml.",
                "[A.2] DOC_HOW",
            ),
            line_143(&sub_bar("A.2.1: Negative Exits"), "[A.2.1] NEG"),
            line_143(&box_bot, "[A.2] END"),
            line_143(
                &roof("A.3: [ASSERT] Section 3 - Live Assertions (Dynamic Relations)"),
                "[A.3] ASSERT",
            ),
            line_143(
                "| DOC: WHAT - Live check between [alias] and workspace crates.",
                "[A.3] DOC_WHAT",
            ),
            line_143(
                "| DOC: WHY  - No hardcoded crate snapshot counts.",
                "[A.3] DOC_WHY",
            ),
            line_143("| DOC: HOW  - cargo lint & cargo t0-test.", "[A.3] DOC_HOW"),
            line_143(&sub_bar("A.3.1: Relational Targets"), "[A.3.1] LIVE"),
            line_143(&box_bot, "[A.3] END"),
            line_143(
                &roof("A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR"),
                "[A.4] EMERGE",
            ),
            line_143(
                "| DOC: WHAT - Simulates crates 1 layer up; binds Quad + DAR.",
                "[A.4] DOC_WHAT",
            ),
            line_143(
                "| DOC: WHY  - Catches upward alias/cycle drift cleanly.",
                "[A.4] DOC_WHY",
            ),
            line_143(
                "| DOC: HOW  - Forward DAG spiral + DAR_MAP below.",
                "[A.4] DOC_HOW",
            ),
            line_143(&sub_bar("A.4.1: Forward Spiral, Quad & A.4.3 DAR"), "[A.4.1] EM"),
            line_143(
                "| +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE",
                "[A.4.2] QUAD",
            ),
            line_143(
                "| DAR_MAP: sec=A.1 | target=[alias] | sec=A.4 | target=Cargo.toml",
                "[A.4.3] DAR",
            ),
            line_143(&box_bot, "[A.4] END"),
            line_143(
                &roof("A.5: [PROOF] Proof Sheet (Valid vs Sound Summary)"),
                "[A.5] PROOF",
            ),
            line_143("| DOC: WHAT - Records Proof Sheet status.", "[A.5] DOC_WHAT"),
            line_143(
                "| DOC: WHY  - Distinguishes VALID vs SOUND cleanly.",
                "[A.5] DOC_WHY",
            ),
            line_143(
                "| DOC: HOW  - validity=VALID | soundness=SOUND | \
                 t4_verdict=+1:PROCEED",
                "[A.5] DOC_HOW",
            ),
            line_143(&box_bot, "[A.5] END"),
            line_143(
                &aside_roof(
                    "A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY",
                ),
                "[A.6] WHY",
            ),
            line_143(&aside_ln("For Everyday Builders: Clear clean-room aliases."), "[A.6] HUMAN"),
            line_143(
                &aside_ln("For Intermediate Developers: Verifies .cargo/config.toml tables."),
                "[A.6] MID",
            ),
            line_143(
                &aside_ln("For Verifiers & Systems Architects: Class B cargo_audit gate."),
                "[A.6] ENGINE",
            ),
            line_143(
                &aside_ln(
                    "@audit_contract class=cargo_audit.config | archetype=data_contract | \
                     verify=true | validate=true",
                ),
                "[A.6] CONTRACT",
            ),
            line_143(
                &aside_ln(
                    "@audit_contract+ t4_tripwires=true | four_sections=true | \
                     live_assertions=true",
                ),
                "[A.6] CONTRACT+",
            ),
            line_143(
                &aside_ln(
                    "@audit_contract+ proof_sheet=true | dar_table=true | \
                     non_destructive=true | no_leak=true",
                ),
                "[A.6] CONTRACT++",
            ),
            line_143(
                &aside_ln("@audit_contract+ audience=tri | schema_tier=standard"),
                "[A.6] CONTR_3",
            ),
            line_143(&aside_bot, "[A.6] FLOOR"),
            cap,
            "# BLOCK 5:".to_string(),
        ]
        .join("\n");
        let mut r_cfg = CheckReport::default();
        let a_cfg = audit_audit_with_rules(
            Path::new("omnicode/.cargo/config.toml"),
            &cargo_cfg,
            MetadataFileKind::Toml,
            &rules,
            &mut r_cfg,
        );
        assert_eq!(
            a_cfg.tier,
            AuditTier::Standard,
            "cfg gaps: {:?}, issues: {:?}",
            a_cfg.gaps,
            r_cfg.issues
        );
        assert_eq!(r_cfg.error_count(), 0);

        // v0.1.3 bare class + dual-only + no schema_tier -> -1:OUTDATED, 0 errors, PROCEED.
        let v013_cfg = cargo_cfg
            .replace(
                "For Intermediate Developers: Verifies .cargo/config.toml tables.",
                "Legacy v0.1.3 audit rationale line.                             ",
            )
            .replace("class=cargo_audit.config", "class=cargo_audit       ")
            .replace(
                "@audit_contract+ audience=tri | schema_tier=standard",
                "Legacy v0.1.3 closing audit note.                   ",
            );
        let mut r_leg = CheckReport::default();
        let a_leg = audit_audit_with_rules(
            Path::new("omnicode/.cargo/config.toml"),
            &v013_cfg,
            MetadataFileKind::Toml,
            &rules,
            &mut r_leg,
        );
        assert_eq!(r_leg.verdict(), T4Verdict::Proceed, "{:?}", r_leg.issues);
        assert_eq!(r_leg.error_count(), 0);
        assert_eq!(a_leg.tier, AuditTier::AlignedOutdated, "gaps: {:?}", a_leg.gaps);
        assert!(a_leg.gaps.iter().any(|g| g.starts_with("legacy:v0.2-subclass")));
        assert!(a_leg.gaps.iter().any(|g| g.starts_with("legacy:v0.2-schema-tier")));
        assert!(a_leg.gaps.iter().any(|g| g.starts_with("legacy:v0.2-tri-audience")));

        // v0.2.0 explicit schema_tier=minimum with dotted subclass -> 0:MINIMAL, 0 errors.
        let v020_min = cargo_cfg
            .replace(
                "For Intermediate Developers: Verifies .cargo/config.toml tables.",
                "Compact v0.2.0 minimum audit note.                              ",
            )
            .replace(
                "@audit_contract+ audience=tri | schema_tier=standard",
                "@audit_contract+ schema_tier=minimum                ",
            );
        let mut r_min = CheckReport::default();
        let a_min = audit_audit_with_rules(
            Path::new("omnicode/.cargo/config.toml"),
            &v020_min,
            MetadataFileKind::Toml,
            &rules,
            &mut r_min,
        );
        assert_eq!(r_min.verdict(), T4Verdict::Proceed, "{:?}", r_min.issues);
        assert_eq!(r_min.error_count(), 0);
        assert_eq!(a_min.tier, AuditTier::Minimal, "gaps: {:?}", a_min.gaps);
    }

    #[test]
    fn test_audit_sec3_cmake_nested_foreach_in_lists_and_delegation() {
        let rules = RuleSet::builtin_rev5();
        let matrix_mod = concat!(
            "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n",
            "# Verification + Validation (+1 / 0 / -1 / NULL tripwires)\n",
            "# @audit_contract class=cmake_module | archetype=cmake_vv\n",
            "# @audit_contract+ ctest_targets=43 | verify=true | validate=true | no_leak=true\n",
            "foreach(_hdr IN LISTS OMNI_BEDROCK_PUBLIC_HEADERS)\nendforeach()\n",
            "if(NOT _hdr_count EQUAL 33)\nendif()\n",
            "foreach(c_std IN ITEMS 99 11 17 23)\n",
            "  foreach(suite IN ITEMS a b c d e f g)\n",
            "    omnicode_add_track0_probe(p \"s\" \"C\" \"${c_std}\")\n",
            "  endforeach()\n",
            "endforeach()\n",
            "omnicode_add_track0_probe(omnicode_asm \"h\" \"ASM\" \"99\")\n",
            "foreach(cxx_std IN ITEMS 20 23)\n",
            "  foreach(suite IN ITEMS a b c d e f g)\n",
            "    omnicode_add_track0_probe(px \"s\" \"CXX\" \"${cxx_std}\")\n",
            "  endforeach()\n",
            "endforeach()\n",
            "if(NOT _probe_total EQUAL 43)\nendif()\n",
            "# BLOCK 5:\n",
        );
        let mut r_mod = CheckReport::default();
        let a_mod = audit_audit_with_rules(
            Path::new("cmake/track_0/probe_matrix.cmake"),
            matrix_mod,
            MetadataFileKind::Cmake,
            &rules,
            &mut r_mod,
        );
        assert_eq!(a_mod.profile.observed_ctest_targets, Some(43));
        assert_eq!(a_mod.profile.cmake_expected_total, Some(43));
        assert_eq!(r_mod.error_count(), 0, "{:?}", r_mod.issues);

        let delegated_root = concat!(
            "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n",
            "# Verification + Validation\n",
            "# @audit_contract class=cmake_orchestrator | archetype=cmake_vv\n",
            "# @audit_contract+ ctest_targets=43 | verify=true | validate=true | no_leak=true\n",
            "include(track_0/probe_matrix)\n",
            "if(NOT OMNI_TRACK0_PROBE_TOTAL EQUAL 43)\nendif()\n",
            "# BLOCK 5:\n",
        );
        let mut r_root = CheckReport::default();
        let a_root = audit_audit_with_rules(
            Path::new("CMakeLists.txt"),
            delegated_root,
            MetadataFileKind::Cmake,
            &rules,
            &mut r_root,
        );
        assert!(a_root.profile.cmake_delegates_probe_include);
        assert_eq!(r_root.error_count(), 0, "{:?}", r_root.issues);
    }

    #[test]
    fn test_audit_sec3_all_aligned_templates_standard_and_cpp_negative_gates() {
        let rules = RuleSet::builtin_rev5();
        let cases: &[(&str, MetadataFileKind, &str, &str)] = &[
            (
                "audit_block.toml",
                MetadataFileKind::Toml,
                "#",
                include_str!("../../../../../templates/toml/audit_block.toml"),
            ),
            (
                "Cargo.toml",
                MetadataFileKind::Toml,
                "#",
                include_str!("../../../../../templates/toml/audit_block_cargo.toml"),
            ),
            (
                "CMakeLists.txt",
                MetadataFileKind::Cmake,
                "#",
                include_str!("../../../../../templates/cmake/audit_block.cmake"),
            ),
            (
                "cmake/audit_block_module.cmake",
                MetadataFileKind::Cmake,
                "#",
                include_str!("../../../../../templates/cmake/audit_block_module.cmake"),
            ),
            (
                "audit_block.h",
                MetadataFileKind::C,
                "//",
                include_str!("../../../../../templates/c/audit_block.h"),
            ),
            (
                "audit_block_sub_orchestrator.h",
                MetadataFileKind::C,
                "//",
                include_str!("../../../../../templates/c/audit_block_sub_orchestrator.h"),
            ),
            (
                "audit_block.c",
                MetadataFileKind::C,
                "//",
                include_str!("../../../../../templates/c/audit_block.c"),
            ),
            (
                "audit_block.hpp",
                MetadataFileKind::C,
                "//",
                include_str!("../../../../../templates/c/audit_block.hpp"),
            ),
            (
                "audit_block.cpp",
                MetadataFileKind::C,
                "//",
                include_str!("../../../../../templates/c/audit_block.cpp"),
            ),
        ];
        for &(fname, kind, pfx, src) in cases {
            let full = format!(
                "{pfx} BLOCK 1:\n{pfx} BLOCK 2:\n{pfx} BLOCK 3:\n{src}{pfx} BLOCK 5:\n"
            );
            let mut rep = CheckReport::default();
            let assess = audit_audit_with_rules(Path::new(fname), &full, kind, &rules, &mut rep);
            assert_eq!(rep.error_count(), 0, "{fname} -> {:?}", rep.issues);
            assert_eq!(
                assess.tier,
                AuditTier::Standard,
                "{fname} expected Standard, gaps={:?}",
                assess.gaps
            );
        }

        // Extension/class mismatch across .h / .c / .hpp / .cpp must fail.
        let h_tmpl = format!(
            "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n{}// BLOCK 5:\n",
            include_str!("../../../../../templates/c/audit_block.h")
        );
        let mut r_hc = CheckReport::default();
        let a_hc = audit_audit_with_rules(
            Path::new("wrong_unit.c"),
            &h_tmpl,
            MetadataFileKind::C,
            &rules,
            &mut r_hc,
        );
        assert_eq!(a_hc.tier, AuditTier::Misaligned);
        assert!(r_hc.issues.iter().any(|i| i.message.contains("expected unit|entry|probe")));

        let hpp_tmpl = format!(
            "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n{}// BLOCK 5:\n",
            include_str!("../../../../../templates/c/audit_block.hpp")
        );
        let mut r_cpp = CheckReport::default();
        let a_cpp = audit_audit_with_rules(
            Path::new("wrong_unit.cpp"),
            &hpp_tmpl,
            MetadataFileKind::C,
            &rules,
            &mut r_cpp,
        );
        assert_eq!(a_cpp.tier, AuditTier::Misaligned);
        assert!(r_cpp.issues.iter().any(|i| i.message.contains("expected unit|entry|probe")));

        // C++ -fno-exceptions and -fno-rtti rejection in Block 4.
        let cpp_bad = concat!(
            "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n// BLOCK 4:\n",
            "// @audit_contract class=cpp_header | archetype=cpp_header_abi | no_leak=true\n",
            "inline int bad_exc(int x) { if (x < 0) { throw x; } return x; }\n",
            "inline void* bad_rtti(void* p) { return dynamic_cast<void*>(p); }\n",
            "// BLOCK 5:\n",
        );
        let mut r_bad = CheckReport::default();
        let a_bad = audit_audit_with_rules(
            Path::new("bad_audit.hpp"),
            cpp_bad,
            MetadataFileKind::C,
            &rules,
            &mut r_bad,
        );
        assert_eq!(a_bad.tier, AuditTier::Misaligned);
        assert!(r_bad.issues.iter().any(|i| i.message.contains("-fno-exceptions")));
        assert!(r_bad.issues.iter().any(|i| i.message.contains("-fno-rtti")));

        // Opt-in domain, subsystems & per-room T4_COND honesty checks.
        let t4_ok = concat!(
            "// BLOCK 1:\n// @tags domain:prelude class:c_header\n",
            "// BLOCK 2:\n// BLOCK 3:\n// @body_contract class=c_header | subsystems=3\n",
            "// BLOCK 4:\n",
            "// A.1: [VERIFY] Always Pass\n",
            "// T4_COND A.1: +1=PROCEED | 0=AWAIT | -1=ROLLBACK | NULL=HALT\n",
            "// A.2: [VALIDATE] Never Fail\n",
            "// T4_COND A.2: +1=PROCEED | 0=AWAIT | -1=ROLLBACK | NULL=HALT\n",
            "// A.3: [ASSERT] Live Relations\n",
            "// T4_COND A.3: +1=PROCEED | 0=AWAIT | -1=ROLLBACK | NULL=HALT\n",
            "// A.4: [EMERGE] 1-Layer Up\n",
            "// T4_COND A.4: +1=PROCEED | 0=AWAIT | -1=ROLLBACK | NULL=HALT\n",
            "// @audit_contract class=c_header | domain=prelude | subsystems=3 | ",
            "t4_conditions=true\n",
            "// BLOCK 5:\n",
        );
        let mut r_t4_ok = CheckReport::default();
        let a_t4_ok = audit_audit_with_rules(
            Path::new("dialect.h"),
            t4_ok,
            MetadataFileKind::C,
            &rules,
            &mut r_t4_ok,
        );
        assert_ne!(a_t4_ok.tier, AuditTier::Misaligned);
        assert_eq!(r_t4_ok.error_count(), 0);
        assert_eq!(a_t4_ok.profile.rooms_with_t4_conditions, vec![1, 2, 3, 4]);

        let t4_bad = t4_ok
            .replace("domain=prelude", "domain=scan")
            .replace("subsystems=3 | t4_conditions", "subsystems=2 | t4_conditions")
            .replace("T4_COND A.4:", "NOTE A.4:");
        let mut r_t4_bad = CheckReport::default();
        let a_t4_bad = audit_audit_with_rules(
            Path::new("dialect.h"),
            &t4_bad,
            MetadataFileKind::C,
            &rules,
            &mut r_t4_bad,
        );
        assert_eq!(a_t4_bad.tier, AuditTier::Misaligned);
        assert!(r_t4_bad.issues.iter().any(|i| i.message.contains("domain:prelude")));
        assert!(r_t4_bad.issues.iter().any(|i| i.message.contains("subsystems=3")));
        assert!(r_t4_bad.issues.iter().any(|i| i.message.contains("proof rooms [4]")));

        // Opt-in 4-Signal Quad (`signal_quad=true`) honesty verification.
        let old_c6 = concat!(
            ": @audit_contract+ schema_tier=template_schema | subsections=6 | groups=6",
            "                                       :",
        );
        let new_c6 = concat!(
            ": @audit_contract+ schema_tier=template_schema | subsections=6 | groups=6 | ",
            "signal_quad=true                    :",
        );
        let quad_missing_clear = format!(
            "// BLOCK 1:\n// @tags domain:prelude class:c_opening.header\n\
             // BLOCK 2:\n// BLOCK 3:\n// @body_contract class=c_body.header | subsystems=3\n\
             {}\n// BLOCK 5:\n",
            include_str!("../../../../../templates/c/audit_block.h").replacen(old_c6, new_c6, 1)
        );
        let mut r_qm = CheckReport::default();
        let a_qm = audit_audit_with_rules(
            Path::new("quad_bad.h"),
            &quad_missing_clear,
            MetadataFileKind::C,
            &rules,
            &mut r_qm,
        );
        assert_eq!(a_qm.tier, AuditTier::Misaligned);
        assert!(r_qm.issues.iter().any(|i| i.message.contains("OMNI_CLEAR_IF")));

        let catch_row = concat!(
            "  return OMNI_CATCH_OR(nominal_ok, OMNI_TMPL_PROCEED, OMNI_TMPL_AWAIT);",
            "                                            // ==| || [A.3.1] CAT_RET ||",
        );
        let clear_and_catch = format!(
            "{:<117}// | || [A.3.1] CLR_RET ||\n{}",
            "  OMNI_CLEAR_IF(nominal_ok, OMNI_TMPL_PROCEED);",
            catch_row,
        );
        let quad_ok = quad_missing_clear.replacen(catch_row, &clear_and_catch, 1);
        let mut r_qo = CheckReport::default();
        let a_qo = audit_audit_with_rules(
            Path::new("quad_ok.h"),
            &quad_ok,
            MetadataFileKind::C,
            &rules,
            &mut r_qo,
        );
        assert_eq!(a_qo.tier, AuditTier::Standard, "gaps={:?} issues={:?}", a_qo.gaps, r_qo.issues);
        assert!(a_qo.profile.observed_signal_quad);
        assert!(a_qo.profile.observed_c_quad_code);
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence & Lifecycle (Self-Audit & Readiness Check)
    // -------------------------------------------------------------------------

    #[test]
    fn test_audit_sec4_emergence_readiness() {
        assert!(audit_self_audit().is_ok());
        assert!(is_audit_auditor_ready());
    }
}

/// Returns `true` when [`audit_self_audit`] succeeds cleanly.
pub fn is_audit_auditor_ready() -> bool {
    audit_self_audit().is_ok()
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Live QA Verdict Handoff Signal & 4-Tier Unit Test Readiness )
// =============================================================================
// Handshake: AUDIT VERIFIED --> CLOSING EXECUTABLE OUTPUT (auditors::audit READY).
