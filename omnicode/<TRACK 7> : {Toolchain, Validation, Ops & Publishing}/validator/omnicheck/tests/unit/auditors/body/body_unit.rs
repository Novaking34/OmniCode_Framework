// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-2 Unit Suite: 1:1 Mirror For `src/auditors/body.rs` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/unit/auditors/body/body_unit.rs
// @id            omnicode.track7.validator.omnicheck.tests.unit.auditors.body
// @layer         Track 7: Automated Toolchain - Tier-2 Isolated Unit Suite
// @archetype     verification | unit_mirror_suite
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-22
// @updated       2026-12-22
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Body Auditor (`omnicheck::auditors::body`)
// @role          Stress Acyclic DAG Checks, Block Leakage & @body_contract Truth
// @maturity      Rev 5 5-Block Hardened | Paired 1:1 With src/auditors/body.rs
// @chassis       zero-deps | Rust 2024 | std-only
// @scale         O(N) isolated in-memory Block 3 DAG & contract verification
// @seams         tests_unit_of: src/auditors/body.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Zero external crates, zero network I/O, zero mutations.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Isolated Tier-2 unit suite exercising `src/auditors/body.rs`: downward DAG
//   enforcement across `[[layers]]`, Block 2/4/5 leak firewalling, strict lint
//   contract truth, and clean legacy `0:PASSED_OUTDATED` classification.
// =============================================================================

//! Tier-2 unit tests mirroring `src/auditors/body.rs`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Shared Imports & Unit Mirror Anchor )
// =============================================================================

use std::path::Path;

use omnicheck::auditors::body::{
    BODY_AUDITOR_ID, audit_body_with_rules, body_self_audit, extract_body_profile_with_rules,
    is_body_auditor_ready,
};
use omnicheck::auditors::metadata::MetadataFileKind;
use omnicheck::{BodyTier, CheckReport, RuleSet, T4Verdict};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Module Identifier Constant )
// =============================================================================

const UNIT_BODY_ID: &str = "omnicode.track7.validator.omnicheck.tests.unit.auditors.body";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Four-Section Ontological Unit Tests )
// =============================================================================

fn unit_body_self_audit() -> Result<(), &'static str> {
    if UNIT_BODY_ID.is_empty() || BODY_AUDITOR_ID.is_empty() {
        return Err("body unit ID empty");
    }
    body_self_audit()
}

// -----------------------------------------------------------------------------
// Section 1: Always Pass (Downward DAG Extraction & Factory Cog Verification)
// -----------------------------------------------------------------------------

#[test]
fn test_unit_body_sec1_always_pass_downward_dag_and_prelude_macro() {
    let rules = RuleSet::builtin_rev5();
    let ok = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n",
        "# @body_contract archetype=operational | acyclic_dag=true | no_leak=true\n",
        "[[layers]]\nname = \"l0\"\nrank = 0\nallowed_dependencies = []\n",
        "[[layers]]\nname = \"l1\"\nrank = 1\nallowed_dependencies = [\"l0\"]\n",
        "# BLOCK 4:\n# BLOCK 5:\n",
    );
    let prof = extract_body_profile_with_rules(ok, MetadataFileKind::Toml, &rules);
    assert!(prof.has_block3_banner);
    assert!(prof.contradictions.is_empty());
    assert_eq!(prof.observed_layers.len(), 2);

    let proto = concat!(
        "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n",
        "// @body_contract archetype=protocol_prelude | no_leak=true\n",
        "#define OMNI_STATIC_ASSERT(cond, uid, msg) static_assert((cond), msg)\n",
        "// BLOCK 4:\n// BLOCK 5:\n",
    );
    let p_prof = extract_body_profile_with_rules(proto, MetadataFileKind::C, &rules);
    assert!(p_prof.leakage_violations.is_empty());
    assert!(p_prof.contradictions.is_empty());
}

// -----------------------------------------------------------------------------
// Section 2: Never Fail (Rejects Upward DAG, Leakage & False strict_lints)
// -----------------------------------------------------------------------------

