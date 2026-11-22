// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 0 Shared 4-Tier Verification Harness: Fixtures, Envelopes & C Probes )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          tests/common/mod.rs
// @id            omnicode.track0.tests.common
// @layer         Track 0 Layer 5 - Shared 4-Tier Verification Common Harness
// @archetype     verification | shared_test_harness
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 0 Verification Floor
// @role          Provide Fixture Readers, Envelope Checkers & C/C++ Runner
// @maturity      Leg 0 Pass 1 Shared 4-Tier Verification Harness
// @chassis       zero-deps | Rust 2024 std-only (temp-exe cleanup on return)
// @scale         O(N) disk fixture reads + O(1) temp binary probe cleanup
// @seams         used_by: tests/{functional,unit,integrated,system}/main.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Zero external test crates (pure `std`).
//                3. C probes pass `-I include/` cleanly and never pollute repo.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Centralizes shared disk fixture loaders, `.omni`/`.tape` structural
//   envelope checks, `track0_playtest` binary lookup, and clean temporary
//   `gcc`/`g++` C/C++ parity execution across all four Track 0 test tiers.
//
//   ### For Everyday Builders & Non-Programmers:
//   Gives every Track 0 test tier one dependable set of workbench helpers so
//   Rust, C, `.toml`, and `.tablet` checks run without duplicate code.
//
//   ### For Systems Programmers & Crate Architects:
//   Uses atomic PID+counter filenames inside `std::env::temp_dir()` and
//   removes probe binaries immediately after capture.
// =============================================================================

//! Shared helpers across Track 0 Tier-1..Tier-4 verification suites.

#![allow(dead_code)]

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Standard Library Imports & Process Counter )
// =============================================================================

use std::fs;
use std::path::PathBuf;
use std::process::{self, Command};
use std::sync::atomic::{AtomicUsize, Ordering};

use omnicode_track0::scan::validate_ascii;

/// Monotonic sequence suffix preventing temporary C binary collisions.
static PROBE_SEQ: AtomicUsize = AtomicUsize::new(1);

/// Canonical module identifier for Track 0 shared test helpers.
pub const TRACK0_TEST_COMMON_ID: &str = "omnicode.track0.tests.common";

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Path Resolvers, Envelope Validator & Clean C/C++ Binary Runner )
// =============================================================================

/// Returns `<TRACK 0> : {Silicon, Boot & Hardware Probes}` root directory.
pub fn track0_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Returns the Track 0 separated C/C++ header directory (`include/`).
pub fn track0_include_dir() -> PathBuf {
    track0_root().join("include")
}

/// Reads any relative file under `<TRACK 0>` into a byte vector cleanly.
pub fn track0_file(rel: &str) -> Vec<u8> {
    let path = track0_root().join(rel);
    fs::read(&path).unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()))
}

/// Verifies pure ASCII, `[80, 100]` column ceilings, and monotonic `BLOCK 1..5` headers.
pub fn verify_five_block_code_envelope(raw: &[u8], label: &str) {
    let text = validate_ascii(raw).unwrap_or_else(|e| panic!("{label} non-ASCII: {e:?}"));
    let mut next_block = 1u8;
    for (idx, raw_line) in text.split('\n').enumerate() {
        let line_no = idx + 1;
        let line = raw_line.trim_end_matches('\r');
        assert!(
            line.len() <= 100,
            "{label}:{line_no} exceeded 100 columns ({})",
            line.len()
        );
        if line.contains("====") {
            assert!(
                line.len() <= 80,
                "{label}:{line_no} banner exceeded 80 columns ({})",
                line.len()
            );
        }
        if let Some(rest) = line.strip_prefix("# BLOCK ")
            && let Some(digit) = rest.as_bytes().first()
            && digit.is_ascii_digit()
        {
            let b = digit - b'0';
            assert_eq!(
                b, next_block,
                "{label}:{line_no} expected BLOCK {next_block}, found {b}"
            );
            next_block += 1;
        }
    }
    assert_eq!(next_block, 6, "{label} missing one or more BLOCK 1..5 walls");
}

