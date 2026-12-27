// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-3 Integrated Suite: Track Policy + Header Sweep Pipeline )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/integrated/auditors/auditors.rs
// @id            omnicode.track7.validator.omnicheck.tests.integrated.auditors
// @layer         Track 7: Verification Floor - Tier 3 Track Pipeline Integration
// @archetype     verification | integrated_domain_suite
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-12-22
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Whole-Track Pipeline (`track.rs` -> all auditors)
// @role          Exercise TrackPolicy + Separated include/ + Data/Omni Pairing
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(F + H) over temporary multi-layer Track directory trees
// @seams         tests: track.rs -> track.toml -> adoc/toml/tablet/rust/c/omni
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Synthesizes complete mini-Track directories inside `TempDirGuard` with
//   `track.toml`, `Cargo.toml`, `TRACK.adoc`, `data/`, separated `include/`,
//   Rust source, and `.omni`/`.tape` pairs to test the full `track` pipeline.
//
//   ### For Everyday Builders & Non-Programmers:
//   Checks that a realistic project folder containing all file kinds together
//   passes cleanly, while any missing partner file is caught immediately.
//
//   ### For Systems Programmers & Crate Architects:
//   Verifies `audit_track_dir_with_options` honors `--no-tools`, checks `1:1`
//   data and `.omni`/`.tape` stems, and compiles `include/` headers with `-I`.
// =============================================================================

//! Tier-3 integrated pipeline tests for whole-Track orchestration.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Auditor Pipeline Imports & Rung-6 Framework Mount )
// =============================================================================

#[path = "framework/mod.rs"]
pub mod framework;

use crate::common::{self, TempDirGuard};
use omnicheck::auditors::track::{audit_track_dir_with_options, track_self_audit};
use omnicheck::{CheckReport, RuleSet, T4Verdict};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Synthetic Clean Mini-Track Builder )
// =============================================================================

