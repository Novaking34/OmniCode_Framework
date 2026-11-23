// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 0 Tier-3 Integrated Suite: Sentinels Dual-Format & Trace Pipeline )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          tests/integrated/sentinels.rs
// @id            omnicode.track0.tests.integrated.sentinels
// @layer         Track 0 Layer 5 - Tier 3 Sentinels Integration
// @archetype     verification | integrated_domain_suite
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Tryte5 Sentinels Integration Pipeline
// @role          Verify Disk Sentinels Triangle + Cross-Band Origin Tracing
// @maturity      Leg 0 Pass 1 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) dual-file parse + 13-slot provenance sweep
// @seams         tests: data/abi/sentinels.{toml,tablet} -> sentinels::reader
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Exercises the complete Sentinels pipeline from genuine disk files
//   (`data/abi/sentinels.{toml,tablet}`) into `SentinelTable`, verifying exact
//   band mapping (`4` bands across `13` slots), line origins, and fault traps.
//
//   ### For Everyday Builders & Non-Programmers:
//   Confirms every sentinel read from TOML and `.tablet` agrees 1:1 on name,
//   hex value, band, T4 decision, and exact disk line range.
//
//   ### For Systems Programmers & Crate Architects:
//   Audits `SentinelTrace::entry_origins` and mutated vault trap routing.
// =============================================================================

//! Tier-3 integrated pipeline tests for Track 0 `sentinels`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Sentinels Pipeline Imports )
// =============================================================================

use crate::common;
use omnicode_track0::scan::{ScanError, SourceFormat, SourceZone};
use omnicode_track0::sentinels::reader::{
    parse_sentinels_tablet, parse_sentinels_tablet_with_trace, parse_sentinels_toml,
    parse_sentinels_toml_with_trace, sentinel_reader_self_audit,
};
use omnicode_track0::sentinels::{
    SENTINEL_COUNT, SentinelCode, SentinelTable, sentinels_self_audit,
};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Suite Anchor )
// =============================================================================

const INT_SENTINELS_ID: &str = "omnicode.track0.tests.integrated.sentinels";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Integration Tests )
// =============================================================================

fn int_sentinels_self_audit() -> Result<(), &'static str> {
    if INT_SENTINELS_ID.is_empty() {
        return Err("integrated sentinels ID empty");
    }
    sentinels_self_audit()?;
    sentinel_reader_self_audit()
}

#[test]
fn test_int_sentinels_sec1_always_pass_toml_tablet_triangle_and_traces() {
    let toml_raw = common::track0_file("data/abi/sentinels.toml");
    let tab_raw = common::track0_file("data/abi/sentinels.tablet");
    let (from_toml, toml_tr) = parse_sentinels_toml_with_trace(&toml_raw).unwrap();
    let (from_tab, tab_tr) = parse_sentinels_tablet_with_trace(&tab_raw).unwrap();
    let compiled = SentinelTable::canonical();

    assert_eq!(from_toml, compiled);
    assert_eq!(from_tab, compiled);
    assert_eq!(toml_tr.format, SourceFormat::Toml);
    assert_eq!(tab_tr.format, SourceFormat::Tablet);
    assert_eq!(tab_tr.entry_origins[4].room_minor, 2);
    assert_eq!(tab_tr.entry_origins[5].room_minor, 3);
}

#[test]
fn test_int_sentinels_sec2_never_fail_all_mutation_traps() {
    let tab = common::track0_file("data/abi/sentinels.tablet");
    let text = String::from_utf8(tab.clone()).unwrap();
    let broken_pillar = text.replacen(
        "|| [Z:+1] METADATA ||",
        "|X [Z:+1] METADATA ||",
        1,
    );
    let err = parse_sentinels_tablet(broken_pillar.as_bytes()).unwrap_err();
    assert_eq!(err, ScanError::PillarFracture(2));
    assert_eq!(err.trap_sentinel(), SentinelCode::TrapBounds as u8);

    let toml_txt = String::from_utf8(common::track0_file("data/abi/sentinels.toml")).unwrap();
    let bad_toml = toml_txt.replacen("byte_hex = \"0xF8\"", "byte_hex = \"0xFF\"", 1);
    assert_eq!(
        parse_sentinels_toml(bad_toml.as_bytes()),
        Err(ScanError::ParityMismatch)
    );
}

#[test]
fn test_int_sentinels_sec3_invariants_contiguous_dec_and_valid_spans() {
    let (_, tr_toml) =
        parse_sentinels_toml_with_trace(&common::track0_file("data/abi/sentinels.toml")).unwrap();
    let (table, tr_tab) = parse_sentinels_tablet_with_trace(
        &common::track0_file("data/abi/sentinels.tablet"),
    )
    .unwrap();

    for i in 0..SENTINEL_COUNT {
        assert_eq!(table.entries[i].byte_dec, 243 + (i as u8));
        assert_eq!(tr_tab.entry_origins[i].zone, SourceZone::TabletInnerAndGutter);
        assert!(tr_tab.entry_origins[i].line_start > 0);
        assert_eq!(tr_toml.entry_origins[i].zone, SourceZone::TomlSection);
        assert!(tr_toml.entry_origins[i].line_end >= tr_toml.entry_origins[i].line_start);
    }
}

#[test]
fn test_int_sentinels_sec4_emergence_readiness() {
    assert!(int_sentinels_self_audit().is_ok());
    assert!(is_int_sentinels_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_int_sentinels_ready() -> bool {
    int_sentinels_self_audit().is_ok()
}
