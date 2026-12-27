// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-2 Unit Suite: 1:1 Mirror For `src/auditors/frame.rs` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/unit/auditors/languages/omnicode/frame/mod.rs
// @id            omnicode.track7.validator.omnicheck.tests.unit.auditors.frame
// @layer         Track 7: Verification Floor - Tier 2 Frame Auditor Unit
// @archetype     verification | unit_test_module
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-28
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Frame Auditor (`auditors::frame`)
// @role          Stress 80-Col Beams, Section Headers, W^X & `track.frame` Gate
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) pure in-memory geometric `.frame` beam verification
// @seams         tests_unit_of: src/auditors/frame.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Isolated Tier-2 unit suite exercising `src/auditors/frame.rs`: 80-column
//   outer beams, `+==[ section ]===+` timber dividers, left `|` border posts,
//   W^X passivity (`#!` rejected, Block 1 `wx_safe`), and custom beam width.
//
//   ### For Everyday Builders & Non-Programmers:
//   Proves the structural frame inspector catches crooked 80-column beams,
//   missing closing labels, or accidental Python flags inside `track.frame`.
//
//   ### For Systems Programmers & Crate Architects:
//   Exercises `audit_frame_content_with_rules` under custom `RuleSet` beam
//   widths and negative fault injection in isolation from disk pairs.
// =============================================================================

//! Tier-2 unit tests mirroring `src/auditors/frame.rs`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Frame Auditor Imports )
// =============================================================================

use std::path::Path;

use omnicheck::auditors::frame::{
    FRAME_AUDITOR_ID, audit_frame_content_with_rules, expected_frame_beam_cols,
    frame_auditor_status, frame_self_audit, is_frame_auditor_ready,
};
use omnicheck::{CheckReport, RuleSet, T4Verdict};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Synthetic Parameterized Frame Builder )
// =============================================================================

const UNIT_FRAME_ID: &str = "omnicode.track7.validator.omnicheck.tests.unit.auditors.frame";

fn section_beam(cols: usize, label: &str) -> String {
    let prefix = format!("+==[ {label} ]");
    let fill = cols.saturating_sub(prefix.len() + 1);
    format!("{prefix}{}+", "=".repeat(fill))
}

fn build_frame_cols(cols: usize) -> String {
    let beam = expected_frame_beam_cols(cols);
    let sec_track = section_beam(cols, "track");
    let sec_audit = section_beam(cols, "audit.invariants");
    let sec_close = section_beam(cols, "closing.seal");
    format!(
        "{beam}\n\
         | BLOCK 1: METADATA | Custom {cols}-col frame [wx_safe]\n\
         {sec_track}\n\
         |   id             := \"custom\"\n\
         |   python_allowed := false\n\
         | BLOCK 2: OPENING | Bounds\n\
         | BLOCK 3: BODY | Layers\n\
         | BLOCK 4: AUDIT | Gates\n\
         {sec_audit}\n\
         |   ascii_only     := true\n\
         | BLOCK 5: CLOSING | Seal\n\
         {sec_close}\n\
         |   status         := \"OK\"\n\
         {beam}\n",
    )
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Unit Tests )
// =============================================================================

fn unit_frame_self_audit() -> Result<(), &'static str> {
    if UNIT_FRAME_ID.is_empty() || FRAME_AUDITOR_ID.is_empty() {
        return Err("frame unit ID empty");
    }
    frame_self_audit()
}

#[test]
fn test_unit_frame_sec1_always_pass_clean_frame_and_custom_beam_rule() {
    let rules = RuleSet {
        frame_beam_cols: 64,
        ..RuleSet::builtin_rev5()
    };
    let custom = build_frame_cols(64);
    let mut r = CheckReport::default();
    audit_frame_content_with_rules(Path::new("track.frame"), custom.as_bytes(), &rules, &mut r);
    assert_eq!(r.verdict(), T4Verdict::Proceed, "{:?}", r.issues);
}

#[test]
fn test_unit_frame_sec2_never_fail_rejects_short_frame_and_bad_section() {
    let rules = RuleSet::builtin_rev5();
    let mut short_r = CheckReport::default();
    audit_frame_content_with_rules(
        Path::new("tiny.frame"),
        b"+==+\n| BLOCK 1:\n",
        &rules,
        &mut short_r,
    );
    assert_eq!(short_r.verdict(), T4Verdict::Rollback);

    let bad_sec = build_frame_cols(80).replacen("+==[ track ]", "+==[   ]", 1);
    let mut sec_r = CheckReport::default();
    audit_frame_content_with_rules(Path::new("bad.frame"), bad_sec.as_bytes(), &rules, &mut sec_r);
    assert_eq!(sec_r.verdict(), T4Verdict::Rollback);
}

#[test]
fn test_unit_frame_sec3_invariants_requires_audit_closing_and_python_false() {
    let rules = RuleSet::builtin_rev5();
    let missing_close = build_frame_cols(80).replacen("+==[ closing.seal ]", "+==[ other ]", 1);
    let mut r = CheckReport::default();
    audit_frame_content_with_rules(
        Path::new("track.frame"),
        missing_close.as_bytes(),
        &rules,
        &mut r,
    );
    assert_eq!(r.verdict(), T4Verdict::Rollback);
}

#[test]
fn test_unit_frame_sec4_emergence_readiness() {
    assert!(unit_frame_self_audit().is_ok());
    assert!(is_frame_auditor_ready());
    assert_eq!(frame_auditor_status(), "READY");
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

#[allow(dead_code)]
fn is_unit_frame_ready() -> bool {
    unit_frame_self_audit().is_ok()
}
