// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-2 Unit Suite: 1:1 Mirror For `src/auditors/closing.rs` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/unit/auditors/closing/closing_unit.rs
// @id            omnicode.track7.validator.omnicheck.tests.unit.auditors.closing
// @layer         Track 7: Automated Toolchain - Tier-2 Isolated Unit Suite
// @archetype     verification | unit_mirror_suite
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-22
// @updated       2026-12-22
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Closing Auditor (`omnicheck::auditors::closing`)
// @role          Stress 4 T4 Positions, Baton Counts, Profiles & @closing_contract
// @maturity      Rev 5 5-Block Hardened | Paired 1:1 With src/auditors/closing.rs
// @chassis       zero-deps | Rust 2024 | std-only
// @scale         O(N) isolated in-memory Block 5 output & switch verification
// @seams         tests_unit_of: src/auditors/closing.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Zero external crates, zero network I/O, zero mutations.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Isolated Tier-2 unit suite exercising `src/auditors/closing.rs`: multi-line
//   `baton_consumers` parsing, all 4 explicit `T4` switch states, upstream
//   Block 1..4 leakage rejection, Quad-State `Minimal`/`Outdated`/`Standard`/
//   `Misaligned` tiers, `C.10+` open rooms, and EOF `#endif` guard closure.
// =============================================================================

//! Tier-2 unit tests mirroring `src/auditors/closing.rs`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Shared Imports & Unit Mirror Anchor )
// =============================================================================

use std::path::Path;

use omnicheck::auditors::closing::{
    CLOSING_AUDITOR_ID, audit_closing_with_rules, closing_self_audit,
    extract_closing_profile_with_rules, is_closing_auditor_ready,
};
use omnicheck::auditors::metadata::MetadataFileKind;
use omnicheck::{CheckReport, ClosingTier, RuleSet, T4Verdict};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Module Identifier Constant )
// =============================================================================

const UNIT_CLOSING_ID: &str = "omnicode.track7.validator.omnicheck.tests.unit.auditors.closing";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Four-Section Ontological Unit Tests )
// =============================================================================

fn unit_closing_self_audit() -> Result<(), &'static str> {
    if UNIT_CLOSING_ID.is_empty() || CLOSING_AUDITOR_ID.is_empty() {
        return Err("closing unit ID empty");
    }
    closing_self_audit()
}

// -----------------------------------------------------------------------------
// Section 1: Always Pass (Multi-Line Baton Array & 4 T4 Switch Positions)
// -----------------------------------------------------------------------------

#[test]
fn test_unit_closing_sec1_always_pass_baton_and_four_positions() {
    let rules = RuleSet::builtin_rev5();
    let sample = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
        "# AUDIT --> CLOSING | T4 Switch\n",
        "# WHY Everyday: Clear output. WHY Systems: Consumers + 4 positions.\n",
        "# @closing_contract archetype=manifest_handoff | baton_consumers=5\n",
        "# @closing_contract+ t4_state=0:AWAIT | t4_positions=4 | third_key=true | no_leak=true\n",
        "[closing.lifecycle]\n",
        "t4_state = \"0:AWAIT\"\n",
        "[closing.positions]\n",
        "proceed_pos1 = \"+1:PROCEED\"\n",
        "await_0 = \"0:AWAIT\"\n",
        "rollback_neg1 = \"-1:ROLLBACK\"\n",
        "halt_null = \"NULL:HALT\"\n",
        "[closing.handoff]\n",
        "baton_consumers = [\n",
        "  \"track_1\",\n  \"track_3\",\n  \"track_4\",\n  \"track_5\",\n  \"track_6\",\n",
        "]\n",
        "# @scripture_third_key Proverbs 24:3 (open:WEB) [C69.235]\n",
    );
    let prof = extract_closing_profile_with_rules(sample, MetadataFileKind::Toml, &rules);
    assert_eq!(prof.observed_baton_consumers, Some(5));
    assert_eq!(prof.observed_t4_positions.len(), 4);
    assert_eq!(prof.observed_t4_state.as_deref(), Some("0:AWAIT"));
    assert!(prof.has_third_key);
    assert!(prof.contradictions.is_empty(), "{:?}", prof.contradictions);
}

// -----------------------------------------------------------------------------
// Section 2: Never Fail (Rejects Switch Omissions, Baton Lies & Leaks)
// -----------------------------------------------------------------------------

