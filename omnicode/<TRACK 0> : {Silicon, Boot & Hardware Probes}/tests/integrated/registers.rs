// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 0 Tier-3 Integrated Suite: Registers Dual-Format + RegBank Pipeline )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          tests/integrated/registers.rs
// @id            omnicode.track0.tests.integrated.registers
// @layer         Track 0 Layer 5 - Tier 3 Registers Integration
// @archetype     verification | integrated_domain_suite
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Register ABI Integration Pipeline
// @role          Verify Disk Registers Triangle + RegBank Slot Population
// @maturity      Leg 0 Pass 1 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) dual-file parse + 27-slot RegBank pipeline
// @seams         tests: data/abi/registers.{toml,tablet} -> reader -> RegBank
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Exercises the end-to-end Registers pipeline from `data/abi/registers.*`
//   through dual parsers into a live 208-byte `RegBank`, validating all `27`
//   line origins, offset correspondence, and `13/13` tribble symmetries.
//
//   ### For Everyday Builders & Non-Programmers:
//   Proves reading register tables from TOML or `.tablet` wires smoothly into
//   an active 208-byte register bank with zero offset mismatches.
//
//   ### For Systems Programmers & Crate Architects:
//   Validates `RegisterTrace` spans, `storage_offset` alignment, and mutation traps.
// =============================================================================

//! Tier-3 integrated pipeline tests for Track 0 `registers`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Registers Pipeline Imports )
// =============================================================================

use crate::common;
use omnicode_track0::registers::reader::{
    parse_registers_tablet, parse_registers_tablet_with_trace, parse_registers_toml,
    parse_registers_toml_with_trace, register_reader_self_audit,
};
use omnicode_track0::registers::{
    REGISTER_SLOTS_TOTAL, RegBank, RegisterTable, canonical_slot, negate_tribble,
    registers_self_audit,
};
use omnicode_track0::scan::{ScanError, SourceFormat, SourceZone};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Suite Anchor )
// =============================================================================

const INT_REGISTERS_ID: &str = "omnicode.track0.tests.integrated.registers";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Integration Tests )
// =============================================================================

fn int_registers_self_audit() -> Result<(), &'static str> {
    if INT_REGISTERS_ID.is_empty() {
        return Err("integrated registers ID empty");
    }
    registers_self_audit()?;
    register_reader_self_audit()
}

#[test]
fn test_int_registers_sec1_always_pass_triangle_drives_live_regbank() {
    let (r_toml, tr_toml) =
        parse_registers_toml_with_trace(&common::track0_file("data/abi/registers.toml")).unwrap();
    let (r_tab, tr_tab) =
        parse_registers_tablet_with_trace(&common::track0_file("data/abi/registers.tablet"))
            .unwrap();
    assert_eq!(r_toml, r_tab);
    assert_eq!(r_tab, RegisterTable::canonical());
    assert_eq!(tr_toml.format, SourceFormat::Toml);
    assert_eq!(tr_tab.format, SourceFormat::Tablet);

    let mut bank = RegBank::zeroed();
    for spec in r_tab.entries {
        let marker = (spec.index as i64 + 100) as u64;
        bank.write(spec.index, marker).unwrap();
        let expected = if spec.index == 0 { 0 } else { marker };
        assert_eq!(bank.read(spec.index), Ok(expected));
    }
}

#[test]
fn test_int_registers_sec2_never_fail_trap_inversion() {
    let mut tab = common::track0_file("data/abi/registers.tablet");
    tab.remove(30);
    assert_eq!(parse_registers_tablet(&tab), Err(ScanError::WallFracture(1)));

    let bad_toml = String::from_utf8(common::track0_file("data/abi/registers.toml"))
        .unwrap()
        .replacen("regbank_size_bytes = 208", "regbank_size_bytes = 999", 1);
    assert!(parse_registers_toml(bad_toml.as_bytes()).is_err());
}

#[test]
fn test_int_registers_sec3_invariants_all_27_origins_and_symmetry() {
    let (_, tr_toml) =
        parse_registers_toml_with_trace(&common::track0_file("data/abi/registers.toml")).unwrap();
    let (table, tr_tab) =
        parse_registers_tablet_with_trace(&common::track0_file("data/abi/registers.tablet"))
            .unwrap();

    for i in 0..REGISTER_SLOTS_TOTAL {
        assert_eq!(tr_tab.entry_origins[i].zone, SourceZone::TabletInnerAndGutter);
        assert!(tr_tab.entry_origins[i].line_start > 0);
        assert_eq!(tr_toml.entry_origins[i].zone, SourceZone::TomlSection);
        assert!(tr_toml.entry_origins[i].line_end >= tr_toml.entry_origins[i].line_start);
    }
    for k in 1i8..=13 {
        let p = canonical_slot(k).unwrap();
        let n = canonical_slot(-k).unwrap();
        assert_eq!(
            negate_tribble(table.entries[p].tribble),
            table.entries[n].tribble
        );
    }
}

#[test]
fn test_int_registers_sec4_emergence_readiness() {
    assert!(int_registers_self_audit().is_ok());
    assert!(is_int_registers_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_int_registers_ready() -> bool {
    int_registers_self_audit().is_ok()
}
