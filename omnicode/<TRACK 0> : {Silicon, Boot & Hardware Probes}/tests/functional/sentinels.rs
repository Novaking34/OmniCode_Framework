// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 0 Tier-1 Functional Suite: `sentinels` + `sentinels::reader` Surface )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          tests/functional/sentinels.rs
// @id            omnicode.track0.tests.functional.sentinels
// @layer         Track 0 Layer 5 - Tier 1 Sentinels Functional Surface
// @archetype     verification | functional_domain_suite
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Tryte5 Sentinels (`243..255` / `0xF3..0xFF`)
// @role          Verify Coarse Sentinels Table & Reader API Contracts
// @maturity      Leg 0 Pass 1 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(1) table lookup + coarse reader boundary checks
// @seams         tests: omnicode_track0::sentinels public API
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Exercises coarse public API functions of `sentinels` and
//   `sentinels::reader` across nominal states (`0..=242` vs `243..=255`), blank
//   input recovery, boundary invariants, and module readiness.
//
//   ### For Everyday Builders & Non-Programmers:
//   Confirms the `243..255` hardware control plane keeps data bytes separate
//   from OS traps and parses nominal/bad inputs cleanly.
//
//   ### For Systems Programmers & Crate Architects:
//   Validates `SentinelTable::canonical()`, `SentinelCode::from_byte()`, and
//   coarse reader entrypoints.
// =============================================================================

//! Tier-1 functional tests for Track 0 `sentinels` and `sentinels::reader`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Sentinels Public Surface Imports )
// =============================================================================

use omnicode_track0::sentinels::reader::{
    is_sentinel_reader_ready, parse_sentinels_tablet, parse_sentinels_toml,
    sentinel_reader_self_audit,
};
use omnicode_track0::sentinels::{
    SENTINEL_BYTE_MAX, SENTINEL_BYTE_MIN, SENTINEL_COUNT, SentinelCode, SentinelTable, T4State,
    is_data_byte, is_sentinel_byte, is_sentinels_ready, sentinels_self_audit,
};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Suite Anchor )
// =============================================================================

const FUNC_SENTINELS_ID: &str = "omnicode.track0.tests.functional.sentinels";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Functional Tests )
// =============================================================================

fn func_sentinels_self_audit() -> Result<(), &'static str> {
    if FUNC_SENTINELS_ID.is_empty() {
        return Err("sentinels functional ID empty");
    }
    sentinels_self_audit()?;
    sentinel_reader_self_audit()
}

#[test]
fn test_func_sentinels_sec1_always_pass_canonical_and_states() {
    let table = SentinelTable::canonical();
    assert!(table.validate_invariants().is_ok());
    assert_eq!(SentinelCode::from_byte(0xF6), Some(SentinelCode::Proceed));
    assert_eq!(T4State::from_token("+1:PROCEED"), Some(T4State::Proceed));
}

#[test]
fn test_func_sentinels_sec2_never_fail_rejects_empty_readers() {
    assert!(parse_sentinels_toml(b"").is_err());
    assert!(parse_sentinels_tablet(b"").is_err());
    assert_eq!(SentinelCode::from_byte(0x00), None);
}

#[test]
fn test_func_sentinels_sec3_invariants_partition_bounds() {
    assert_eq!(SENTINEL_BYTE_MIN, 243);
    assert_eq!(SENTINEL_BYTE_MAX, 255);
    assert_eq!(SENTINEL_COUNT, 13);
    assert!(is_data_byte(242));
    assert!(!is_data_byte(243));
    assert!(is_sentinel_byte(243));
    assert!(!is_sentinel_byte(242));
}

#[test]
fn test_func_sentinels_sec4_emergence_readiness() {
    assert!(func_sentinels_self_audit().is_ok());
    assert!(is_sentinels_ready());
    assert!(is_sentinel_reader_ready());
    assert!(is_func_sentinels_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_func_sentinels_ready() -> bool {
    func_sentinels_self_audit().is_ok()
}