#[test]
fn test_unit_closing_sec2_never_fail_rejects_lies_and_leaks() {
    let rules = RuleSet::builtin_rev5();
    let bad_switch = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
        "# @closing_contract t4_positions=4\n",
        "proceed_pos1 = \"+1:PROCEED\"\n",
        "await_0 = \"0:AWAIT\"\n",
    );
    let mut r1 = CheckReport::default();
    let a1 = audit_closing_with_rules(
        Path::new("bad_sw.toml"),
        bad_switch,
        MetadataFileKind::Toml,
        &rules,
        &mut r1,
    );
    assert_eq!(a1.tier, ClosingTier::Misaligned);
    assert_eq!(r1.verdict(), T4Verdict::Rollback);

    let cmake_leak = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
        "omnicode_add_track0_probe(\"illegal_in_b5\")\n",
    );
    let mut r2 = CheckReport::default();
    let a2 = audit_closing_with_rules(
        Path::new("CMakeLists.txt"),
        cmake_leak,
        MetadataFileKind::Cmake,
        &rules,
        &mut r2,
    );
    assert_eq!(a2.tier, ClosingTier::Misaligned);
    assert!(a2.profile.has_block_leakage);

    let no_third = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
        "# @closing_contract third_key=true\n",
    );
    let mut r3 = CheckReport::default();
    let a3 = audit_closing_with_rules(
        Path::new("nothird.toml"),
        no_third,
        MetadataFileKind::Toml,
        &rules,
        &mut r3,
    );
    assert_eq!(a3.tier, ClosingTier::Misaligned);
    assert!(r3.error_count() >= 1);

    let no_echo = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
        "# @closing_contract web_echo=true\n",
    );
    let mut r4 = CheckReport::default();
    let a4 = audit_closing_with_rules(
        Path::new("noecho.toml"),
        no_echo,
        MetadataFileKind::Toml,
        &rules,
        &mut r4,
    );
    assert_eq!(a4.tier, ClosingTier::Misaligned);
    assert!(r4.error_count() >= 1);
}

// -----------------------------------------------------------------------------
// Section 3: Invariants (Quad-State 0:MINIMAL Skeleton & -1:OUTDATED Legacy)
// -----------------------------------------------------------------------------

#[test]
fn test_unit_closing_sec3_invariants_legacy_rev5_outdated_clean() {
    let rules = RuleSet::builtin_rev5();
    let skeleton = concat!(
        "// @archetype skeleton | closing_unit\n",
        "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n",
        "#endif /* OMNI_SKEL_H */\n",
    );
    let mut r_skel = CheckReport::default();
    let a_skel = audit_closing_with_rules(
        Path::new("skel.h"),
        skeleton,
        MetadataFileKind::C,
        &rules,
        &mut r_skel,
    );
    assert_eq!(a_skel.tier, ClosingTier::Minimal);
    assert_eq!(a_skel.tier.as_token(), "0:MINIMAL");
    assert!(a_skel.profile.observed_c_guard_close);
    assert_eq!(r_skel.error_count(), 0);
    assert_eq!(r_skel.closing_minimal, 1);

    let legacy =
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n[closing.seal]\n";
    let mut r = CheckReport::default();
    let a = audit_closing_with_rules(
        Path::new("leg.toml"),
        legacy,
        MetadataFileKind::Toml,
        &rules,
        &mut r,
    );
    assert_eq!(a.tier, ClosingTier::AlignedOutdated);
    assert_eq!(a.tier.as_token(), "-1:OUTDATED");
    assert_eq!(r.error_count(), 0);
    assert_eq!(r.closing_outdated, 1);

    let legacy_echo = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
        "# AUDIT --> CLOSING | T4 Switch\n",
        "# WHY Everyday: Ok. WHY Systems: Ok.\n",
        "# [C.1] Legacy\n",
        "# @closing_contract web_echo=true | t4_positions=4\n",
        "[closing.positions]\n",
        "# +1:PROCEED | 0:AWAIT | -1:ROLLBACK | NULL:HALT\n",
        "# @scripture_web_echo Proverbs 24:3 :: \"Through wisdom...\"\n",
    );
    let mut rl = CheckReport::default();
    let al = audit_closing_with_rules(
        Path::new("legacy_echo.toml"),
        legacy_echo,
        MetadataFileKind::Toml,
        &rules,
        &mut rl,
    );
    assert_eq!(al.tier, ClosingTier::AlignedOutdated, "issues: {:?}", rl.issues);
    assert_eq!(rl.error_count(), 0);
    assert!(al.gaps.iter().any(|g| g.starts_with("legacy:")));
}

// -----------------------------------------------------------------------------
// Section 4: Emergence (Self-Audit & Mirror Readiness)
// -----------------------------------------------------------------------------

#[test]
fn test_unit_closing_sec4_emergence_readiness() {
    assert!(unit_closing_self_audit().is_ok());
    assert!(is_closing_auditor_ready());
}

