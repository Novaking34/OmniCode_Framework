// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track Contract Sweeper: Root Manifests, Data 1:1 Pairing & C/C++ Headers )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/track.rs
// @id            omnicode.track7.validator.omnicheck.auditors.track
// @layer         Track 7: Automated Toolchain - Whole-Track Verification Sweeper
// @archetype     operational | track_orchestrator_auditor
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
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

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::auditors::adoc::audit_adoc_content_with_rules;
use crate::auditors::c_src::audit_c_content_with_rules;
use crate::auditors::frame::audit_frame_with_pair_with_rules;
use crate::auditors::go_src::{audit_go_content_with_rules, audit_go_mod_content_with_rules};
use crate::auditors::omni_tape::audit_omni_tape_content_with_rules;
use crate::auditors::rust_src::audit_rust_content_with_rules;
use crate::auditors::slate::audit_slate_with_pair_with_rules;
use crate::auditors::tablet::{audit_tablet_with_pair_with_rules, extract_tablet_data_identity};
use crate::auditors::toml::{audit_toml_content_with_rules, extract_toml_data_identity};
use crate::core::CheckReport;
use crate::rules::{RuleSet, TrackPolicy, parse_track_policy_frame, parse_track_policy_toml};

/// Fallback source subdirectories when a `track.toml` omits `[[layers]]`.
const CODE_LAYER_DIRS: [&str; 5] = ["bedrock", "hal", "boot", "verify", "tests"];

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Pinned C/C++ Polyglot Standard Matrix Constants
// -----------------------------------------------------------------------------

/// Pinned ISO C language standards swept via `gcc -x c -fsyntax-only`.
pub const C_POLYGLOT_STDS: [&str; 4] = ["c99", "c11", "c17", "c23"];

/// Pinned ISO C++ language standards swept via `g++ -x c++ -fsyntax-only`.
pub const CXX_POLYGLOT_STDS: [&str; 2] = ["c++20", "c++23"];

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Deterministic File Discovery, Data Pairing, C/C++ Sweeps & Track Audit )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Deterministic File Discovery & Data Pairing Set Diff
// -----------------------------------------------------------------------------

/// Returns `true` when `dir` is a VCS, build-cache, or alias directory skipped during sweeps.
fn is_skipped_scan_dir(dir: &Path) -> bool {
    matches!(
        dir.file_name().and_then(|n| n.to_str()),
        Some(".git" | "target" | ".aliases")
    )
}

/// Recursively collects files ending with `ext` (without leading `.`) sorted lexically.
///
/// Missing or unreadable directories return cleanly without panicking so optional
/// Track trees (such as empty pre-code `bedrock/`) scan deterministically.
pub fn collect_files_by_ext(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for p in paths {
        if p.is_dir() {
            if !is_skipped_scan_dir(&p) {
                collect_files_by_ext(&p, ext, out);
            }
        } else if p.extension().and_then(|e| e.to_str()) == Some(ext) {
            out.push(p);
        }
    }
}

/// Recursively collects files whose exact basename matches `target_name`.
pub fn collect_files_by_name(dir: &Path, target_name: &str, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for p in paths {
        if p.is_dir() {
            if !is_skipped_scan_dir(&p) {
                collect_files_by_name(&p, target_name, out);
            }
        } else if p.file_name().and_then(|n| n.to_str()) == Some(target_name) {
            out.push(p);
        }
    }
}

