// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 0 Tier-2 Unit Suite: 1:1 Mirror For `bedrock/registers/reader.rs` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          tests/unit/bedrock/registers/reader_unit.rs
// @id            omnicode.track0.tests.unit.bedrock.registers.reader
// @layer         Track 0 Layer 5 - Tier 2 Registers Reader Unit Isolation
// @archetype     verification | unit_test_module
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 0 Dual Registers Reader
// @role          Stress TOML/.tablet Parsers & Provenance Spans For 27 Slots
// @maturity      Leg 0 Pass 1 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) pure buffer parse checks
// @seams         tests_unit_of: bedrock/registers/reader.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Isolated Tier-2 unit suite covering `bedrock/registers/reader.rs`: dual
//   parsing of `data/abi/registers.{toml,tablet}`, 27-slot provenance spans,
//   and malformed offset / short line trap behavior.
//
//   ### For Everyday Builders & Non-Programmers:
//   Proves both `.toml` and `.tablet` register specifications parse into the
//   exact same 27 register definitions and report line origins accurately.
//
//   ### For Systems Programmers & Crate Architects:
//   Verifies `parse_registers_{toml,tablet}_with_trace` and fault mutations.
// =============================================================================

//! Dedicated Tier-2 unit suite mirroring `bedrock/registers/reader.rs`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Registers Reader Imports )
// =============================================================================

use crate::common;
use omnicode_track0::registers::reader::{
    REGISTER_READER_MODULE_ID, is_register_reader_ready, parse_registers_tablet,
    parse_registers_tablet_with_trace, parse_registers_toml, parse_registers_toml_with_trace,
    register_reader_self_audit, register_reader_status,
};
use omnicode_track0::scan::{
    ScanError, SourceFormat, SourceZone, strip_toml_comment, trim_ascii,
};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Suite Anchor )
// =============================================================================

const UNIT_REG_READER_ID: &str = "omnicode.track0.tests.unit.bedrock.registers.reader";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Unit Tests )
// =============================================================================

fn unit_reg_reader_self_audit() -> Result<(), &'static str> {
    if UNIT_REG_READER_ID.is_empty()
        || REGISTER_READER_MODULE_ID != "omnicode.track0.bedrock.registers.reader"
    {
        return Err("register reader unit ID drifted");
    }
    register_reader_self_audit()
}

#[test]
fn test_unit_reg_reader_sec1_always_pass_local_toml_and_tablet() {
    let toml_bytes = common::track0_file("data/abi/registers.toml");
    let tab_bytes = common::track0_file("data/abi/registers.tablet");

    let (r_toml, tr_toml) = parse_registers_toml_with_trace(&toml_bytes).unwrap();
    let (r_tab, tr_tab) = parse_registers_tablet_with_trace(&tab_bytes).unwrap();
    assert_eq!(r_toml, r_tab);
    assert_eq!(tr_toml.format, SourceFormat::Toml);
    assert_eq!(tr_tab.format, SourceFormat::Tablet);
}

#[test]
fn test_unit_reg_reader_sec2_never_fail_rejects_wall_and_pillar_faults() {
    let mut short = common::track0_file("data/abi/registers.tablet");
    short.remove(45);
    assert_eq!(parse_registers_tablet(&short), Err(ScanError::WallFracture(1)));

    let toml_text = String::from_utf8(common::track0_file("data/abi/registers.toml")).unwrap();
    let bad_off = toml_text.replacen(
        "storage_offset_bytes = 0",
        "storage_offset_bytes = 999",
        1,
    );
    assert_ne!(bad_off, toml_text);
    assert!(parse_registers_toml(bad_off.as_bytes()).is_err());
}

#[test]
fn test_unit_reg_reader_sec3_invariants_exact_slot_line_provenance() {
    let toml_bytes = common::track0_file("data/abi/registers.toml");
    let tab_bytes = common::track0_file("data/abi/registers.tablet");
    let (_, tr_toml) = parse_registers_toml_with_trace(&toml_bytes).unwrap();
    let (_, tr_tab) = parse_registers_tablet_with_trace(&tab_bytes).unwrap();
    let toml_lines: Vec<&str> = core::str::from_utf8(&toml_bytes).unwrap().lines().collect();
    let tab_lines: Vec<&str> = core::str::from_utf8(&tab_bytes).unwrap().lines().collect();

    assert_eq!(tr_tab.entry_origins[0].zone, SourceZone::TabletInnerAndGutter);
    assert_eq!(tr_tab.entry_origins[0].block, 3);
    assert_eq!(tr_tab.entry_origins[0].room_major, 3);
    assert_eq!(tr_tab.entry_origins[0].room_minor, 1);
    assert_eq!(tr_tab.entry_origins[26].room_minor, 4);

    for i in 1..27 {
        assert!(tr_tab.entry_origins[i].line_start > tr_tab.entry_origins[i - 1].line_start);
        assert!(tr_toml.entry_origins[i].line_start > tr_toml.entry_origins[i - 1].line_start);
    }

    let z0_tab_line = tab_lines[(tr_tab.entry_origins[0].line_start - 1) as usize];
    let ext5_tab_line = tab_lines[(tr_tab.entry_origins[26].line_start - 1) as usize];
    assert!(z0_tab_line.contains("discard"));
    assert!(ext5_tab_line.contains("ext5"));

    let z0_toml = &tr_toml.entry_origins[0];
    let ext5_toml = &tr_toml.entry_origins[26];
    assert_eq!(
        trim_ascii(strip_toml_comment(toml_lines[(z0_toml.line_start - 1) as usize])),
        "[[registers]]"
    );
    let ext5_start = (ext5_toml.line_start - 1) as usize;
    let ext5_end = (ext5_toml.line_end - 1) as usize;
    let ext5_span = toml_lines[ext5_start..=ext5_end].join("\n");
    assert!(ext5_span.contains("name = \"ext5\""));
}

#[test]
fn test_unit_reg_reader_sec4_emergence_readiness() {
    assert!(unit_reg_reader_self_audit().is_ok());
    assert!(is_register_reader_ready());
    assert_eq!(register_reader_status(), "READY");
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

#[test]
fn test_unit_reg_reader_epilogue_flag() {
    assert!(is_register_reader_ready());
}
