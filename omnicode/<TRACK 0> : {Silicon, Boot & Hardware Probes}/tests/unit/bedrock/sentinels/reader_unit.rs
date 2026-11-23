// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 0 Tier-2 Unit Suite: 1:1 Mirror For `bedrock/sentinels/reader.rs` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          tests/unit/bedrock/sentinels/reader_unit.rs
// @id            omnicode.track0.tests.unit.bedrock.sentinels.reader
// @layer         Track 0 Layer 5 - Tier 2 Sentinels Reader Unit Isolation
// @archetype     verification | unit_test_module
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 0 Dual Sentinels Reader
// @role          Stress TOML/.tablet Parsers & Trace Zone Extraction Invariant
// @maturity      Leg 0 Pass 1 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) pure buffer parse checks
// @seams         tests_unit_of: bedrock/sentinels/reader.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Isolated Tier-2 unit suite covering `bedrock/sentinels/reader.rs`:
//   dual-format parsing of `data/abi/sentinels.{toml,tablet}`, line-accurate
//   `SentinelTrace` zones, and trap-mapped error inversion.
//
//   ### For Everyday Builders & Non-Programmers:
//   Proves the sentinels reader handles both `.toml` and `.tablet` inputs
//   accurately and rejects malformed vaults with the exact hardware trap byte.
//
//   ### For Systems Programmers & Crate Architects:
//   Checks `parse_sentinels_{toml,tablet}_with_trace` against corrupted hex,
//   shebang W^X, wall fracture, and pillar shift mutations.
// =============================================================================

//! Dedicated Tier-2 unit suite mirroring `bedrock/sentinels/reader.rs`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Sentinels Reader Imports )
// =============================================================================

use crate::common;
use omnicode_track0::scan::{
    ScanError, SourceFormat, SourceZone, strip_toml_comment, trim_ascii,
};
use omnicode_track0::sentinels::SentinelCode;
use omnicode_track0::sentinels::reader::{
    SENTINEL_READER_MODULE_ID, is_sentinel_reader_ready, parse_sentinels_tablet,
    parse_sentinels_tablet_with_trace, parse_sentinels_toml, parse_sentinels_toml_with_trace,
    sentinel_reader_self_audit, sentinel_reader_status,
};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Suite Anchor )
// =============================================================================

const UNIT_SENT_READER_ID: &str = "omnicode.track0.tests.unit.bedrock.sentinels.reader";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Unit Tests )
// =============================================================================

fn unit_sent_reader_self_audit() -> Result<(), &'static str> {
    if UNIT_SENT_READER_ID.is_empty()
        || SENTINEL_READER_MODULE_ID != "omnicode.track0.bedrock.sentinels.reader"
    {
        return Err("sentinel reader unit ID drifted");
    }
    sentinel_reader_self_audit()
}

#[test]
fn test_unit_sent_reader_sec1_always_pass_local_toml_and_tablet() {
    let toml_bytes = common::track0_file("data/abi/sentinels.toml");
    let tab_bytes = common::track0_file("data/abi/sentinels.tablet");

    let (t_toml, tr_toml) = parse_sentinels_toml_with_trace(&toml_bytes).unwrap();
    let (t_tab, tr_tab) = parse_sentinels_tablet_with_trace(&tab_bytes).unwrap();
    assert_eq!(t_toml, t_tab);
    assert_eq!(tr_toml.format, SourceFormat::Toml);
    assert_eq!(tr_tab.format, SourceFormat::Tablet);
}

#[test]
fn test_unit_sent_reader_sec2_never_fail_trap_mutations() {
    let tab_bytes = common::track0_file("data/abi/sentinels.tablet");
    let mut shebang = b"#!/bin/sh\n".to_vec();
    shebang.extend_from_slice(&tab_bytes);
    let e_wx = parse_sentinels_tablet(&shebang).unwrap_err();
    assert_eq!(e_wx, ScanError::ExecutableViolation(1));
    assert_eq!(e_wx.trap_sentinel(), SentinelCode::Halt as u8);

    let toml_text = String::from_utf8(common::track0_file("data/abi/sentinels.toml")).unwrap();
    let bad_hex = toml_text.replacen("byte_hex = \"0xF8\"", "byte_hex = \"0xFF\"", 1);
    let e_hex = parse_sentinels_toml(bad_hex.as_bytes()).unwrap_err();
    assert_eq!(e_hex, ScanError::ParityMismatch);
    assert_eq!(e_hex.trap_sentinel(), SentinelCode::TrapParityCrc as u8);
}

#[test]
fn test_unit_sent_reader_sec3_invariants_exact_entry_origins() {
    let toml_bytes = common::track0_file("data/abi/sentinels.toml");
    let tab_bytes = common::track0_file("data/abi/sentinels.tablet");
    let (_, tr_toml) = parse_sentinels_toml_with_trace(&toml_bytes).unwrap();
    let (_, tr_tab) = parse_sentinels_tablet_with_trace(&tab_bytes).unwrap();
    let toml_lines: Vec<&str> = core::str::from_utf8(&toml_bytes).unwrap().lines().collect();
    let tab_lines: Vec<&str> = core::str::from_utf8(&tab_bytes).unwrap().lines().collect();

    assert_eq!(tr_tab.entry_origins[0].zone, SourceZone::TabletInnerAndGutter);
    assert_eq!(tr_tab.entry_origins[0].block, 3);
    assert_eq!(tr_tab.entry_origins[0].room_major, 3);
    assert_eq!(tr_tab.entry_origins[0].room_minor, 1);
    assert_eq!(tr_tab.entry_origins[12].room_minor, 4);
    assert_eq!(tr_toml.entry_origins[0].zone, SourceZone::TomlSection);

    for i in 1..13 {
        assert!(tr_tab.entry_origins[i].line_start > tr_tab.entry_origins[i - 1].line_start);
        assert!(tr_toml.entry_origins[i].line_start > tr_toml.entry_origins[i - 1].line_start);
    }

    let halt_line = tab_lines[(tr_tab.entry_origins[0].line_start - 1) as usize];
    let null_line = tab_lines[(tr_tab.entry_origins[12].line_start - 1) as usize];
    assert!(halt_line.contains("HALT"));
    assert!(null_line.contains("TRIT_NULL_SENTINEL"));

    let null_toml = &tr_toml.entry_origins[12];
    let first_toml_line = toml_lines[(tr_toml.entry_origins[0].line_start - 1) as usize];
    assert_eq!(trim_ascii(strip_toml_comment(first_toml_line)), "[[sentinels]]");
    let null_start = (null_toml.line_start - 1) as usize;
    let null_end = (null_toml.line_end - 1) as usize;
    let null_span = toml_lines[null_start..=null_end].join("\n");
    assert!(null_span.contains("symbol = \"TRIT_NULL_SENTINEL\""));
}

#[test]
fn test_unit_sent_reader_sec4_emergence_readiness() {
    assert!(unit_sent_reader_self_audit().is_ok());
    assert!(is_sentinel_reader_ready());
    assert_eq!(sentinel_reader_status(), "READY");
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

#[test]
fn test_unit_sent_reader_epilogue_flag() {
    assert!(is_sentinel_reader_ready());
}
