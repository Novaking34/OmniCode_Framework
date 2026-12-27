// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Tier-1 Functional Suite: 7 Format Auditors Surface )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/tests/functional/auditors/auditors.rs
// @id            omnicode.track7.validator.omnicheck.tests.functional.auditors
// @layer         Track 7: Verification Floor - Tier 1 Auditors Surface
// @archetype     verification | functional_domain_suite
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-28
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Auditors Surface (`omnicheck::auditors`)
// @role          Exercise Public Surface of All Nine Rev 5 Format Auditors
// @maturity      Rev 5 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) over synthetic minimal per-format probes
// @seams         tests: omnicheck::auditors::{adoc,toml,tablet,frame,slate,rust,c,omni,track}
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Covers all 9 active auditors without touching external tools.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Exercises the public top-level functions of all nine registered auditors
//   so regressions in any format contract surface immediately in Tier 1.
//
//   ### For Everyday Builders & Non-Programmers:
//   Pokes every one of the 9 format inspectors (`.adoc`, `.toml`, `.tablet`,
//   `.frame`, `.slate`, `.rs`, `.c`/`.h`, `.omni`/`.tape`, `track`) cleanly.
//
//   ### For Systems Programmers & Crate Architects:
//   Validates registry completeness (`ACTIVE_AUDITORS`) alongside clean pass
//   and malformed fail behavior on minimal self-contained byte fixtures.
// =============================================================================

//! Tier-1 functional tests across [`omnicheck::auditors`].

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Auditor Imports, Rung-6 Framework Hub & Registry Constants )
// =============================================================================

#[path = "framework/mod.rs"]
pub mod framework;

use std::path::Path;

use crate::common;
use omnicheck::auditors::adoc::audit_adoc_content;
use omnicheck::auditors::c_src::audit_c_content;
use omnicheck::auditors::frame::audit_frame_content;
use omnicheck::auditors::go_src::audit_go_content;
use omnicheck::auditors::md::audit_md_content;
use omnicheck::auditors::omni_tape::audit_omni_tape_content;
use omnicheck::auditors::rust_src::audit_rust_content;
use omnicheck::auditors::slate::audit_slate_content;
use omnicheck::auditors::tablet::audit_tablet_content;
use omnicheck::auditors::toml::audit_toml_content;
use omnicheck::auditors::{ACTIVE_AUDITORS, auditors_self_audit, is_auditors_suite_ready};
use omnicheck::{CheckReport, T4Verdict};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Minimal Format Surface Smoke Helper )
// =============================================================================

const FUNC_AUDITORS_ID: &str = "omnicode.track7.validator.omnicheck.tests.functional.auditors";

fn sample_valid_tablet() -> String {
    let bar = format!("+{}+", "=".repeat(98));
    let mut out = String::new();
    out.push_str(&bar);
    out.push('\n');
    for b in 1..=5 {
        let mut inner = format!("BLOCK {b}: ROOM {b}.1 | [wx_safe]");
        while inner.len() < 73 {
            inner.push(' ');
        }
        let mut gut = format!("[B{b}] TAG");
        while gut.len() < 21 {
            gut.push(' ');
        }
        out.push_str(&format!("| {inner} | {gut}|\n"));
    }
    out.push_str(&bar);
    out.push('\n');
    out
}

fn section_beam(cols: usize, label: &str) -> String {
    let prefix = format!("+==[ {label} ]");
    let fill = cols.saturating_sub(prefix.len() + 1);
    format!("{prefix}{}+", "=".repeat(fill))
}

fn sample_valid_frame() -> String {
    let beam = format!("+{}+", "=".repeat(78));
    let sec = section_beam(80, "track");
    let aud = section_beam(80, "audit.invariants");
    let cls = section_beam(80, "closing.seal");
    let b = |n: u8, tag: &str| format!("| BLOCK {n}: {tag}");
    format!(
        "{beam}\n\
         {} [wx_safe]\n\
         {sec}\n\
         |   id             := \"func\"\n\
         |   python_allowed := false\n\
         {}\n{}\n{}\n\
         {aud}\n|   ascii_only     := true\n\
         {}\n\
         {cls}\n|   status         := \"OK\"\n\
         {beam}\n",
        b(1, "METADATA"),
        b(2, "OPENING"),
        b(3, "BODY"),
        b(4, "AUDIT"),
        b(5, "CLOSING"),
    )
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Functional Tests )
// =============================================================================

fn func_auditors_self_audit() -> Result<(), &'static str> {
    if FUNC_AUDITORS_ID.is_empty() || ACTIVE_AUDITORS.len() != 18 {
        return Err("functional auditors constants drifted");
    }
    auditors_self_audit()
}

