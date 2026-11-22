// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 0 Tier-4 System Suite: Live C23 vs Rust Sentinels Trace Parity )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          tests/system/sentinels.rs
// @id            omnicode.track0.tests.system.sentinels
// @layer         Track 0 Layer 5 - Tier 4 System Sentinels E2E
// @archetype     verification | system_domain_suite
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Tryte5 Sentinels C23 <-> Rust Live Trace Parity
// @role          Verify C23 Trace Output Matches Rust Canonical Sentinels 1:1
// @maturity      Leg 0 Pass 1 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only + gcc -std=c23
// @scale         O(13) live sentinel trace line checks
// @seams         spawns: c_dual_reader_parity (-v) | compares: SentinelTable
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Runs the C23 dual-reader binary with `-v` and compares every emitted
//   sentinel provenance line (`243..255` / `0xF3..0xFF`) directly against Rust's
//   `SentinelTable::canonical()` and `parse_sentinels_*_with_trace`.
//
//   ### For Everyday Builders & Non-Programmers:
//   Proves C23 and Rust print the exact same sentinel symbols, hex bytes, and
//   line numbers when reading disk files live.
//
//   ### For Systems Programmers & Crate Architects:
//   Verifies cross-language stdout telemetry equivalence at Tier 4.
// =============================================================================

//! Tier-4 system tests for live C23 <-> Rust Sentinels trace equivalence.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Sentinels System Imports )
// =============================================================================

use crate::common;
use omnicode_track0::sentinels::reader::parse_sentinels_tablet_with_trace;
use omnicode_track0::sentinels::{SENTINEL_COUNT, SentinelTable, sentinels_self_audit};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Suite Anchor )
// =============================================================================

const SYS_SENTINELS_ID: &str = "omnicode.track0.tests.system.sentinels";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological System Tests )
// =============================================================================

fn sys_sentinels_self_audit() -> Result<(), &'static str> {
    if SYS_SENTINELS_ID.is_empty() {
        return Err("system sentinels ID empty");
    }
    sentinels_self_audit()
}

#[test]
fn test_sys_sentinels_sec1_always_pass_c23_trace_matches_rust_table() {
    let t0 = common::track0_root().display().to_string();
    let (code, out, err) = common::compile_and_run_c_parity("gcc", "c23", &["-v", &t0]);
    assert_eq!(code, 0, "c23 -v failed: {err}");

    let (table, trace) =
        parse_sentinels_tablet_with_trace(&common::track0_file("data/abi/sentinels.tablet"))
            .unwrap();
    assert_eq!(table, SentinelTable::canonical());

    for i in 0..SENTINEL_COUNT {
        let spec = &table.entries[i];
        let line_no = trace.entry_origins[i].line_start;
        let expected_sym = spec.symbol.as_str();
        let expected_line = format!("L{line_no}");
        assert!(
            out.lines()
                .any(|l| l.contains(expected_sym) && l.contains(&expected_line)),
            "missing C23 sentinel trace for {expected_sym} at {expected_line}"
        );
    }
}

#[test]
fn test_sys_sentinels_sec2_never_fail_count_reported() {
    let t0 = common::track0_root().display().to_string();
    let (code, out, _) = common::compile_and_run_c_parity("gcc", "c99", &[&t0]);
    assert_eq!(code, 0);
    assert!(out.contains("13 sentinels"));
}

#[test]
fn test_sys_sentinels_sec3_invariants_ff_faithnet_witness_in_c() {
    let t0 = common::track0_root().display().to_string();
    let (code, out, _) = common::compile_and_run_c_parity("g++", "c++23", &["-v", &t0]);
    assert_eq!(code, 0);
    assert!(out.contains("0xFF TRIT_NULL_SENTINEL"));
}

#[test]
fn test_sys_sentinels_sec4_emergence_readiness() {
    assert!(sys_sentinels_self_audit().is_ok());
    assert!(is_sys_sentinels_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_sys_sentinels_ready() -> bool {
    sys_sentinels_self_audit().is_ok()
}
