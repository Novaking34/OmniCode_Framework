// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-1 Functional Suite: `core` Shared Ontology & Rulers Surface )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/functional/core/core.rs
// @id            omnicode.track7.validator.omnicheck.tests.functional.core
// @layer         Track 7: Verification Floor - Tier 1 Core Surface
// @archetype     verification | functional_domain_suite
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-28
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Core Surface (`omnicheck::core`)
// @role          Verify Top-Level Rulers, Verdicts & Report Aggregation
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) hygiene passes + O(1) verdict algebra
// @seams         tests: omnicheck::core public API
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Exercises coarse public entrypoints exported by `omnicheck::core` across
//   ASCII validation, `%XX` decoding, 5-Block banners, and `T4Verdict` tokens.
//
//   ### For Everyday Builders & Non-Programmers:
//   Confirms the shared inspector kernel accurately tags warnings vs errors
//   and decodes spaced directory names like `%3CTRACK%200%3E`.
//
//   ### For Systems Programmers & Crate Architects:
//   Verifies public `core` functions operate reentrantly atop clean `CheckReport`
//   values without external state.
// =============================================================================

//! Tier-1 functional tests for [`omnicheck::core`].

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Core Crate Imports )
// =============================================================================

use std::path::Path;

use omnicheck::core::{
    BANNER_COLS, MAX_LINE_COLS, audit_common_hygiene, core_self_audit, is_block_banner_line,
    is_core_ready, url_decode_ascii,
};
use omnicheck::{CheckReport, T4Verdict};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Functional Helper Constants )
// =============================================================================

const FUNC_CORE_ID: &str = "omnicode.track7.validator.omnicheck.tests.functional.core";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Functional Tests )
// =============================================================================

fn func_core_self_audit() -> Result<(), &'static str> {
    if FUNC_CORE_ID.is_empty() {
        return Err("functional core ID empty");
    }
    core_self_audit()
}

#[test]
fn test_func_core_sec1_always_pass_nominal_surface() {
    let mut r = CheckReport::default();
    audit_common_hygiene(
        Path::new("clean.txt"),
        b"BLOCK 1:\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n",
        true,
        &mut r,
    );
    assert_eq!(r.verdict(), T4Verdict::Proceed);
    assert_eq!(url_decode_ascii("%3CTRACK%207%3E"), "<TRACK 7>");
}

#[test]
fn test_func_core_sec2_never_fail_rejects_bad_order() {
    let mut r = CheckReport::default();
    audit_common_hygiene(Path::new("bad.txt"), b"BLOCK 2:\nBLOCK 1:\n", true, &mut r);
    assert_eq!(r.verdict(), T4Verdict::Rollback);
}

#[test]
fn test_func_core_sec3_invariants_rulers_and_banner_matcher() {
    assert_eq!(BANNER_COLS, 80);
    assert_eq!(MAX_LINE_COLS, 100);
    assert!(is_block_banner_line("// BLOCK 1: METADATA", "BLOCK 1:"));
    assert!(!is_block_banner_line("| | desc \"BLOCK 1:\"", "BLOCK 1:"));
}

#[test]
fn test_func_core_sec4_emergence_readiness() {
    assert!(func_core_self_audit().is_ok());
    assert!(is_core_ready());
    assert!(is_func_core_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_func_core_ready() -> bool {
    func_core_self_audit().is_ok()
}
