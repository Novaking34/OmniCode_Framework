// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Shared Temp-Workspace Fixtures & Subprocess Runner For All 4 Test Tiers )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/common/mod.rs
// @id            omnicode.track7.validator.omnicheck.tests.common
// @layer         Track 7: Verification Harness - Shared 4-Tier Common Module
// @archetype     verification | shared_test_harness
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Verification Floor (`omnicheck` + `omnitool`)
// @role          Provide RAII TempDirs, Binary Resolution & Live Output Capture
// @maturity      Rev 5 4-Tier Test Harness Helper Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(1) fixture path lookups + O(N) subprocess process capture
// @seams         used_by: tests/{functional,unit,integrated,system}/main.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Zero external test crates (pure `std`).
//                3. Auto-cleans temp dirs via Drop (`TempDirGuard`).
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Supplies uniform path resolvers, leak-free temporary test directories, and
//   subprocess runners (`omnicheck`, `omnitool`) shared across all four Cargo
//   verification tiers cleanly with zero duplicated boilerplate.
//
//   ### For Everyday Builders & Non-Programmers:
//   Provides the clean test workbench helpers so every test tier inspects real
//   files and isolated scratch workspaces without leaving junk files behind.
//
//   ### For Systems Programmers & Crate Architects:
//   Uses atomic process-unique directory names plus deterministic `Drop` cleanup
//   so concurrent test threads never collide on filesystem fixtures.
// =============================================================================

//! Shared helpers, temp-dir RAII guards, and binary runners across Track 7 test tiers.

#![allow(dead_code)]

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Standard Library Imports & Process Counter )
// =============================================================================

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{self, Command};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Process-wide monotonic suffix guaranteeing collision-free scratch dirs.
static TEMP_SEQ: AtomicUsize = AtomicUsize::new(1);

/// Canonical module identifier for the shared Track 7 test harness.
pub const TEST_COMMON_ID: &str = "omnicode.track7.validator.omnicheck.tests.common";

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Path Resolvers, RAII Temp Workspace & Subprocess Helpers )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Canonical Clean-Room Workspace Path Resolvers
// -----------------------------------------------------------------------------

/// Returns the manifest directory of `omnicheck` (`validator/omnicheck`).
pub fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Returns the Track 7 root directory containing `track.toml` and `TRACK.adoc`.
pub fn track7_dir() -> PathBuf {
    manifest_dir()
        .parent()
        .and_then(Path::parent)
        .expect("validator/omnicheck must sit inside Track 7 root")
        .to_path_buf()
}

/// Returns the clean-room `omnicode/` workspace root directory.
pub fn omnicode_root() -> PathBuf {
    track7_dir()
        .parent()
        .expect("Track 7 root must sit inside omnicode/")
        .to_path_buf()
}

/// Returns the Track 0 root directory (`<TRACK 0> : {Silicon, Boot & Hardware Probes}`).
pub fn track0_dir() -> PathBuf {
    omnicode_root().join("<TRACK 0> : {Silicon, Boot & Hardware Probes}")
}

/// Returns the Track 7 rule contract directory (`validator/rules`).
pub fn rules_dir() -> PathBuf {
    track7_dir().join("validator/rules")
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Leak-Free Temporary Workspace Guard & Subprocess Runners
// -----------------------------------------------------------------------------

/// Owned scratch directory removed cleanly on [`Drop`].
pub struct TempDirGuard {
    path: PathBuf,
}

impl TempDirGuard {
    /// Creates an isolated scratch directory under `std::env::temp_dir()`.
    pub fn new(tag: &str) -> Self {
        let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "omnicheck_test_{tag}_{}_{}",
            process::id(),
            seq
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("must create scratch test directory");
        Self { path: dir }
    }

    /// Returns the filesystem path to the scratch workspace root.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Writes `content` to relative `rel` inside the scratch directory.
    pub fn write(&self, rel: &str, content: &[u8]) -> PathBuf {
        let target = self.path.join(rel);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).expect("must create parent fixture dir");
        }
        fs::write(&target, content).expect("must write scratch test file");
        target
    }
}

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// Resolves the compiled debug/release executable path for `omnicheck` or `omnitool`.
pub fn resolve_bin(name: &str) -> PathBuf {
    let env_key = format!("CARGO_BIN_EXE_{name}");
    if let Ok(val) = std::env::var(&env_key) {
        let p = PathBuf::from(val);
        if p.is_file() {
            return p;
        }
    }
    let debug_fallback = omnicode_root().join("target/debug").join(name);
    if debug_fallback.is_file() {
        return debug_fallback;
    }
    omnicode_root().join("target/release").join(name)
}

/// Spawns `bin_name` with `args` from `omnicode/` and returns `(code, stdout, stderr)`.
pub fn run_bin(bin_name: &str, args: &[&str]) -> (i32, String, String) {
    let bin = resolve_bin(bin_name);
    let out = Command::new(&bin)
        .current_dir(omnicode_root())
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("failed spawning {}: {e}", bin.display()));
    let code = out.status.code().unwrap_or(-1);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    (code, stdout, stderr)
}

/// Generates a minimal clean 5-Block `.rs` fixture matching Rev 5 rules.
pub fn sample_clean_rust() -> &'static str {
    "// BLOCK 1:\n// BLOCK 2:\n//! Test module docs.\n// BLOCK 3:\n\
     /// Doc.\npub fn demo() {}\n// BLOCK 4:\n// BLOCK 5:\n"
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Harness Internal Self-Audit Probe )
// =============================================================================

/// Verifies that workspace anchors (`track.toml`, `validator/rules/`) exist cleanly.
pub fn common_self_audit() -> Result<(), &'static str> {
    if TEST_COMMON_ID != "omnicode.track7.validator.omnicheck.tests.common" {
        return Err("common test module ID drifted");
    }
    if !track7_dir().join("track.toml").is_file() || !rules_dir().is_dir() {
        return Err("Track 7 root or validator/rules missing");
    }
    Ok(())
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe & Status Handshake )
// =============================================================================

/// Returns `true` when the shared Track 7 test harness passes self-audit.
pub fn is_common_ready() -> bool {
    common_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for common test harness status checks.
pub fn common_status() -> &'static str {
    if is_common_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}
