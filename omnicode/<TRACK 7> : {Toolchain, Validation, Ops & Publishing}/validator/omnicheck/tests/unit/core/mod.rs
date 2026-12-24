// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-2 Unit Suite: 1:1 Mirror For `src/core.rs` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/unit/core/mod.rs
// @id            omnicode.track7.validator.omnicheck.tests.unit.core
// @layer         Track 7: Verification Floor - Tier 2 Core Unit Isolation
// @archetype     verification | unit_test_module
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-12-22
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Core Hygiene Kernel (`omnicheck::core`)
// @role          Unit-Test Non-ASCII Trap, URL Decoding, Banners & Warnings
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) pure in-memory hygiene checks
// @seams         tests_unit_of: src/core.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Isolated Tier-2 unit suite exercising `src/core.rs` functions directly
//   across exact byte boundaries (`80` / `100` cols), comment-prefixed block
//   banners, scaffold heading checks, and `CheckReport` verdict precedence.
//
//   ### For Everyday Builders & Non-Programmers:
//   Makes sure long lines, non-English glyphs, and out-of-order block banners
//   are caught at the exact right line number every time.
//
//   ### For Systems Programmers & Crate Architects:
//   Verifies core edge limits (`80`-col `====`, `100`-col active code, UTF-8
//   non-ASCII octets, and warning-vs-error verdict algebra).
// =============================================================================

//! Tier-2 unit tests mirroring `src/core.rs`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Core Symbol Imports )
// =============================================================================

use std::path::Path;

use omnicheck::core::{
    CORE_MODULE_ID, REQUIRED_BLOCKS, audit_common_hygiene_with_rules, banner_line_over_limit,
    core_self_audit, find_non_ascii, is_block_banner_line, is_core_ready, is_scaffold_heading,
    is_valid_schema_tier, split_class_and_subclass, strip_unquoted_hash, url_decode_ascii,
};
use omnicheck::{CheckReport, RuleSet, T4Verdict};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Core Test Helper Constants )
// =============================================================================

const UNIT_CORE_ID: &str = "omnicode.track7.validator.omnicheck.tests.unit.core";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Unit Tests )
// =============================================================================

fn unit_core_self_audit() -> Result<(), &'static str> {
    if CORE_MODULE_ID != "omnicode.track7.validator.omnicheck.core" || UNIT_CORE_ID.is_empty() {
        return Err("core unit ID drifted");
    }
    core_self_audit()
}

#[test]
fn test_unit_core_sec1_always_pass_banner_and_scaffold_helpers() {
    assert_eq!(REQUIRED_BLOCKS.len(), 5);
    assert!(is_block_banner_line("//// BLOCK 3: BODY", "BLOCK 3:"));
    assert!(is_block_banner_line("# BLOCK 5: CLOSING", "BLOCK 5:"));
    assert!(is_scaffold_heading("Block 2: Overview"));
    assert!(is_scaffold_heading("PLAY"));
    assert!(!is_scaffold_heading("Overview of Track 0"));
}

#[test]
fn test_unit_core_sec2_never_fail_rejects_non_ascii_and_long_lines() {
    let raw_utf8 = b"line1\nhello \xE2\x80\x94 world\n";
    assert_eq!(find_non_ascii(raw_utf8), Some((2, 0xE2)));

    let mut rules = RuleSet::builtin_rev5();
    rules.max_line_cols = 40;
    let payload = format!(
        "BLOCK 1:\nBLOCK 2:\n{}\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n",
        "a".repeat(41)
    );
    let mut r = CheckReport::default();
    audit_common_hygiene_with_rules(
        Path::new("narrow.txt"),
        payload.as_bytes(),
        true,
        &rules,
        &mut r,
    );
    assert_eq!(r.verdict(), T4Verdict::Rollback);
}

#[test]
fn test_unit_core_sec3_invariants_exact_limits_and_decode_guards() {
    assert_eq!(banner_line_over_limit(&"=".repeat(80)), None);
    assert_eq!(banner_line_over_limit(&"=".repeat(81)), Some(81));
    assert_eq!(url_decode_ascii("safe_%80_%ZZ"), "safe_%80_%ZZ");
    assert_eq!(url_decode_ascii("%7BToolchain%7D"), "{Toolchain}");

    assert_eq!(
        strip_unquoted_hash("id = 'a#b' # comment"),
        "id = 'a#b' "
    );
    assert_eq!(
        strip_unquoted_hash("msg = \"x\\\"#y\" # trailing"),
        "msg = \"x\\\"#y\" "
    );
    assert!(is_valid_schema_tier("minimum"));
    assert!(is_valid_schema_tier("standard"));
    assert!(is_valid_schema_tier("extended"));
    assert!(is_valid_schema_tier("template_schema"));
    assert!(!is_valid_schema_tier("legacy_v0"));
    assert_eq!(
        split_class_and_subclass("cargo_opening.config"),
        Ok(("cargo_opening", Some("config")))
    );
    assert_eq!(
        split_class_and_subclass("toml_body"),
        Ok(("toml_body", None))
    );
    assert!(split_class_and_subclass("cargo_body.").is_err());
    assert!(split_class_and_subclass("a.b.c").is_err());

    let mut r = CheckReport::default();
    r.push_warn(Path::new("w.rs"), None, "note");
    assert_eq!(r.warning_count(), 1);
    assert_eq!(r.verdict(), T4Verdict::Proceed);
    r.push_error(Path::new("e.rs"), Some(9), "err");
    assert_eq!(r.verdict(), T4Verdict::Rollback);
}

#[test]
fn test_unit_core_sec4_emergence_readiness() {
    assert!(unit_core_self_audit().is_ok());
    assert!(is_core_ready());
    assert!(is_unit_core_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_unit_core_ready() -> bool {
    unit_core_self_audit().is_ok()
}
