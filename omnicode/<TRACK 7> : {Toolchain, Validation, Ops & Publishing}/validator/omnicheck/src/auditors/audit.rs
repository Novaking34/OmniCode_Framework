// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Fractal Audit Block Auditor: A.0..A.K QA Bench & V&V Honesty )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/audit.rs
// @id            omnicode.track7.validator.omnicheck.auditors.audit
// @layer         Track 7: Automated Toolchain - Fractal Block 4 Audit Auditor
// @archetype     operational | sovereign_audit_validator
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-22
// @updated       2026-11-23
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck`)
// @role          Classify Block 4 Conformance, Audit A.0..A.K QA & Contract Truth
// @maturity      Rev 5 5-Block Hardened | 3-Tier Fractal QA Bench Auditor
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) single-pass Block 4 QA extractor, V&V & T4 honesty verifier
// @seams         in: core + rules + metadata | out: all format auditors + cli
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Classifies Block 4 cleanly into -1:ROLLBACK, 0:PASSED_OUTDATED,
//                   or +1:STANDARD without breaking clean legacy Rev 5 files.
//                3. Enforces Non-Destructive QA (no rm -rf / file(REMOVE)), zero
//                   Block 2/3/5 leakage, and honest @audit_contract guarantees.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Validates Block 4 (`AUDIT BLOCK`) as each file's fractal V&V inspection
//   station and pre-flight QA interlock before execution leaves Block 4 for
//   live output in Block 5 (`CLOSING BLOCK` = output & final send-off).
//
//   ### For Everyday Builders & Non-Programmers:
//   Checks the factory quality-assurance bay (`A.0..A.K`) of each file to make
//   sure static build checks (Verification), live run suites (Validation), and
//   `T4` emergency brakes (`+1/0/-1/NULL`) are separated, non-destructive, and
//   truthful about what the test bay actually covers.
//
//   ### For Systems Programmers & Validator Architects:
//   Reuses `core::find_audit_frame_span` and `metadata::inspect_framed_image_span`
//   to enforce `140`-col Sovereign Vellum QA frames, parses `[dev-dependencies]`
//   emptiness, CMake `foreach(... IN ITEMS ...)` * `add_test(` arities, and
//   verifies declared `@audit_contract` promises without silent false-greens.
// =============================================================================

//! Fractal Block 4 (`AUDIT BLOCK`) QA Bench, V&V & contract truth auditor.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Auditor Identifier, Audit Contract Profile & Three-Tier Assessment )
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
    AuditTier, CheckReport, find_audit_frame_span, is_block_banner_line, strip_unquoted_hash,
};
use crate::rules::RuleSet;

/// Canonical module identifier registered inside `ACTIVE_AUDITORS`.
pub const AUDIT_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.audit";

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Deterministic Audit Contract Profile & Assessment
// -----------------------------------------------------------------------------

/// Deterministic Block 4 QA vector extracted from `A.0..A.K` rooms and active
/// verification/validation definitions for `@audit_contract` honesty checks.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AuditContractProfile {
    /// Declared `@audit_contract` key-value promises (lowercased keys).
    pub declared_contract: BTreeMap<String, String>,
    /// Detected `A.1..A.9` QA room declarations inside Block 4.
    pub rooms_found: Vec<String>,
    /// Detected `Z=+1`, `Z=0`, `Z=-1` structural relief markers inside Block 4.
    pub z_markers_found: Vec<String>,
    /// True when a `BLOCK 4:` banner line exists in the buffer.
    pub has_block4_banner: bool,
    /// True when Block 4 opens a wide `140`-col Sovereign Audit Frame.
    pub has_140_frame: bool,
    /// True when Block 4 declares `A.0` (`QA Index`) inside its top atrium.
    pub has_qa_map: bool,
    /// True when Block 4 contains non-empty QA rooms or active test code.
    pub has_content: bool,
    /// True when Block 4 flow-handoff markers (`AUDIT`, `CLOSING`, `T4`, `-->`) appear.
    pub has_flow_gate: bool,
    /// True when dual-audience Block 4 WHY rationale appears (`Everyday` + `Systems`).
    pub has_dual_audience: bool,
    /// True when Block 2, Block 3, or Block 5 sections leaked into Block 4.
    pub has_block_leakage: bool,
    /// True when active destructive cleanup commands (`rm -rf`, `file(REMOVE`) appear.
    pub has_destructive_ops: bool,
    /// True when `[dev-dependencies]` / `[ [dev-dependencies] ]` appears in Block 4.
    pub dev_deps_declared: bool,
    /// True when `[dev-dependencies]` contains zero dependency entries.
    pub dev_deps_empty: bool,
    /// Observed count of CTest targets computed from loops/rosters when present.
    pub observed_ctest_targets: Option<usize>,
    /// Expected CTest total from `if(NOT ... EQUAL N)` parity guard when present.
    pub cmake_expected_total: Option<usize>,
    /// True when `T4` tripwire grammar (`+1`, `0`, `-1`, `NULL` / `t4_halt_conditions`) appears.
    pub has_t4_tripwires: bool,
    /// True when both Verification (`verify`) and Validation (`validate`) signals appear.
    pub has_v_and_v_separation: bool,
    /// Count of compile-time `OMNI_STATIC_ASSERT` / `static_assert` pins in C Block 4.
    pub observed_c_static_asserts: usize,
    /// True when active C Block 4 defines a `_self_audit` fn or `PREFLIGHT_OK` probe.
    pub observed_c_self_audit: bool,
    /// True when Block 4 labels distinguish Catch, Throw, and Tripwire signal tiers.
    pub observed_signal_triad: bool,
    /// True when forbidden heap allocator calls appear in active Block 4 C code.
    pub observed_has_heap_alloc: bool,
    /// Hard geometry faults observed inside a declared `140`-col Block 4 Frame.
    pub frame_geometry_errors: Vec<(usize, String)>,
    /// Direct contradictions between declared `@audit_contract` and live Block 4 QA.
    pub contradictions: Vec<String>,
}

/// Complete three-tier Block 4 assessment outcome for a single audited file.
#[derive(Debug, Clone)]
pub struct AuditAssessment {
    /// Final three-tier classification (`Standard`, `AlignedOutdated`, `Misaligned`).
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
    let mut prof = AuditContractProfile::default();
    let lines: Vec<&str> = text.lines().collect();

    let mut block4_idx = None;
    let mut block5_idx = lines.len();
    for (i, line) in lines.iter().enumerate() {
        if block4_idx.is_none() && is_block_banner_line(line, "BLOCK 4:") {
            block4_idx = Some(i);
        } else if block4_idx.is_some() && is_block_banner_line(line, "BLOCK 5:") {
            block5_idx = i;
            break;
        }
    }

    let Some(b4_idx) = block4_idx else {
        return prof;
    };
    prof.has_block4_banner = true;
    let b4_line = b4_idx + 1;
    let b5_line = block5_idx + 1;

    if kind.supports_vault_140()
        && let Some((start_ln, end_ln)) = find_audit_frame_span(
            text,
            b4_line,
            b5_line,
            rules.max_line_cols,
            rules.vault_cols,
        )
    {
        prof.has_140_frame = true;
        let span = &lines[start_ln.saturating_sub(1)..end_ln.min(lines.len())];
        prof.frame_geometry_errors = inspect_framed_image_span(
            span,
            start_ln,
            "BLOCK 4 (Audit Frame)",
            matches!(kind, MetadataFileKind::Frame | MetadataFileKind::Tablet),
            rules,
        );
    }

    let block_slice = &lines[b4_idx..block5_idx.min(lines.len())];
    scan_block4_slice(block_slice, b4_line, kind, rules, &mut prof);
    verify_audit_contract_consistency(block_slice, kind, rules, &mut prof);
    prof
}

/// Scans Block 4 lines for rooms, Z-markers, flow/audience/V&V cues, active code,
/// CTest loop arity, `[dev-dependencies]` emptiness, leaks, and destructive ops.
fn scan_block4_slice(
    block_slice: &[&str],
    scan_start_ln: usize,
    kind: MetadataFileKind,
    rules: &RuleSet,
    prof: &mut AuditContractProfile,
) {
    let mut has_why = false;
    let mut has_everyday = false;
    let mut has_systems = false;
    let mut has_arrow = false;
    let mut flow_seen: BTreeSet<String> = BTreeSet::new();
    let mut has_verify_signal = false;
    let mut has_validate_signal = false;
    let mut has_catch = false;
    let mut has_throw = false;
    let mut has_tripwire = false;
    let mut in_c_block_comment = false;
    let mut t4_tokens: BTreeSet<&'static str> = BTreeSet::new();

    let mut in_dev_deps = false;
    let mut cmake_foreach_arity: usize = 1;
    let mut cmake_add_tests: usize = 0;
    let mut last_room: usize = 0;

    for (rel_idx, &raw_line) in block_slice.iter().enumerate() {
        let line_no = scan_start_ln + rel_idx;
        if kind == MetadataFileKind::Adoc && raw_line.trim() == "////" {
            last_room = 0;
        }
        let clean = strip_metadata_line_decor(raw_line, rules.vault_cols);
        parse_audit_contract_directives(raw_line, &clean, &mut prof.declared_contract);

        for z in ["Z=+1", "Z=0", "Z=-1"] {
            if contains_z_compact(raw_line, z) && !prof.z_markers_found.iter().any(|x| x == z) {
                prof.z_markers_found.push(z.to_string());
            }
        }

        detect_qa_room_and_markers(&clean, line_no, &mut last_room, prof);

        let upper = clean.to_ascii_uppercase();
        if upper.contains("WHY") {
            has_why = true;
        }
        if upper.contains("EVERYDAY") || upper.contains("NON-PROGRAMMER") {
            has_everyday = true;
        }
        if upper.contains("SYSTEMS") || upper.contains("ARCHITECT") || upper.contains("VERIFIER") {
            has_systems = true;
        }
        if upper.contains("VERIF") {
            has_verify_signal = true;
        }
        if upper.contains("VALID") {
            has_validate_signal = true;
        }
        if !clean.starts_with("+---") {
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
        if clean.contains("-->") || upper.contains("GATE") || upper.contains("HANDOFF") {
            has_arrow = true;
        }
        for marker in &rules.audit_flow_markers {
            if upper.contains(&marker.to_ascii_uppercase()) {
                flow_seen.insert(marker.clone());
            }
        }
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

        if kind == MetadataFileKind::C {
            inspect_c_block4_line(raw_line, rules, &mut in_c_block_comment, prof);
        }

        let Some(active) = extract_active_code_line(raw_line, kind) else {
            continue;
        };
        if active.is_empty() {
            continue;
        }
        prof.has_content = true;

        let active_low = active.to_ascii_lowercase();
        let is_destructive = if matches!(kind, MetadataFileKind::Rust | MetadataFileKind::C) {
            let scoped_tmp = active_low.contains("&tmp")
                || active_low.contains("&dir")
                || active_low.contains("self.path");
            (active_low.contains("remove_dir_all(") && !scoped_tmp)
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

        scan_dev_deps_and_ctest(
            active,
            &active_low,
            kind,
            &mut in_dev_deps,
            &mut cmake_foreach_arity,
            &mut cmake_add_tests,
            prof,
        );
    }

    if cmake_add_tests > 0 {
        prof.observed_ctest_targets = Some(cmake_add_tests);
    }
    prof.has_dual_audience = has_why && has_everyday && has_systems;
    prof.has_flow_gate =
        has_arrow && rules.audit_flow_markers.iter().all(|m| flow_seen.contains(m));
    prof.has_v_and_v_separation = has_verify_signal && has_validate_signal;
    prof.observed_signal_triad = has_catch && has_throw && has_tripwire;
    if !prof.has_t4_tripwires {
        prof.has_t4_tripwires = t4_tokens.contains("+1")
            && t4_tokens.contains("-1")
            && (t4_tokens.contains("NULL") || t4_tokens.contains("T4"));
    }
    if !prof.rooms_found.is_empty() {
        prof.has_content = true;
    }
}

/// Inspects a C/C++ Block 4 line for Block 5 echo leakage, hosted includes/allocs,
/// `OMNI_STATIC_ASSERT` pins, and runtime `_self_audit` / `PREFLIGHT_OK` probes.
fn inspect_c_block4_line(
    raw_line: &str,
    rules: &RuleSet,
    in_c_block_comment: &mut bool,
    prof: &mut AuditContractProfile,
) {
    if raw_line.contains("@scripture_web_echo") {
        prof.has_block_leakage = true;
    }
    let code = strip_c_comments_on_line(raw_line, in_c_block_comment);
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
        prof.observed_c_static_asserts += 1;
    }
    if active.contains("_self_audit") || active.contains("PREFLIGHT_OK") {
        prof.observed_c_self_audit = true;
    }
}

/// Parses `@audit_contract` and `@audit_contract+` continuation directives into `out`.
fn parse_audit_contract_directives(
    raw_line: &str,
    clean: &str,
    out: &mut BTreeMap<String, String>,
) {
    let trimmed = raw_line.trim();
    let payload = clean
        .strip_prefix("@audit_contract+")
        .or_else(|| clean.strip_prefix("@audit_contract"))
        .or_else(|| trimmed.strip_prefix("# @audit_contract+"))
        .or_else(|| trimmed.strip_prefix("# @audit_contract"))
        .or_else(|| trimmed.strip_prefix("// @audit_contract+"))
        .or_else(|| trimmed.strip_prefix("// @audit_contract"))
        .or_else(|| trimmed.strip_prefix(": @audit_contract+"))
        .or_else(|| trimmed.strip_prefix(": @audit_contract"));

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

/// Detects `A.0:` QA Index and monotonic `A.1..A.9:` QA room declarations cleanly.
fn detect_qa_room_and_markers(
    clean: &str,
    line_no: usize,
    last_room: &mut usize,
    prof: &mut AuditContractProfile,
) {
    if !clean.contains("BLOCK 4:") {
        for n in 0..=9usize {
            let colon = format!("A.{n}:");
            let paren = format!("(A.{n})");
            let code = format!("(`A.{n}`)");
            if clean.contains(&colon) || clean.contains(&paren) || clean.contains(&code) {
                if n == 0 {
                    prof.has_qa_map = true;
                } else {
                    let tag = format!("A.{n}");
                    if !prof.rooms_found.iter().any(|r| r == &tag) {
                        prof.rooms_found.push(tag.clone());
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
                break;
            }
        }
    }
    if clean.contains("QA INDEX") || clean.contains("QA MAP") {
        prof.has_qa_map = true;
    }
}

/// Extracts active code payload from a Block 4 line while ignoring pure comment/box
/// prose so explanatory examples do not trigger false-positive leakage or `rm -rf`.
fn extract_active_code_line(raw_line: &str, kind: MetadataFileKind) -> Option<&str> {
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
    cmake_foreach_arity: &mut usize,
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
        if let Some((lhs, rhs)) = active.split_once(":=")
            && lhs.trim() == "ctest_total"
            && let Ok(n) = rhs.trim().parse::<usize>()
        {
            prof.observed_ctest_targets = Some(n);
        }
    } else if kind == MetadataFileKind::Cmake {
        if trimmed.starts_with("foreach(")
            && let Some(idx) = trimmed.find(" items ")
        {
            let rest = trimmed[idx + " items ".len()..]
                .trim_end_matches(')')
                .trim();
            *cmake_foreach_arity = rest.split_whitespace().count().max(1);
        } else if trimmed.starts_with("endforeach(") {
            *cmake_foreach_arity = 1;
        } else if trimmed.starts_with("add_test(")
            || trimmed.starts_with("omnicode_add_track0_probe(")
        {
            *cmake_add_tests += *cmake_foreach_arity;
        } else if trimmed.starts_with("if(not ")
            && let Some(idx) = trimmed.find(" equal ")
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

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Live `@audit_contract` Honesty Cross-Check & Classifier
// -----------------------------------------------------------------------------

/// Verifies every declared `@audit_contract` promise against live Block 4 evidence
/// so fabricated contracts fail deterministically with clear diagnostics.
fn verify_audit_contract_consistency(
    block_slice: &[&str],
    kind: MetadataFileKind,
    _rules: &RuleSet,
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
    for (k, v) in &prof.declared_contract {
        if v.is_empty() {
            prof.contradictions
                .push(format!("@audit_contract key '{k}' has empty value"));
            continue;
        }
        match k.as_str() {
            "archetype" => {}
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
                    None if matches!(kind, MetadataFileKind::Cmake | MetadataFileKind::Slate) => {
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
            "t4_tripwires" if v == "true" && !prof.has_t4_tripwires => {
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
                Ok(_) => {}
                Err(_) => prof.contradictions.push(format!(
                    "@audit_contract key 'static_asserts={v}' is not a valid uint"
                )),
            },
            "self_audit"
                if v == "true" && kind == MetadataFileKind::C && !prof.observed_c_self_audit =>
            {
                prof.contradictions.push(
                    "@audit_contract claims self_audit=true without _self_audit/PREFLIGHT_OK"
                        .to_string(),
                );
            }
            "signal_triad" if v == "true" && !prof.observed_signal_triad => {
                prof.contradictions.push(
                    "@audit_contract claims signal_triad=true without Catch/Throw/Tripwire"
                        .to_string(),
                );
            }
            "zero_heap" if v == "true" && prof.observed_has_heap_alloc => {
                prof.contradictions.push(
                    "@audit_contract claims zero_heap=true while heap allocator appeared"
                        .to_string(),
                );
            }
            _ => {}
        }
    }
}

/// Audits Block 4 QA Bench for one file, pushing blocking errors on `FAILED`
/// violations and recording `[AUDIT]` tier counters cleanly on `report`.
pub fn audit_audit_with_rules(
    path: &Path,
    text: &str,
    kind: MetadataFileKind,
    rules: &RuleSet,
    report: &mut CheckReport,
) -> AuditAssessment {
    let profile = extract_audit_profile_with_rules(text, kind, rules);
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

    let enforce_guard = kind != MetadataFileKind::Adoc;
    if rules.audit_forbid_block_leakage && enforce_guard && profile.has_block_leakage {
        hard_failed = true;
        report.push_error(
            path,
            None,
            "Block leakage in BLOCK 4: Block 2/3/5 tables or build defs in AUDIT BLOCK",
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

    if kind.supports_vault_140() && rules.audit_require_frame_140 && !profile.has_140_frame {
        gaps.push(format!(
            "frame-{} (missing 140-col Block 4 QA Frame)",
            rules.vault_cols
        ));
    }

    if rules.audit_require_qa_map && !profile.has_qa_map {
        gaps.push("qa-map (missing A.0: QA Index)".to_string());
    }
    if rules.audit_require_non_empty && (profile.rooms_found.is_empty() || !profile.has_content) {
        gaps.push("rooms-content (missing A.1..A.K chambers or QA body)".to_string());
    }
    if rules.audit_require_flow_gate && !profile.has_flow_gate {
        gaps.push("flow-gate (missing AUDIT --> CLOSING & T4 gate)".to_string());
    }
    if rules.audit_require_dual_audience && !profile.has_dual_audience {
        gaps.push("dual-audience (missing WHY Everyday + Systems rationale)".to_string());
    }
    if rules.audit_require_contract && profile.declared_contract.is_empty() {
        gaps.push("audit-contract (missing @audit_contract declaration)".to_string());
    }

    let tier = if hard_failed {
        AuditTier::Misaligned
    } else if gaps.is_empty() {
        AuditTier::Standard
    } else {
        AuditTier::AlignedOutdated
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

/// Executes O(1) in-memory verification of Block 4 3-tier classification and
/// non-destructive / `@audit_contract` honesty checks.
///
/// # Errors
/// Returns a static diagnostic string if classification or honesty gates drift.
pub fn audit_self_audit() -> Result<(), &'static str> {
    let rules = RuleSet::builtin_rev5();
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
        return Err("audit self-audit failed: clean legacy did not yield PASSED_OUTDATED");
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
            cap.clone(),
            row_hull(
                "BLOCK 4: AUDIT PROCEDURES BLOCK (Verification + Validation Bench)",
                "Z=+1 | A.0",
            ),
            row_hull(
                &format!(
                    "+---[ A.0: QA INDEX & AUDIT --> CLOSING GATE ] {}+",
                    "-".repeat(63)
                ),
                "Z=0 | [A.0]",
            ),
            row_hull(
                &format!(
                    "| {:<110}|",
                    "WHY Everyday: Checks test gates. WHY Systems: V&V + T4 interlock."
                ),
                "Z=-1 | WHY",
            ),
            row_hull(
                &format!(
                    "| {:<110}|",
                    "[A.1] Zero-Dep Firewall | [A.2] V&V & T4 Tripwires"
                ),
                "Z=-1 | MAP",
            ),
            row_hull(
                &format!(
                    "| {:<110}|",
                    "@audit_contract archetype=qa_bench | verify=true | validate=true"
                ),
                "Z=-1 | CONTRACT",
            ),
            row_hull(
                &format!(
                    "| {:<110}|",
                    "@audit_contract+ t4_tripwires=true | dev_deps_empty=true | \
                     non_destructive=true | no_leak=true"
                ),
                "Z=-1 | CONTRACT",
            ),
            row_hull(&box_bot, "Z=0 | [/A.0]"),
            row_hull(
                &format!("+---[ A.1: ZERO-DEP DEV FIREWALL ] {}+", "-".repeat(76)),
                "Z=0 | A.1: DEPS",
            ),
            row_code("[dev-dependencies]", "Z=+1 | [dev-dep]"),
            row_hull(&box_bot, "Z=0 | [/A.1]"),
            row_hull(
                &format!(
                    "+---[ A.2: T4 TRIPWIRE & V&V METADATA ] {}+",
                    "-".repeat(71)
                ),
                "Z=0 | A.2: V&V",
            ),
            row_code("[package.metadata.audit]", "Z=+1 | [audit]"),
            row_code(
                "verify_calipers = [\"80_col_banner\", \"100_col_code\"]",
                "Z=0 | VERIFY",
            ),
            row_code(
                "validate_ladders = [\"unit\", \"functional\", \"integrated\", \"system\"]",
                "Z=0 | VALIDATE",
            ),
            row_code(
                "t4_halt_conditions = [\"+1\", \"0\", \"-1\", \"NULL\"]",
                "Z=0 | T4",
            ),
            row_hull(&box_bot, "Z=0 | [/A.2]"),
            cap,
            "# BLOCK 5: CLOSING BLOCK".to_string(),
        ]
        .join("\n")
    }

    fn sample_standard_c_audit_header() -> String {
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
            cap.clone(),
            row_hull(
                "BLOCK 4: AUDIT PROCEDURES BLOCK (Verification, Self-Audit & Triad)",
                "Z=+1 | A.0",
            ),
            row_hull(
                &format!("+---[ A.0: QA INDEX & AUDIT --> CLOSING GATE ] {}+", "-".repeat(62)),
                "Z=0 | [A.0]",
            ),
            row_hull(
                &format!(
                    "| {:<109}|",
                    "WHY Everyday: Micro-checks gate output. WHY Systems: Static+self_audit+T4."
                ),
                "Z=-1 | WHY",
            ),
            row_hull(
                &format!("| {:<109}|", "[A.1] Static Pins | [A.2] Self Audit | [A.3] Signal Triad"),
                "Z=-1 | MAP",
            ),
            row_hull(
                &format!(
                    "| {:<109}|",
                    "@audit_contract archetype=c_header|verify=true|validate=true|static_asserts=1"
                ),
                "Z=-1 | CONTRACT",
            ),
            row_hull(
                &format!(
                    "| {:<109}|",
                    concat!(
                        "@audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|",
                        "zero_heap=true|no_leak=true"
                    )
                ),
                "Z=-1 | CONTRACT+",
            ),
            row_hull(&box_bot, "Z=0 | [/A.0]"),
            row_hull(
                &format!("+---[ A.1: STATIC PINS ] {}+", "-".repeat(85)),
                "Z=0 | A.1: PINS",
            ),
            row_code("OMNI_STATIC_ASSERT(1 == 1, pin_ok, \"pin\");", "Z=+1 | PIN"),
            row_hull(&box_bot, "Z=0 | [/A.1]"),
            row_hull(
                &format!("+---[ A.2: SELF AUDIT ] {}+", "-".repeat(86)),
                "Z=0 | A.2: AUDIT",
            ),
            row_code("static inline int omni_hdr_self_audit(void) { return 1; }", "Z=0 | SELF"),
            row_hull(&box_bot, "Z=0 | [/A.2]"),
            row_hull(
                &format!("+---[ A.3: CATCH / THROW / TRIPWIRE TRIAD ] {}+", "-".repeat(66)),
                "Z=0 | A.3: T4",
            ),
            row_hull(
                &format!(
                    "| {:<109}|",
                    "Catch=+1 adapt | Throw=0/-1 inspect | Tripwire=-1/NULL brake (+1/0/-1/NULL T4)"
                ),
                "Z=-1 | TRIAD",
            ),
            row_hull(&box_bot, "Z=0 | [/A.3]"),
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
        let src = sample_standard_audit_toml();
        let mut r = CheckReport::default();
        let a = audit_audit_with_rules(
            Path::new("std.toml"),
            &src,
            MetadataFileKind::Toml,
            &rules,
            &mut r,
        );
        assert_eq!(
            a.tier,
            AuditTier::Standard,
            "gaps: {:?}, issues: {:?}",
            a.gaps,
            r.issues
        );
        assert_eq!(r.error_count(), 0);
        assert_eq!(r.audit_standard, 1);
        assert!(a.profile.dev_deps_declared && a.profile.dev_deps_empty);
        assert!(a.profile.has_t4_tripwires && a.profile.has_v_and_v_separation);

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
        assert_eq!(a_c.profile.observed_c_static_asserts, 1);
        assert!(a_c.profile.observed_c_self_audit);
        assert!(a_c.profile.observed_signal_triad);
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
            Path::new("bad_deps.toml"),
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
            Path::new("leak.toml"),
            &leaked,
            MetadataFileKind::Toml,
            &rules,
            &mut r2,
        );
        assert_eq!(a2.tier, AuditTier::Misaligned);
        assert_eq!(r2.verdict(), T4Verdict::Rollback);

        let destructive = sample_standard_audit_toml().replacen(
            "t4_halt_conditions = [\"+1\", \"0\", \"-1\", \"NULL\"]",
            "cmd = \"rm -rf /tmp/build\"",
            1,
        );
        let mut r3 = CheckReport::default();
        let a3 = audit_audit_with_rules(
            Path::new("rm.toml"),
            &destructive,
            MetadataFileKind::Toml,
            &rules,
            &mut r3,
        );
        assert_eq!(a3.tier, AuditTier::Misaligned);
        assert!(a3.profile.has_destructive_ops);

        let unclosed = sample_standard_audit_toml()
            .lines()
            .filter(|l| !l.contains("[/A.2]"))
            .collect::<Vec<_>>()
            .join("\n");
        let mut r4 = CheckReport::default();
        let a4 = audit_audit_with_rules(
            Path::new("unclosed.toml"),
            &unclosed,
            MetadataFileKind::Toml,
            &rules,
            &mut r4,
        );
        assert_eq!(a4.tier, AuditTier::Misaligned);
        assert!(!a4.profile.frame_geometry_errors.is_empty());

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
            sample_standard_c_audit_header().replacen("static_asserts=1", "static_asserts=3", 1);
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
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Legacy Rev 5 Files Pass Cleanly as 0:PASSED_OUTDATED)
    // -------------------------------------------------------------------------

    #[test]
    fn test_audit_sec3_invariants_legacy_rev5_outdated_zero_errors() {
        let rules = RuleSet::builtin_rev5();
        let legacy =
            "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n[dev-dependencies]\n# BLOCK 5:\n";
        let mut r = CheckReport::default();
        let a = audit_audit_with_rules(
            Path::new("legacy.toml"),
            legacy,
            MetadataFileKind::Toml,
            &rules,
            &mut r,
        );
        assert_eq!(a.tier, AuditTier::AlignedOutdated);
        assert_eq!(r.error_count(), 0);
        assert_eq!(r.audit_outdated, 1);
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