fn seed_mini_track(g: &TempDirGuard) {
    g.write(
        "track.toml",
        b"# BLOCK 1:\n# BLOCK 2:\n[track]\nid = \"mini\"\nprimary_doc = \"TRACK.adoc\"\n\
          cargo_manifest = \"Cargo.toml\"\npython_allowed = false\n\
          [toolchains]\nheader_dirs = [\"include\"]\nc_standards = [\"c11\"]\n\
          cpp_compat_standards = [\"c++20\"]\n\
          [filesystem]\ndata_dirs = [\"data\"]\n\
          # BLOCK 3:\n[[layers]]\nname = \"src\"\nrank = 1\npath = \"src\"\n\
          # BLOCK 4:\n[audit.invariants]\n# BLOCK 5:\n[closing.seal]\n",
    );
    let beam = format!("+{}+", "=".repeat(78));
    let sec_beam = |label: &str| {
        let p = format!("+==[ {label} ]");
        format!("{p}{}+", "=".repeat(80usize.saturating_sub(p.len() + 1)))
    };
    let frame = format!(
        "{beam}\n\
         | BLOCK 1: METADATA | [wx_safe] pairs: track.toml\n\
         {}\n\
         |   id             := \"mini\"\n\
         |   primary_doc    := \"TRACK.adoc\"\n\
         |   cargo_manifest := \"Cargo.toml\"\n\
         |   python_allowed := false\n\
         {}\n\
         |   header_dirs          := [ \"include\" ]\n\
         |   c_standards          := [ \"c11\" ]\n\
         |   cpp_compat_standards := [ \"c++20\" ]\n\
         | BLOCK 2: OPENING\n\
         {}\n\
         |   data_dirs      := [ \"data\" ]\n\
         | BLOCK 3: BODY\n\
         {}\n\
         |   [1] src <-- [] ( path: \"src\" )\n\
         | BLOCK 4: AUDIT\n\
         {}\n\
         | BLOCK 5: CLOSING\n\
         {}\n\
         {beam}\n",
        sec_beam("track"),
        sec_beam("toolchains"),
        sec_beam("filesystem"),
        sec_beam("layers"),
        sec_beam("audit.invariants"),
        sec_beam("closing.seal"),
    );
    g.write("track.frame", frame.as_bytes());
    g.write(
        "Cargo.toml",
        b"# BLOCK 1:\n# BLOCK 2:\n[package]\nname = \"mini\"\n[dependencies]\n\
          # BLOCK 3:\n# BLOCK 4:\n[package.metadata.audit]\n\
          # BLOCK 5:\n[package.metadata.closing]\n",
    );
    g.write(
        "cargo.slate",
        b"# BLOCK 1: [wx_safe] pairs: Cargo.toml\n\
          [ [package] ]\n  name := \"mini\"\n\
          # BLOCK 2:\n[ [dependencies] ]\n\
          # BLOCK 3:\n# BLOCK 4:\n[ [package.metadata.audit] ]\n\
          # BLOCK 5:\n[ [package.metadata.closing] ]\n  status := \"OK\"\n",
    );
    g.write(
        "TRACK.adoc",
        b"////\nBLOCK 1:\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n",
    );
    g.write("src/lib.rs", common::sample_clean_rust().as_bytes());
    g.write(
        "include/base.h",
        b"/** @role synthetic base header */\n\
          // BLOCK 1:\n#ifndef BASE_H\n#define BASE_H\n\
          #ifdef __cplusplus\nextern \"C\" {\n#endif\n\
          // BLOCK 2:\n// BLOCK 3:\ntypedef int mini_base_t;\n// BLOCK 4:\n// BLOCK 5:\n\
          #ifdef __cplusplus\n}\n#endif\n#endif\n",
    );
    g.write(
        "include/top.h",
        b"/** @role synthetic top header */\n\
          // BLOCK 1:\n#ifndef TOP_H\n#define TOP_H\n#include \"base.h\"\n\
          #ifdef __cplusplus\nextern \"C\" {\n#endif\n// BLOCK 2:\n// BLOCK 3:\n\
          typedef mini_base_t mini_top_t;\n\
          // BLOCK 4:\n// BLOCK 5:\n#ifdef __cplusplus\n}\n#endif\n#endif\n",
    );
    g.write(
        "src/obj.omni",
        b"# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n[ x ] --> [ y ]\n# BLOCK 4:\n# BLOCK 5:\n",
    );
    g.write(
        "src/obj.tape",
        b"# BLOCK 1:\nMETADATA [ M ] { [ x ] --> [ y ] }\n\
          # BLOCK 2:\nHEAD [ H ] { [ a ] }\n\
          # BLOCK 3:\nBODY [ B ] { [ b ] }\n\
          # BLOCK 4:\nAUDIT [ A ] { [ c ] }\n\
          # BLOCK 5:\nREEL [ R ] { [ d ] }\n",
    );
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Integration Tests )
// =============================================================================

fn int_auditors_self_audit() -> Result<(), &'static str> {
    track_self_audit()
}

#[test]
fn test_int_auditors_sec1_always_pass_mini_track_with_include_roots() {
    let g = TempDirGuard::new("mini_track");
    seed_mini_track(&g);
    let mut r = CheckReport::default();
    let rules = RuleSet::builtin_rev5();
    audit_track_dir_with_options(g.path(), &rules, true, &mut r);
    assert_eq!(r.verdict(), T4Verdict::Proceed, "{:?}", r.issues);
    assert_eq!(r.warning_count(), 0);
    assert!(r.traces.iter().any(|t| t.contains("[policy-pair]")));
}

