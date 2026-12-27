// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-2 Unit Suite: 1:1 Mirror For `auditors::languages::traditional::cmake` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/unit/auditors/languages/traditional/cmake/mod.rs
// @id            omnicode.track7.validator.omnicheck.tests.unit.auditors.cmake
// @layer         Track 7: Verification Floor - Tier 2 CMake Auditor Unit Suite
// @archetype     verification | unit_test_suite
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-12-24
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 CMake Auditor (`omnicheck::auditors::cmake`)
// @role          Verify 8-Floor CMake House Rules, Guards & Readiness Externally
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) isolated in-memory CMake buffer verification
// @seams         tests_unit_of: src/auditors/languages/traditional/cmake/mod.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Completes 18/18 1:1 external Tier-2 unit coverage for Track 7's CMake
//   auditor (`CMakeLists.txt` and `*.cmake` modules).
//
//   ### For Everyday Builders & Non-Programmers:
//   Checks CMake build files cleanly in memory without running CMake itself.
//
//   ### For Systems Programmers & Crate Architects:
//   Exercises `audit_cmake_content`, `cmake_self_audit`, and module readiness.
// =============================================================================

//! Tier-2 unit tests mirroring `src/auditors/languages/traditional/cmake/mod.rs`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Public CMake Auditor Imports )
// =============================================================================

use std::path::Path;

use omnicheck::T4Verdict;
use omnicheck::auditors::cmake::{
    CMAKE_AUDITOR_ID, audit_cmake_content_with_rules, cmake_self_audit, is_cmake_auditor_ready,
};
use omnicheck::core::CheckReport;
use omnicheck::rules::RuleSet;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Suite Identity )
// =============================================================================

const UNIT_CMAKE_ID: &str = "omnicode.track7.validator.omnicheck.tests.unit.auditors.cmake";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Four-Section Ontological Unit Tests )
// =============================================================================

#[test]
fn test_unit_cmake_sec1_always_pass_clean_5block_cmakelists() {
    let raw = concat!(
        "# BLOCK 1: METADATA\n# @file CMakeLists.txt\n",
        "# BLOCK 2: OPENING\ncmake_minimum_required(VERSION 3.28)\nproject(sample LANGUAGES C)\n",
        "# BLOCK 3: BODY\nadd_library(sample INTERFACE)\n",
        "# BLOCK 4: AUDIT\nenable_testing()\n",
        "# BLOCK 5: CLOSING\n# Status: READY\n"
    );
    let mut rep = CheckReport::default();
    let rules = RuleSet::builtin_rev5();
    audit_cmake_content_with_rules(Path::new("CMakeLists.txt"), raw.as_bytes(), &rules, &mut rep);
    assert_eq!(rep.verdict(), T4Verdict::Proceed, "issues: {:?}", rep.issues);
}

#[test]
fn test_unit_cmake_sec2_never_fail_rejects_missing_blocks_and_non_ascii() {
    let mut rep = CheckReport::default();
    let rules = RuleSet::builtin_rev5();
    audit_cmake_content_with_rules(
        Path::new("CMakeLists.txt"),
        b"project(bad \xE2\x80\x94)\n",
        &rules,
        &mut rep,
    );
    assert_eq!(rep.verdict(), T4Verdict::Rollback);
}

#[test]
fn test_unit_cmake_sec2_module_requires_guard_and_forbids_project() {
    let rules = RuleSet::builtin_rev5();
    let bad_mod = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
        "project(ForbiddenModule)\n",
    );
    let mut r_bad = CheckReport::default();
    audit_cmake_content_with_rules(
        Path::new("cmake/probe_factory.cmake"),
        bad_mod.as_bytes(),
        &rules,
        &mut r_bad,
    );
    assert!(
        r_bad.issues.iter().any(|i| i.message.contains("include_guard(GLOBAL)")),
        "{:?}",
        r_bad.issues
    );
    assert!(
        r_bad.issues.iter().any(|i| i.message.contains("must not declare `project(...)`")),
        "{:?}",
        r_bad.issues
    );

    let ok_mod = concat!(
        "# BLOCK 1:\n# BLOCK 2:\ninclude_guard(GLOBAL)\n",
        "# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
    );
    let mut r_ok = CheckReport::default();
    audit_cmake_content_with_rules(
        Path::new("cmake/probe_factory.cmake"),
        ok_mod.as_bytes(),
        &rules,
        &mut r_ok,
    );
    assert_eq!(r_ok.error_count(), 0, "{:?}", r_ok.issues);

    let mut r_root = CheckReport::default();
    audit_cmake_content_with_rules(
        Path::new("CMakeLists.txt"),
        b"# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
        &rules,
        &mut r_root,
    );
    assert!(
        r_root.issues.iter().any(|i| i.message.contains("cmake_minimum_required")),
        "{:?}",
        r_root.issues
    );
}

#[test]
fn test_unit_cmake_sec3_invariants_auditor_id() {
    assert_eq!(CMAKE_AUDITOR_ID, "omnicode.track7.validator.omnicheck.auditors.cmake");
    assert!(!UNIT_CMAKE_ID.is_empty());
}

#[test]
fn test_unit_cmake_sec4_emergence_readiness() {
    assert!(cmake_self_audit().is_ok());
    assert!(is_cmake_auditor_ready());
    assert!(is_unit_cmake_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_unit_cmake_ready() -> bool {
    cmake_self_audit().is_ok()
}
