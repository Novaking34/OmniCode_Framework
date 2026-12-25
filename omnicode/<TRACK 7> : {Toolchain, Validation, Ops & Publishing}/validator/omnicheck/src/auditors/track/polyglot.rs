// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Rung 6 Track Auditor Polyglot Compiler Probe Leaf )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/track/polyglot.rs
// @id            omnicode.track7.validator.omnicheck.auditors.track.polyglot
// @layer         Track 7: Automated Toolchain - Rung 6 Polyglot Probe Leaf
// @archetype     operational | zero_dep_track_polyglot
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-12-24
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Clean-Room Track 7 Validator (`omnicheck`)
// @role          Drive Multi-Dialect C/C++ External Verification Probes
// @maturity      Rev 5 5-Block Hardened Track Polyglot Leaf
// @chassis       zero-deps | Rust 2024 std-only (piped stdin gcc/g++ probes)
// @scale         O(D) over dialect probe matrix D
// @seams         parent: auditors/track/mod.rs | peers: discovery, pairing
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Zero temporary files written to disk during syntax sweeps.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Isolates external `gcc`/`g++` `-fsyntax-only` polyglot header probes
//   across `C99..C23` and `C++20..C++23` using stdin pipes cleanly from
//   pure in-memory Track structural audits.
//
//   ### For Everyday Builders & Non-Programmers:
//   Runs external compiler checks when enabled (and skips cleanly on `--no-tools`).
//
//   ### For Systems Programmers & Crate Architects:
//   Separates subprocess tool execution cleanly from pure in-memory audits.
// =============================================================================

//! Rung 6 Track polyglot compiler probe leaf for `omnicheck::auditors::track`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Standard Library Imports & Pinned C/C++ Standard Matrices )
// =============================================================================

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::core::CheckReport;

/// Track polyglot probe revision pin (`Rev 5`).
pub const TRACK_POLYGLOT_REV: u32 = 5;

/// Pinned ISO C language standards swept via `gcc -x c -fsyntax-only`.
pub const C_POLYGLOT_STDS: [&str; 4] = ["c99", "c11", "c17", "c23"];

/// Pinned ISO C++ language standards swept via `g++ -x c++ -fsyntax-only`.
pub const CXX_POLYGLOT_STDS: [&str; 2] = ["c++20", "c++23"];

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Zero-Temp-File C/C++ Polyglot Header Sweepers )
// =============================================================================

/// Formats a compiler dialect standard flag (`"-std=c23"`, `"-std=c++23"`).
#[must_use]
pub fn format_std_flag(std_token: &str) -> String {
    format!("-std={}", std_token.trim())
}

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
    cmd.arg(format_std_flag(std_flag))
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

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Static Calipers & Non-Destructive Self-Audit )
// =============================================================================

const _: () = assert!(TRACK_POLYGLOT_REV == 5);

/// Verifies standard pins and flag formatting for `auditors::track::polyglot`.
///
/// # Errors
/// Returns a static diagnostic string if compiler pins or flag formatting drifts.
pub fn polyglot_self_audit() -> Result<(), &'static str> {
    if C_POLYGLOT_STDS.contains(&"c20")
        || CXX_POLYGLOT_STDS != ["c++20", "c++23"]
        || format_std_flag("c23") != "-std=c23"
        || format_std_flag("c++23") != "-std=c++23"
    {
        return Err("track::polyglot self-audit failed: polyglot matrix or std flag drifted");
    }
    Ok(())
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Module Identity Seal )
// =============================================================================

/// Canonical dot-separated module identity for `auditors::track::polyglot`.
pub const TRACK_POLYGLOT_MODULE_ID: &str =
    "omnicode.track7.validator.omnicheck.auditors.track.polyglot";
