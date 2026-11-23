// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 0 Tier-1 Functional Suite: `bedrock` Crate & `scan` Surface )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          tests/functional/bedrock.rs
// @id            omnicode.track0.tests.functional.bedrock
// @layer         Track 0 Layer 5 - Tier 1 Bedrock Functional Surface
// @archetype     verification | functional_domain_suite
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 0 Silicon Bedrock (`omnicode_track0::scan`)
// @role          Verify Coarse Bedrock Readiness, Scan Helpers & Error Mapping
// @maturity      Leg 0 Pass 1 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(1) coarse API smoke checks
// @seams         tests: omnicode_track0 root + scan public API
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Exercises coarse public API functions exported at the `omnicode_track0`
//   crate root and `scan` scanner surface across nominal, error, limit, and
//   readiness checks.
//
//   ### For Everyday Builders & Non-Programmers:
//   Verifies core text/tablet scanners and crate status probes wake up cleanly
//   with expected trap codes.
//
//   ### For Systems Programmers & Crate Architects:
//   Checks public facade constants, `ScanError::trap_sentinel()`, and
//   `bedrock_self_audit()`.
// =============================================================================

//! Tier-1 functional tests for Track 0 `bedrock` crate root and `scan`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Bedrock Public Surface Imports )
// =============================================================================

use omnicode_track0::scan::{
    TABLET_VAULT_COLS, parse_u8_hex, scan_self_audit, validate_ascii, validate_tablet_line,
};
use omnicode_track0::{
    BEDROCK_MODULE_ID, ScanError, SentinelCode, bedrock_self_audit, bedrock_status,
};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Suite Anchor )
// =============================================================================

const FUNC_BEDROCK_ID: &str = "omnicode.track0.tests.functional.bedrock";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Functional Tests )
// =============================================================================

fn func_bedrock_self_audit() -> Result<(), &'static str> {
    if FUNC_BEDROCK_ID.is_empty() || BEDROCK_MODULE_ID.is_empty() {
        return Err("bedrock functional ID empty");
    }
    bedrock_self_audit()
}

#[test]
fn test_func_bedrock_sec1_always_pass_ascii_and_hex_surface() {
    assert_eq!(validate_ascii(b"hello ascii").unwrap(), "hello ascii");
    assert_eq!(parse_u8_hex("0xF6", 1).unwrap(), 0xF6);
}

#[test]
fn test_func_bedrock_sec2_never_fail_trap_sentinel_mapping() {
    assert_eq!(
        ScanError::ExecutableViolation(1).trap_sentinel(),
        SentinelCode::Halt as u8
    );
    assert!(validate_tablet_line("#!/bin/sh", 1).is_err());
}

#[test]
fn test_func_bedrock_sec3_invariants_vault_cols_and_status() {
    assert_eq!(TABLET_VAULT_COLS, 140);
    assert_eq!(bedrock_status(), "READY");
}

#[test]
fn test_func_bedrock_sec4_emergence_readiness() {
    assert!(func_bedrock_self_audit().is_ok());
    assert!(scan_self_audit().is_ok());
    assert!(is_func_bedrock_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_func_bedrock_ready() -> bool {
    func_bedrock_self_audit().is_ok()
}
