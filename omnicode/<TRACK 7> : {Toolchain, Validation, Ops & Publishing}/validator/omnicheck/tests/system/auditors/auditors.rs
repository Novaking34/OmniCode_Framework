// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-4 System Suite: Live Workspace `track` & `doc` Sweeps )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/system/auditors/auditors.rs
// @id            omnicode.track7.validator.omnicheck.tests.system.auditors
// @layer         Track 7: Verification Floor - Tier 4 Live Track E2E Suite
// @archetype     verification | system_domain_suite
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-12-22
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Live Workspace Auditor Sweep
// @role          Verify Compiled Binary Sweeps Track 7, Track 0 & Docs Clean
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(Repo) end-to-end live repository checks
// @seams         spawns: omnicheck & omnitool on live Track 0 & Track 7
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   End-to-end Tier-4 system suite spawning compiled `omnicheck` and
//   `omnitool` binaries across genuine live workspace targets: Track 7,
//   Track 0 (with `--no-tools` and full `-v`), and core `README.adoc` docs.
//
//   ### For Everyday Builders & Non-Programmers:
//   Executes full live checks across both active Tracks so every `cargo test`
//   proves the live repo itself passes our own rules cleanly.
//
//   ### For Systems Programmers & Crate Architects:
//   Validates real workspace paths (`<TRACK 0>`, `<TRACK 7>`, `docs/`) under
//   process isolation.
// =============================================================================

//! Tier-4 system tests sweeping genuine Track 7, Track 0, and workspace docs.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Common Harness Import & Rung-6 Framework Mount )
// =============================================================================

#[path = "framework/mod.rs"]
pub mod framework;

use crate::common;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Suite Constant )
// =============================================================================

const SYS_AUDITORS_ID: &str = "omnicode.track7.validator.omnicheck.tests.system.auditors";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological System Tests )
// =============================================================================

fn sys_auditors_self_audit() -> Result<(), &'static str> {
    if SYS_AUDITORS_ID.is_empty() {
        return Err("sys auditors ID empty");
    }
    common::common_self_audit()
}

#[test]
fn test_sys_auditors_sec1_always_pass_live_track0_no_tools_and_readme_doc() {
    let t0 = common::track0_dir().display().to_string();
    let (c0, o0, _) = common::run_bin("omnicheck", &["--no-tools", "track", "-v", &t0]);
    assert_eq!(c0, 0, "Track 0 no-tools sweep failed:\n{o0}");
    assert!(o0.contains("VERDICT: +1:PROCEED"));
    assert!(o0.contains("[policy-pair]"));
    assert!(o0.contains("[AUDIT] standard="));
    assert!(o0.contains("[audit-summary]"));
    assert!(o0.contains("[CLOSING] standard="));
    assert!(o0.contains("[closing-summary]"));

    let t0_frame = common::track0_dir().join("track.frame").display().to_string();
    let (cf, of, _) = common::run_bin("omnicheck", &["frame", "-v", &t0_frame]);
    assert_eq!(cf, 0, "Track 0 frame check failed:\n{of}");

    let t0_slate = common::track0_dir().join("cargo.slate").display().to_string();
    let (cs, os, _) = common::run_bin("omnicheck", &["slate", "-v", &t0_slate]);
    assert_eq!(cs, 0, "Track 0 slate check failed:\n{os}");

    let (cd, od, _) = common::run_bin("omnitool", &["check", "--no-tools", "doc", "README.adoc"]);
    assert_eq!(cd, 0, "README doc check failed:\n{od}");
    assert!(od.contains("VERDICT: +1:PROCEED"));
}

#[test]
fn test_sys_auditors_sec2_never_fail_missing_track_fails_gracefully() {
    let (code, out, _) = common::run_bin("omnicheck", &["track", "/nonexistent/omnicode/track"]);
    assert_eq!(code, 1);
    assert!(out.contains("VERDICT: -1:ROLLBACK"));
}

#[test]
fn test_sys_auditors_sec3_invariants_self_track_passes_fast() {
    let t7 = common::track7_dir().display().to_string();
    let (c7, o7, _) = common::run_bin("omnicheck", &["--no-tools", "track", "-v", &t7]);
    assert_eq!(c7, 0, "Track 7 self-sweep failed:\n{o7}");
    assert!(o7.contains("VERDICT: +1:PROCEED"));
    assert!(o7.contains("[audit-summary]"));
    assert!(o7.contains("[closing-summary]"));

    let tmpl_dir = common::track7_dir()
        .join("validator/templates/toml")
        .display()
        .to_string();
    let (cf, of, _) = common::run_bin("omnicheck", &["fmt", "-v", "--check", &tmpl_dir]);
    assert_eq!(cf, 0, "TOML templates fmt check failed:\n{of}");
    assert!(
        of.contains("can audit 13 file(s)"),
        "expected directory bundle report:\n{of}"
    );
    assert!(of.contains("checked=13"), "expected 13 TOML templates:\n{of}");

    let (cc, oc, _) = common::run_bin("omnicheck", &["toml", "-v", ".cargo"]);
    assert_eq!(cc, 0, ".cargo toml bundle check failed:\n{oc}");
    assert!(oc.contains("can audit 1 file(s): config.toml"), "{oc}");
    let (cs, os, _) = common::run_bin("omnicheck", &["slate", "-v", ".cargo"]);
    assert_eq!(cs, 0, ".cargo slate bundle check failed:\n{os}");
    assert!(os.contains("can audit 1 file(s): config.slate"), "{os}");
    let (cd, od, _) = common::run_bin("omnicheck", &["--no-tools", "doc", "-v", ".cargo"]);
    assert_eq!(cd, 0, ".cargo doc bundle check failed:\n{od}");
    assert!(od.contains("can audit 1 file(s): README.adoc"), "{od}");
}

#[test]
fn test_sys_auditors_sec4_emergence_readiness() {
    assert!(sys_auditors_self_audit().is_ok());
    assert!(is_sys_auditors_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_sys_auditors_ready() -> bool {
    sys_auditors_self_audit().is_ok()
}
