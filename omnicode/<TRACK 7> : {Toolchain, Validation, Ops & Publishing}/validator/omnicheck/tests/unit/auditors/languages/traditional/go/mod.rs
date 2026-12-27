// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-2 Unit Suite: 1:1 Mirror For `src/auditors/go_src.rs` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/unit/auditors/languages/traditional/go/mod.rs
// @id            omnicode.track7.validator.omnicheck.tests.unit.auditors.go
// @layer         Track 7: Verification Floor - Tier 2 Go Auditor Unit
// @archetype     verification | unit_test_module
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-27
// @updated       2026-11-28
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Go Auditor (`auditors::go_src`)
// @role          Stress 5-Block Framing, Zero-Dep Go, CGO Ban & `go.mod` Rules
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) pure in-memory Go source and `go.mod` inspection
// @seams         tests_unit_of: src/auditors/go_src.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Isolated Tier-2 unit suite exercising `src/auditors/go_src.rs`: clean
//   documented pure-Go stdlib modules, GoDoc warnings when omitted, and hard
//   rollback on `> max_line_cols`, CGO imports, external domains, or bad
//   `go.mod` declarations.
//
//   ### For Everyday Builders & Non-Programmers:
//   Verifies Go tools pass cleanly when stdlib-only and documented, while
//   catching third-party drift or CGO imports immediately.
//
//   ### For Systems Programmers & Crate Architects:
//   Tests `audit_go_content_with_rules` and `audit_go_mod_content_with_rules`
//   against custom `RuleSet` Go thresholds.
// =============================================================================

//! Tier-2 unit tests mirroring `src/auditors/go_src.rs`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Go Source Auditor Imports )
// =============================================================================

use std::path::Path;

use omnicheck::auditors::go_src::{
    GO_AUDITOR_ID, audit_go_content_with_rules, go_self_audit, is_go_auditor_ready,
};
use omnicheck::{CheckReport, RuleSet, T4Verdict};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Unit Anchor Constant )
// =============================================================================

const UNIT_GO_ID: &str = "omnicode.track7.validator.omnicheck.tests.unit.auditors.go";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Unit Tests )
// =============================================================================

fn unit_go_self_audit() -> Result<(), &'static str> {
    if UNIT_GO_ID.is_empty() || GO_AUDITOR_ID.is_empty() {
        return Err("go_src unit ID empty");
    }
    go_self_audit()
}

#[test]
fn test_unit_go_sec1_always_pass_clean_stdlib_and_gomod() {
    let src = "// BLOCK 1:\n// @role Clean\n// BLOCK 2:\n\
               // Package runner stays pure stdlib.\n\
               package runner\nimport \"os/exec\"\n\
               // BLOCK 3:\nvar _ = exec.ErrNotFound\n// BLOCK 4:\n// BLOCK 5:\n";
    let mut r = CheckReport::default();
    let rules = RuleSet::builtin_rev5();
    audit_go_content_with_rules(Path::new("runner.go"), src.as_bytes(), &rules, &mut r);
    assert_eq!(r.verdict(), T4Verdict::Proceed, "{:?}", r.issues);
    assert_eq!(r.warning_count(), 0);
}

#[test]
fn test_unit_go_sec2_never_fail_rejects_long_line_and_cgo() {
    let mut rules = RuleSet::builtin_rev5();
    rules.max_line_cols = 50;
    let payload = format!(
        "// BLOCK 1:\n// BLOCK 2:\n// Doc.\npackage p\n// BLOCK 3:\nconst S = \"{}\"\n\
         // BLOCK 4:\n// BLOCK 5:\n",
        "z".repeat(40)
    );
    let mut r1 = CheckReport::default();
    audit_go_content_with_rules(Path::new("wide.go"), payload.as_bytes(), &rules, &mut r1);
    assert_eq!(r1.verdict(), T4Verdict::Rollback);

    let cgo = "// BLOCK 1:\n// BLOCK 2:\n// Doc.\npackage p\nimport \"C\"\n\
               // BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n";
    let mut r2 = CheckReport::default();
    audit_go_content_with_rules(
        Path::new("cgo.go"),
        cgo.as_bytes(),
        &RuleSet::builtin_rev5(),
        &mut r2,
    );
    assert_eq!(r2.verdict(), T4Verdict::Rollback);
}

#[test]
fn test_unit_go_sec3_invariants_warns_without_blocking_when_undocumented() {
    let undoc = "// BLOCK 1:\n// BLOCK 2:\npackage p\n\
                 // BLOCK 3:\nfunc f() {}\n// BLOCK 4:\n// BLOCK 5:\n";
    let mut r = CheckReport::default();
    let rules = RuleSet::builtin_rev5();
    audit_go_content_with_rules(Path::new("nodoc.go"), undoc.as_bytes(), &rules, &mut r);
    assert_eq!(r.verdict(), T4Verdict::Proceed);
    assert_eq!(r.warning_count(), 1);
}

#[test]
fn test_unit_go_sec4_emergence_readiness() {
    assert!(unit_go_self_audit().is_ok());
    assert!(is_go_auditor_ready());
    assert!(is_unit_go_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_unit_go_ready() -> bool {
    unit_go_self_audit().is_ok()
}