#[test]
fn test_unit_closing_sec5_class_profiles_double_rail_proof_commit_and_witness() {
    let rules = RuleSet::builtin_rev5();
    let cargo_ok = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n",
        "t4_verdict = \"+1:PROCEED\"\n",
        "# BLOCK 5:\n",
        "# AUDIT --> CLOSING | T4 Switch\n",
        "# WHY Everyday: Clear. WHY Systems: Cargo profiles, rails & 4 witnesses.\n",
        "# @closing_contract class=cargo_closing | profiles=dev+release+bench | double_rail=true\n",
        "# @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4\n",
        "# @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | third_key=true\n",
        "# @closing_contract+ no_leak=true\n",
        "[profile.dev]\n[profile.release]\n[profile.bench]\n",
        "[package.metadata.closing.positions]\n",
        "proceed_pos1 = \"+1:PROCEED\"\nawait_0 = \"0:AWAIT\"\n",
        "rollback_neg1 = \"-1:ROLLBACK\"\nhalt_null = \"NULL:HALT\"\n",
        "[package.metadata.closing.rails]\nreverse_walk = \"Closing <-- Audit\"\n",
        "[package.metadata.closing]\nproof_sheet_ref = \"Block 4 A.5\"\n",
        "t4_state = \"+1:PROCEED\"\n",
        "# - witness_proceed | - witness_await | - witness_rollback | - witness_halt\n",
        "# @scripture_third_key Proverbs 24:3 (open:WEB) [C69.235]\n",
    );
    let p_ok = extract_closing_profile_with_rules(cargo_ok, MetadataFileKind::Toml, &rules);
    assert!(p_ok.has_profile_bench);
    assert!(p_ok.has_pkg_closing_table);
    assert!(p_ok.has_double_rail_reverse_walk);
    assert!(p_ok.has_proof_sheet_binding);
    assert_eq!(p_ok.observed_witness_states.len(), 4);
    assert!(p_ok.contradictions.is_empty(), "{:?}", p_ok.contradictions);

    let bad_promo = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n",
        "t4_verdict = \"0:AWAIT\"\n",
        "# BLOCK 5:\n",
        "# @closing_contract class=toml_closing | proof_bound=true | commit_mode=pass_on\n",
        "# @closing_contract+ double_rail=true | witness_states=4 | t4_state=+1:PROCEED\n",
        "[package.metadata.audit.sub]\n",
        "[closing.seal]\nproof_sheet_ref = \"A.5\"\nt4_state = \"+1:PROCEED\"\n",
    );
    let p_bad = extract_closing_profile_with_rules(bad_promo, MetadataFileKind::Toml, &rules);
    assert!(p_bad.has_block_leakage);
    assert!(p_bad.contradictions.iter().any(|c| c.contains("proof_bound")));
    assert!(p_bad.contradictions.iter().any(|c| c.contains("commit_mode")));
    assert!(p_bad.contradictions.iter().any(|c| c.contains("double_rail")));
    assert!(p_bad.contradictions.iter().any(|c| c.contains("witness_states")));

    let cfg_ok = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
        "# AUDIT --> CLOSING | T4 Switch\n",
        "# WHY: For Everyday Builders: a. For Intermediate Developers: b.\n",
        "# For Senior Engineers: c.\n",
        "# @closing_contract class=cargo_closing.config | archetype=data_contract\n",
        "# @closing_contract+ audience=tri | schema_tier=standard | t4_positions=4\n",
        "# @closing_contract+ third_key=true | no_leak=true\n",
        "[term]\ncolor = \"auto\"\nunicode = false\n",
        "# +1:PROCEED | 0:AWAIT | -1:ROLLBACK | NULL:HALT\n",
        "# @scripture_third_key Genesis 17:15 (open:WEB) [C1.169]\n",
    );
    let mut r_cfg = CheckReport::default();
    let a_cfg = audit_closing_with_rules(
        Path::new(".cargo/config.toml"),
        cfg_ok,
        MetadataFileKind::Toml,
        &rules,
        &mut r_cfg,
    );
    assert!(a_cfg.profile.has_cargo_term_table);
    assert!(a_cfg.profile.has_tri_audience);
    assert!(a_cfg.profile.contradictions.is_empty(), "{:?}", a_cfg.profile.contradictions);
    assert_eq!(r_cfg.error_count(), 0);

    let cfg_wrong_sub =
        cfg_ok.replace("class=cargo_closing.config", "class=cargo_closing.manifest");
    let mut r_bad = CheckReport::default();
    let a_bad = audit_closing_with_rules(
        Path::new(".cargo/config.toml"),
        &cfg_wrong_sub,
        MetadataFileKind::Toml,
        &rules,
        &mut r_bad,
    );
    assert_eq!(a_bad.tier, ClosingTier::Misaligned);
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// =============================================================================
// Handshake: Closing Tier-2 unit suite complete.
