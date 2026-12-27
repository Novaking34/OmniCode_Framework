// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-2 Unit Suite: 1:1 Mirror For `src/auditors/tablet.rs` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/unit/auditors/languages/omnicode/tablet/mod.rs
// @id            omnicode.track7.validator.omnicheck.tests.unit.auditors.tablet
// @layer         Track 7: Verification Floor - Tier 2 Tablet Vault Unit
// @archetype     verification | unit_test_module
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-28
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Tablet Auditor (`auditors::tablet`)
// @role          Stress 100-Col Collider, Col-77 Pillar & Quoted Block Isolation
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) pure in-memory geometric vault collision checks
// @seams         tests_unit_of: src/auditors/tablet.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Isolated Tier-2 unit suite exercising `src/auditors/tablet.rs`: 100-col
//   roof/floor walls, column-77 pillar alignment, inner room framing `[3, 75]`,
//   W^X passivity (`#![` rejection, `[wx_safe]`), and rule-text non-collision.
//
//   ### For Everyday Builders & Non-Programmers:
//   Proves the box-wall collider catches even 1-column alignment shifts in
//   `.tablet` diagrams while ignoring prose inside inner rooms mentioning blocks.
//
//   ### For Systems Programmers & Crate Architects:
//   Validates `expected_vault_roof_cols` and `audit_tablet_content_with_rules`
//   with zero disk sibling lookups inside Tier 2.
// =============================================================================

//! Tier-2 unit tests mirroring `src/auditors/tablet.rs`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Tablet Auditor Imports )
// =============================================================================

use std::path::Path;

use omnicheck::auditors::tablet::{
    TABLET_AUDITOR_ID, audit_tablet_content_with_rules, expected_vault_roof,
    is_tablet_auditor_ready, tablet_self_audit,
};
use omnicheck::{CheckReport, RuleSet, T4Verdict};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Synthetic 100-Column Vault Fixture Builder )
// =============================================================================

const UNIT_TABLET_ID: &str = "omnicode.track7.validator.omnicheck.tests.unit.auditors.tablet";

fn make_row(inner_text: &str, gutter_text: &str) -> String {
    let mut inner = inner_text.to_string();
    while inner.len() < 73 {
        inner.push(' ');
    }
    let mut gut = gutter_text.to_string();
    while gut.len() < 21 {
        gut.push(' ');
    }
    format!("| {inner} | {gut}|")
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Unit Tests )
// =============================================================================

fn unit_tablet_self_audit() -> Result<(), &'static str> {
    if UNIT_TABLET_ID.is_empty() || TABLET_AUDITOR_ID.is_empty() {
        return Err("tablet unit ID empty");
    }
    tablet_self_audit()
}

#[test]
fn test_unit_tablet_sec1_always_pass_clean_vault_and_inner_rule_text() {
    let bar = expected_vault_roof();
    let rule_room = format!("| {:<69} |", "required_blocks: BLOCK 1: | BLOCK 5:");
    let lines = [
        bar.clone(),
        make_row("BLOCK 1: ROOM 1.1 | [wx_safe]", "[B1] META"),
        make_row("BLOCK 2: ROOM 2.1", "[B2] OPEN"),
        make_row("BLOCK 3: ROOM 3.1", "[B3] BODY"),
        make_row(&rule_room, "[B3] RULE"),
        make_row("BLOCK 4: ROOM 4.1", "[B4] AUDIT"),
        make_row("BLOCK 5: ROOM 5.1", "[B5] SEAL"),
        bar,
    ];
    let payload = format!("{}\n", lines.join("\n"));
    let mut r = CheckReport::default();
    let rules = RuleSet::builtin_rev5();
    audit_tablet_content_with_rules(Path::new("ok.tablet"), payload.as_bytes(), &rules, &mut r);
    assert_eq!(r.verdict(), T4Verdict::Proceed, "{:?}", r.issues);
}

#[test]
fn test_unit_tablet_sec2_never_fail_catches_pillar_shift_and_shebang() {
    let bad = format!("#!/bin/sh\n{}", expected_vault_roof());
    let mut r = CheckReport::default();
    let rules = RuleSet::builtin_rev5();
    audit_tablet_content_with_rules(Path::new("wx.tablet"), bad.as_bytes(), &rules, &mut r);
    assert_eq!(r.verdict(), T4Verdict::Rollback);

    let shifted = format!(
        "{}\n| {} | X [B1] |\n{}\n",
        expected_vault_roof(),
        "x".repeat(71),
        expected_vault_roof()
    );
    let mut sr = CheckReport::default();
    audit_tablet_content_with_rules(Path::new("col.tablet"), shifted.as_bytes(), &rules, &mut sr);
    assert_eq!(sr.verdict(), T4Verdict::Rollback);
}

#[test]
fn test_unit_tablet_sec3_invariants_roof_is_100_cols() {
    let roof = expected_vault_roof();
    assert_eq!(roof.len(), 100);
    assert!(roof.starts_with("+="));
    assert!(roof.ends_with("=+"));

    let bar = roof;
    let rail = format!("| +{}+ | {:<20} |", "-".repeat(71), "");
    let mismatched = [
        bar.clone(),
        make_row("BLOCK 1: ROOM 1.1", "[B1] META"),
        rail.clone(),
        make_row("| ROOM 2.1: WRONG BLOCK", "[wx_safe]"),
        rail.clone(),
        make_row("BLOCK 2: OPEN", "[B2] OPEN"),
        make_row("BLOCK 3: BODY", "[B3] BODY"),
        make_row("BLOCK 4: AUDIT", "[B4] AUDIT"),
        make_row("BLOCK 5: CLOSING", "[B5] SEAL"),
        bar.clone(),
    ]
    .join("\n");
    let rules = RuleSet::builtin_rev5();
    let mut r_bad = CheckReport::default();
    audit_tablet_content_with_rules(
        Path::new("bad.tablet"),
        mismatched.as_bytes(),
        &rules,
        &mut r_bad,
    );
    assert_eq!(r_bad.verdict(), T4Verdict::Rollback);

    let unclosed = [
        bar.clone(),
        make_row("BLOCK 1: ROOM 1.1", "[B1] META"),
        rail,
        make_row("| ROOM 1.1: OPEN ONLY", "[wx_safe]"),
        make_row("BLOCK 2: OPEN", "[B2] OPEN"),
        make_row("BLOCK 3: BODY", "[B3] BODY"),
        make_row("BLOCK 4: AUDIT", "[B4] AUDIT"),
        make_row("BLOCK 5: CLOSING", "[B5] SEAL"),
        bar,
    ]
    .join("\n");
    let mut r_open = CheckReport::default();
    audit_tablet_content_with_rules(
        Path::new("open.tablet"),
        unclosed.as_bytes(),
        &rules,
        &mut r_open,
    );
    assert_eq!(r_open.verdict(), T4Verdict::Rollback);
}

#[test]
fn test_unit_tablet_sec4_emergence_readiness() {
    assert!(unit_tablet_self_audit().is_ok());
    assert!(is_tablet_auditor_ready());
    assert!(is_unit_tablet_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_unit_tablet_ready() -> bool {
    unit_tablet_self_audit().is_ok()
}
