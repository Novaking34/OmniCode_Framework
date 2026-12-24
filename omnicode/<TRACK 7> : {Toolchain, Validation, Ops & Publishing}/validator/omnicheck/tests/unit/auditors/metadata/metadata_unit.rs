// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-2 Unit Suite: 1:1 Mirror For `src/auditors/metadata.rs` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/unit/auditors/metadata/metadata_unit.rs
// @id            omnicode.track7.validator.omnicheck.tests.unit.auditors.metadata
// @layer         Track 7: Automated Toolchain - Tier-2 Isolated Unit Suite
// @archetype     verification | unit_mirror_suite
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-22
// @updated       2026-12-22
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Metadata Auditor (`omnicheck::auditors::metadata`)
// @role          Stress Tag Extraction, Date Causality & Three-Tier Metadata Gates
// @maturity      Rev 5 5-Block Hardened | Paired 1:1 With src/auditors/metadata.rs
// @chassis       zero-deps | Rust 2024 | std-only
// @scale         O(N) isolated in-memory Metadata extraction & tier checks
// @seams         tests_unit_of: src/auditors/metadata.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Zero external crates, zero network I/O, zero mutations.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Isolated Tier-2 unit suite exercising `src/auditors/metadata.rs`: format
//   kind detection, empty `@tag` rejection, `created > updated` rejection, and
//   clean legacy `0:PASSED_OUTDATED` classification.
// =============================================================================

//! Tier-2 unit tests mirroring `src/auditors/metadata.rs`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Shared Imports & Unit Mirror Anchor )
// =============================================================================

use std::path::Path;

use omnicheck::auditors::metadata::{
    METADATA_AUDITOR_ID, MetadataFileKind, audit_metadata_with_rules,
    extract_metadata_with_rules, is_metadata_auditor_ready, metadata_self_audit,
};
use omnicheck::{CheckReport, MetadataTier, RuleSet, T4Verdict};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Module Identifier Constant )
// =============================================================================

const UNIT_META_ID: &str = "omnicode.track7.validator.omnicheck.tests.unit.auditors.metadata";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Four-Section Ontological Unit Tests )
// =============================================================================

fn unit_meta_self_audit() -> Result<(), &'static str> {
    if UNIT_META_ID.is_empty() || METADATA_AUDITOR_ID.is_empty() {
        return Err("metadata unit ID empty");
    }
    metadata_self_audit()
}

// -----------------------------------------------------------------------------
// Section 1: Always Pass (Kind Detection & Tag Extraction)
// -----------------------------------------------------------------------------

#[test]
fn test_unit_metadata_sec1_always_pass_kind_detection_and_tags() {
    assert_eq!(MetadataFileKind::from_path(Path::new("CMakeLists.txt")), MetadataFileKind::Cmake);
    assert_eq!(MetadataFileKind::from_path(Path::new("main.go")), MetadataFileKind::Go);
    assert_eq!(MetadataFileKind::from_path(Path::new("go.mod")), MetadataFileKind::Go);
    assert_eq!(MetadataFileKind::from_path(Path::new("track.toml")), MetadataFileKind::Toml);
    assert_eq!(MetadataFileKind::from_path(Path::new("x.tablet")), MetadataFileKind::Tablet);
    assert!(MetadataFileKind::Tablet.supports_vault_140());
    assert!(MetadataFileKind::Toml.supports_vault_140());

    let rules = RuleSet::builtin_rev5();
    let sample = "# BLOCK 1:\n# @id omnicode.demo\n# @created 2026-11-20\n# @updated 2026-11-22\n";
    let ext = extract_metadata_with_rules(sample, MetadataFileKind::Toml, &rules);
    assert_eq!(ext.tags.get("id").map(String::as_str), Some("omnicode.demo"));
    assert!(ext.empty_tags.is_empty());
}

// -----------------------------------------------------------------------------
// Section 2: Never Fail (Rejects Empty Tags & Chronological Inversions)
// -----------------------------------------------------------------------------