/// Resolves the compiled `track0_playtest` binary path if present.
pub fn resolve_playtest_bin() -> Option<PathBuf> {
    if let Some(p) = option_env!("CARGO_BIN_EXE_track0_playtest") {
        let path = PathBuf::from(p);
        if path.is_file() {
            return Some(path);
        }
    }
    let omnicode_root = track0_root().parent()?.to_path_buf();
    for profile in ["debug", "release"] {
        let cand = omnicode_root.join("target").join(profile).join("track0_playtest");
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

/// Compiles and executes a freestanding C/C++ test source relative to Track 0 root.
///
/// Passes `-Wall -Wextra -Wpedantic -Werror -I <track0_include_dir>`, executes
/// with `run_args`, removes the temporary executable, and returns `(code, out, err)`.
pub fn compile_and_run_c_source(
    src_rel: &str,
    compiler: &str,
    std_flag: &str,
    run_args: &[&str],
) -> (i32, String, String) {
    let seq = PROBE_SEQ.fetch_add(1, Ordering::Relaxed);
    let safe_std = std_flag.replace('+', "p");
    let exe = std::env::temp_dir().join(format!(
        "track0_c_probe_{}_{}_{}",
        safe_std,
        process::id(),
        seq
    ));
    let src = track0_root().join(src_rel);
    let inc = track0_include_dir();

    let comp = Command::new(compiler)
        .arg(format!("-std={std_flag}"))
        .arg("-Wall")
        .arg("-Wextra")
        .arg("-Wpedantic")
        .arg("-Werror")
        .arg("-I")
        .arg(&inc)
        .arg(&src)
        .arg("-o")
        .arg(&exe)
        .output()
        .unwrap_or_else(|e| panic!("failed spawning {compiler} -std={std_flag}: {e}"));
    assert!(
        comp.status.success(),
        "{compiler} -std={std_flag} ({src_rel}) compile failed:\n{}",
        String::from_utf8_lossy(&comp.stderr)
    );

    let run = Command::new(&exe)
        .args(run_args)
        .output()
        .unwrap_or_else(|e| panic!("failed running {}: {e}", exe.display()));
    let _ = fs::remove_file(&exe);

    let code = run.status.code().unwrap_or(-1);
    let stdout = String::from_utf8_lossy(&run.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&run.stderr).into_owned();
    (code, stdout, stderr)
}

/// Compiles and executes `tests/unit/bedrock/c_dual_reader_parity.c` cleanly.
pub fn compile_and_run_c_parity(
    compiler: &str,
    std_flag: &str,
    run_args: &[&str],
) -> (i32, String, String) {
    compile_and_run_c_source(
        "tests/unit/bedrock/c_dual_reader_parity.c",
        compiler,
        std_flag,
        run_args,
    )
}

/// Compiles and executes `tests/unit/bedrock/c_bedrock_orchestrator_test.c` cleanly.
pub fn compile_and_run_c_orchestrator(compiler: &str, std_flag: &str) -> (i32, String, String) {
    compile_and_run_c_source(
        "tests/unit/bedrock/c_bedrock_orchestrator_test.c",
        compiler,
        std_flag,
        &[],
    )
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Shared Harness Internal Self-Audit Probe )
// =============================================================================

/// Verifies `include/bedrock/` and `data/abi/` roots exist cleanly on disk.
pub fn common_self_audit() -> Result<(), &'static str> {
    if TRACK0_TEST_COMMON_ID != "omnicode.track0.tests.common" {
        return Err("Track 0 common test ID drifted");
    }
    if !track0_include_dir().join("bedrock/tablet_reader.h").is_file() {
        return Err("include/bedrock/tablet_reader.h missing");
    }
    if !track0_root().join("data/abi/sentinels.tablet").is_file() {
        return Err("data/abi/sentinels.tablet missing");
    }
    Ok(())
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe & Status Handshake )
// =============================================================================

/// Returns `true` when Track 0 shared test helpers pass preflight checks.
pub fn is_common_ready() -> bool {
    common_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for Track 0 test common diagnostics.
pub fn common_status() -> &'static str {
    if is_common_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}
