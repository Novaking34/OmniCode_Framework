// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-2 Unit Suite: 1:1 Mirror For `src/auditors/opening.rs` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/unit/auditors/opening/opening_unit.rs
// @id            omnicode.track7.validator.omnicheck.tests.unit.auditors.opening
// @layer         Track 7: Automated Toolchain - Tier-2 Isolated Unit Suite
// @archetype     verification | unit_mirror_suite
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-22
// @updated       2026-12-22
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Opening Auditor (`omnicheck::auditors::opening`)
// @role          Stress O.1..O.6 Intake Profiles & @intake_posture Honesty Gates
// @maturity      Rev 5 5-Block Hardened | Paired 1:1 With src/auditors/opening.rs
// @chassis       zero-deps | Rust 2024 | std-only
// @scale         O(N) isolated in-memory Block 2 posture verification
// @seams         tests_unit_of: src/auditors/opening.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Zero external crates, zero network I/O, zero mutations.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Isolated Tier-2 unit suite exercising `src/auditors/opening.rs`:
//   orphan preamble counting, `@intake_posture` falsehood rejection, and clean
//   legacy `0:PASSED_OUTDATED` pass-through.
// =============================================================================

//! Tier-2 unit tests mirroring `src/auditors/opening.rs`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Shared Imports & Unit Mirror Anchor )
// =============================================================================

use std::path::Path;

use omnicheck::auditors::metadata::MetadataFileKind;
use omnicheck::auditors::opening::{
    OPENING_AUDITOR_ID, audit_opening_with_rules, extract_opening_profile_with_rules,
    is_opening_auditor_ready, opening_self_audit,
};
use omnicheck::{CheckReport, OpeningTier, RuleSet, T4Verdict};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Module Identifier Constant )
// =============================================================================

const UNIT_OPEN_ID: &str = "omnicode.track7.validator.omnicheck.tests.unit.auditors.opening";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Four-Section Ontological Unit Tests )
// =============================================================================

fn unit_open_self_audit() -> Result<(), &'static str> {
    if UNIT_OPEN_ID.is_empty() || OPENING_AUDITOR_ID.is_empty() {
        return Err("opening unit ID empty");
    }
    opening_self_audit()
}

// -----------------------------------------------------------------------------
// Section 1: Always Pass (Orphan Preamble Measurement & Profile Signal)
// -----------------------------------------------------------------------------

#[test]
fn test_unit_opening_sec1_always_pass_profile_extraction() {
    let rules = RuleSet::builtin_rev5();
    let ok = concat!(
        "# BLOCK 1:\n",
        "[schema]\nname = \"clean\"\n",
        "# BLOCK 2:\n",
        "# @intake_posture wx_safe=true | zero_deps=true\n",
        "[dependencies]\n",
        "# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
    );
    let prof = extract_opening_profile_with_rules(ok, MetadataFileKind::Toml, &rules);
    assert!(prof.observed_wx_passive);
    assert!(!prof.observed_has_external_deps);
    assert!(prof.contradictions.is_empty());
}

// -----------------------------------------------------------------------------
// Section 2: Never Fail (Rejects W^X & Dep Posture Lies & Missing Block 2)
// -----------------------------------------------------------------------------