#[test]
fn test_unit_body_sec2_never_fail_rejects_cycles_leaks_and_false_lints() {
    let rules = RuleSet::builtin_rev5();
    let upward = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n",
        "# @body_contract archetype=operational | acyclic_dag=true\n",
        "[[layers]]\nname = \"l0\"\nrank = 0\nallowed_dependencies = [\"l1\"]\n",
        "[[layers]]\nname = \"l1\"\nrank = 1\nallowed_dependencies = []\n",
        "# BLOCK 4:\n# BLOCK 5:\n",
    );
    let mut r1 = CheckReport::default();
    let a1 = audit_body_with_rules(
        Path::new("cycle.toml"),
        upward,
        MetadataFileKind::Toml,
        &rules,
        &mut r1,
    );
    assert_eq!(a1.tier, BodyTier::Misaligned);
    assert_eq!(r1.verdict(), T4Verdict::Rollback);

    let false_lints = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n",
        "# @body_contract archetype=operational | strict_lints=true\n",
        "[lib]\nname = \"x\"\n",
        "# BLOCK 4:\n# BLOCK 5:\n",
    );
    let mut r2 = CheckReport::default();
    let a2 = audit_body_with_rules(
        Path::new("nolints.toml"),
        false_lints,
        MetadataFileKind::Toml,
        &rules,
        &mut r2,
    );
    assert_eq!(a2.tier, BodyTier::Misaligned);
    assert!(r2.error_count() >= 1);

    let main_leak = concat!(
        "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n",
        "// @body_contract archetype=operational | no_leak=true\n",
        "int main(void) { return 0; }\n",
        "// BLOCK 4:\n// BLOCK 5:\n",
    );
    let mut r3 = CheckReport::default();
    let a3 = audit_body_with_rules(
        Path::new("main_leak.c"),
        main_leak,
        MetadataFileKind::C,
        &rules,
        &mut r3,
    );
    assert_eq!(a3.tier, BodyTier::Misaligned);
    assert!(r3.error_count() >= 1);

    let alias_in_manifest = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n",
        "# @body_contract class=cargo_body.manifest | archetype=operational | no_leak=true\n",
        "[alias]\nlint = \"clippy\"\n",
        "# BLOCK 4:\n# BLOCK 5:\n",
    );
    let mut r4 = CheckReport::default();
    let a4 = audit_body_with_rules(
        Path::new("Cargo.toml"),
        alias_in_manifest,
        MetadataFileKind::Toml,
        &rules,
        &mut r4,
    );
    assert_eq!(a4.tier, BodyTier::Misaligned);

    let slate_aliases = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n",
        "# For Everyday Builders: a.\n# For Intermediate Developers: b.\n",
        "# For Senior Engineers: c.\n",
        "# @body_contract class=slate_body.cargo_config | archetype=data_contract\n",
        "# @body_contract+ portable_aliases=2 | audience=tri | schema_tier=standard\n",
        "[ [alias] ]\n  . lint => \"clippy\"\n  . docs => \"doc\"\n",
        "# BLOCK 4:\n# BLOCK 5:\n",
    );
    let mut r5 = CheckReport::default();
    let a5 = audit_body_with_rules(
        Path::new(".cargo/config.slate"),
        slate_aliases,
        MetadataFileKind::Slate,
        &rules,
        &mut r5,
    );
    assert_eq!(a5.profile.observed_aliases, 2);
    assert!(a5.profile.contradictions.is_empty(), "{:?}", a5.profile.contradictions);
    assert_eq!(r5.error_count(), 0);
}

// -----------------------------------------------------------------------------
// Section 3: Invariants (Quad-State 0:MINIMAL & -1:OUTDATED With 0 Errors)
// -----------------------------------------------------------------------------

#[test]
fn test_unit_body_sec3_invariants_legacy_rev5_outdated_and_minimal_clean() {
    let rules = RuleSet::builtin_rev5();
    let skel = "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n";
    let mut r_sk = CheckReport::default();
    let a_sk = audit_body_with_rules(
        Path::new("skel.toml"),
        skel,
        MetadataFileKind::Toml,
        &rules,
        &mut r_sk,
    );
    assert_eq!(a_sk.tier, BodyTier::Minimal);
    assert_eq!(r_sk.error_count(), 0);
    assert_eq!(r_sk.body_minimal, 1);

    let legacy = "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n[lib]\n# BLOCK 4:\n# BLOCK 5:\n";
    let mut r = CheckReport::default();
    let a = audit_body_with_rules(
        Path::new("leg.toml"),
        legacy,
        MetadataFileKind::Toml,
        &rules,
        &mut r,
    );
    assert_eq!(a.tier, BodyTier::AlignedOutdated);
    assert_eq!(r.error_count(), 0);
    assert_eq!(r.body_outdated, 1);
}

// -------------------------------------------------------------------------
// Section 4: Emergence (Self-Audit & Mirror Readiness)
// -------------------------------------------------------------------------

#[test]
fn test_unit_body_sec4_emergence_readiness() {
    assert!(unit_body_self_audit().is_ok());
    assert!(is_body_auditor_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// =============================================================================
// Handshake: Body Tier-2 unit suite complete.
