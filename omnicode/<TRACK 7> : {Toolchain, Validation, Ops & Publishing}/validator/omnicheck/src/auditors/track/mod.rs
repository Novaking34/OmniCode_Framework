// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track Contract Sweeper: Root Manifests, Data 1:1 Pairing & C/C++ Headers )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/track/mod.rs
// @id            omnicode.track7.validator.omnicheck.auditors.track
// @layer         Track 7: Automated Toolchain - Whole-Track Verification Sweeper
// @archetype     operational | track_orchestrator_auditor
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck`)
// @role          Sweep Track Manifests, Data .toml/.tablet Parity & .h Polyglots
// @maturity      Rev 5 5-Block Hardened | 1:1 Data Parity & 6-Std Header Probe
// @chassis       zero-deps | Rust 2024 std-only (piped stdin gcc/g++ probes)
// @scale         O(F + H) across sorted Track data pairs & `.h` headers
// @seams         in: adoc + toml + tablet + core | out: lib + cli track command
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 1:1 `.toml` <-> `.tablet` pairing inside `data/`.
//                3. Sweeps `.h` headers across `C99..C23` and `C++20..C++23` via
//                   stdin pipes with zero temporary files written to disk.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Orchestrates whole-Track verification across root contracts (`track.toml`,
//   `Cargo.toml`, `TRACK.adoc`), `data/` 1:1 `.toml`/`.tablet` schema parity,
//   and zero-temp-file polyglot `gcc`/`g++` header compilation sweeps with
//   `-I` flags across declared `header_dirs` (e.g. `include/`).
//
//   ### For Everyday Builders & Non-Programmers:
//   Walks an entire Track folder in predictable alphabetical order -- verifying
//   its cover docs, checking that every `.toml` data sheet matches its `.tablet`
//   visual twin, and confirming C/C++ headers compile cleanly before commit.
//
//   ### For Systems Programmers & Crate Architects:
//   Isolates pure set-difference logic ([`find_unpaired_data_stems`]) and
//   pinned compiler ladders ([`C_POLYGLOT_STDS`], [`CXX_POLYGLOT_STDS`]) so
//   `track_self_audit()` stays O(1) without spawning host compilers.
// =============================================================================

//! Directory-level Track contract auditor uniting TOML, `.adoc`, `.tablet`
//! 1:1 data pairing, and zero-temp-file polyglot `gcc`/`g++` header sweeps.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Std/Auditor Imports & Pinned C/C++ Polyglot Standard Matrix )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Standard Library & Sibling Auditor Imports
// -----------------------------------------------------------------------------

/// Track filesystem and root-manifest discovery leaf.
pub mod discovery;
/// 1:1 `.omni`/`.tape` and `.toml`/`.tablet` twin pairing leaf.
pub mod pairing;
/// Polyglot C/C++/Cargo/Go compiler probe leaf.
pub mod polyglot;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub use self::discovery::{
    collect_files_by_ext, collect_files_by_name, dedup_sorted, is_skipped_scan_dir,
    is_track_root_manifest, read_track_item_with_rules,
};
pub use self::pairing::{
    diff_paired_stems, find_unpaired_data_stems, verify_data_pair_identity,
    verify_unique_track_scripture_pairs,
};
pub use self::polyglot::{
    C_POLYGLOT_STDS, CXX_POLYGLOT_STDS, format_std_flag, sweep_cpp_header_with_includes,
    sweep_polyglot_header, sweep_polyglot_header_with_includes, sweep_polyglot_header_with_stds,
};
use crate::auditors::adoc::audit_adoc_content_with_rules;
use crate::auditors::c_src::audit_c_content_with_rules;
use crate::auditors::frame::audit_frame_with_pair_with_rules;
use crate::auditors::go_src::{audit_go_content_with_rules, audit_go_mod_content_with_rules};
use crate::auditors::omni_tape::audit_omni_tape_content_with_rules;
use crate::auditors::rust_src::audit_rust_content_with_rules;
use crate::auditors::slate::audit_slate_with_pair_with_rules;
use crate::auditors::tablet::audit_tablet_with_pair_with_rules;
use crate::auditors::toml::audit_toml_content_with_rules;
use crate::core::CheckReport;
use crate::rules::{RuleSet, TrackPolicy, parse_track_policy_frame, parse_track_policy_toml};

/// Fallback source subdirectories when a `track.toml` omits `[[layers]]`.
const CODE_LAYER_DIRS: [&str; 5] = ["bedrock", "hal", "boot", "verify", "tests"];

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Whole-Track Directory Contract Orchestrator )
// =============================================================================

/// Sweeps `.rs`, `.c`, `.omni`/`.tape` pairs, and `.h` headers for `policy`.
fn sweep_track_layers_with(
    track_dir: &Path,
    policy: &TrackPolicy,
    rules: &RuleSet,
    run_external_tools: bool,
    collected_docs: &mut Vec<(PathBuf, Vec<u8>)>,
    report: &mut CheckReport,
) {
    let mut scan_roots: Vec<PathBuf> = Vec::new();
    if !policy.layers.is_empty() {
        for layer in &policy.layers {
            if !policy.data_dirs.iter().any(|d| d == &layer.path) {
                scan_roots.push(track_dir.join(&layer.path));
            }
        }
    } else {
        for layer in CODE_LAYER_DIRS {
            scan_roots.push(track_dir.join(layer));
        }
    }
    dedup_sorted(&mut scan_roots);

    let mut rs_files = Vec::new();
    let mut c_files = Vec::new();
    let mut go_files = Vec::new();
    let mut go_mod_files = Vec::new();
    let mut omni_files = Vec::new();
    let mut tape_files = Vec::new();

    for dir in &scan_roots {
        collect_files_by_ext(dir, "rs", &mut rs_files);
        collect_files_by_ext(dir, "c", &mut c_files);
        collect_files_by_ext(dir, "cpp", &mut c_files);
        collect_files_by_ext(dir, "cc", &mut c_files);
        collect_files_by_ext(dir, "go", &mut go_files);
        collect_files_by_name(dir, "go.mod", &mut go_mod_files);
        collect_files_by_ext(dir, "omni", &mut omni_files);
        collect_files_by_ext(dir, "tape", &mut tape_files);
    }
    let root_gomod = track_dir.join("go.mod");
    if root_gomod.is_file() {
        go_mod_files.push(root_gomod);
    }
    dedup_sorted(&mut rs_files);
    dedup_sorted(&mut c_files);
    dedup_sorted(&mut go_files);
    dedup_sorted(&mut go_mod_files);
    dedup_sorted(&mut omni_files);
    dedup_sorted(&mut tape_files);

    for p in rs_files {
        if fs::metadata(&p).is_ok_and(|m| m.len() == 0) {
            report.push_trace(
                "track-stub",
                &p,
                "0:AWAIT staged 0-byte placeholder source skipped",
            );
            continue;
        }
        read_track_item_with_rules(
            &p,
            rules,
            collected_docs,
            report,
            audit_rust_content_with_rules,
        );
    }
    for p in c_files {
        read_track_item_with_rules(
            &p,
            rules,
            collected_docs,
            report,
            audit_c_content_with_rules,
        );
    }
    for p in go_files {
        read_track_item_with_rules(
            &p,
            rules,
            collected_docs,
            report,
            audit_go_content_with_rules,
        );
    }
    for p in go_mod_files {
        read_track_item_with_rules(
            &p,
            rules,
            collected_docs,
            report,
            audit_go_mod_content_with_rules,
        );
    }

    let mut omni_stems = Vec::with_capacity(omni_files.len());
    for p in &omni_files {
        if let Ok(rel) = p.strip_prefix(track_dir) {
            omni_stems.push(rel.with_extension("").to_string_lossy().into_owned());
        }
        read_track_item_with_rules(
            p,
            rules,
            collected_docs,
            report,
            audit_omni_tape_content_with_rules,
        );
    }

    let mut tape_stems = Vec::with_capacity(tape_files.len());
    for p in &tape_files {
        if let Ok(rel) = p.strip_prefix(track_dir) {
            tape_stems.push(rel.with_extension("").to_string_lossy().into_owned());
        }
        read_track_item_with_rules(
            p,
            rules,
            collected_docs,
            report,
            audit_omni_tape_content_with_rules,
        );
    }

    let (missing_tapes, missing_omnis) = find_unpaired_data_stems(&omni_stems, &tape_stems);
    for stem in missing_tapes {
        report.push_error(
            track_dir,
            None,
            format!("OmniCode object '{stem}.omni' missing companion '{stem}.tape'"),
        );
    }
    for stem in missing_omnis {
        report.push_error(
            track_dir,
            None,
            format!("OmniCode ribbon '{stem}.tape' missing companion '{stem}.omni'"),
        );
    }

    let mut header_roots: Vec<PathBuf> = Vec::new();
    if policy.has_explicit_header_dirs {
        for rel in &policy.header_dirs {
            header_roots.push(track_dir.join(rel));
        }
    } else if !policy.layers.is_empty() {
        header_roots = scan_roots;
        let inc_dir = track_dir.join("include");
        if inc_dir.is_dir() {
            header_roots.push(inc_dir);
        }
    } else {
        header_roots.push(track_dir.join("include"));
        header_roots.push(track_dir.join("bedrock"));
        header_roots.push(track_dir.join("boot/common"));
    }
    dedup_sorted(&mut header_roots);

    if header_roots.is_empty() {
        return;
    }

    let mut headers = Vec::new();
    let mut cpp_headers = Vec::new();
    for dir in &header_roots {
        collect_files_by_ext(dir, "h", &mut headers);
        collect_files_by_ext(dir, "hpp", &mut cpp_headers);
    }
    dedup_sorted(&mut headers);
    dedup_sorted(&mut cpp_headers);
    if policy.expected_headers != 0 {
        let live_total = headers.len() + cpp_headers.len();
        if live_total != policy.expected_headers {
            report.push_error(
                track_dir,
                None,
                format!(
                    "TrackPolicy expected_headers={} disagrees with live disk .h/.hpp count \
                     ({live_total})",
                    policy.expected_headers
                ),
            );
        }
    }
    if headers.is_empty() && cpp_headers.is_empty() {
        report.notes.push(
            "No .h/.hpp headers found under declared header_dirs (C/C++ polyglot sweep ready)"
                .to_string(),
        );
    } else {
        for h in headers {
            if fs::metadata(&h).is_ok_and(|m| m.len() == 0) {
                report.push_trace(
                    "track-stub",
                    &h,
                    "0:AWAIT staged 0-byte placeholder header skipped",
                );
                continue;
            }
            read_track_item_with_rules(
                &h,
                rules,
                collected_docs,
                report,
                audit_c_content_with_rules,
            );
            if run_external_tools {
                sweep_polyglot_header_with_includes(
                    &h,
                    &header_roots,
                    &rules.c_standards,
                    &rules.cpp_standards,
                    report,
                );
            }
        }
        for hpp in cpp_headers {
            if fs::metadata(&hpp).is_ok_and(|m| m.len() == 0) {
                report.push_trace(
                    "track-stub",
                    &hpp,
                    "0:AWAIT staged 0-byte placeholder C++ header skipped",
                );
                continue;
            }
            read_track_item_with_rules(
                &hpp,
                rules,
                collected_docs,
                report,
                audit_c_content_with_rules,
            );
            if run_external_tools {
                sweep_cpp_header_with_includes(&hpp, &header_roots, &rules.cpp_standards, report);
            }
        }
    }
}

/// Runs data-driven Track verification with optional external compiler/doc tool execution.
pub fn audit_track_dir_with_options(
    track_dir: &Path,
    base_rules: &RuleSet,
    run_external_tools: bool,
    report: &mut CheckReport,
) {
    let track_toml = track_dir.join("track.toml");
    let mut root_docs: Vec<(PathBuf, Vec<u8>)> = Vec::new();

    let policy = match fs::read(&track_toml) {
        Ok(bytes) => {
            audit_toml_content_with_rules(&track_toml, &bytes, base_rules, report);
            let parsed = match parse_track_policy_toml(&bytes, base_rules) {
                Ok(p) => {
                    report.push_trace(
                        "policy",
                        &track_toml,
                        format!(
                            "track={} layers={} data_dirs={} max_cols={}",
                            p.track_id,
                            p.layers.len(),
                            p.data_dirs.len(),
                            p.max_line_cols
                        ),
                    );
                    p
                }
                Err(e) => {
                    report.push_error(&track_toml, None, format!("TrackPolicy parse failed: {e}"));
                    TrackPolicy::defaults_from(base_rules)
                }
            };
            root_docs.push((track_toml.clone(), bytes));
            parsed
        }
        Err(e) => {
            report.push_error(
                &track_toml,
                None,
                format!("Missing required Track file: {e}"),
            );
            TrackPolicy::defaults_from(base_rules)
        }
    };

    let eff_rules = policy.effective_ruleset(base_rules);
    for surf in &policy.required_surfaces {
        if !track_dir.join(surf).exists() {
            report.push_error(
                track_dir,
                None,
                format!("TrackPolicy required surface '{surf}' missing on disk"),
            );
        }
    }
    let track_frame = track_dir.join("track.frame");
    if track_frame.is_file() {
        match fs::read(&track_frame) {
            Ok(bytes) => {
                audit_frame_with_pair_with_rules(&track_frame, &bytes, &eff_rules, report);
                match parse_track_policy_frame(&bytes, base_rules) {
                    Ok(frame_pol) if frame_pol == policy => {
                        report.push_trace(
                            "policy-pair",
                            &track_frame,
                            format!(
                                "track.toml == track.frame (track={} layers={})",
                                policy.track_id,
                                policy.layers.len()
                            ),
                        );
                    }
                    Ok(_) => report.push_error(
                        &track_frame,
                        None,
                        "Policy parity mismatch: track.frame contract diverges from track.toml",
                    ),
                    Err(e) => report.push_error(
                        &track_frame,
                        None,
                        format!("TrackPolicy .frame parse failed: {e}"),
                    ),
                }
                root_docs.push((track_frame, bytes));
            }
            Err(e) => report.push_error(
                &track_frame,
                None,
                format!("Failed to read Track frame: {e}"),
            ),
        }
    }

    let cargo_toml = track_dir.join(&policy.cargo_manifest);
    let track_adoc = track_dir.join(&policy.primary_doc);

    match fs::read(&cargo_toml) {
        Ok(bytes) => {
            audit_toml_content_with_rules(&cargo_toml, &bytes, &eff_rules, report);
            root_docs.push((cargo_toml.clone(), bytes));
        }
        Err(e) => report.push_error(
            &cargo_toml,
            None,
            format!("Missing required Track Cargo manifest: {e}"),
        ),
    }
    let cmake_path = cargo_toml.with_file_name("CMakeLists.txt");
    if cmake_path.is_file() {
        match fs::read(&cmake_path) {
            Ok(bytes) => {
                crate::auditors::cmake::audit_cmake_content_with_rules(
                    &cmake_path,
                    &bytes,
                    &eff_rules,
                    report,
                );
                root_docs.push((cmake_path, bytes));
            }
            Err(e) => report.push_error(
                &cmake_path,
                None,
                format!("Failed to read Track CMakeLists.txt: {e}"),
            ),
        }
        audit_cmake_modules_in_dir(
            &track_dir.join("cmake"),
            &eff_rules,
            &mut root_docs,
            report,
        );
        if let Some(ws_root) = track_dir.parent() {
            let shared_cmake = ws_root.join("cmake");
            let reg_toml = shared_cmake.join("registry.toml");
            if reg_toml.is_file() {
                match fs::read(&reg_toml) {
                    Ok(bytes) => {
                        audit_toml_content_with_rules(&reg_toml, &bytes, &eff_rules, report);
                        root_docs.push((reg_toml, bytes));
                    }
                    Err(e) => report.push_error(
                        &reg_toml,
                        None,
                        format!("Failed to read shared cmake/registry.toml: {e}"),
                    ),
                }
            }
            let reg_frame = shared_cmake.join("registry.frame");
            if reg_frame.is_file() {
                match fs::read(&reg_frame) {
                    Ok(bytes) => {
                        audit_frame_with_pair_with_rules(&reg_frame, &bytes, &eff_rules, report);
                        root_docs.push((reg_frame, bytes));
                    }
                    Err(e) => report.push_error(
                        &reg_frame,
                        None,
                        format!("Failed to read shared cmake/registry.frame: {e}"),
                    ),
                }
            }
            let mut cmake_mod_count =
                audit_cmake_modules_in_dir(&shared_cmake, &eff_rules, &mut root_docs, report);
            if !policy.track_id.is_empty() {
                cmake_mod_count += audit_cmake_modules_in_dir(
                    &shared_cmake.join(&policy.track_id),
                    &eff_rules,
                    &mut root_docs,
                    report,
                );
            }
            if policy.expected_cmake_modules != 0
                && cmake_mod_count != policy.expected_cmake_modules
            {
                report.push_error(
                    &shared_cmake,
                    None,
                    format!(
                        "TrackPolicy expected_cmake_modules={} disagrees with live disk \
                         .cmake count ({cmake_mod_count})",
                        policy.expected_cmake_modules
                    ),
                );
            }
            crate::auditors::cmake::audit_cmake_registry_parity(
                &shared_cmake,
                &policy.track_id,
                report,
            );
        }
    }
    for (slate_name, kind_label) in [("cargo.slate", "Cargo"), ("cmake.slate", "CMake")] {
        let slate_path = cargo_toml.with_file_name(slate_name);
        if slate_path.is_file() {
            match fs::read(&slate_path) {
                Ok(bytes) => {
                    audit_slate_with_pair_with_rules(&slate_path, &bytes, &eff_rules, report);
                    root_docs.push((slate_path, bytes));
                }
                Err(e) => report.push_error(
                    &slate_path,
                    None,
                    format!("Failed to read Track {kind_label} slate: {e}"),
                ),
            }
        }
    }
    match fs::read(&track_adoc) {
        Ok(bytes) => {
            audit_adoc_content_with_rules(
                &track_adoc,
                &bytes,
                run_external_tools,
                &eff_rules,
                report,
            );
            root_docs.push((track_adoc, bytes));
        }
        Err(e) => report.push_error(
            &track_adoc,
            None,
            format!("Missing required Track primary manual: {e}"),
        ),
    }

    let mut total_data_pairs = 0usize;
    for rel_data in &policy.data_dirs {
        let data_dir = track_dir.join(rel_data);
        if !data_dir.is_dir() {
            continue;
        }
        let mut tomls = Vec::new();
        let mut tablets = Vec::new();
        collect_files_by_ext(&data_dir, "toml", &mut tomls);
        collect_files_by_ext(&data_dir, "tablet", &mut tablets);

        let mut toml_stems = Vec::with_capacity(tomls.len());
        let mut toml_cache: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        for p in &tomls {
            let stem = p
                .strip_prefix(&data_dir)
                .ok()
                .map(|rel| rel.with_extension("").to_string_lossy().into_owned());
            if let Some(ref s) = stem {
                toml_stems.push(s.clone());
            }
            match fs::read(p) {
                Ok(bytes) => {
                    audit_toml_content_with_rules(p, &bytes, &eff_rules, report);
                    root_docs.push((p.clone(), bytes.clone()));
                    if let Some(s) = stem {
                        toml_cache.insert(s, bytes);
                    }
                }
                Err(e) => report.push_error(p, None, format!("Failed to read data toml: {e}")),
            }
        }

        let mut tablet_stems = Vec::with_capacity(tablets.len());
        let mut tablet_cache: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        for p in &tablets {
            let stem = p
                .strip_prefix(&data_dir)
                .ok()
                .map(|rel| rel.with_extension("").to_string_lossy().into_owned());
            if let Some(ref s) = stem {
                tablet_stems.push(s.clone());
            }
            match fs::read(p) {
                Ok(bytes) => {
                    audit_tablet_with_pair_with_rules(p, &bytes, &eff_rules, report);
                    root_docs.push((p.clone(), bytes.clone()));
                    if let Some(s) = stem {
                        tablet_cache.insert(s, bytes);
                    }
                }
                Err(e) => report.push_error(p, None, format!("Failed to read data tablet: {e}")),
            }
        }

        let (missing_tablets, missing_tomls) =
            find_unpaired_data_stems(&toml_stems, &tablet_stems);
        for stem in missing_tablets {
            report.push_error(
                &data_dir,
                None,
                format!("Data contract '{stem}.toml' missing companion '{stem}.tablet'"),
            );
        }
        for stem in missing_tomls {
            report.push_error(
                &data_dir,
                None,
                format!("Data schema '{stem}.tablet' missing companion '{stem}.toml'"),
            );
        }

        total_data_pairs += toml_cache
            .keys()
            .filter(|k| tablet_cache.contains_key(*k))
            .count();

        if eff_rules.enforce_pair_identity_parity {
            for (stem, toml_bytes) in &toml_cache {
                if let Some(tab_bytes) = tablet_cache.get(stem) {
                    verify_data_pair_identity(&data_dir, stem, toml_bytes, tab_bytes, report);
                }
            }
        }
    }
    if policy.expected_schema_pairs != 0 && total_data_pairs != policy.expected_schema_pairs {
        report.push_error(
            track_dir,
            None,
            format!(
                "TrackPolicy expected_schema_pairs={} disagrees with live disk data/ pairs \
                 ({total_data_pairs})",
                policy.expected_schema_pairs
            ),
        );
    }

    sweep_track_layers_with(
        track_dir,
        &policy,
        &eff_rules,
        run_external_tools,
        &mut root_docs,
        report,
    );

    verify_unique_track_scripture_pairs(&root_docs, &eff_rules, report);

    report.push_trace(
        "meta-summary",
        track_dir,
        format!(
            "standard={} outdated={} misaligned={}",
            report.metadata_standard, report.metadata_outdated, report.metadata_misaligned
        ),
    );
    report.push_trace(
        "open-summary",
        track_dir,
        format!(
            "standard={} outdated={} misaligned={}",
            report.opening_standard, report.opening_outdated, report.opening_misaligned
        ),
    );
    report.push_trace(
        "body-summary",
        track_dir,
        format!(
            "standard={} minimal={} outdated={} misaligned={}",
            report.body_standard, report.body_minimal, report.body_outdated, report.body_misaligned
        ),
    );
    report.push_trace(
        "audit-summary",
        track_dir,
        format!(
            "standard={} minimal={} outdated={} misaligned={}",
            report.audit_standard,
            report.audit_minimal,
            report.audit_outdated,
            report.audit_misaligned
        ),
    );
    report.push_trace(
        "closing-summary",
        track_dir,
        format!(
            "standard={} minimal={} outdated={} misaligned={}",
            report.closing_standard,
            report.closing_minimal,
            report.closing_outdated,
            report.closing_misaligned
        ),
    );
}

/// Audits all direct `*.cmake` module files inside `dir` in deterministic path order.
fn audit_cmake_modules_in_dir(
    dir: &Path,
    rules: &RuleSet,
    docs: &mut Vec<(PathBuf, Vec<u8>)>,
    report: &mut CheckReport,
) -> usize {
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|ent| ent.path())
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .and_then(|s| s.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("cmake"))
        })
        .collect();
    paths.sort();
    let count = paths.len();
    for p in paths {
        match fs::read(&p) {
            Ok(bytes) => {
                crate::auditors::cmake::audit_cmake_content_with_rules(
                    &p, &bytes, rules, report,
                );
                docs.push((p, bytes));
            }
            Err(e) => report.push_error(&p, None, format!("Failed to read CMake module: {e}")),
        }
    }
    count
}

/// Runs data-driven Track verification: reads `<TRACK N>/track.toml` into a
/// [`TrackPolicy`], merges it with `base_rules`, audits root contracts,
/// verifies `1:1` `.toml`/`.tablet` pairs across declared `data_dirs`, sweeps
/// `.rs`/`.c`/`.omni`/`.tape` across declared layers, and probes `.h` headers.
pub fn audit_track_dir_with_rules(
    track_dir: &Path,
    base_rules: &RuleSet,
    report: &mut CheckReport,
) {
    audit_track_dir_with_options(track_dir, base_rules, true, report);
}

/// Runs full Track verification using compiled Rev 5 default rules merged with
/// the target Track's `track.toml` [`TrackPolicy`].
pub fn audit_track_dir(track_dir: &Path, report: &mut CheckReport) {
    let defaults = RuleSet::builtin_rev5();
    audit_track_dir_with_rules(track_dir, &defaults, report);
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Internal Self-Audit Probe & Four-Section Ontological Unit Suite )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Internal Track Auditor Self-Audit Probe
// -----------------------------------------------------------------------------

/// Executes O(1) pure in-memory preflight checks over Track data pairing and C stds.
///
/// Confirms `C_POLYGLOT_STDS` excludes nonexistent `"c20"`, balanced `.toml`/`.tablet`
/// stem lists yield empty mismatches, and orphaned stems sort deterministically.
///
/// # Errors
/// Returns a static reason if C standard pins or data-pairing set math drifts.
pub fn track_self_audit() -> Result<(), &'static str> {
    discovery::discovery_self_audit()?;
    pairing::pairing_self_audit()?;
    polyglot::polyglot_self_audit()?;

    let balanced_a = vec!["abi/registers".to_string(), "abi/sentinels".to_string()];
    let balanced_b = vec!["abi/sentinels".to_string(), "abi/registers".to_string()];
    let (miss_t, miss_m) = find_unpaired_data_stems(&balanced_a, &balanced_b);
    if !miss_t.is_empty() || !miss_m.is_empty() {
        return Err("track self-audit failed: balanced 1:1 data pairing flagged error");
    }

    let left = vec!["z_extra".to_string(), "a_extra".to_string()];
    let right = vec!["tablet_only".to_string()];
    let (lt, rm) = find_unpaired_data_stems(&left, &right);
    if lt != vec!["a_extra", "z_extra"] || rm != vec!["tablet_only"] {
        return Err("track self-audit failed: orphaned stem sorting drifted");
    }

    Ok(())
}

// -----------------------------------------------------------------------------
// Sub-Assembly 4.2: Four-Section Ontological Unit Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[allow(clippy::items_after_test_module)]
mod tests {
    use super::*;

    // -------------------------------------------------------------------------
    // Section 1: Always Pass (Nominal Golden Surface Path)
    // -------------------------------------------------------------------------

    #[test]
    fn test_track_sec1_always_pass_balanced_data_pairing() {
        let a = vec!["abi/registers".to_string(), "abi/sentinels".to_string()];
        let b = vec!["abi/sentinels".to_string(), "abi/registers".to_string()];
        let (miss_t, miss_m) = find_unpaired_data_stems(&a, &b);
        assert!(miss_t.is_empty());
        assert!(miss_m.is_empty());
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fault Inversion & Graceful Degradation)
    // -------------------------------------------------------------------------

    #[test]
    fn test_track_sec2_never_fail_detects_orphaned_toml_and_tablet() {
        let tomls = vec!["abi/registers".to_string(), "abi/orphan".to_string()];
        let tablets = vec!["abi/registers".to_string(), "profiles/extra".to_string()];
        let (miss_t, miss_m) = find_unpaired_data_stems(&tomls, &tablets);
        assert_eq!(miss_t, vec!["abi/orphan"]);
        assert_eq!(miss_m, vec!["profiles/extra"]);
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Structural Bounds & Mathematical Guards)
    // -------------------------------------------------------------------------

    #[test]
    fn test_track_sec3_invariants_sorted_deterministic_diff() {
        let tomls = vec!["z".to_string(), "a".to_string()];
        let tablets = vec![];
        let (miss_t, _) = find_unpaired_data_stems(&tomls, &tablets);
        assert_eq!(miss_t, vec!["a", "z"]);
        assert_eq!(C_POLYGLOT_STDS, ["c99", "c11", "c17", "c23"]);
        assert_eq!(CXX_POLYGLOT_STDS, ["c++20", "c++23"]);
    }

    #[test]
    fn test_track_sec3_cmake_modules_in_dir_sweep() {
        let tmp_dir = std::env::temp_dir().join(format!(
            "omnicheck_cmake_sweep_test_{}",
            std::process::id()
        ));
        let track_sub = tmp_dir.join("track_0");
        let _ = fs::remove_dir_all(&tmp_dir);
        fs::create_dir_all(&track_sub).expect("create temp cmake dir");
        fs::write(
            tmp_dir.join("toolchain.cmake"),
            "# BLOCK 1:\n# BLOCK 2:\ninclude_guard(GLOBAL)\n\
             # BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
        )
        .expect("write clean module");
        fs::write(
            track_sub.join("bad_mod.cmake"),
            "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n\
             project(Disallowed)\n",
        )
        .expect("write bad module");
        fs::write(tmp_dir.join("ignored.txt"), "not cmake").expect("write txt");

        let rules = RuleSet::builtin_rev5();
        let mut docs = Vec::new();
        let mut report = CheckReport::default();
        audit_cmake_modules_in_dir(&tmp_dir, &rules, &mut docs, &mut report);
        assert_eq!(docs.len(), 1);
        assert_eq!(report.error_count(), 0, "{:?}", report.issues);

        audit_cmake_modules_in_dir(&track_sub, &rules, &mut docs, &mut report);
        assert_eq!(docs.len(), 2);
        assert!(report.error_count() >= 2, "{:?}", report.issues);
        let _ = fs::remove_dir_all(&tmp_dir);
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (System Integration & Epilogue Readiness)
    // -------------------------------------------------------------------------

    #[test]
    fn test_track_sec4_emergence_empty_data_stays_clean() {
        let (miss_t, miss_m) = find_unpaired_data_stems(&[], &[]);
        assert!(miss_t.is_empty() && miss_m.is_empty());
    }

    #[test]
    fn test_track_sec4_emergence_self_audit_and_readiness() {
        assert!(track_self_audit().is_ok());
        assert!(is_track_auditor_ready());
        assert_eq!(track_auditor_status(), "READY");
        assert_eq!(TRACK_AUDITOR_ID, "omnicode.track7.validator.omnicheck.auditors.track");
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe, Status Handshake & Track Auditor Seal )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe & Status Handshake
// -----------------------------------------------------------------------------

/// Returns `true` when the Track orchestrator passes [`track_self_audit`].
pub fn is_track_auditor_ready() -> bool {
    track_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for Track 7 orchestrator status checks.
pub fn track_auditor_status() -> &'static str {
    if is_track_auditor_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 5.2: Canonical Track Auditor Identity Seal
// -----------------------------------------------------------------------------

/// Canonical identifier for the Track contract and data-pairing auditor.
pub const TRACK_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.track";
