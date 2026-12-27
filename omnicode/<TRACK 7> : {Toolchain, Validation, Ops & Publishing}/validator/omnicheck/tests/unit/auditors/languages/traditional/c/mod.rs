// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-2 Unit Suite: 1:1 Mirror For `src/auditors/c_src.rs` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/unit/auditors/languages/traditional/c/mod.rs
// @id            omnicode.track7.validator.omnicheck.tests.unit.auditors.c_src
// @layer         Track 7: Verification Floor - Tier 2 C/C++ Auditor Unit
// @archetype     verification | unit_test_module
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-28
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 C/C++ Auditor (`auditors::c_src`)
// @role          Stress Polyglot Guards, Include Bedrock Firewall & Comments
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) comment-stripped C/C++ token scans
// @seams         tests_unit_of: src/auditors/c_src.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Isolated Tier-2 unit suite exercising `src/auditors/c_src.rs`: include
//   guards and `extern "C"` warnings on `.h`, `include/bedrock/` zero-heap
//   enforcement vs test-directory exemption, and safe comment stripping.
//
//   ### For Everyday Builders & Non-Programmers:
//   Verifies `bedrock/` C headers never pull in heap allocation while comments
//   explaining why it's banned don't trigger false alarms.
//
//   ### For Systems Programmers & Crate Architects:
//   Verifies `include/bedrock/*.h` component detection triggers `zero_heap_layers`
//   and `tests/` exempts C parity runners using `<stdio.h>`.
// =============================================================================

//! Tier-2 unit tests mirroring `src/auditors/c_src.rs`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( C Source Auditor Imports )
// =============================================================================

use std::path::Path;

use omnicheck::auditors::c_src::{
    C_AUDITOR_ID, audit_c_content_with_rules, c_src_self_audit, is_c_auditor_ready,
};
use omnicheck::{CheckReport, RuleSet, T4Verdict};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Unit Anchor Constant )
// =============================================================================

const UNIT_C_ID: &str = "omnicode.track7.validator.omnicheck.tests.unit.auditors.c_src";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Unit Tests )
// =============================================================================

fn unit_c_self_audit() -> Result<(), &'static str> {
    if UNIT_C_ID.is_empty() || C_AUDITOR_ID.is_empty() {
        return Err("c_src unit ID empty");
    }
    c_src_audit_check()
}

fn c_src_audit_check() -> Result<(), &'static str> {
    c_src_self_audit()
}

#[test]
fn test_unit_c_sec1_always_pass_include_bedrock_polyglot_header() {
    let hdr = "/** @role Zero malloc() or <stdio.h> in prose */\n\
               // BLOCK 1:\n#ifndef OK_H\n#define OK_H\n\
               #ifdef __cplusplus\nextern \"C\" {\n#endif\n\
               // BLOCK 2:\n// BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n\
               #ifdef __cplusplus\n}\n#endif\n#endif\n";
    let mut r = CheckReport::default();
    let rules = RuleSet::builtin_rev5();
    audit_c_content_with_rules(Path::new("include/bedrock/ok.h"), hdr.as_bytes(), &rules, &mut r);
    assert_eq!(r.verdict(), T4Verdict::Proceed, "{:?}", r.issues);
    assert_eq!(r.warning_count(), 0);
}

#[test]
fn test_unit_c_sec2_never_fail_blocks_bedrock_malloc_and_stdio() {
    let bad = "// BLOCK 1:\n#ifndef BAD_H\n#define BAD_H\n#ifdef __cplusplus\nextern \"C\" {\n\
               #endif\n// BLOCK 2:\n#include <stdlib.h>\nvoid *f(void) { return malloc(4); }\n\
               // BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n#ifdef __cplusplus\n}\n#endif\n#endif\n";
    let mut r = CheckReport::default();
    let rules = RuleSet::builtin_rev5();
    audit_c_content_with_rules(Path::new("include/bedrock/bad.h"), bad.as_bytes(), &rules, &mut r);
    assert_eq!(r.verdict(), T4Verdict::Rollback);
    assert!(r.error_count() >= 2);
}

#[test]
fn test_unit_c_sec3_invariants_test_dir_exempt_and_extern_c_warn() {
    let test_c = "/* BLOCK 1: */\n#include <stdio.h>\n/* BLOCK 2: */\n/* BLOCK 3: */\n\
                  int main(void) { return 0; }\n/* BLOCK 4: */\n/* BLOCK 5: */\n";
    let mut r = CheckReport::default();
    let rules = RuleSet::builtin_rev5();
    audit_c_content_with_rules(
        Path::new("tests/unit/bedrock/c_test.c"),
        test_c.as_bytes(),
        &rules,
        &mut r,
    );
    assert_eq!(r.verdict(), T4Verdict::Proceed);

    let no_extern = "/// @role header without extern C\n\
                     // BLOCK 1:\n#ifndef G_H\n#define G_H\n// BLOCK 2:\n// BLOCK 3:\n\
                     // BLOCK 4:\n// BLOCK 5:\n#endif\n";
    let mut wr = CheckReport::default();
    audit_c_content_with_rules(
        Path::new("include/bedrock/g.h"),
        no_extern.as_bytes(),
        &rules,
        &mut wr,
    );
    assert_eq!(wr.verdict(), T4Verdict::Proceed);
    assert_eq!(wr.warning_count(), 1);
}

#[test]
fn test_unit_c_sec4_emergence_readiness() {
    assert!(unit_c_self_audit().is_ok());
    assert!(is_c_auditor_ready());
    assert!(is_unit_c_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_unit_c_ready() -> bool {
    unit_c_self_audit().is_ok()
}
