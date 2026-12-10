// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-1 Functional Suite: `rules` Loader & TrackPolicy Surface )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/functional/rules/rules.rs
// @id            omnicode.track7.validator.omnicheck.tests.functional.rules
// @layer         Track 7: Verification Floor - Tier 1 Rules Surface
// @archetype     verification | functional_domain_suite
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-28
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Rule Surface (`omnicheck::rules`)
// @role          Verify Live Rule Discovery, Disk Parity & Fallback Defaults
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(R) over two rule-contract file pairs
// @seams         in: validator/rules/*/*.{toml,tablet} | tests: omnicheck::rules
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Exercises coarse public rule-loading surfaces (`load_ruleset_from_dir`,
//   `discover_default_rules_dir`, `RuleSet::builtin_rev5`) over live Track 7
//   and synthetic missing directories.
//
//   ### For Everyday Builders & Non-Programmers:
//   Confirms the validator can locate `validator/rules/` automatically and
//   prove `.toml` and `.tablet` rules match without manual configuration.
//
//   ### For Systems Programmers & Crate Architects:
//   Verifies graceful fallback to `RuleSource::BuiltinRev5` on absent rule
//   directories with clean diagnostic accumulation.
// =============================================================================

//! Tier-1 functional tests for [`omnicheck::rules`].

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Rules Imports & Common Harness Access )
// =============================================================================

use std::path::Path;

use crate::common;
use omnicheck::rules::{is_rules_ready, load_ruleset_from_dir, rules_self_audit};
use omnicheck::{CheckReport, RuleSet, RuleSource, T4Verdict};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Suite Anchor )
// =============================================================================

const FUNC_RULES_ID: &str = "omnicode.track7.validator.omnicheck.tests.functional.rules";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Functional Tests )
// =============================================================================

fn func_rules_self_audit() -> Result<(), &'static str> {
    if FUNC_RULES_ID.is_empty() {
        return Err("functional rules ID empty");
    }
    rules_self_audit()
}

#[test]
fn test_func_rules_sec1_always_pass_live_disk_parity() {
    let mut report = CheckReport::default();
    let (loaded, src) = load_ruleset_from_dir(&common::rules_dir(), &mut report);
    assert_eq!(report.verdict(), T4Verdict::Proceed, "{:?}", report.issues);
    assert_eq!(loaded, RuleSet::builtin_rev5());
    assert!(matches!(src, RuleSource::DiskParity(_)));
}

#[test]
fn test_func_rules_sec2_never_fail_missing_dir_fallback() {
    let mut report = CheckReport::default();
    let (loaded, src) = load_ruleset_from_dir(Path::new("/nonexistent/rules/dir"), &mut report);
    assert_eq!(loaded, RuleSet::builtin_rev5());
    assert_eq!(src, RuleSource::BuiltinRev5);
    assert_eq!(report.verdict(), T4Verdict::Rollback);
}

#[test]
fn test_func_rules_sec3_invariants_rev5_rulers() {
    let r = RuleSet::builtin_rev5();
    assert_eq!(r.banner_cols, 80);
    assert_eq!(r.max_line_cols, 100);
    assert_eq!(r.tablet_vault_cols, 100);
    assert_eq!(r.tablet_pillar_col, 77);
    assert_eq!(r.audit_tier_standard, "+1:STANDARD");
    assert_eq!(r.audit_tier_minimal, "0:MINIMAL");
    assert_eq!(r.audit_tier_outdated, "-1:OUTDATED");
    assert_eq!(r.audit_tier_failed, "NULL:ERROR");
    assert!(r.audit_allow_minimal_skeleton);
    assert_eq!(
        r.audit_room_classes,
        vec![
            "VERIFY", "VALIDATE", "ASSERT", "TRIAD", "EMERGE", "PROOF", "WHY"
        ]
    );
    assert_eq!(r.audit_flow_markers, vec!["AUDIT", "CLOSING", "T4"]);
    assert_eq!(r.audit_toml_classes, vec!["toml_audit", "cargo_audit"]);
    assert_eq!(
        r.audit_proof_sections,
        vec!["always_pass", "never_fail", "assertions", "emergence"]
    );
    assert_eq!(
        r.audit_signal_states,
        vec!["CLEAR:+1", "CATCH:0", "THROW:-1", "TRIPWIRE:NULL"]
    );
    assert_eq!(r.audit_domain_tags.len(), 19);
    assert_eq!(r.audit_contract_keys.len(), 25);
    assert_eq!(r.closing_flow_markers, vec!["AUDIT", "CLOSING", "T4"]);
    assert_eq!(r.closing_contract_keys.len(), 24);
}

#[test]
fn test_func_rules_sec4_emergence_readiness() {
    assert!(func_rules_self_audit().is_ok());
    assert!(is_rules_ready());
    assert!(is_func_rules_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_func_rules_ready() -> bool {
    func_rules_self_audit().is_ok()
}