#[test]
fn test_unit_metadata_sec2_never_fail_rejects_empty_tags_and_bad_dates() {
    let rules = RuleSet::builtin_rev5();
    let empty_tag = "# BLOCK 1:\n# @role\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n";
    let mut r1 = CheckReport::default();
    let a1 = audit_metadata_with_rules(
        Path::new("empty.toml"),
        empty_tag,
        MetadataFileKind::Toml,
        &rules,
        &mut r1,
    );
    assert_eq!(a1.tier, MetadataTier::Misaligned);
    assert_eq!(r1.verdict(), T4Verdict::Rollback);

    let inverted = concat!(
        "# BLOCK 1:\n",
        "# @created 2026-11-25\n",
        "# @updated 2026-11-20\n",
        "# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
    );
    let mut r2 = CheckReport::default();
    let a2 = audit_metadata_with_rules(
        Path::new("dates.toml"),
        inverted,
        MetadataFileKind::Toml,
        &rules,
        &mut r2,
    );
    assert_eq!(a2.tier, MetadataTier::Misaligned);
    assert!(r2.error_count() >= 1);

    let fake_tri = concat!(
        "# BLOCK 1:\n",
        "# For Everyday Builders: plain.\n",
        "# For Systems Architects: deep.\n",
        "# @metadata_contract archetype=toml_metadata | audience=tri | schema_tier=standard\n",
        "# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
    );
    let mut r3 = CheckReport::default();
    let a3 = audit_metadata_with_rules(
        Path::new("fake_tri.toml"),
        fake_tri,
        MetadataFileKind::Toml,
        &rules,
        &mut r3,
    );
    assert_eq!(a3.tier, MetadataTier::Misaligned);

    let bad_tier = concat!(
        "# BLOCK 1:\n",
        "# For Everyday Builders: a.\n# For Intermediate Developers: b.\n",
        "# For Senior Engineers: c.\n",
        "# @metadata_contract archetype=toml_metadata | audience=tri | schema_tier=bogus\n",
        "# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
    );
    let mut r4 = CheckReport::default();
    let a4 = audit_metadata_with_rules(
        Path::new("bad_tier.toml"),
        bad_tier,
        MetadataFileKind::Toml,
        &rules,
        &mut r4,
    );
    assert_eq!(a4.tier, MetadataTier::Misaligned);

    let good_tri = concat!(
        "# BLOCK 1:\n# PURPOSE & ARCHITECTURAL ROLE:\n",
        "# For Everyday Builders: a.\n# For Intermediate Developers: b.\n",
        "# For Senior Engineers: c.\n",
        "# @metadata_contract archetype=toml_metadata | no_leak=true | audience=tri\n",
        "# @metadata_contract+ schema_tier=standard\n",
        "# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
    );
    let mut r5 = CheckReport::default();
    let a5 = audit_metadata_with_rules(
        Path::new("good_tri.toml"),
        good_tri,
        MetadataFileKind::Toml,
        &rules,
        &mut r5,
    );
    assert!(a5.extracted.has_tri_audience);
    assert_ne!(a5.tier, MetadataTier::Misaligned);
    assert_eq!(r5.error_count(), 0);
}

// -----------------------------------------------------------------------------
// Section 3: Invariants (0:MINIMAL Skeletons & -1:OUTDATED Legacy Files)
// -----------------------------------------------------------------------------

#[test]
fn test_unit_metadata_sec3_invariants_minimal_and_legacy_zero_errors() {
    let rules = RuleSet::builtin_rev5();
    let skeleton =
        "# BLOCK 1:\n# @id omnicode.skeleton\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n";
    let mut r_skel = CheckReport::default();
    let a_skel = audit_metadata_with_rules(
        Path::new("skel.toml"),
        skeleton,
        MetadataFileKind::Toml,
        &rules,
        &mut r_skel,
    );
    assert_eq!(a_skel.tier, MetadataTier::Minimal);
    assert_eq!(a_skel.tier.as_token(), "0:MINIMAL");
    assert_eq!(r_skel.error_count(), 0);
    assert_eq!(r_skel.metadata_minimal, 1);

    let legacy = "# BLOCK 1:\n# @id omnicode.legacy\n# @date 2026-11-21\n\
                  # BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n";
    let mut r = CheckReport::default();
    let a = audit_metadata_with_rules(
        Path::new("leg.toml"),
        legacy,
        MetadataFileKind::Toml,
        &rules,
        &mut r,
    );
    assert_eq!(a.tier, MetadataTier::AlignedOutdated);
    assert_eq!(a.tier.as_token(), "-1:OUTDATED");
    assert_eq!(r.error_count(), 0);
    assert_eq!(r.metadata_outdated, 1);
}

// -------------------------------------------------------------------------
// Section 4: Emergence (Self-Audit & Mirror Readiness)
// -------------------------------------------------------------------------

#[test]
fn test_unit_metadata_sec4_emergence_readiness() {
    assert!(unit_meta_self_audit().is_ok());
    assert!(is_metadata_auditor_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// =============================================================================
// Handshake: Metadata Tier-2 unit suite complete.
