// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 0 Tier-1 Functional Suite: `registers` + `registers::reader` Surface )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          tests/functional/registers.rs
// @id            omnicode.track0.tests.functional.registers
// @layer         Track 0 Layer 5 - Tier 1 Registers Functional Surface
// @archetype     verification | functional_domain_suite
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Signed Tribble Register ABI (`RegBank` 208B)
// @role          Verify Coarse RegBank R/W, Size & Reader Surface Contracts
// @maturity      Leg 0 Pass 1 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(1) RegBank read/write + coarse reader checks
// @seams         tests: omnicode_track0::registers public API
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Exercises coarse public API functions of `registers` and
//   `registers::reader`: `RegBank::zeroed()`, zero-sink `@0`, out-of-bounds
//   error recovery, exact `208 B` ABI layout, and reader readiness.
//
//   ### For Everyday Builders & Non-Programmers:
//   Proves the 27 register slots (`-13..0..+13`) behave safely and fit exact
//   208-byte hardware boundaries cleanly.
//
//   ### For Systems Programmers & Crate Architects:
//   Checks public `RegBank`, `RegisterTable`, and reader error contracts.
// =============================================================================

//! Tier-1 functional tests for Track 0 `registers` and `registers::reader`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Registers Public Surface Imports )
// =============================================================================

use omnicode_track0::registers::reader::{
    is_register_reader_ready, parse_registers_tablet, parse_registers_toml,
    register_reader_self_audit,
};
use omnicode_track0::registers::{
    REGBANK_SIZE_BYTES, REGISTER_SLOTS_TOTAL, RegBank, RegError, RegisterTable,
    is_registers_ready, negate_tribble, parse_tribble, registers_self_audit,
};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Suite Anchor )
// =============================================================================

const FUNC_REGISTERS_ID: &str = "omnicode.track0.tests.functional.registers";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Functional Tests )
// =============================================================================

fn func_registers_self_audit() -> Result<(), &'static str> {
    if FUNC_REGISTERS_ID.is_empty() {
        return Err("registers functional ID empty");
    }
    registers_self_audit()?;
    register_reader_self_audit()
}

#[test]
fn test_func_registers_sec1_always_pass_regbank_rw_and_tribble() {
    let mut bank = RegBank::zeroed();
    bank.write(4, 0xCAFE_BABE).unwrap();
    assert_eq!(bank.read(4), Ok(0xCAFE_BABE));
    bank.write(0, 0xFFFF_FFFF).unwrap();
    assert_eq!(bank.read(0), Ok(0));

    let tri = parse_tribble("0++").unwrap();
    assert_eq!(negate_tribble(tri), [b'0', b'-', b'-']);
}

#[test]
fn test_func_registers_sec2_never_fail_bounds_and_blank_readers() {
    let mut bank = RegBank::zeroed();
    assert_eq!(bank.read(-14), Err(RegError::OutOfBounds(-14)));
    assert_eq!(bank.write(14, 1), Err(RegError::OutOfBounds(14)));
    assert!(parse_registers_toml(b"").is_err());
    assert!(parse_registers_tablet(b"").is_err());
}

#[test]
fn test_func_registers_sec3_invariants_208_byte_regbank_layout() {
    assert_eq!(REGBANK_SIZE_BYTES, 208);
    assert_eq!(REGISTER_SLOTS_TOTAL, 27);
    assert_eq!(core::mem::size_of::<RegBank>(), 208);
    assert!(RegisterTable::canonical().validate_invariants().is_ok());
}

#[test]
fn test_func_registers_sec4_emergence_readiness() {
    assert!(func_registers_self_audit().is_ok());
    assert!(is_registers_ready());
    assert!(is_register_reader_ready());
    assert!(is_func_registers_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_func_registers_ready() -> bool {
    func_registers_self_audit().is_ok()
}
