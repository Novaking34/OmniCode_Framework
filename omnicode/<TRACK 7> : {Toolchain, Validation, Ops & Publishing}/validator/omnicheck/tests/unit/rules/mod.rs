// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-2 Unit Suite: 1:1 Mirror For `src/rules.rs` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/unit/rules/mod.rs
// @id            omnicode.track7.validator.omnicheck.tests.unit.rules
// @layer         Track 7: Verification Floor - Tier 2 Rules Unit Isolation
// @archetype     verification | unit_test_module
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Rules Engine (`omnicheck::rules`)
// @role          Unit-Test TOML/.tablet Rule Parsers & TrackPolicy Merging
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(R) in-memory TOML/tablet KV parser verification
// @seams         tests_unit_of: src/rules.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Pure in-memory fixtures (no dependency on repo disk layout).
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Isolated Tier-2 unit suite exercising `src/rules.rs`: quote-safe `#`
//   comment handling, multi-line TOML string arrays, `.tablet` KV extraction,
//   and `TrackPolicy::effective_ruleset` override merging.
//
//   ### For Everyday Builders & Non-Programmers:
//   Tests that `#` symbols inside quoted rules (like `#![`) don't get cut off
//   as comments, and per-Track policies override base limits accurately.
//
//   ### For Systems Programmers & Crate Architects:
//   Directly invokes `parse_structural_rulers_toml`, `parse_language_policies_toml`,
//   and `parse_track_policy_toml` on controlled synthetic inputs.
// =============================================================================

//! Tier-2 unit tests mirroring `src/rules.rs`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Rules Imports & Default Fixture Helpers )
// =============================================================================

use omnicheck::RuleSet;
use omnicheck::rules::{
    RULES_MODULE_ID, is_rules_ready, parse_language_policies_toml, parse_structural_rulers_toml,
    parse_track_policy_toml, rules_self_audit,
};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Synthetic Unit Rule Fixture Payloads )
// =============================================================================

const UNIT_RULES_ID: &str = "omnicode.track7.validator.omnicheck.tests.unit.rules";

const SYNTHETIC_RULERS_TOML: &[u8] = b"\
[rulers]\n\
banner_cols = 78\n\
max_line_cols = 96\n\
tablet_vault_cols = 100\n\
tablet_pillar_col = 77\n\
tablet_room_left_col = 3\n\
tablet_room_right_col = 75\n\
ascii_only = true\n\
require_5block = true\n\
[envelopes]\n\
required_blocks = [\n\
  \"BLOCK 1:\",\n\
  \"BLOCK 2:\",\n\
  \"BLOCK 3:\",\n\
  \"BLOCK 4:\",\n\
  \"BLOCK 5:\",\n\
]\n";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Unit Tests )
// =============================================================================

fn unit_rules_self_audit() -> Result<(), &'static str> {
    if RULES_MODULE_ID.is_empty() || UNIT_RULES_ID.is_empty() {
        return Err("rules unit ID empty");
    }
    rules_self_audit()
}

#[test]
fn test_unit_rules_sec1_always_pass_parsers_and_effective_merge() {
    let mut rules = RuleSet::builtin_rev5();
    parse_structural_rulers_toml(SYNTHETIC_RULERS_TOML, &mut rules).unwrap();
    assert_eq!(rules.banner_cols, 78);
    assert_eq!(rules.max_line_cols, 96);

    let pol = parse_track_policy_toml(
        b"[track]\nid = \"t9\"\n[toolchains]\nc_standards = [\"c23\"]\n\
          header_dirs = [\"include\"]\n[audit.invariants]\nmax_line_cols = 88\n",
        &rules,
    )
    .unwrap();
    let eff = pol.effective_ruleset(&rules);
    assert_eq!(eff.max_line_cols, 88);
    assert_eq!(eff.c_standards, vec!["c23"]);
    assert!(pol.has_explicit_header_dirs);
    assert_eq!(pol.header_dirs, vec!["include"]);
}

#[test]
fn test_unit_rules_sec2_never_fail_rejects_bad_bool_and_short_blocks() {
    let mut rules = RuleSet::builtin_rev5();
    let bad = b"[rulers]\nascii_only = \"maybe\"\n";
    assert!(parse_structural_rulers_toml(bad, &mut rules).is_err());

    let bad_num = b"[rulers]\nbanner_cols = \"not_a_number\"\n";
    assert!(parse_structural_rulers_toml(bad_num, &mut rules).is_err());
}

#[test]
fn test_unit_rules_sec3_invariants_shebang_hash_preserved_inside_quotes() {
    let mut rules = RuleSet::builtin_rev5();
    let pol_toml = b"[omni_policy]\nforbid_shebang = false\n\
                     [rust_policy]\ndoc_prefixes = [\"#![\", \"//! \"]\n";
    parse_language_policies_toml(pol_toml, &mut rules).unwrap();
    assert!(!rules.forbid_shebang);
    assert_eq!(rules.rust_doc_prefixes, vec!["#![", "//! "]);
}

#[test]
fn test_unit_rules_sec4_emergence_readiness() {
    assert!(unit_rules_self_audit().is_ok());
    assert!(is_rules_ready());
    assert!(is_unit_rules_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_unit_rules_ready() -> bool {
    unit_rules_self_audit().is_ok()
}
