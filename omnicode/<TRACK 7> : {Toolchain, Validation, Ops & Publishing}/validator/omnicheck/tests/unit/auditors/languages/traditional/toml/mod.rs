// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-2 Unit Suite: 1:1 Mirror For `src/auditors/toml.rs` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/unit/auditors/languages/traditional/toml/mod.rs
// @id            omnicode.track7.validator.omnicheck.tests.unit.auditors.toml
// @layer         Track 7: Verification Floor - Tier 2 TOML Auditor Unit
// @archetype     verification | unit_test_module
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-12-22
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 TOML Auditor (`auditors::toml`)
// @role          Stress Zero-Deps Gate, Track Python Gate & Multiline Strings
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) pure in-memory TOML line/table scanning
// @seams         tests_unit_of: src/auditors/toml.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Isolated Tier-2 unit suite exercising `src/auditors/toml.rs`: clean
//   `Cargo.toml` / `track.toml` manifests, third-party dependency blocking,
//   `python_allowed = true` rejection, and multiline string state boundaries.
//
//   ### For Everyday Builders & Non-Programmers:
//   Guarantees empty `[dependencies]` stay empty and banned Python flags get
//   caught immediately in `track.toml`.
//
//   ### For Systems Programmers & Crate Architects:
//   Verifies `audit_toml_content_with_rules` handles `"""[dependencies]"""`
//   inside documentation strings cleanly without false errors.
// =============================================================================

//! Tier-2 unit tests mirroring `src/auditors/toml.rs`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( TOML Auditor Imports )
// =============================================================================

use std::path::Path;

use omnicheck::auditors::toml::{
    TOML_AUDITOR_ID, audit_toml_content_with_rules, is_toml_auditor_ready, toml_self_audit,
};
use omnicheck::{CheckReport, RuleSet, T4Verdict};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Unit Anchor Constant )
// =============================================================================

const UNIT_TOML_ID: &str = "omnicode.track7.validator.omnicheck.tests.unit.auditors.toml";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Unit Tests )
// =============================================================================

fn unit_toml_self_audit() -> Result<(), &'static str> {
    if UNIT_TOML_ID.is_empty() || TOML_AUDITOR_ID.is_empty() {
        return Err("toml unit ID empty");
    }
    toml_self_audit()
}

#[test]
fn test_unit_toml_sec1_always_pass_clean_track_and_cargo_toml() {
    let track = "# BLOCK 1:\n# BLOCK 2:\n[track]\npython_allowed = false\n# BLOCK 3:\n\
                 # BLOCK 4:\n[audit.invariants]\n# BLOCK 5:\n[closing.seal]\n";
    let cargo = "# BLOCK 1:\n# BLOCK 2:\n[dependencies]\n# BLOCK 3:\n\
                 # BLOCK 4:\n[package.metadata.audit]\n# BLOCK 5:\n[package.metadata.closing]\n";
    let mut r = CheckReport::default();
    let rules = RuleSet::builtin_rev5();
    audit_toml_content_with_rules(Path::new("track.toml"), track.as_bytes(), &rules, &mut r);
    audit_toml_content_with_rules(Path::new("Cargo.toml"), cargo.as_bytes(), &rules, &mut r);
    assert_eq!(r.verdict(), T4Verdict::Proceed, "{:?}", r.issues);
}

#[test]
fn test_unit_toml_sec2_never_fail_blocks_python_and_crates() {
    let bad_track = "# BLOCK 1:\n# BLOCK 2:\n[track]\npython_allowed = true\n# BLOCK 3:\n\
                     # BLOCK 4:\n[audit.invariants]\n# BLOCK 5:\n[closing.seal]\n";
    let mut r = CheckReport::default();
    let rules = RuleSet::builtin_rev5();
    audit_toml_content_with_rules(Path::new("track.toml"), bad_track.as_bytes(), &rules, &mut r);
    assert_eq!(r.verdict(), T4Verdict::Rollback);

    let bad_cargo = "# BLOCK 1:\n# BLOCK 2:\n[dev-dependencies]\nclap = \"4\"\n# BLOCK 3:\n\
                     # BLOCK 4:\n[package.metadata.audit]\n\
                     # BLOCK 5:\n[package.metadata.closing]\n";
    let mut cr = CheckReport::default();
    audit_toml_content_with_rules(Path::new("Cargo.toml"), bad_cargo.as_bytes(), &rules, &mut cr);
    assert_eq!(cr.verdict(), T4Verdict::Rollback);
}

#[test]
fn test_unit_toml_sec3_invariants_multiline_string_does_not_leak_deps() {
    let cargo = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n[package]\n",
        "desc = \"\"\"\n[dependencies]\nserde = \"1\"\n\"\"\"\n",
        "[dependencies]\n# BLOCK 3:\n# BLOCK 4:\n",
        "[package.metadata.audit]\n# BLOCK 5:\n[package.metadata.closing]\n",
    );
    let mut r = CheckReport::default();
    let rules = RuleSet::builtin_rev5();
    audit_toml_content_with_rules(Path::new("Cargo.toml"), cargo.as_bytes(), &rules, &mut r);
    assert_eq!(r.verdict(), T4Verdict::Proceed, "{:?}", r.issues);

    let bad_schema = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n[schema]\nid = \"omnicode.x\"\nname = \"x\"\n",
        "version = \"0.1.3-dev\"\ninterface_rev = \"Rev 5\"\n",
        "passivity = \"unknown\"\ntablet_pair = \"x.tablet\"\n",
        "# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n"
    );
    let mut sr = CheckReport::default();
    audit_toml_content_with_rules(Path::new("x.toml"), bad_schema.as_bytes(), &rules, &mut sr);
    assert_eq!(sr.verdict(), T4Verdict::Rollback);
    assert!(sr.error_count() >= 3);

    let rich_toml = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n[opening.pins]\n",
        "lit = 'raw # literal [dependencies]'\n",
        "multi = '''\n[dependencies]\nfoo = '1'\n'''\n",
        "nested = [[1, 2], [3, 4]]\n",
        "inline = { when = \"auto\", width = 80 }\n",
        "hex = 0x00FF\nbin = 0b1010_0101\nslab = 1_048_576\n",
        "# BLOCK 3:\n# BLOCK 4:\n[audit.invariants]\n# BLOCK 5:\n[closing.seal]\n",
    );
    let mut rr = CheckReport::default();
    audit_toml_content_with_rules(Path::new("rich.toml"), rich_toml.as_bytes(), &rules, &mut rr);
    assert_eq!(rr.verdict(), T4Verdict::Proceed, "{:?}", rr.issues);

    let bad_inline = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n[term]\n",
        "progress = { when = \"auto\", width = 80\n",
        "# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
    );
    let mut br = CheckReport::default();
    audit_toml_content_with_rules(
        Path::new(".cargo/config.toml"),
        bad_inline.as_bytes(),
        &rules,
        &mut br,
    );
    assert_eq!(br.verdict(), T4Verdict::Rollback);
}

#[test]
fn test_unit_toml_sec4_emergence_readiness() {
    assert!(unit_toml_self_audit().is_ok());
    assert!(is_toml_auditor_ready());
    assert!(is_unit_toml_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_unit_toml_ready() -> bool {
    unit_toml_self_audit().is_ok()
}
