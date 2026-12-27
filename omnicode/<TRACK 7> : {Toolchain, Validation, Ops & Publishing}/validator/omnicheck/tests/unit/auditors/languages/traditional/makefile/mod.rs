// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-2 Unit Suite: 1:1 Mirror For `auditors::languages::traditional::makefile` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/unit/auditors/languages/traditional/makefile/mod.rs
// @id            omnicode.track7.validator.omnicheck.tests.unit.auditors.makefile
// @layer         Track 7: Verification Floor - Tier 2 Makefile Auditor Unit Suite
// @archetype     verification | unit_test_suite
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-12-24
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Makefile Auditor (`omnicheck::auditors::makefile`)
// @role          Verify GNU Makefile Class A/B Rules, Hygiene & Readiness
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) isolated in-memory Makefile verification
// @seams         tests_unit_of: src/auditors/languages/traditional/makefile/mod.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Completes 18/18 1:1 external Tier-2 unit coverage for Track 7's 18th
//   active auditor (`makefile`).
//
//   ### For Everyday Builders & Non-Programmers:
//   Checks Makefiles cleanly in memory without executing build targets.
//
//   ### For Systems Programmers & Crate Architects:
//   Exercises `audit_makefile_content`, `makefile_self_audit`, and readiness.
// =============================================================================

//! Tier-2 unit tests mirroring `src/auditors/languages/traditional/makefile/mod.rs`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Public Makefile Auditor Imports )
// =============================================================================

use std::path::Path;

use omnicheck::T4Verdict;
use omnicheck::auditors::makefile::{
    MAKEFILE_AUDITOR_ID, audit_makefile_content, is_makefile_auditor_ready, makefile_self_audit,
};
use omnicheck::core::CheckReport;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Suite Identity )
// =============================================================================

const UNIT_MAKEFILE_ID: &str =
    "omnicode.track7.validator.omnicheck.tests.unit.auditors.makefile";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Four-Section Ontological Unit Tests )
// =============================================================================

#[test]
fn test_unit_makefile_sec1_always_pass_clean_5block_makefile() {
    let raw = concat!(
        "# BLOCK 1: METADATA\n# @file Makefile\n",
        "# BLOCK 2: OPENING\n.RECIPEPREFIX := >\n.ONESHELL:\n",
        "# BLOCK 3: BODY\n.PHONY: help makefile-audit makefile-ready\nhelp:\n> @echo ok\n",
        "# BLOCK 4: AUDIT\nmakefile-audit:\n> @echo audit\n",
        "# BLOCK 5: CLOSING\nmakefile-ready:\n> @echo ready\n"
    );
    let mut rep = CheckReport::default();
    audit_makefile_content(Path::new("Makefile"), raw.as_bytes(), &mut rep);
    assert_eq!(rep.verdict(), T4Verdict::Proceed, "issues: {:?}", rep.issues);
}

#[test]
fn test_unit_makefile_sec2_never_fail_rejects_non_ascii_and_missing_blocks() {
    let mut rep = CheckReport::default();
    audit_makefile_content(Path::new("Makefile"), b"all:\n\t@echo \xE2\x80\x94\n", &mut rep);
    assert_eq!(rep.verdict(), T4Verdict::Rollback);
}

#[test]
fn test_unit_makefile_sec3_invariants_auditor_id() {
    assert_eq!(
        MAKEFILE_AUDITOR_ID,
        "omnicode.track7.validator.omnicheck.auditors.makefile"
    );
    assert!(!UNIT_MAKEFILE_ID.is_empty());
}

#[test]
fn test_unit_makefile_sec4_emergence_readiness() {
    assert!(makefile_self_audit().is_ok());
    assert!(is_makefile_auditor_ready());
    assert!(is_unit_makefile_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_unit_makefile_ready() -> bool {
    makefile_self_audit().is_ok()
}
