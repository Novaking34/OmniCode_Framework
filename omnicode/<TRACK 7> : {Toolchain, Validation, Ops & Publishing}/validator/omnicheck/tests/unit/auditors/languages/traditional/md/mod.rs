// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-2 Unit Suite: 1:1 Mirror For `auditors::languages::traditional::md` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/unit/auditors/languages/traditional/md/mod.rs
// @id            omnicode.track7.validator.omnicheck.tests.unit.auditors.md
// @layer         Track 7: Verification Floor - Tier 2 Markdown Auditor Unit Suite
// @archetype     verification | unit_test_suite
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-12-24
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Markdown Auditor (`omnicheck::auditors::md`)
// @role          Verify 100-Col Open-Border Markdown, Fences & Readiness
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) isolated in-memory Markdown verification
// @seams         tests_unit_of: src/auditors/languages/traditional/md/mod.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Completes 18/18 1:1 external Tier-2 unit coverage for Track 7's Markdown
//   open-border documentation auditor (`md`).
//
//   ### For Everyday Builders & Non-Programmers:
//   Checks Markdown docs for 5-Block walls, clean fences, and plain ASCII.
//
//   ### For Systems Programmers & Crate Architects:
//   Exercises `audit_md_content`, `md_self_audit`, and module readiness.
// =============================================================================

//! Tier-2 unit tests mirroring `src/auditors/languages/traditional/md/mod.rs`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Public Markdown Auditor Imports )
// =============================================================================

use std::path::Path;

use omnicheck::T4Verdict;
use omnicheck::auditors::md::{
    MD_AUDITOR_ID, audit_md_content, is_md_auditor_ready, md_self_audit,
};
use omnicheck::core::CheckReport;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Suite Identity )
// =============================================================================

const UNIT_MD_ID: &str = "omnicode.track7.validator.omnicheck.tests.unit.auditors.md";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Four-Section Ontological Unit Tests )
// =============================================================================

#[test]
fn test_unit_md_sec1_always_pass_clean_5block_markdown() {
    let raw = concat!(
        "<!--\nBLOCK 1: METADATA\n-->\n# Sample\n",
        "<!--\nBLOCK 2: OPENING\n-->\nOpening prose.\n",
        "<!--\nBLOCK 3: BODY\n-->\nBody prose.\n",
        "<!--\nBLOCK 4: AUDIT\n-->\nAudit notes.\n",
        "<!--\nBLOCK 5: CLOSING\n-->\nClosing seal.\n"
    );
    let mut rep = CheckReport::default();
    audit_md_content(Path::new("README.md"), raw.as_bytes(), &mut rep);
    assert_eq!(rep.verdict(), T4Verdict::Proceed, "issues: {:?}", rep.issues);
}

#[test]
fn test_unit_md_sec2_never_fail_rejects_unclosed_fence() {
    let raw = concat!(
        "<!--\nBLOCK 1: METADATA\n-->\n",
        "<!--\nBLOCK 2: OPENING\n-->\n",
        "<!--\nBLOCK 3: BODY\n-->\n```text\nunclosed\n",
        "<!--\nBLOCK 4: AUDIT\n-->\n",
        "<!--\nBLOCK 5: CLOSING\n-->\n"
    );
    let mut rep = CheckReport::default();
    audit_md_content(Path::new("BAD.md"), raw.as_bytes(), &mut rep);
    assert_eq!(rep.verdict(), T4Verdict::Rollback);
}

#[test]
fn test_unit_md_sec3_invariants_auditor_id() {
    assert_eq!(MD_AUDITOR_ID, "md");
    assert!(!UNIT_MD_ID.is_empty());
}

#[test]
fn test_unit_md_sec4_emergence_readiness() {
    assert!(md_self_audit().is_ok());
    assert!(is_md_auditor_ready());
    assert!(is_unit_md_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_unit_md_ready() -> bool {
    md_self_audit().is_ok()
}
