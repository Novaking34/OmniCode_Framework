// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-2 Unit Suite: 1:1 Mirror For `src/auditors/adoc.rs` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/unit/auditors/languages/traditional/adoc/mod.rs
// @id            omnicode.track7.validator.omnicheck.tests.unit.auditors.adoc
// @layer         Track 7: Verification Floor - Tier 2 AsciiDoc Auditor Unit
// @archetype     verification | unit_test_module
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-28
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 AsciiDoc Auditor (`auditors::adoc`)
// @role          Stress Delimiter FSMs, Link Decoding & Scaffold Heading Checks
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) pure in-memory AsciiDoc inspection
// @seams         tests_unit_of: src/auditors/adoc.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Isolated Tier-2 unit suite covering `src/auditors/adoc.rs`: unclosed `////`
//   and `----` delimiter tracking, local `link:` checks skipping `----` blocks,
//   and exposed scaffold heading rejection.
//
//   ### For Everyday Builders & Non-Programmers:
//   Verifies documentation audits catch broken `link:` macros and forgotten
//   closing fences without complaining about code examples inside `----`.
//
//   ### For Systems Programmers & Crate Architects:
//   Tests `audit_adoc_content_with_rules` with external compiler disabled for
//   deterministic millisecond unit execution.
// =============================================================================

//! Tier-2 unit tests mirroring `src/auditors/adoc.rs`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( AsciiDoc Auditor Imports )
// =============================================================================

use std::path::Path;

use omnicheck::auditors::adoc::{
    ADOC_AUDITOR_ID, adoc_self_audit, audit_adoc_content_with_rules, is_adoc_auditor_ready,
    verify_adoc_links_on_line,
};
use omnicheck::{CheckReport, RuleSet, T4Verdict};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Fixture Builder Helper )
// =============================================================================

const UNIT_ADOC_ID: &str = "omnicode.track7.validator.omnicheck.tests.unit.auditors.adoc";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Unit Tests )
// =============================================================================

fn unit_adoc_self_audit() -> Result<(), &'static str> {
    if UNIT_ADOC_ID.is_empty() || ADOC_AUDITOR_ID.is_empty() {
        return Err("adoc unit ID empty");
    }
    adoc_self_audit()
}

#[test]
fn test_unit_adoc_sec1_always_pass_example_links_inside_code_fence() {
    let src = "////\nBLOCK 1:\n////\n\n////\nBLOCK 2:\n////\n\n\
               [source,adoc]\n----\nlink:nonexistent/example.adoc[ex]\n----\n\n\
               ////\nBLOCK 3:\n////\n////\nBLOCK 4:\n////\n////\nBLOCK 5:\n////\n";
    let mut r = CheckReport::default();
    let rules = RuleSet::builtin_rev5();
    audit_adoc_content_with_rules(Path::new("guide.adoc"), src.as_bytes(), false, &rules, &mut r);
    assert_eq!(r.verdict(), T4Verdict::Proceed, "{:?}", r.issues);
}

#[test]
fn test_unit_adoc_sec2_never_fail_rejects_unclosed_comment_and_bad_link() {
    let bad = "////\nBLOCK 1:\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n";
    let mut r = CheckReport::default();
    let rules = RuleSet::builtin_rev5();
    audit_adoc_content_with_rules(Path::new("broken.adoc"), bad.as_bytes(), false, &rules, &mut r);
    assert_eq!(r.verdict(), T4Verdict::Rollback);

    let mut lr = CheckReport::default();
    verify_adoc_links_on_line(
        Path::new("docs/test.adoc"),
        14,
        "See link:missing_target_xyz.adoc[broken]",
        &mut lr,
    );
    assert_eq!(lr.error_count(), 1);
}

#[test]
fn test_unit_adoc_sec3_invariants_skips_http_and_rejects_scaffold() {
    let mut lr = CheckReport::default();
    verify_adoc_links_on_line(
        Path::new("docs/test.adoc"),
        1,
        "Repo: https://example.com link:https://example.com[web]",
        &mut lr,
    );
    assert_eq!(lr.error_count(), 0);

    let bad_head = "////\nBLOCK 1:\nBLOCK 2:\nBLOCK 3:\n////\n== Block 3: Leaked Heading\n\
                    ////\nBLOCK 4:\nBLOCK 5:\n////\n";
    let mut r = CheckReport::default();
    let rules = RuleSet::builtin_rev5();
    audit_adoc_content_with_rules(
        Path::new("scaf.adoc"),
        bad_head.as_bytes(),
        false,
        &rules,
        &mut r,
    );
    assert_eq!(r.verdict(), T4Verdict::Rollback);
}

#[test]
fn test_unit_adoc_sec4_emergence_readiness() {
    assert!(unit_adoc_self_audit().is_ok());
    assert!(is_adoc_auditor_ready());
    assert!(is_unit_adoc_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_unit_adoc_ready() -> bool {
    unit_adoc_self_audit().is_ok()
}