/// Computes unpaired stems between `.toml` and `.tablet` sets inside `data/`.
///
/// # Returns
/// Tuple `(tomls_missing_tablet, tablets_missing_toml)` sorted lexically so
/// diagnostics stay deterministic across filesystems and OS directory orderings.
pub fn find_unpaired_data_stems(
    toml_stems: &[String],
    tablet_stems: &[String],
) -> (Vec<String>, Vec<String>) {
    let mut missing_tablets: Vec<String> = toml_stems
        .iter()
        .filter(|s| !tablet_stems.contains(s))
        .cloned()
        .collect();
    let mut missing_tomls: Vec<String> = tablet_stems
        .iter()
        .filter(|s| !toml_stems.contains(s))
        .cloned()
        .collect();
    missing_tablets.sort();
    missing_tomls.sort();
    (missing_tablets, missing_tomls)
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Zero-Temp-File C/C++ Polyglot Header Sweeper
// -----------------------------------------------------------------------------

/// Syntax-checks a polyglot `.h` header across custom `include_dirs`, `c_stds`, and `cpp_stds`.
///
/// Pipes a synthetic `#include "<canonical_header>"` wrapper straight into each
/// compiler's standard input with `-I <dir>` roots so zero temporary files touch disk.
pub fn sweep_polyglot_header_with_includes(
    header: &Path,
    include_dirs: &[PathBuf],
    c_stds: &[String],
    cpp_stds: &[String],
    report: &mut CheckReport,
) {
    let before_errors = report.error_count();
    let abs_header = fs::canonicalize(header).unwrap_or_else(|_| header.to_path_buf());
    let mut probe_c = String::from("#include \"");
    probe_c.push_str(&abs_header.display().to_string());
    probe_c.push_str("\"\nint omnicheck_header_ok(void) { return 0; }\n");

    for std in c_stds {
        run_syntax_compiler("gcc", "c", std, include_dirs, header, probe_c.as_bytes(), report);
    }
    for std in cpp_stds {
        run_syntax_compiler(
            "g++",
            "c++",
            std,
            include_dirs,
            header,
            probe_c.as_bytes(),
            report,
        );
    }
    if report.error_count() == before_errors {
        report.push_trace(
            "c-abi",
            header,
            format!(
                "polyglot -fsyntax-only C({}) + C++({}) OK",
                c_stds.join(","),
                cpp_stds.join(",")
            ),
        );
    }
}

/// Syntax-checks a polyglot `.h` header across custom `c_stds` and `cpp_stds`.
pub fn sweep_polyglot_header_with_stds(
    header: &Path,
    c_stds: &[String],
    cpp_stds: &[String],
    report: &mut CheckReport,
) {
    sweep_polyglot_header_with_includes(header, &[], c_stds, cpp_stds, report);
}

/// Syntax-checks a polyglot `.h` header across default `C99..C23` and `C++20..C++23`.
///
/// Pipes a synthetic `#include "<canonical_header>"` wrapper straight into each
/// compiler's standard input so zero temporary `.c`/`.cpp` files touch disk.
pub fn sweep_polyglot_header(header: &Path, report: &mut CheckReport) {
    let c_stds: Vec<String> = C_POLYGLOT_STDS.iter().map(|s| (*s).to_string()).collect();
    let cpp_stds: Vec<String> = CXX_POLYGLOT_STDS.iter().map(|s| (*s).to_string()).collect();
    sweep_polyglot_header_with_includes(header, &[], &c_stds, &cpp_stds, report);
}

/// Syntax-checks a native `.hpp` C++ header across `cpp_stds` under `-fno-exceptions -fno-rtti`.
pub fn sweep_cpp_header_with_includes(
    header: &Path,
    include_dirs: &[PathBuf],
    cpp_stds: &[String],
    report: &mut CheckReport,
) {
    let before_errors = report.error_count();
    let abs_header = fs::canonicalize(header).unwrap_or_else(|_| header.to_path_buf());
    let mut probe_cpp = String::from("#include \"");
    probe_cpp.push_str(&abs_header.display().to_string());
    probe_cpp.push_str("\"\nint omnicheck_cpp_header_ok() noexcept { return 0; }\n");

    for std in cpp_stds {
        run_syntax_compiler_with_extra(
            "g++",
            "c++",
            std,
            &["-fno-exceptions", "-fno-rtti"],
            include_dirs,
            header,
            probe_cpp.as_bytes(),
            report,
        );
    }
    if report.error_count() == before_errors {
        report.push_trace(
            "cpp-abi",
            header,
            format!("native C++ -fsyntax-only C++({}) OK", cpp_stds.join(",")),
        );
    }
}

/// Runs `compiler -std=<std_flag> -x <lang> -fsyntax-only` over an in-memory probe.
fn run_syntax_compiler(
    compiler: &str,
    lang: &str,
    std_flag: &str,
    include_dirs: &[PathBuf],
    header: &Path,
    source_bytes: &[u8],
    report: &mut CheckReport,
) {
    run_syntax_compiler_with_extra(
        compiler,
        lang,
        std_flag,
        &[],
        include_dirs,
        header,
        source_bytes,
        report,
    );
}

/// Runs `compiler` with optional extra dialect flags over an in-memory syntax probe.
#[allow(clippy::too_many_arguments)]
fn run_syntax_compiler_with_extra(
    compiler: &str,
    lang: &str,
    std_flag: &str,
    extra_flags: &[&str],
    include_dirs: &[PathBuf],
    header: &Path,
    source_bytes: &[u8],
    report: &mut CheckReport,
) {
    let mut cmd = Command::new(compiler);
    cmd.arg(format!("-std={std_flag}"))
        .arg("-x")
        .arg(lang)
        .arg("-fsyntax-only")
        .arg("-Wall")
        .arg("-Wextra")
        .arg("-Wpedantic")
        .arg("-Werror");
    for flag in extra_flags {
        cmd.arg(flag);
    }
    for inc in include_dirs {
        if inc.is_dir() {
            cmd.arg("-I").arg(inc);
        }
    }
    let mut child = match cmd
        .arg("-")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            report.push_warn(header, None, format!("{compiler} -std={std_flag} skipped: {e}"));
            return;
        }
    };

    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(source_bytes);
    }
    match child.wait_with_output() {
        Ok(out) if out.status.success() => {}
        Ok(out) => {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            report.push_error(
                header,
                None,
                format!("{compiler} -std={std_flag} polyglot check failed: {err}"),
            );
        }
        Err(e) => {
            report.push_error(header, None, format!("{compiler} wait error: {e}"));
        }
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.3: Whole-Track Directory Contract Orchestrator
// -----------------------------------------------------------------------------

/// Reads `path` bytes and pushes `(path, bytes)` into `collected_docs` for Track-wide checks.
fn read_track_item_with_rules(
    path: &Path,
    rules: &RuleSet,
    collected_docs: &mut Vec<(PathBuf, Vec<u8>)>,
    report: &mut CheckReport,
    audit_fn: impl FnOnce(&Path, &[u8], &RuleSet, &mut CheckReport),
) {
    match fs::read(path) {
        Ok(bytes) => {
            audit_fn(path, &bytes, rules, report);
            collected_docs.push((path.to_path_buf(), bytes));
        }
        Err(e) => report.push_error(path, None, format!("Failed to read Track item: {e}")),
    }
}

/// Deduplicates and sorts collected paths lexically across overlapping roots.
fn dedup_sorted(paths: &mut Vec<PathBuf>) {
    let unique: BTreeSet<PathBuf> = paths.drain(..).collect();
    paths.extend(unique);
}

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

/// Verifies every Track root file claiming `(KJV, WEB)` Scripture witnesses uses a unique pair.
fn verify_unique_track_scripture_pairs(
    docs: &[(PathBuf, Vec<u8>)],
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    let mut seen: BTreeMap<(String, String, String, String), PathBuf> = BTreeMap::new();
    for (path, raw) in docs {
        let Ok(text) = std::str::from_utf8(raw) else {
            continue;
        };
        let meta = crate::auditors::metadata::extract_metadata_with_rules(
            text,
            crate::auditors::metadata::MetadataFileKind::from_path(path),
            rules,
        );
        if let (Some(kjv), Some(web)) = (
            meta.tags.get("scripture_kjv"),
            meta.tags.get("scripture_web"),
        ) {
            let seal_val = meta
                .tags
                .get("scripture_seal")
                .map_or("", String::as_str)
                .trim();
            let (mode_tag, third_key) = if seal_val.starts_with("OMNI-SEAL-V2:")
                && meta.has_block5_third_key
            {
                let m = seal_val.split(':').nth(1).unwrap_or("O").to_string();
                let t = crate::scripture::extract_declared_third_ref(&meta.block5_third_key_line)
                    .unwrap_or_else(|| meta.block5_third_key_line.trim().to_string())
                    .to_ascii_lowercase();
                (m, t)
            } else {
                ("V1".to_string(), String::new())
            };
            let key = (
                kjv.trim().to_ascii_lowercase(),
                web.trim().to_ascii_lowercase(),
                mode_tag,
                third_key,
            );
            if let Some(prev) = seen.get(&key) {
                report.push_error(
                    path,
                    None,
                    format!(
                        "Duplicate triadic Scripture seal (KJV={}, WEB={}, mode={}, third={}) \
                         already used by {}",
                        kjv,
                        web,
                        key.2,
                        key.3,
                        prev.display()
                    ),
                );
            } else {
                seen.insert(key, path.clone());
            }
        }
    }
}

/// Checks schema ID, schema name, bidirectional companion filenames, and Block 5
/// closing verdict parity across a paired `<stem>.{toml,tablet}` contract.
fn verify_data_pair_identity(
    data_dir: &Path,
    stem: &str,
    toml_bytes: &[u8],
    tab_bytes: &[u8],
    report: &mut CheckReport,
) {
    let toml_id = extract_toml_data_identity(toml_bytes);
    let tab_id = extract_tablet_data_identity(tab_bytes);
    match (toml_id, tab_id) {
        (Some(tl), Some(tb)) => {
            let base = Path::new(stem)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(stem);
            let exp_tablet = format!("{base}.tablet");
            let exp_toml = format!("{base}.toml");
            let pair_path = data_dir.join(&exp_toml);

            if tl.id != tb.id || tl.id.is_empty() {
                report.push_error(
                    &pair_path,
                    None,
                    format!(
                        "Data pair id mismatch ({stem}): .toml '{}' != .tablet '{}'",
                        tl.id, tb.id
                    ),
                );
            }
            if tl.name != tb.name || tl.name.is_empty() {
                report.push_error(
                    &pair_path,
                    None,
                    format!(
                        "Data pair name mismatch ({stem}): .toml '{}' != .tablet '{}'",
                        tl.name, tb.name
                    ),
                );
            }
            if tl.pair_ref != exp_tablet {
                report.push_error(
                    &pair_path,
                    None,
                    format!(
                        "Data contract '{stem}.toml' tablet_pair '{}' != '{exp_tablet}'",
                        tl.pair_ref
                    ),
                );
            }
            if !tb.pair_ref.is_empty() && tb.pair_ref != exp_toml {
                report.push_error(
                    &data_dir.join(format!("{stem}.tablet")),
                    None,
                    format!(
                        "Data tablet '{stem}.tablet' toml_pair '{}' != '{exp_toml}'",
                        tb.pair_ref
                    ),
                );
            }
            if !tl.t4_state.is_empty() && !tb.t4_state.is_empty() && tl.t4_state != tb.t4_state {
                report.push_error(
                    &pair_path,
                    None,
                    format!(
                        "Data pair t4_state mismatch ({stem}): .toml '{}' != .tablet '{}'",
                        tl.t4_state, tb.t4_state
                    ),
                );
            }
            report.push_trace(
                "data-pair",
                &data_dir.join(stem),
                format!("{stem}.toml == {stem}.tablet (id={})", tl.id),
            );
        }
        (Some(_), None) => report.push_error(
            &data_dir.join(format!("{stem}.tablet")),
            None,
            format!("Data tablet '{stem}.tablet' missing Block 1 id/name for paired [schema]"),
        ),
        (None, Some(_)) => report.push_error(
            &data_dir.join(format!("{stem}.toml")),
            None,
            format!("Data contract '{stem}.toml' missing [schema] table for paired .tablet"),
        ),
        (None, None) => {}
    }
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
    if C_POLYGLOT_STDS.contains(&"c20") || CXX_POLYGLOT_STDS != ["c++20", "c++23"] {
        return Err("track self-audit failed: polyglot C/C++ standard matrix invalid");
    }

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
