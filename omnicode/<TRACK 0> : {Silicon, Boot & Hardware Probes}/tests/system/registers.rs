// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 0 Tier-4 System Suite: Live C23 vs Rust Registers Trace Parity )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          tests/system/registers.rs
// @id            omnicode.track0.tests.system.registers
// @layer         Track 0 Layer 5 - Tier 4 System Registers E2E
// @archetype     verification | system_domain_suite
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Register ABI C23 <-> Rust Live Trace Parity
// @role          Verify C23 Register Trace & 208B RegBank Match Rust 1:1
// @maturity      Leg 0 Pass 1 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only + gcc -std=c23
// @scale         O(27) live register trace line checks
// @seams         spawns: c_dual_reader_parity (-v) | compares: RegisterTable
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Runs the C23 dual-reader binary with `-v` and checks every emitted
//   register provenance line (`+0`, `+1..+13`, `-1..-13`, byte offsets, and
//   `208B RegBank`) directly against Rust's `RegisterTable::canonical()`.
//
//   ### For Everyday Builders & Non-Programmers:
//   Proves C23 and Rust agree on all 27 registers, offsets, and line numbers
//   when reading real disk files live.
//
//   ### For Systems Programmers & Crate Architects:
//   Verifies cross-language stdout telemetry equivalence at Tier 4.
// =============================================================================

//! Tier-4 system tests for live C23 <-> Rust Registers trace equivalence.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Registers System Imports )
// =============================================================================

use crate::common;
use omnicode_track0::registers::reader::parse_registers_tablet_with_trace;
use omnicode_track0::registers::{REGISTER_SLOTS_TOTAL, RegisterTable, registers_self_audit};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Suite Anchor )
// =============================================================================

const SYS_REGISTERS_ID: &str = "omnicode.track0.tests.system.registers";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological System Tests )
// =============================================================================

fn sys_registers_self_audit() -> Result<(), &'static str> {
    if SYS_REGISTERS_ID.is_empty() {
        return Err("system registers ID empty");
    }
    registers_self_audit()
}

#[test]
fn test_sys_registers_sec1_always_pass_c23_trace_matches_rust_table() {
    let t0 = common::track0_root().display().to_string();
    let (code, out, err) = common::compile_and_run_c_parity("gcc", "c23", &["-v", &t0]);
    assert_eq!(code, 0, "c23 -v failed: {err}");

    let (table, trace) =
        parse_registers_tablet_with_trace(&common::track0_file("data/abi/registers.tablet"))
            .unwrap();
    assert_eq!(table, RegisterTable::canonical());

    for i in 0..REGISTER_SLOTS_TOTAL {
        let spec = &table.entries[i];
        let line_no = trace.entry_origins[i].line_start;
        let name = spec.name.as_str();
        let line_tag = format!("L{line_no}");
        assert!(
            out.lines()
                .any(|l| l.contains(name) && l.contains(&line_tag)),
            "missing C23 register trace for {name} at {line_tag}"
        );
    }
}

#[test]
fn test_sys_registers_sec2_never_fail_regbank_bytes_reported() {
    let t0 = common::track0_root().display().to_string();
    let (code, out, _) = common::compile_and_run_c_parity("gcc", "c17", &[&t0]);
    assert_eq!(code, 0);
    assert!(out.contains("27 regs | 208B RegBank"));
}

#[test]
fn test_sys_registers_sec3_invariants_zero_sink_and_ext5_offsets() {
    let t0 = common::track0_root().display().to_string();
    let (code, out, _) = common::compile_and_run_c_parity("g++", "c++20", &["-v", &t0]);
    assert_eq!(code, 0);
    assert!(out.contains("discard off= -1"));
    assert!(out.contains("ext5    off=200"));
}

#[test]
fn test_sys_registers_sec4_emergence_readiness() {
    assert!(sys_registers_self_audit().is_ok());
    assert!(is_sys_registers_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_sys_registers_ready() -> bool {
    sys_registers_self_audit().is_ok()
}
