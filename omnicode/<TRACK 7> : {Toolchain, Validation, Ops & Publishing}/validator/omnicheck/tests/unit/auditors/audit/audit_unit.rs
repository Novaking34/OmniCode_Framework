// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-2 Unit Suite: 1:1 Mirror For `src/auditors/audit.rs` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/unit/auditors/audit/audit_unit.rs
// @id            omnicode.track7.validator.omnicheck.tests.unit.auditors.audit
// @layer         Track 7: Automated Toolchain - Tier-2 Isolated Unit Suite
// @archetype     verification | unit_mirror_suite
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-22
// @updated       2026-12-22
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Audit Auditor (`omnicheck::auditors::audit`)
// @role          Stress Quad-State T4, Open A.0..A.N, CTest Arity & DAR Honesty
// @maturity      Rev 5 5-Block Hardened | Paired 1:1 With src/auditors/audit.rs
// @chassis       zero-deps | Rust 2024 | std-only
// @scale         O(N) isolated in-memory Block 4 V&V and honesty verification
// @seams         tests_unit_of: src/auditors/audit.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Zero external crates, zero network I/O, zero mutations.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Isolated Tier-2 unit suite exercising `src/auditors/audit.rs`: CMake
//   `foreach(... IN ITEMS ...)` * `add_test(` calculation, empty
//   `[dev-dependencies]` firewalling, destructive command blocking (`rm -rf`
//   / `file(REMOVE`), open-ended `A.0 -> A.1..A.N` contracts, DAR cell honesty,
//   and clean `0:MINIMAL` / `-1:OUTDATED` pass-through.
// =============================================================================

//! Tier-2 unit tests mirroring `src/auditors/audit.rs`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Shared Imports & Unit Mirror Anchor )
// =============================================================================

use std::path::Path;

use omnicheck::auditors::audit::{
    AUDIT_AUDITOR_ID, audit_audit_with_rules, audit_self_audit, extract_audit_profile_with_rules,
    is_audit_auditor_ready,
};
use omnicheck::auditors::metadata::MetadataFileKind;
use omnicheck::{AuditTier, CheckReport, RuleSet, T4Verdict};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Module Identifier Constant )
// =============================================================================

const UNIT_AUDIT_ID: &str = "omnicode.track7.validator.omnicheck.tests.unit.auditors.audit";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Four-Section Ontological Unit Tests )
// =============================================================================

fn unit_audit_self_audit() -> Result<(), &'static str> {
    if UNIT_AUDIT_ID.is_empty() || AUDIT_AUDITOR_ID.is_empty() {
        return Err("audit unit ID empty");
    }
    audit_self_audit()
}

// -----------------------------------------------------------------------------
// Section 1: Always Pass (CMake Loop Arity Counting & Empty Dev-Deps)
// -----------------------------------------------------------------------------

#[test]
fn test_unit_audit_sec1_always_pass_cmake_loop_arity_and_dev_deps() {
    let rules = RuleSet::builtin_rev5();
    let cmake = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n",
        "# Verification + Validation matrix with +1 / 0 / -1 / NULL tripwires\n",
        "# @audit_contract archetype=cmake_vv | verify=true | validate=true\n",
        "# @audit_contract+ ctest_targets=12 | non_destructive=true | no_leak=true\n",
        "foreach(c_std IN ITEMS 99 11 17 23)\n",
        "  add_test(\n    NAME \"A\"\n  )\n",
        "  add_test(\n    NAME \"B\"\n  )\n",
        "endforeach()\n",
        "foreach(cxx_std IN ITEMS 20 23)\n",
        "  add_test(\n    NAME \"C\"\n  )\n",
        "  add_test(\n    NAME \"D\"\n  )\n",
        "endforeach()\n",
        "if(NOT N EQUAL 12)\nendif()\n",
        "# BLOCK 5:\n",
    );
    let prof = extract_audit_profile_with_rules(cmake, MetadataFileKind::Cmake, &rules);
    assert_eq!(prof.observed_ctest_targets, Some(12));
    assert_eq!(prof.cmake_expected_total, Some(12));
    assert!(prof.contradictions.is_empty(), "contradictions: {:?}", prof.contradictions);
}

// -----------------------------------------------------------------------------
// Section 2: Never Fail (Rejects False Counts, file(REMOVE), Leaks & Non-Empty Deps)
// -----------------------------------------------------------------------------