#[test]
fn test_func_auditors_sec1_always_pass_all_ten_surfaces() {
    let mut r = CheckReport::default();
    let adoc = "////\nBLOCK 1:\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n";
    let toml = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n[package]\nname = \"x\"\n",
        "# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
    );
    let tablet = sample_valid_tablet();
    let frame = sample_valid_frame();
    let slate = concat!(
        "# BLOCK 1: METADATA [wx_safe]\n[ [package] ]\n  name := \"x\"\n",
        "# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
    );
    let c_hdr = concat!(
        "/** @role demo */\n// BLOCK 1:\n",
        "#ifndef X_H\n#define X_H\n",
        "#ifdef __cplusplus\nextern \"C\" {\n#endif\n",
        "// BLOCK 2:\n// BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n",
        "#ifdef __cplusplus\n}\n#endif\n#endif\n",
    );
    let tape = "# BLOCK 1:\nMETADATA [ A ] { [ X ] --> [ Y ] }\n\
                # BLOCK 2:\nHEAD [ H ] { [ A ] }\n\
                # BLOCK 3:\nBODY [ B ] { [ C ] }\n\
                # BLOCK 4:\nAUDIT [ A ] { [ D ] }\n\
                # BLOCK 5:\nREEL [ R ] { [ E ] }\n";

    audit_adoc_content(Path::new("a.adoc"), adoc.as_bytes(), false, &mut r);
    audit_toml_content(Path::new("a.toml"), toml.as_bytes(), &mut r);
    audit_tablet_content(Path::new("a.tablet"), tablet.as_bytes(), &mut r);
    audit_frame_content(Path::new("track.frame"), frame.as_bytes(), &mut r);
    audit_slate_content(Path::new("config.slate"), slate.as_bytes(), &mut r);
    audit_rust_content(
        Path::new("a.rs"),
        common::sample_clean_rust().as_bytes(),
        &mut r,
    );
    audit_c_content(Path::new("a.h"), c_hdr.as_bytes(), &mut r);
    let go_src = "// BLOCK 1:\n// BLOCK 2:\n// Doc.\npackage p\n// BLOCK 3:\nfunc f() {}\n\
                  // BLOCK 4:\n// BLOCK 5:\n";
    audit_go_content(Path::new("a.go"), go_src.as_bytes(), &mut r);
    audit_omni_tape_content(Path::new("a.tape"), tape.as_bytes(), &mut r);
    let md_doc = concat!(
        "<!-- BLOCK 1: -->\n<!-- BLOCK 2: -->\n",
        "<!-- BLOCK 3: -->\n<!-- BLOCK 4: -->\n<!-- BLOCK 5: -->\n",
    );
    audit_md_content(Path::new("a.md"), md_doc.as_bytes(), &mut r);

    assert_eq!(r.items_checked, 10);
    assert_eq!(r.verdict(), T4Verdict::Proceed, "{:?}", r.issues);
}

#[test]
fn test_func_auditors_sec2_never_fail_rejects_broken_formats() {
    let mut r = CheckReport::default();
    audit_omni_tape_content(Path::new("bad.omni"), b"#!/bin/sh\n", &mut r);
    assert_eq!(r.verdict(), T4Verdict::Rollback);
}

#[test]
fn test_func_auditors_sec3_invariants_fifteen_registered() {
    assert_eq!(ACTIVE_AUDITORS.len(), 18);
    assert!(ACTIVE_AUDITORS.contains(&omnicheck::auditors::cmake::CMAKE_AUDITOR_ID));
    assert!(ACTIVE_AUDITORS.contains(&omnicheck::auditors::md::MD_AUDITOR_ID));
    assert!(ACTIVE_AUDITORS.contains(&omnicheck::auditors::makefile::MAKEFILE_AUDITOR_ID));
    assert!(ACTIVE_AUDITORS.contains(&omnicheck::auditors::go_src::GO_AUDITOR_ID));
    assert!(ACTIVE_AUDITORS.contains(&omnicheck::auditors::tablet::TABLET_AUDITOR_ID));
    assert!(ACTIVE_AUDITORS.contains(&omnicheck::auditors::frame::FRAME_AUDITOR_ID));
    assert!(ACTIVE_AUDITORS.contains(&omnicheck::auditors::slate::SLATE_AUDITOR_ID));
    assert!(ACTIVE_AUDITORS.contains(&omnicheck::auditors::track::TRACK_AUDITOR_ID));
    assert!(ACTIVE_AUDITORS.contains(&omnicheck::auditors::metadata::METADATA_AUDITOR_ID));
    assert!(ACTIVE_AUDITORS.contains(&omnicheck::auditors::opening::OPENING_AUDITOR_ID));
    assert!(ACTIVE_AUDITORS.contains(&omnicheck::auditors::body::BODY_AUDITOR_ID));
    assert!(ACTIVE_AUDITORS.contains(&omnicheck::auditors::audit::AUDIT_AUDITOR_ID));
    assert!(ACTIVE_AUDITORS.contains(&omnicheck::auditors::closing::CLOSING_AUDITOR_ID));
}

#[test]
fn test_func_auditors_sec4_emergence_readiness() {
    assert!(func_auditors_self_audit().is_ok());
    assert!(is_auditors_suite_ready());
    assert!(is_func_auditors_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_func_auditors_ready() -> bool {
    func_auditors_self_audit().is_ok()
}
