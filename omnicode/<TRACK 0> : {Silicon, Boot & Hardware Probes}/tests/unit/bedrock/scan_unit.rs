// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 0 Tier-2 Unit Suite: 1:1 Mirror For `bedrock/scan.rs` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          tests/unit/bedrock/scan_unit.rs
// @id            omnicode.track0.tests.unit.bedrock.scan
// @layer         Track 0 Layer 5 - Tier 2 Pure Scanner Unit Isolation
// @archetype     verification | unit_test_module
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 0 Vault Collider & Radix Parsers (`bedrock::scan`)
// @role          Stress FixedStr, 100-Col Collider, Radices & SourceOrigin
// @maturity      Leg 0 Pass 1 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) pure in-memory scanner checks
// @seams         tests_unit_of: bedrock/scan.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Isolated Tier-2 unit suite exercising `bedrock/scan.rs`: `FixedStr<N>`,
//   100-col `.tablet` wall/pillar geometry, TOML comment stripping, radix
//   parsers (`u8`, `i8`, `hex`, ranges), and `SourceOrigin` spans.
//
//   ### For Everyday Builders & Non-Programmers:
//   Verifies the low-level text and table-wall scanner decodes numbers
//   accurately and catches misaligned walls on exact line numbers.
//
//   ### For Systems Programmers & Crate Architects:
//   Covers pure scanner functions in memory with zero heap allocations.
// =============================================================================

//! Dedicated Tier-2 unit suite mirroring `bedrock/scan.rs`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Scanner Imports )
// =============================================================================

use omnicode_track0::scan::{
    FixedStr, SCAN_MODULE_ID, ScanError, SourceFormat, SourceOrigin, SourceZone,
    TABLET_PILLAR_IDX, TABLET_VAULT_COLS, extract_gutter_bracket, is_scan_ready,
    parse_block_marker, parse_i8_dec, parse_room_marker, parse_toml_kv, parse_u8_hex,
    parse_u8_range, scan_self_audit, split_pipes, strip_toml_comment, unquote_toml_str,
    validate_ascii, validate_tablet_line,
};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Test Helper )
// =============================================================================

fn build_row(inner: &str, gutter: &str) -> String {
    format!("|{inner:<75}|{gutter:<22}|")
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Unit Tests )
// =============================================================================

fn unit_scan_self_audit() -> Result<(), &'static str> {
    if SCAN_MODULE_ID != "omnicode.track0.bedrock.scan" {
        return Err("scan module ID drifted");
    }
    scan_self_audit()
}

#[test]
fn test_unit_scan_sec1_always_pass_radix_kv_and_markers() {
    assert_eq!(parse_u8_hex("0xFF", 1).unwrap(), 255);
    assert_eq!(parse_i8_dec("-13", 1).unwrap(), -13);
    assert_eq!(parse_u8_range("243..255", 1).unwrap(), (243, 255));
    assert_eq!(strip_toml_comment("key = \"a#b\" # tail"), "key = \"a#b\" ");
    assert_eq!(parse_toml_kv("name = \"head\""), Some(("name", "\"head\"")));
    assert_eq!(unquote_toml_str("\"head\""), Some("head"));
    assert_eq!(parse_block_marker("BLOCK 3: BODY"), Some(3));
    assert_eq!(parse_room_marker("| ROOM 2.4: DATA"), Some((2, 4)));
    assert_eq!(parse_room_marker("+---[ ROOM 3.0: MAP ]---+"), Some((3, 0)));
    assert_eq!(extract_gutter_bracket(" [B3] CTRL"), Some("B3"));
}

#[test]
fn test_unit_scan_sec2_never_fail_rejects_wall_pillar_and_unicode() {
    assert_eq!(
        validate_ascii("bad \u{2014}".as_bytes()),
        Err(ScanError::NonAscii(1))
    );
    assert_eq!(
        validate_tablet_line(&"x".repeat(99), 7),
        Err(ScanError::WallFracture(7))
    );
    let bad_pillar = format!("|{}X{}|", " ".repeat(75), " ".repeat(22));
    assert_eq!(
        validate_tablet_line(&bad_pillar, 8),
        Err(ScanError::PillarFracture(8))
    );
    let bad_140_pillar = format!("||{}X {}||", " ".repeat(117), " ".repeat(17));
    assert_eq!(
        validate_tablet_line(&bad_140_pillar, 9),
        Err(ScanError::PillarFracture(9))
    );
    assert!(FixedStr::<4>::from_checked_str("too_long", 2).is_err());
}

#[test]
fn test_unit_scan_sec3_invariants_cols_pipes_and_origins() {
    assert_eq!(TABLET_VAULT_COLS, 140);
    assert_eq!(TABLET_PILLAR_IDX, 119);
    let row = build_row(" | a | b | c | ", "[B3]");
    let parsed = validate_tablet_line(&row, 5).unwrap().unwrap();
    assert_eq!(split_pipes::<3>(parsed.inner), Some(["a", "b", "c"]));
    let row140 = format!("|| {:<115} || {:<16}||", "| x | y | z |", "[140]");
    let parsed140 = validate_tablet_line(&row140, 6).unwrap().unwrap();
    assert_eq!(split_pipes::<3>(parsed140.inner), Some(["x", "y", "z"]));

    let orig = SourceOrigin::tablet_row(SourceZone::TabletInnerAndGutter, 3, 3, 2, 79);
    assert_eq!(orig.format, SourceFormat::Tablet);
    assert_eq!(orig.zone, SourceZone::TabletInnerAndGutter);
    assert_eq!(orig.line_start, 79);
}

#[test]
fn test_unit_scan_sec4_emergence_readiness() {
    assert!(unit_scan_self_audit().is_ok());
    assert!(is_scan_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

#[test]
fn test_unit_scan_epilogue_ready_flag() {
    assert!(is_scan_ready());
}
