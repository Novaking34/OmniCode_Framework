// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-2 Unit Suite: 1:1 Mirror For `src/fmt/` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/unit/fmt/mod.rs
// @id            omnicode.track7.validator.omnicheck.tests.unit.fmt
// @layer         Track 7: Verification Floor - Tier 2 Fmt Unit Suite
// @archetype     verification | unit_test_suite
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-12-24
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Option A Formatter (`omnicheck::fmt`)
// @role          Verify 20 Template Profiles, RustBin Routing & Fmt Self-Audit
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(20) template profile external verification
// @seams         tests_unit_of: src/fmt/mod.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//
// PURPOSE & ARCHITECTURAL ROLE:
//   External Tier-2 unit suite exercising `omnicheck::fmt`'s 20 template
//   profiles (including `RustBin`), path classification, and self-audit.
//
//   ### For Everyday Builders & Non-Programmers:
//   Verifies the formatter recognizes every language and template variant.
//
//   ### For Systems Programmers & Crate Architects:
//   Tests `FmtTemplateSet::load_embedded` and `TemplateFamily::for_path`.
// =============================================================================

//! Tier-2 unit tests mirroring `src/fmt/`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Public Fmt Module Imports )
// =============================================================================

use std::path::Path;

use omnicheck::fmt::{
    DEFAULT_FMT_TOLERANCE, FmtMode, FmtTemplateSet, TemplateFamily, fmt_self_audit,
};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Suite Identity )
// =============================================================================

const UNIT_FMT_ID: &str = "omnicode.track7.validator.omnicheck.tests.unit.fmt";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Four-Section Ontological Unit Tests )
// =============================================================================

#[test]
fn test_unit_fmt_sec1_always_pass_family_routing() {
    assert_eq!(TemplateFamily::for_path(Path::new("src/main.rs")), TemplateFamily::RustBin);
    assert_eq!(TemplateFamily::for_path(Path::new("src/lib.rs")), TemplateFamily::RustModHub);
    assert_eq!(
        TemplateFamily::for_path(Path::new("tests/unit/main.rs")),
        TemplateFamily::RustTest
    );
    assert_eq!(TemplateFamily::for_path(Path::new("src/core.rs")), TemplateFamily::Rust);
}

#[test]
fn test_unit_fmt_sec2_never_fail_default_mode_non_mutating() {
    const { assert!(DEFAULT_FMT_TOLERANCE >= 1) };
    assert_eq!(FmtMode::default(), FmtMode::Check);
}

#[test]
fn test_unit_fmt_sec3_invariants_embedded_profiles_load() {
    let set = FmtTemplateSet::load_embedded().expect("embedded fmt profiles load");
    assert_eq!(set.rust_bin.family, TemplateFamily::RustBin);
    assert_eq!(set.rust_bin.target_cols, 143);
    assert!(!UNIT_FMT_ID.is_empty());
}

#[test]
fn test_unit_fmt_sec4_emergence_self_audit() {
    assert!(fmt_self_audit().is_ok());
    assert!(is_unit_fmt_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_unit_fmt_ready() -> bool {
    fmt_self_audit().is_ok()
}
