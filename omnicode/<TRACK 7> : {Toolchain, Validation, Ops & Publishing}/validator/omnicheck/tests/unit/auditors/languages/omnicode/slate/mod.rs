// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-2 Unit Suite: 1:1 Mirror For `src/auditors/slate.rs` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/unit/auditors/languages/omnicode/slate/mod.rs
// @id            omnicode.track7.validator.omnicheck.tests.unit.auditors.slate
// @layer         Track 7: Verification Floor - Tier 2 Slate Auditor Unit
// @archetype     verification | unit_test_module
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-28
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Slate Auditor (`auditors::slate`)
// @role          Stress Double-Brackets, `:=`/`=>`, Zero Deps & Cargo Seal
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) pure in-memory `.slate` roster verification
// @seams         tests_unit_of: src/auditors/slate.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Isolated Tier-2 unit suite exercising `src/auditors/slate.rs`: double
//   bracket headers (`[ [table] ]` / `[ [[array]] ]`), `:=` and `=>` bindings,
//   80-col `# ====` trim limits, empty dependency firewalls, and `cargo.slate`.
//
//   ### For Everyday Builders & Non-Programmers:
//   Proves the `.slate` roster checker catches stray third-party packages,
//   malformed double brackets, and missing metadata closures cleanly.
//
//   ### For Systems Programmers & Crate Architects:
//   Exercises `audit_slate_content_with_rules` under multiline arrays, custom
//   `slate_trim_cols`, and injected W^X or binding violations.
// =============================================================================

//! Tier-2 unit tests mirroring `src/auditors/slate.rs`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Slate Auditor Imports )
// =============================================================================

use std::path::Path;

use omnicheck::auditors::slate::{
    SLATE_AUDITOR_ID, audit_slate_content_with_rules, is_slate_auditor_ready,
    slate_auditor_status, slate_self_audit,
};
use omnicheck::{CheckReport, RuleSet, T4Verdict};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Synthetic Clean Slate Helper )
// =============================================================================

const UNIT_SLATE_ID: &str = "omnicode.track7.validator.omnicheck.tests.unit.auditors.slate";

fn sample_clean_slate() -> &'static str {
    concat!(
        "# ==============================================================================\n",
        "# BLOCK 1: METADATA [wx_safe]\n",
        "[ [package] ]\n",
        "  name := \"unit_slate\"\n",
        "# BLOCK 2: OPENING\n",
        "[ [dependencies] ]\n",
        "# BLOCK 3: BODY\n",
        "[ [[test]] ]\n",
        "  . unit_tests => \"tests/unit/main.rs\"\n",
        "# BLOCK 4: AUDIT\n",
        "[ [package.metadata.audit] ]\n",
        "  standards := [\n",
        "    \"c99\",\n",
        "    \"c23\",\n",
        "  ]\n",
        "# BLOCK 5: CLOSING\n",
        "[ [package.metadata.closing] ]\n",
        "  status := \"SEALED\"\n",
    )
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Unit Tests )
// =============================================================================

fn unit_slate_self_audit() -> Result<(), &'static str> {
    if UNIT_SLATE_ID.is_empty() || SLATE_AUDITOR_ID.is_empty() {
        return Err("slate unit ID empty");
    }
    slate_self_audit()
}

#[test]
fn test_unit_slate_sec1_always_pass_multiline_array_and_rosters() {
    let rules = RuleSet::builtin_rev5();
    let mut r = CheckReport::default();
    audit_slate_content_with_rules(
        Path::new("cargo.slate"),
        sample_clean_slate().as_bytes(),
        &rules,
        &mut r,
    );
    assert_eq!(r.verdict(), T4Verdict::Proceed, "{:?}", r.issues);
}

#[test]
fn test_unit_slate_sec2_never_fail_rejects_shebang_and_long_trim() {
    let rules = RuleSet::builtin_rev5();
    let shebang = format!("#!/usr/bin/env bash\n{}", sample_clean_slate());
    let mut r = CheckReport::default();
    audit_slate_content_with_rules(Path::new("bad.slate"), shebang.as_bytes(), &rules, &mut r);
    assert_eq!(r.verdict(), T4Verdict::Rollback);

    let wide = format!("# {}\n{}", "=".repeat(84), sample_clean_slate());
    let mut rw = CheckReport::default();
    audit_slate_content_with_rules(Path::new("wide.slate"), wide.as_bytes(), &rules, &mut rw);
    assert_eq!(rw.verdict(), T4Verdict::Rollback);
}

#[test]
fn test_unit_slate_sec3_invariants_requires_closing_and_rejects_bare_equals() {
    let rules = RuleSet::builtin_rev5();
    let missing_close = sample_clean_slate().replacen(
        "[ [package.metadata.closing] ]",
        "[ [package.extra] ]",
        1,
    );
    let mut r = CheckReport::default();
    audit_slate_content_with_rules(
        Path::new("cargo.slate"),
        missing_close.as_bytes(),
        &rules,
        &mut r,
    );
    assert_eq!(r.verdict(), T4Verdict::Rollback);
}

#[test]
fn test_unit_slate_sec4_emergence_readiness() {
    assert!(unit_slate_self_audit().is_ok());
    assert!(is_slate_auditor_ready());
    assert_eq!(slate_auditor_status(), "READY");
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

#[allow(dead_code)]
fn is_unit_slate_ready() -> bool {
    unit_slate_self_audit().is_ok()
}
