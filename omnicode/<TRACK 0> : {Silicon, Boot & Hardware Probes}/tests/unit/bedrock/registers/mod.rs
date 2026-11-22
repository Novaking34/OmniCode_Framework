// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 0 Tier-2 Unit Suite: 1:1 Mirror For `bedrock/registers/mod.rs` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          tests/unit/bedrock/registers/mod.rs
// @id            omnicode.track0.tests.unit.bedrock.registers
// @layer         Track 0 Layer 5 - Tier 2 Registers Unit Mesh
// @archetype     verification | unit_test_module
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Signed Tribble Register ABI (`RegBank` 208B)
// @role          Mount `reader_unit` & Stress `bedrock/registers/mod.rs`
// @maturity      Leg 0 Pass 1 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(1) RegBank, tribble symmetry & offset invariants
// @seams         tests_unit_of: bedrock/registers/{mod.rs, reader.rs}
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Mirrors `bedrock/registers/mod.rs` cleanly inside `tests/unit/bedrock/`,
//   mounting `reader_unit` and testing all 27 register slots, zero-sink `@0`,
//   13/13 tribble negation pairs, plane offsets, and `RegBank` ABI size.
//
//   ### For Everyday Builders & Non-Programmers:
//   Gives the register bank and its reader their own dedicated test room
//   inside `tests/unit/bedrock/registers/`.
//
//   ### For Systems Programmers & Crate Architects:
//   Exercises `canonical_slot`, `RegBank::storage_offset_for_index`,
//   `negate_tribble`, and out-of-bounds guards cleanly.
// =============================================================================

//! Dedicated Tier-2 unit suite mirroring `bedrock/registers/`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Registers Reader Submodule & ABI Imports )
// =============================================================================

mod reader_unit;

use omnicode_track0::registers::{
    CSR_PLANE_OFFSET, EXEC_PLANE_OFFSET, EXT_PLANE_OFFSET, PLANE_COUNT, REGBANK_SIZE_BYTES,
    REGISTER_ADDRESS_MAX, REGISTER_ADDRESS_MIN, REGISTER_SLOTS_TOTAL, REGISTERS_MODULE_ID,
    RegBank, RegError, RegisterPlane, RegisterTable, STORED_SLOTS, ZERO_SINK_INDEX,
    canonical_slot, is_registers_ready, negate_tribble, parse_tribble, registers_self_audit,
    registers_status,
};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Suite Anchor )
// =============================================================================

const UNIT_REGISTERS_ID: &str = "omnicode.track0.tests.unit.bedrock.registers";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Unit Tests )
// =============================================================================

fn unit_registers_self_audit() -> Result<(), &'static str> {
    if UNIT_REGISTERS_ID.is_empty()
        || REGISTERS_MODULE_ID != "omnicode.track0.bedrock.registers"
    {
        return Err("registers unit ID drifted");
    }
    registers_self_audit()
}

#[test]
fn test_unit_registers_sec1_always_pass_all_26_mutable_slots_and_zero_sink() {
    let mut bank = RegBank::zeroed();
    bank.write(ZERO_SINK_INDEX, 0xAAAA_BBBB_CCCC_DDDD).unwrap();
    assert_eq!(bank.read(0), Ok(0));

    for idx in 1i8..=13 {
        let v = 0x1000u64 + (idx as u64);
        bank.write(idx, v).unwrap();
        assert_eq!(bank.read(idx), Ok(v));
        bank.write(-idx, v * 2).unwrap();
        assert_eq!(bank.read(-idx), Ok(v * 2));
    }
}

#[test]
fn test_unit_registers_sec2_never_fail_rejects_bad_indices_and_tribbles() {
    let mut bank = RegBank::zeroed();
    assert_eq!(bank.read(-14), Err(RegError::OutOfBounds(-14)));
    assert_eq!(bank.write(14, 9), Err(RegError::OutOfBounds(14)));
    assert_eq!(parse_tribble("0+x"), None);
    assert_eq!(parse_tribble("00"), None);
    assert_eq!(RegisterPlane::from_id("missing_plane"), None);
}

#[test]
fn test_unit_registers_sec3_invariants_planes_offsets_and_tribble_mirror() {
    assert_eq!(REGISTER_ADDRESS_MIN, -13);
    assert_eq!(REGISTER_ADDRESS_MAX, 13);
    assert_eq!(REGISTER_SLOTS_TOTAL, 27);
    assert_eq!(STORED_SLOTS, 26);
    assert_eq!(REGBANK_SIZE_BYTES, 208);
    assert_eq!(EXEC_PLANE_OFFSET, 0);
    assert_eq!(CSR_PLANE_OFFSET, 104);
    assert_eq!(EXT_PLANE_OFFSET, 168);
    assert_eq!(PLANE_COUNT, 4);

    assert_eq!(RegBank::storage_offset_for_index(0), Some(-1));
    assert_eq!(RegBank::storage_offset_for_index(1), Some(0));
    assert_eq!(RegBank::storage_offset_for_index(-1), Some(104));
    assert_eq!(RegBank::storage_offset_for_index(-9), Some(168));
    assert_eq!(RegBank::storage_offset_for_index(-13), Some(200));

    let table = RegisterTable::canonical();
    assert!(table.validate_invariants().is_ok());
    for k in 1i8..=13 {
        let pos_slot = canonical_slot(k).unwrap();
        let neg_slot = canonical_slot(-k).unwrap();
        assert_eq!(
            negate_tribble(table.entries[pos_slot].tribble),
            table.entries[neg_slot].tribble
        );
    }
}

#[test]
fn test_unit_registers_sec4_emergence_readiness() {
    assert!(unit_registers_self_audit().is_ok());
    assert!(is_registers_ready());
    assert_eq!(registers_status(), "READY");
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

#[test]
fn test_unit_registers_epilogue_flag() {
    assert!(is_registers_ready());
}