#[test]
fn test_unit_opening_sec2_never_fail_rejects_posture_contradictions() {
    let rules = RuleSet::builtin_rev5();
    let shebang_lie = concat!(
        "#!/usr/bin/env bash\n",
        "# BLOCK 1:\n# BLOCK 2:\n",
        "# @intake_posture wx_safe=true\n",
        "# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
    );
    let mut r1 = CheckReport::default();
    let a1 = audit_opening_with_rules(
        Path::new("shebang.toml"),
        shebang_lie,
        MetadataFileKind::Toml,
        &rules,
        &mut r1,
    );
    assert_eq!(a1.tier, OpeningTier::Misaligned);
    assert_eq!(r1.verdict(), T4Verdict::Rollback);

    let deps_lie = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n",
        "# @intake_posture zero_deps=true\n",
        "[dependencies]\ntokio = \"1.0\"\n",
        "# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
    );
    let mut r2 = CheckReport::default();
    let a2 = audit_opening_with_rules(
        Path::new("deps.toml"),
        deps_lie,
        MetadataFileKind::Toml,
        &rules,
        &mut r2,
    );
    assert_eq!(a2.tier, OpeningTier::Misaligned);
    assert!(r2.error_count() >= 1);

    let wrong_sub = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n",
        "# @intake_posture class=cargo_opening.manifest | wx_safe=true\n",
        "[build]\ntarget-dir = \"target\"\n",
        "# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
    );
    let mut r3 = CheckReport::default();
    let a3 = audit_opening_with_rules(
        Path::new(".cargo/config.toml"),
        wrong_sub,
        MetadataFileKind::Toml,
        &rules,
        &mut r3,
    );
    assert_eq!(a3.tier, OpeningTier::Misaligned);

    let pkg_in_cfg = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n",
        "# @intake_posture class=cargo_opening.config | wx_safe=true\n",
        "[package]\nname = \"illegal\"\n",
        "# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
    );
    let mut r4 = CheckReport::default();
    let a4 = audit_opening_with_rules(
        Path::new(".cargo/config.toml"),
        pkg_in_cfg,
        MetadataFileKind::Toml,
        &rules,
        &mut r4,
    );
    assert_eq!(a4.tier, OpeningTier::Misaligned);

    let fake_tri = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n",
        "# For Everyday Builders: a.\n# For Systems Architects: b.\n",
        "# @intake_posture class=toml_opening.data | audience=tri | schema_tier=standard\n",
        "# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
    );
    let mut r5 = CheckReport::default();
    let a5 = audit_opening_with_rules(
        Path::new("tri.toml"),
        fake_tri,
        MetadataFileKind::Toml,
        &rules,
        &mut r5,
    );
    assert_eq!(a5.tier, OpeningTier::Misaligned);

    let slate_bad = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n",
        "# @intake_posture class=slate_opening.cargo_manifest | wx_safe=true\n",
        "[ [build] ]\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
    );
    let mut r6 = CheckReport::default();
    let a6 = audit_opening_with_rules(
        Path::new(".cargo/config.slate"),
        slate_bad,
        MetadataFileKind::Slate,
        &rules,
        &mut r6,
    );
    assert_eq!(a6.tier, OpeningTier::Misaligned);
}

// -----------------------------------------------------------------------------
// Section 3: Invariants (0:MINIMAL Skeleton & -1:OUTDATED Legacy Files Pass)
// -----------------------------------------------------------------------------

#[test]
fn test_unit_opening_sec3_invariants_minimal_and_legacy_clean() {
    let rules = RuleSet::builtin_rev5();
    let skeleton = "# BLOCK 1:\n# BLOCK 2:\n[dependencies]\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n";
    let mut r_skel = CheckReport::default();
    let a_skel = audit_opening_with_rules(
        Path::new("skel.toml"),
        skeleton,
        MetadataFileKind::Toml,
        &rules,
        &mut r_skel,
    );
    assert_eq!(a_skel.tier, OpeningTier::Minimal);
    assert_eq!(a_skel.tier.as_token(), "0:MINIMAL");
    assert_eq!(r_skel.error_count(), 0);
    assert_eq!(r_skel.opening_minimal, 1);

    let legacy = "# BLOCK 1:\n# BLOCK 2:\n# Sub-Assembly 2.1: Legacy\n\
                  [dependencies]\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n";
    let mut r = CheckReport::default();
    let a = audit_opening_with_rules(
        Path::new("leg.toml"),
        legacy,
        MetadataFileKind::Toml,
        &rules,
        &mut r,
    );
    assert_eq!(a.tier, OpeningTier::AlignedOutdated);
    assert_eq!(a.tier.as_token(), "-1:OUTDATED");
    assert_eq!(r.error_count(), 0);
    assert_eq!(r.opening_outdated, 1);
}

// -------------------------------------------------------------------------
// Section 4: Emergence (Self-Audit & Mirror Readiness)
// -------------------------------------------------------------------------

#[test]
fn test_unit_opening_sec4_emergence_readiness() {
    assert!(unit_open_self_audit().is_ok());
    assert!(is_opening_auditor_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// =============================================================================
// Handshake: Opening Tier-2 unit suite complete.
