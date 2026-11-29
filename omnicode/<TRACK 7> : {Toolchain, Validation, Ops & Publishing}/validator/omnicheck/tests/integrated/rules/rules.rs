// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-3 Integrated Suite: Custom Rules -> CLI/Auditors Pipeline )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/integrated/rules/rules.rs
// @id            omnicode.track7.validator.omnicheck.tests.integrated.rules
// @layer         Track 7: Verification Floor - Tier 3 Rules Integration
// @archetype     verification | integrated_domain_suite
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-28
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Rules Integration (`rules` -> `auditors`)
// @role          Verify Custom --rules Overrides & TOML/Tablet Skew Trap
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(R + N) over scratch rule pairs and target source files
// @seams         tests: validator/rules/*/*.{toml,tablet} -> cli -> auditors
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Proves `--rules <custom_dir>` drives live auditor limits dynamically from
//   paired `.toml`/`.tablet` contracts, and detects rule drift immediately when
//   a `.toml` rule file disagrees with its `.tablet` twin.
//
//   ### For Everyday Builders & Non-Programmers:
//   Demonstrates that changing a rule on disk actually changes what `omnicheck`
//   enforces, while skewed rule pairs get caught cleanly before doing harm.
//
//   ### For Systems Programmers & Crate Architects:
//   Copies live `validator/rules/` into `TempDirGuard`, mutates `max_line_cols`
//   or induces parity skew, and checks exact CLI verdict transitions.
// =============================================================================

//! Tier-3 integrated pipeline tests for data-driven [`omnicheck::rules`].

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Rules Integration Imports )
// =============================================================================

use std::fs;
use std::process::ExitCode;

use crate::common::{self, TempDirGuard};
use omnicheck::cli::run_standalone_cli;
use omnicheck::rules::rules_self_audit;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Rule Cloning Helper )
// =============================================================================

fn copy_rules_to(guard: &TempDirGuard) {
    let src_dir = common::rules_dir();
    for stem in [
        "structural_rulers",
        "language_policies",
        "metadata_standard",
        "opening_standard",
        "body_standard",
        "audit_standard",
        "closing_standard",
    ] {
        for ext in ["toml", "tablet"] {
            let rel = format!("{stem}/{stem}.{ext}");
            let bytes = fs::read(src_dir.join(&rel)).expect("repo rule file must exist");
            guard.write(&rel, &bytes);
        }
    }
}

fn update_tablet_max_cols(tab: &str, new_val: &str) -> String {
    let mut out = String::with_capacity(tab.len());
    for line in tab.split_inclusive('\n') {
        if line.contains("| | max_line_cols") && line.contains(": 100") {
            let mut replacement = String::from(": ");
            replacement.push_str(new_val);
            while replacement.len() < ": 100".len() {
                replacement.push(' ');
            }
            out.push_str(&line.replacen(": 100", &replacement, 1));
        } else {
            out.push_str(line);
        }
    }
    out
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Integration Tests )
// =============================================================================

fn int_rules_self_audit() -> Result<(), &'static str> {
    rules_self_audit()
}

#[test]
fn test_int_rules_sec1_always_pass_custom_rules_override_drives_rust_limit() {
    let g = TempDirGuard::new("rules_override");
    copy_rules_to(&g);

    let r_toml = fs::read_to_string(
        g.path().join("structural_rulers/structural_rulers.toml"),
    )
    .unwrap();
    let r_tab = fs::read_to_string(
        g.path().join("structural_rulers/structural_rulers.tablet"),
    )
    .unwrap();
    let mod_toml = r_toml.replacen("max_line_cols = 100", "max_line_cols = 60", 1);
    let mod_tab = update_tablet_max_cols(&r_tab, "60");
    assert_ne!(r_tab, mod_tab, "tablet rule room replacement must match");
    g.write("structural_rulers/structural_rulers.toml", mod_toml.as_bytes());
    g.write("structural_rulers/structural_rulers.tablet", mod_tab.as_bytes());

    let rs_70 = g.write(
        "probe_70.rs",
        format!(
            "// BLOCK 1:\n// BLOCK 2:\n//! Doc.\n// BLOCK 3:\n// {}\n// BLOCK 4:\n// BLOCK 5:\n",
            "x".repeat(65)
        )
        .as_bytes(),
    );

    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = run_standalone_cli(
        &[
            "--rules".into(),
            g.path().display().to_string(),
            "rust".into(),
            rs_70.display().to_string(),
        ],
        &mut out,
        &mut err,
    );
    assert_eq!(code, ExitCode::from(1));
    assert!(String::from_utf8_lossy(&out).contains("VERDICT: -1:ROLLBACK"));
}

#[test]
fn test_int_rules_sec2_never_fail_detects_toml_vs_tablet_rule_skew() {
    let g = TempDirGuard::new("rules_skew");
    copy_rules_to(&g);

    let r_toml = fs::read_to_string(
        g.path().join("structural_rulers/structural_rulers.toml"),
    )
    .unwrap();
    let skewed = r_toml.replacen("max_line_cols = 100", "max_line_cols = 95", 1);
    g.write("structural_rulers/structural_rulers.toml", skewed.as_bytes());

    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = run_standalone_cli(
        &["rules".into(), g.path().display().to_string()],
        &mut out,
        &mut err,
    );
    assert_eq!(code, ExitCode::from(1));
    assert!(String::from_utf8_lossy(&out).contains("Rule parity mismatch"));
}

#[test]
fn test_int_rules_sec3_invariants_exact_disk_rules_succeed() {
    let g = TempDirGuard::new("rules_clean");
    copy_rules_to(&g);
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = run_standalone_cli(
        &["-v".into(), "rules".into(), g.path().display().to_string()],
        &mut out,
        &mut err,
    );
    assert_eq!(code, ExitCode::from(0));
    assert!(String::from_utf8_lossy(&out).contains("parity=exact"));
}

#[test]
fn test_int_rules_sec4_emergence_readiness() {
    assert!(int_rules_self_audit().is_ok());
    assert!(is_int_rules_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_int_rules_ready() -> bool {
    int_rules_self_audit().is_ok()
}