#[test]
fn test_unit_audit_sec2_never_fail_rejects_cmake_lie_and_destructive_ops() {
    let rules = RuleSet::builtin_rev5();
    let cmake_lie = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n",
        "# Verification + Validation\n",
        "# @audit_contract ctest_targets=16\n",
        "foreach(c_std IN ITEMS 99 11 17 23)\n",
        "  add_test(NAME \"A\")\n",
        "endforeach()\n",
        "# BLOCK 5:\n",
    );
    let mut r1 = CheckReport::default();
    let a1 = audit_audit_with_rules(
        Path::new("CMakeLists.txt"),
        cmake_lie,
        MetadataFileKind::Cmake,
        &rules,
        &mut r1,
    );
    assert_eq!(a1.tier, AuditTier::Misaligned);
    assert_eq!(r1.verdict(), T4Verdict::Rollback);

    let file_remove = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n",
        "file(REMOVE \"/tmp/bad\")\n",
        "# BLOCK 5:\n",
    );
    let mut r2 = CheckReport::default();
    let a2 = audit_audit_with_rules(
        Path::new("rm.cmake"),
        file_remove,
        MetadataFileKind::Cmake,
        &rules,
        &mut r2,
    );
    assert_eq!(a2.tier, AuditTier::Misaligned);
    assert!(a2.profile.has_destructive_ops);

    let dep_leak = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n",
        "[closing.seal]\nt4 = \"+1\"\n",
        "# BLOCK 5:\n",
    );
    let mut r3 = CheckReport::default();
    let a3 = audit_audit_with_rules(
        Path::new("leak.toml"),
        dep_leak,
        MetadataFileKind::Toml,
        &rules,
        &mut r3,
    );
    assert_eq!(a3.tier, AuditTier::Misaligned);
    assert!(a3.profile.has_block_leakage);

    let active_in_cfg = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n",
        "# @audit_contract class=cargo_audit.config | archetype=data_contract\n",
        "[audit.invariants]\nmax_line_cols = 100\n",
        "# BLOCK 5:\n",
    );
    let mut r4 = CheckReport::default();
    let a4 = audit_audit_with_rules(
        Path::new(".cargo/config.toml"),
        active_in_cfg,
        MetadataFileKind::Toml,
        &rules,
        &mut r4,
    );
    assert_eq!(a4.tier, AuditTier::Misaligned);

    let slate_bad = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n",
        "# @audit_contract class=slate_audit.cmake | archetype=data_contract\n",
        "# BLOCK 5:\n",
    );
    let mut r5 = CheckReport::default();
    let a5 = audit_audit_with_rules(
        Path::new(".cargo/config.slate"),
        slate_bad,
        MetadataFileKind::Slate,
        &rules,
        &mut r5,
    );
    assert_eq!(a5.tier, AuditTier::Misaligned);
}

// -----------------------------------------------------------------------------
// Section 3: Invariants (Quad-State 0:MINIMAL, -1:OUTDATED & Open A.0..A.N)
// -----------------------------------------------------------------------------

#[test]
fn test_unit_audit_sec3_invariants_quad_state_minimal_outdated_and_dar_cell() {
    let rules = RuleSet::builtin_rev5();
    let skel = "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n";
    let mut r_sk = CheckReport::default();
    let a_sk = audit_audit_with_rules(
        Path::new("skel.toml"),
        skel,
        MetadataFileKind::Toml,
        &rules,
        &mut r_sk,
    );
    assert_eq!(a_sk.tier, AuditTier::Minimal);
    assert_eq!(r_sk.error_count(), 0);
    assert_eq!(r_sk.audit_minimal, 1);

    let legacy = "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n[dev-dependencies]\n# BLOCK 5:\n";
    let mut r = CheckReport::default();
    let a = audit_audit_with_rules(
        Path::new("leg.toml"),
        legacy,
        MetadataFileKind::Toml,
        &rules,
        &mut r,
    );
    assert_eq!(a.tier, AuditTier::AlignedOutdated);
    assert_eq!(r.error_count(), 0);
    assert_eq!(r.audit_outdated, 1);

    let dar_c = concat!(
        "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n// BLOCK 4:\n",
        "// A.0: QA INDEX [A.1] [VERIFY] [A.2] [VALIDATE] [A.3] [TRIAD] [A.10] [EMERGE]\n",
        "// A.1: [VERIFY]\nOMNI_STATIC_ASSERT(sizeof(int) >= 4U, p, \"p\");\n",
        "// A.2: [VALIDATE]\nstatic inline int x_self_audit(void) { return 1; }\n",
        "// A.3: [TRIAD] Catch / Throw / Tripwire (+1 / 0 / -1 / NULL T4)\n",
        "// A.10: [EMERGE] Edge probe\n",
        "// @audit_contract static_asserts=1|self_audit=true|signal_triad=true|",
        "bounds_checked=true|dar_cell=true|zero_heap=true|non_destructive=true|no_leak=true\n",
        "// BLOCK 5:\n",
    );
    let mut r_dar = CheckReport::default();
    let a_dar = audit_audit_with_rules(
        Path::new("dar_cell.h"),
        dar_c,
        MetadataFileKind::C,
        &rules,
        &mut r_dar,
    );
    assert_eq!(a_dar.tier, AuditTier::AlignedOutdated);
    assert_eq!(a_dar.profile.room_numbers, vec![1, 2, 3, 10]);
    assert!(a_dar.profile.contradictions.is_empty(), "{:?}", a_dar.profile.contradictions);
    assert_eq!(r_dar.error_count(), 0);
}

// -------------------------------------------------------------------------
// Section 4: Emergence (Self-Audit & Mirror Readiness)
// -------------------------------------------------------------------------

#[test]
fn test_unit_audit_sec4_emergence_readiness() {
    assert!(unit_audit_self_audit().is_ok());
    assert!(is_audit_auditor_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// =============================================================================
// Handshake: Audit Tier-2 unit suite complete.