#[test]
fn test_int_auditors_sec2_never_fail_catches_unpaired_omni_and_missing_toml() {
    let g = TempDirGuard::new("mini_track_orphan");
    seed_mini_track(&g);
    g.write(
        "src/orphan.omni",
        b"# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n( x ) -> [ y ]\n# BLOCK 4:\n# BLOCK 5:\n",
    );
    let mut r = CheckReport::default();
    let rules = RuleSet::builtin_rev5();
    audit_track_dir_with_options(g.path(), &rules, false, &mut r);
    assert_eq!(r.verdict(), T4Verdict::Rollback);
    assert!(
        r.issues
            .iter()
            .any(|i| i.message.contains("missing companion"))
    );

    let g_drift = TempDirGuard::new("mini_track_frame_drift");
    seed_mini_track(&g_drift);
    let drifted = std::fs::read_to_string(g_drift.path().join("track.frame"))
        .unwrap()
        .replacen(
            "id             := \"mini\"",
            "id             := \"other\"",
            1,
        );
    g_drift.write("track.frame", drifted.as_bytes());
    let mut r_drift = CheckReport::default();
    audit_track_dir_with_options(g_drift.path(), &rules, false, &mut r_drift);
    assert_eq!(r_drift.verdict(), T4Verdict::Rollback);
    assert!(
        r_drift
            .issues
            .iter()
            .any(|i| i.message.contains("Policy parity mismatch"))
    );

    let g_data = TempDirGuard::new("mini_track_data_id_drift");
    seed_mini_track(&g_data);
    g_data.write(
        "data/demo.toml",
        b"# BLOCK 1:\n[schema]\nid = \"omnicode.mini.a\"\nname = \"demo\"\n\
          version = \"0.1.3-dev\"\ninterface_rev = \"Rev 5\"\npassivity = \"wx_safe\"\n\
          tablet_pair = \"demo.tablet\"\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n[audit.invariants]\n\
          # BLOCK 5:\n[closing.seal]\nt4_state = \"+1:PROCEED\"\n",
    );
    let roof = format!("+{}+", "=".repeat(98));
    let div = format!("+{}+{}+", "=".repeat(75), "=".repeat(22));
    let rail = format!("| +{}+ | {:<20} |", "-".repeat(71), "");
    let row = |a: &str, b: &str| format!("| {:<73} | {:<20} |", a, b);
    let room = |a: &str, b: &str| format!("| | {:<69} | | {:<20} |", a, b);
    let bad_tab = [
        roof.clone(),
        row("BLOCK 1: METADATA", "[B1] META"),
        div.clone(),
        rail.clone(),
        room(
            "ROOM 1.1: id : omnicode.mini.mismatch | [wx_safe]",
            "SCHEMA",
        ),
        room("name : demo | toml_pair : demo.toml", "PAIR"),
        rail.clone(),
        row("BLOCK 2: OPENING", "[B2] OPEN"),
        div.clone(),
        row("BLOCK 3: BODY", "[B3] BODY"),
        div.clone(),
        row("BLOCK 4: AUDIT", "[B4] AUDIT"),
        div.clone(),
        row("BLOCK 5: CLOSING", "[B5] SEAL"),
        div,
        rail.clone(),
        room("ROOM 5.1: SEAL", "SEAL"),
        room("t4_state : +1:PROCEED", "PROCEED"),
        rail,
        roof,
    ]
    .join("\n");
    g_data.write("data/demo.tablet", bad_tab.as_bytes());
    let mut r_data = CheckReport::default();
    audit_track_dir_with_options(g_data.path(), &rules, false, &mut r_data);
    assert_eq!(r_data.verdict(), T4Verdict::Rollback);
    assert!(
        r_data
            .issues
            .iter()
            .any(|i| i.message.contains("Data pair id mismatch"))
    );
}

