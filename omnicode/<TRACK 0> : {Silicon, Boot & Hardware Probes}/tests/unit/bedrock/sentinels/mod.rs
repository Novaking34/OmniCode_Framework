// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 0 Tier-2 Unit Suite: 1:1 Mirror For `bedrock/sentinels/mod.rs` )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          tests/unit/bedrock/sentinels/mod.rs
// @id            omnicode.track0.tests.unit.bedrock.sentinels
// @layer         Track 0 Layer 5 - Tier 2 Sentinels Unit Mesh
// @archetype     verification | unit_test_module
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Tryte5 Sentinels (`243..255` / `0xF3..0xFF`)
// @role          Mount `reader_unit` & Stress `bedrock/sentinels/mod.rs`
// @maturity      Leg 0 Pass 1 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(1) table & enum invariant checks
// @seams         tests_unit_of: bedrock/sentinels/{mod.rs, reader.rs}
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Strictly standalone; cross-repo FaithNet sits in Tier 3.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Mirrors `bedrock/sentinels/mod.rs` cleanly inside `tests/unit/bedrock/`,
//   mounting `reader_unit` and checking Tryte5 partition bounds (`0..=242` vs
//   `243..=255`), `T4State` tokens, and `SentinelBand` mappings.
//
//   ### For Everyday Builders & Non-Programmers:
//   Gives the Tryte5 control table and its reader their own dedicated test
//   room inside `tests/unit/bedrock/sentinels/`.
//
//   ### For Systems Programmers & Crate Architects:
//   Covers canonical invariants, fault detection on mutated tables, and
//   disjoint binary bridge (`729 - 256`) bounds.
// =============================================================================

//! Dedicated Tier-2 unit suite mirroring `bedrock/sentinels/`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Sentinels Reader Submodule & ABI Imports )
// =============================================================================

mod reader_unit;

use omnicode_track0::sentinels::{
    BAND_COUNT, BINARY_BRIDGE_STATES, DATA_BYTE_MAX, RADIX_STATES, SENTINEL_BYTE_MAX,
    SENTINEL_BYTE_MIN, SENTINEL_COUNT, SENTINELS_MODULE_ID, SentinelBand, SentinelCode,
    SentinelTable, T4State, is_data_byte, is_sentinel_byte, is_sentinels_ready,
    sentinels_self_audit, sentinels_status,
};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Suite Anchor )
// =============================================================================

const UNIT_SENTINELS_ID: &str = "omnicode.track0.tests.unit.bedrock.sentinels";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Unit Tests )
// =============================================================================

fn unit_sentinels_self_audit() -> Result<(), &'static str> {
    if UNIT_SENTINELS_ID.is_empty()
        || SENTINELS_MODULE_ID != "omnicode.track0.bedrock.sentinels"
    {
        return Err("sentinels unit ID drifted");
    }
    sentinels_self_audit()
}

#[test]
fn test_unit_sentinels_sec1_always_pass_table_and_bands() {
    let table = SentinelTable::canonical();
    assert!(table.validate_invariants().is_ok());
    assert_eq!(table.entries.len(), SENTINEL_COUNT);
    assert_eq!(SentinelBand::from_body_room(1), Some(SentinelBand::T4Verdicts));
    assert_eq!(SentinelBand::from_body_room(4), Some(SentinelBand::NullAnchor));
    assert_eq!(T4State::Proceed.as_token(), "+1:PROCEED");
    assert_eq!(T4State::Halt.as_token(), "NULL:HALT");
}

#[test]
fn test_unit_sentinels_sec2_never_fail_rejects_mutated_table() {
    let mut bad = SentinelTable::canonical();
    bad.entries[0].byte_dec = 100;
    assert!(bad.validate_invariants().is_err());

    assert_eq!(SentinelCode::from_byte(242), None);
    assert_eq!(T4State::from_token("UNKNOWN"), None);
    assert_eq!(SentinelBand::from_id("bogus_band"), None);
}

#[test]
fn test_unit_sentinels_sec3_invariants_exact_radix_and_partition() {
    assert_eq!(RADIX_STATES, 243);
    assert_eq!(DATA_BYTE_MAX, 242);
    assert_eq!(SENTINEL_BYTE_MIN, 243);
    assert_eq!(SENTINEL_BYTE_MAX, 255);
    assert_eq!(BAND_COUNT, 4);
    assert_eq!(BINARY_BRIDGE_STATES, 729);
    for b in 0u8..=255 {
        assert_ne!(is_data_byte(b), is_sentinel_byte(b));
    }
}

#[test]
fn test_unit_sentinels_sec4_emergence_readiness() {
    assert!(unit_sentinels_self_audit().is_ok());
    assert!(is_sentinels_ready());
    assert_eq!(sentinels_status(), "READY");
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

#[test]
fn test_unit_sentinels_epilogue_flag() {
    assert!(is_sentinels_ready());
}
