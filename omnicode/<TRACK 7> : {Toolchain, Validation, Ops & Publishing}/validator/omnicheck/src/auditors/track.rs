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
//   and zero-temp-file polyglot `gcc`/`g++` header compilation sweeps under
//   `bedrock/` and `boot/common/`.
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

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::auditors::adoc::audit_adoc_content;
use crate::auditors::tablet::audit_tablet_with_pair;
use crate::auditors::toml::audit_toml_content;
use crate::core::CheckReport;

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
            collect_files_by_ext(&p, ext, out);
        } else if p.extension().and_then(|e| e.to_str()) == Some(ext) {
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

/// Syntax-checks a polyglot `.h` header across `C99..C23` and `C++20..C++23`.
///
/// Pipes a synthetic `#include "<canonical_header>"` wrapper straight into each
/// compiler's standard input so zero temporary `.c`/`.cpp` files touch disk.
pub fn sweep_polyglot_header(header: &Path, report: &mut CheckReport) {
    let abs_header = fs::canonicalize(header).unwrap_or_else(|_| header.to_path_buf());
    let mut probe_c = String::from("#include \"");
    probe_c.push_str(&abs_header.display().to_string());
    probe_c.push_str("\"\nint omnicheck_header_ok(void) { return 0; }\n");

    for std in C_POLYGLOT_STDS {
        run_syntax_compiler("gcc", "c", std, header, probe_c.as_bytes(), report);
    }
    for std in CXX_POLYGLOT_STDS {
        run_syntax_compiler("g++", "c++", std, header, probe_c.as_bytes(), report);
    }
}

/// Runs `compiler -std=<std_flag> -x <lang> -fsyntax-only` over an in-memory probe.
fn run_syntax_compiler(
    compiler: &str,
    lang: &str,
    std_flag: &str,
    header: &Path,
    source_bytes: &[u8],
    report: &mut CheckReport,
) {
    let mut child = match Command::new(compiler)
        .arg(format!("-std={std_flag}"))
        .arg("-x")
        .arg(lang)
        .arg("-fsyntax-only")
        .arg("-Wall")
        .arg("-Wextra")
        .arg("-Wpedantic")
        .arg("-Werror")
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

/// Runs full Track verification: root contracts, `data/` 1:1 `.toml`/`.tablet`
/// pairing + audits, and `bedrock/` / `boot/common/` C/C++ polyglot sweeps.
///
/// # Arguments
/// * `track_dir` - Path to `<TRACK N> : {...}` directory under `omnicode/`.
/// * `report` - Mutable [`CheckReport`] collecting notes, warnings, and errors.
pub fn audit_track_dir(track_dir: &Path, report: &mut CheckReport) {
    let track_toml = track_dir.join("track.toml");
    let cargo_toml = track_dir.join("Cargo.toml");
    let track_adoc = track_dir.join("TRACK.adoc");

    for p in [&track_toml, &cargo_toml, &track_adoc] {
        match fs::read(p) {
            Ok(bytes) => {
                if p.extension().and_then(|s| s.to_str()) == Some("adoc") {
                    audit_adoc_content(p, &bytes, true, report);
                } else {
                    audit_toml_content(p, &bytes, report);
                }
            }
            Err(e) => report.push_error(p, None, format!("Missing required Track file: {e}")),
        }
    }

    let data_dir = track_dir.join("data");
    if data_dir.is_dir() {
        let mut tomls = Vec::new();
        let mut tablets = Vec::new();
        collect_files_by_ext(&data_dir, "toml", &mut tomls);
        collect_files_by_ext(&data_dir, "tablet", &mut tablets);

        let mut toml_stems = Vec::with_capacity(tomls.len());
        for p in &tomls {
            if let Ok(rel) = p.strip_prefix(&data_dir) {
                toml_stems.push(rel.with_extension("").to_string_lossy().into_owned());
            }
            match fs::read(p) {
                Ok(bytes) => audit_toml_content(p, &bytes, report),
                Err(e) => report.push_error(p, None, format!("Failed to read data toml: {e}")),
            }
        }

        let mut tablet_stems = Vec::with_capacity(tablets.len());
        for p in &tablets {
            if let Ok(rel) = p.strip_prefix(&data_dir) {
                tablet_stems.push(rel.with_extension("").to_string_lossy().into_owned());
            }
            match fs::read(p) {
                Ok(bytes) => audit_tablet_with_pair(p, &bytes, report),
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
    }

    let mut headers = Vec::new();
    collect_files_by_ext(&track_dir.join("bedrock"), "h", &mut headers);
    collect_files_by_ext(&track_dir.join("boot/common"), "h", &mut headers);
    if headers.is_empty() {
        report.notes.push(
            "No .h headers under bedrock/ or boot/common/ yet (C99..23/C++20..23 ready)"
                .to_string(),
        );
    } else {
        for h in headers {
            report.items_checked += 1;
            sweep_polyglot_header(&h, report);
        }
    }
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