#[test]
fn test_int_auditors_sec3_invariants_no_tools_skips_compiler_probes() {
    let g = TempDirGuard::new("mini_track_notools");
    seed_mini_track(&g);
    g.write("src/trit_stub.rs", b"");
    g.write("include/trit_stub.h", b"");
    let mut r = CheckReport::default();
    let rules = RuleSet::builtin_rev5();
    audit_track_dir_with_options(g.path(), &rules, false, &mut r);
    assert_eq!(r.verdict(), T4Verdict::Proceed, "{:?}", r.issues);
    assert!(!r.traces.iter().any(|t| t.contains("[c-abi]")));
    assert!(r.traces.iter().any(|t| t.contains("[track-stub]") && t.contains("trit_stub.rs")));
    assert!(r.traces.iter().any(|t| t.contains("[track-stub]") && t.contains("trit_stub.h")));
    assert!(r.traces.iter().any(|t| t.contains("[audit-summary]")));
    assert!(r.audit_standard + r.audit_minimal + r.audit_outdated + r.audit_misaligned > 0);
    assert!(r.traces.iter().any(|t| t.contains("[closing-summary]")));
    assert!(r.closing_standard + r.closing_minimal + r.closing_outdated + r.closing_misaligned > 0);

    let mut direct_rs = CheckReport::default();
    let stub_p = std::path::Path::new("src/trit_stub.rs");
    omnicheck::auditors::rust_src::audit_rust_content(stub_p, b"", &mut direct_rs);
    assert_eq!(direct_rs.verdict(), T4Verdict::Rollback);

    let g_cfg = TempDirGuard::new("cargo_cfg_schema");
    let cfg_body = concat!(
        "# BLOCK 1:\n# PURPOSE & ARCHITECTURAL ROLE:\n",
        "# For Everyday Builders: a.\n# For Intermediate Developers: b.\n",
        "# For Senior Engineers: c.\n",
        "# @metadata_contract archetype=toml_metadata | no_leak=true | audience=tri\n",
        "# @metadata_contract+ schema_tier=standard\n",
        "# BLOCK 2:\n# For Everyday Builders: a.\n# For Intermediate Developers: b.\n",
        "# For Senior Engineers: c.\n",
        "# @intake_posture class=cargo_opening.config | wx_safe=true | audience=tri\n",
        "# @intake_posture+ schema_tier=standard\n",
        "[build]\ntarget-dir = \"target\"\n[net]\noffline = true\nretry = 0\n",
        "# BLOCK 3:\n# For Everyday Builders: a.\n# For Intermediate Developers: b.\n",
        "# For Senior Engineers: c.\n",
        "# @body_contract class=cargo_body.config | archetype=data_contract\n",
        "# @body_contract+ portable_aliases=1 | audience=tri | schema_tier=standard\n",
        "[alias]\nlint = \"clippy --all-targets -- -D warnings\"\n",
        "# BLOCK 4:\n# WHY: Clean-room verification.\n",
        "# For Everyday Builders: a.\n# For Intermediate Developers: b.\n",
        "# For Senior Engineers: c.\n",
        "# @audit_contract class=cargo_audit.config | archetype=data_contract\n",
        "# @audit_contract+ audience=tri | schema_tier=standard | non_destructive=true\n",
        "# BLOCK 5:\n# WHY: Clean-room closing.\n",
        "# For Everyday Builders: a.\n# For Intermediate Developers: b.\n",
        "# For Senior Engineers: c.\n",
        "# @closing_contract class=cargo_closing.config | archetype=data_contract\n",
        "# @closing_contract+ audience=tri | schema_tier=standard | no_leak=true\n",
        "[term]\ncolor = \"auto\"\nunicode = false\nprogress = { when = \"auto\", width = 80 }\n",
    );
    let cfg_p = g_cfg.write(".cargo/config.toml", cfg_body.as_bytes());
    let mut r_cfg = CheckReport::default();
    omnicheck::auditors::toml::audit_toml_content_with_rules(
        &cfg_p,
        cfg_body.as_bytes(),
        &rules,
        &mut r_cfg,
    );
    assert_eq!(r_cfg.verdict(), T4Verdict::Proceed, "{:?}", r_cfg.issues);
}

#[test]
fn test_int_auditors_sec4_emergence_readiness() {
    assert!(int_auditors_self_audit().is_ok());
    assert!(is_int_auditors_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_int_auditors_ready() -> bool {
    int_auditors_self_audit().is_ok()
}
