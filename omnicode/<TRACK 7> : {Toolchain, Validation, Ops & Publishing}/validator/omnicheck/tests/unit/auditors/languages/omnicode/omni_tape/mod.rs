// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-2 Unit Suite: 1:1 Mirror For `src/auditors/omni_tape.rs` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/unit/auditors/languages/omnicode/omni_tape/mod.rs
// @id            omnicode.track7.validator.omnicheck.tests.unit.auditors.omni_tape
// @layer         Track 7: Verification Floor - Tier 2 Omni/Tape Auditor Unit
// @archetype     verification | unit_test_module
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-28
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 `.omni`/`.tape` Auditor (`auditors::omni_tape`)
// @role          Stress W^X Passivity, 5-Stage Spine & Flow Border Checks
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) pure in-memory `.omni`/`.tape` inspection
// @seams         tests_unit_of: src/auditors/omni_tape.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Preserves Tier-2 syntax openness without freezing keywords.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Isolated Tier-2 unit suite exercising `src/auditors/omni_tape.rs`: strict
//   shebang W^X rejection, 5-stage `.tape` spine ordering (`METADATA` ->
//   `REEL`), comment-quoted safety, and flow-operator border warnings.
//
//   ### For Everyday Builders & Non-Programmers:
//   Verifies `.omni` and `.tape` files stay non-executable data objects while
//   keeping their five structural sections in clear order.
//
//   ### For Systems Programmers & Crate Architects:
//   Exercises `audit_omni_tape_content_with_rules` across valid, missing-REEL,
//   shebang-prefixed, and borderless synthetic buffers.
// =============================================================================

//! Tier-2 unit tests mirroring `src/auditors/omni_tape.rs`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Omni/Tape Auditor Imports )
// =============================================================================

use std::path::Path;

use omnicheck::auditors::omni_tape::{
    OMNI_TAPE_AUDITOR_ID, TAPE_SPINE_KEYWORDS, audit_omni_tape_content_with_rules,
    is_omni_tape_auditor_ready, omni_tape_self_audit,
};
use omnicheck::{CheckReport, RuleSet, T4Verdict};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Unit Anchor Constant )
// =============================================================================

const UNIT_OMNI_ID: &str = "omnicode.track7.validator.omnicheck.tests.unit.auditors.omni_tape";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Unit Tests )
// =============================================================================

fn unit_omni_self_audit() -> Result<(), &'static str> {
    if UNIT_OMNI_ID.is_empty()
        || OMNI_TAPE_AUDITOR_ID.is_empty()
        || TAPE_SPINE_KEYWORDS.len() != 5
    {
        return Err("omni_tape unit constants drifted");
    }
    omni_tape_self_audit()
}

#[test]
fn test_unit_omni_sec1_always_pass_valid_tape_and_omni() {
    let tape = "# BLOCK 1:\nMETADATA [ D ] { [ X ] --> [ Y ] }\n\
                # BLOCK 2:\nHEAD [ H ] { [ A ] }\n\
                # BLOCK 3:\nBODY [ B ] { [ C ] }\n\
                # BLOCK 4:\nAUDIT [ A ] { [ D ] }\n\
                # BLOCK 5:\nREEL [ R ] { [ E ] }\n";
    let omni = "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n[ cell ] --> [ out ]\n\
                # BLOCK 4:\n# BLOCK 5:\n";
    let mut r = CheckReport::default();
    let rules = RuleSet::builtin_rev5();
    audit_omni_tape_content_with_rules(Path::new("demo.tape"), tape.as_bytes(), &rules, &mut r);
    audit_omni_tape_content_with_rules(Path::new("demo.omni"), omni.as_bytes(), &rules, &mut r);
    assert_eq!(r.verdict(), T4Verdict::Proceed, "{:?}", r.issues);
    assert_eq!(r.warning_count(), 0);
}

#[test]
fn test_unit_omni_sec2_never_fail_blocks_shebang_and_missing_reel() {
    let rules = RuleSet::builtin_rev5();
    let mut r1 = CheckReport::default();
    audit_omni_tape_content_with_rules(
        Path::new("bad.omni"),
        b"#!/usr/bin/env sh\n# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
        &rules,
        &mut r1,
    );
    assert_eq!(r1.verdict(), T4Verdict::Rollback);

    let mut r2 = CheckReport::default();
    audit_omni_tape_content_with_rules(
        Path::new("no_reel.tape"),
        b"# BLOCK 1:\nMETADATA [ D ] { [ X ] --> [ Y ] }\n\
          # BLOCK 2:\nHEAD [ H ] { [ A ] }\n# BLOCK 3:\nBODY [ B ] { [ C ] }\n\
          # BLOCK 4:\nAUDIT [ A ] { [ D ] }\n# BLOCK 5:\n",
        &rules,
        &mut r2,
    );
    assert_eq!(r2.verdict(), T4Verdict::Rollback);
}

#[test]
fn test_unit_omni_sec3_invariants_ignores_comments_for_flow_check() {
    let only_comment = "# BLOCK 1:\n# ->\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n";
    let mut r = CheckReport::default();
    let rules = RuleSet::builtin_rev5();
    audit_omni_tape_content_with_rules(
        Path::new("warn.omni"),
        only_comment.as_bytes(),
        &rules,
        &mut r,
    );
    assert_eq!(r.verdict(), T4Verdict::Proceed);
    assert_eq!(r.warning_count(), 1);
}

#[test]
fn test_unit_omni_sec4_emergence_readiness() {
    assert!(unit_omni_self_audit().is_ok());
    assert!(is_omni_tape_auditor_ready());
    assert!(is_unit_omni_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_unit_omni_ready() -> bool {
    unit_omni_self_audit().is_ok()
}
