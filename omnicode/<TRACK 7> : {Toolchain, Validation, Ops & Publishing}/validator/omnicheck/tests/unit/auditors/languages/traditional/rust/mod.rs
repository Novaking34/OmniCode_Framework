// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-2 Unit Suite: 1:1 Mirror For `src/auditors/rust_src.rs` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/unit/auditors/languages/traditional/rust/mod.rs
// @id            omnicode.track7.validator.omnicheck.tests.unit.auditors.rust
// @layer         Track 7: Verification Floor - Tier 2 Rust Auditor Unit
// @archetype     verification | unit_test_module
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-28
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Rust Auditor (`auditors::rust_src`)
// @role          Stress 5-Block Framing, Column Bounds & Docstring Warnings
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) pure in-memory Rust source inspection
// @seams         tests_unit_of: src/auditors/rust_src.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Isolated Tier-2 unit suite exercising `src/auditors/rust_src.rs`: clean
//   documented Rust files (`//!` / `///`), warning emission when docstrings
//   are omitted, and hard rollback on `> max_line_cols` violations.
//
//   ### For Everyday Builders & Non-Programmers:
//   Verifies Rust code passes when documented cleanly and warns clearly if a
//   new file forgets explanations.
//
//   ### For Systems Programmers & Crate Architects:
//   Tests `audit_rust_content_with_rules` under overridden `max_line_cols` and
//   custom `rust_doc_prefixes`.
// =============================================================================

//! Tier-2 unit tests mirroring `src/auditors/rust_src.rs`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Rust Source Auditor Imports )
// =============================================================================

use std::path::Path;

use crate::common;
use omnicheck::auditors::rust_src::{
    RUST_AUDITOR_ID, audit_rust_content_with_rules, is_rust_auditor_ready, rust_self_audit,
};
use omnicheck::{CheckReport, RuleSet, T4Verdict};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Unit Anchor Constant )
// =============================================================================

const UNIT_RUST_ID: &str = "omnicode.track7.validator.omnicheck.tests.unit.auditors.rust";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Unit Tests )
// =============================================================================

fn unit_rust_self_audit() -> Result<(), &'static str> {
    if UNIT_RUST_ID.is_empty() || RUST_AUDITOR_ID.is_empty() {
        return Err("rust_src unit ID empty");
    }
    rust_self_audit()
}

#[test]
fn test_unit_rust_sec1_always_pass_documented_source() {
    let mut r = CheckReport::default();
    let rules = RuleSet::builtin_rev5();
    audit_rust_content_with_rules(
        Path::new("clean.rs"),
        common::sample_clean_rust().as_bytes(),
        &rules,
        &mut r,
    );
    assert_eq!(r.verdict(), T4Verdict::Proceed);
    assert_eq!(r.warning_count(), 0);
}

#[test]
fn test_unit_rust_sec2_never_fail_rejects_long_line() {
    let mut rules = RuleSet::builtin_rev5();
    rules.max_line_cols = 50;
    let payload = format!(
        "// BLOCK 1:\n// BLOCK 2:\n//! Doc.\n// BLOCK 3:\npub const S: &str = \"{}\";\n\
         // BLOCK 4:\n// BLOCK 5:\n",
        "z".repeat(40)
    );
    let mut r = CheckReport::default();
    audit_rust_content_with_rules(Path::new("wide.rs"), payload.as_bytes(), &rules, &mut r);
    assert_eq!(r.verdict(), T4Verdict::Rollback);
}

#[test]
fn test_unit_rust_sec3_invariants_warns_without_blocking_when_undocumented() {
    let undoc = "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\nfn f() {}\n// BLOCK 4:\n// BLOCK 5:\n";
    let mut r = CheckReport::default();
    let rules = RuleSet::builtin_rev5();
    audit_rust_content_with_rules(Path::new("nodoc.rs"), undoc.as_bytes(), &rules, &mut r);
    assert_eq!(r.verdict(), T4Verdict::Proceed);
    assert_eq!(r.warning_count(), 1);
}

#[test]
fn test_unit_rust_sec4_emergence_readiness() {
    assert!(unit_rust_self_audit().is_ok());
    assert!(is_rust_auditor_ready());
    assert!(is_unit_rust_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_unit_rust_ready() -> bool {
    unit_rust_self_audit().is_ok()
}
