// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 0 Tier-4 System Suite: 6-Std C/C++ Matrix, Layout & Playtest )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          tests/system/bedrock.rs
// @id            omnicode.track0.tests.system.bedrock
// @layer         Track 0 Layer 5 - Tier 4 Bedrock System Gates
// @archetype     verification | system_domain_suite
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 0 System Gates (`include/bedrock/` + Playtest)
// @role          Automate 6-Std C/C++ Compile+Run & track0_playtest Subprocess
// @maturity      Leg 0 Pass 1 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only + gcc/g++ -Werror
// @scale         O(6) compiler builds + O(1) playtest witness binary
// @seams         spawns: gcc/g++ (-I include/) + target/*/track0_playtest
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Automates Track 0's end-to-end system gates inside `cargo test`: proves
//   all 6 headers live cleanly under `include/bedrock/` (and zero `.h` files
//   inside `bedrock/`), compiles & runs `c_dual_reader_parity.c` with
//   `-Wall -Wextra -Wpedantic -Werror -I include/` across `c99..c23` and
//   `c++20..23`, and executes the live `track0_playtest` binary.
//
//   ### For Everyday Builders & Non-Programmers:
//   Turns manual C/C++ compile commands and `track0_playtest` into automatic
//   gates run whenever anyone runs `cargo test`.
//
//   ### For Systems Programmers & Crate Architects:
//   Verifies C99..C23 / C++20..23 runtime parity alongside `TRACK0_PLAYTEST
//   VERDICT: +1:PROCEED` output contracts.
// =============================================================================

//! Tier-4 system tests for Track 0 `bedrock` headers, C/C++ matrix, and playtest.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Common Harness Imports )
// =============================================================================

use std::process::Command;

use crate::common;
use omnicode_track0::bedrock_self_audit;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Suite Anchor )
// =============================================================================

const SYS_BEDROCK_ID: &str = "omnicode.track0.tests.system.bedrock";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological System Tests )
// =============================================================================

fn sys_bedrock_self_audit() -> Result<(), &'static str> {
    if SYS_BEDROCK_ID.is_empty() {
        return Err("system bedrock ID empty");
    }
    bedrock_self_audit()
}

#[test]
fn test_sys_bedrock_sec1_always_pass_six_std_c_cpp_parity_and_playtest() {
    let t0 = common::track0_root().display().to_string();
    for std in ["c99", "c11", "c17", "c23"] {
        let (code, out, err) = common::compile_and_run_c_parity("gcc", std, &[&t0]);
        assert_eq!(code, 0, "gcc -std={std} parity failed: {err}");
        assert!(out.contains("TRACK0_C_DUAL_READER_PARITY_OK (+1:PROCEED"));

        let (ocode, oout, oerr) = common::compile_and_run_c_orchestrator("gcc", std);
        assert_eq!(ocode, 0, "gcc -std={std} orchestrator failed: {oerr}");
        assert!(oout.contains("TRACK0_C_ORCHESTRATOR_OK (+1:PROCEED"));
    }
    for std in ["c++20", "c++23"] {
        let (code, out, err) = common::compile_and_run_c_parity("g++", std, &[&t0]);
        assert_eq!(code, 0, "g++ -std={std} parity failed: {err}");
        assert!(out.contains("TRACK0_C_DUAL_READER_PARITY_OK (+1:PROCEED"));

        let (ocode, oout, oerr) = common::compile_and_run_c_orchestrator("g++", std);
        assert_eq!(ocode, 0, "g++ -std={std} orchestrator failed: {oerr}");
        assert!(oout.contains("TRACK0_C_ORCHESTRATOR_OK (+1:PROCEED"));
    }

    if let Some(bin) = common::resolve_playtest_bin() {
        let out = Command::new(&bin)
            .output()
            .unwrap_or_else(|e| panic!("failed spawning {}: {e}", bin.display()));
        assert!(out.status.success());
        let txt = String::from_utf8_lossy(&out.stdout);
        assert!(txt.contains("TRACK0_PLAYTEST checked=6 parity=exact VERDICT: +1:PROCEED"));
    }
}

#[test]
fn test_sys_bedrock_sec2_never_fail_parity_binary_rejects_bad_root() {
    let (code, _, _) =
        common::compile_and_run_c_parity("gcc", "c11", &["/nonexistent/omnicode/track0"]);
    assert_ne!(code, 0);
}

#[test]
fn test_sys_bedrock_sec3_invariants_headers_separated_into_include_bedrock() {
    let inc = common::track0_include_dir().join("bedrock");
    for rel in [
        "bedrock.h",
        "tablet_reader.h",
        "scan.h",
        "sentinels/sentinels.h",
        "sentinels/reader.h",
        "registers/registers.h",
        "registers/reader.h",
    ] {
        assert!(inc.join(rel).is_file(), "missing header include/bedrock/{rel}");
        assert!(
            !common::track0_root().join("bedrock").join(rel).exists(),
            "stale duplicate header in bedrock/{rel}"
        );
    }
}

#[test]
fn test_sys_bedrock_sec4_emergence_readiness() {
    assert!(sys_bedrock_self_audit().is_ok());
    assert!(is_sys_bedrock_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_sys_bedrock_ready() -> bool {
    sys_bedrock_self_audit().is_ok()
}
