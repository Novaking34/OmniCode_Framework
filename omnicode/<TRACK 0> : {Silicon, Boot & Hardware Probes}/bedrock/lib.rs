// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 0 Bedrock Crate Root: Sentinels, 208-Byte RegBank & Dual Readers )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          bedrock/lib.rs
// @id            omnicode.track0.bedrock
// @layer         Track 0 Layer 1 - Silicon ABI Bedrock Crate Root
// @archetype     bedrock | zero_heap_nostd_library
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 0 Silicon & Hardware Foundation
// @role          Expose Zero-Dep ABI Bedrock & Cascading Dual-Reader Audits
// @maturity      Leg 0 Pass 1 Bedrock Core (no_std + ALLOC_ZERO_HEAP)
// @chassis       zero-deps | Rust 2024 Edition (bare_metal no_std + host std)
// @scale         O(1) ABI types & register slots; O(N) pure-core dual readers
// @seams         in: data/abi/{sentinels,registers}.{toml,tablet} | out: Track 1+
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Compiles strictly under `#![no_std]` when `bare_metal` set.
//                3. Zero external crates (`[dependencies]` completely empty).
//                4. Cascading self_audit covers scan, sentinels, and registers.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Central library entry for Track 0 Layer 1 (`bedrock/`), exposing signed
//   tribble registers (`-13..0..+13`, `208`-byte `RegBank`), unified `Tryte5`
//   sentinels (`243..255` / `0xF3..0xFF`), and pure-core dual `.toml`/`.tablet`
//   readers matching `data/abi/` and C headers byte-for-byte.
//
//   ### For Everyday Builders & Non-Programmers:
//   Forms the lowest silicon software floor above passive `.tablet`/`.toml`
//   maps -- proving every slot, byte limit, and safety fence holds before higher
//   operating system layers wake up.
//
//   ### For Systems Programmers & Engine Architects:
//   Strict `#![cfg_attr(not(feature = "std"), no_std)]` library crate unifying
//   [`scan`], [`sentinels`], and [`registers`] with zero heap allocations.
// =============================================================================

//! Track 0 Layer 1 (`bedrock/`) zero-heap `no_std` silicon ABI crate.

#![cfg_attr(not(feature = "std"), no_std)]

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Bedrock Submodules & Canonical Crate Re-Exports )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Bedrock Layer 1 Submodules
// -----------------------------------------------------------------------------

pub mod registers;
pub mod scan;
pub mod sentinels;

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Canonical Crate-Level Re-Exports
// -----------------------------------------------------------------------------

pub use crate::registers::{
    RegBank, RegError, RegisterPlane, RegisterSpec, RegisterTable, RegisterTrace,
};
pub use crate::scan::{FixedStr, ScanError, SourceFormat, SourceOrigin, SourceZone};
pub use crate::sentinels::{
    SentinelBand, SentinelCode, SentinelSpec, SentinelTable, SentinelTrace, T4State,
};

use crate::registers::reader::register_reader_self_audit;
use crate::registers::registers_self_audit;
use crate::scan::scan_self_audit;
use crate::sentinels::reader::sentinel_reader_self_audit;
use crate::sentinels::sentinels_self_audit;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Crate Identity & Semantic Version Anchor )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Compiled Coordinate & Architecture Identity
// -----------------------------------------------------------------------------

/// Crate semantic version compiled from Cargo metadata (`0.1.3`).
pub const TRACK0_CRATE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Track 0 lifecycle coordinate lock string (`13%` of Cycle 0 toward `1.0.0`).
pub const TRACK0_COORDINATE: &str = "v0.1.3-dev (13% of Cycle 0 toward 1.0.0)";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Cascading Bedrock Self-Audit & Four-Section Ontological Unit Tests )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Cascading Pure In-Memory Preflight Gate
// -----------------------------------------------------------------------------

/// Runs every `bedrock/` submodule self-audit sequentially without disk I/O.
///
/// # Errors
/// Returns the first failing submodule diagnostic string.
pub fn bedrock_self_audit() -> Result<(), &'static str> {
    scan_self_audit()?;
    sentinels_self_audit()?;
    sentinel_reader_self_audit()?;
    registers_self_audit()?;
    register_reader_self_audit()?;
    Ok(())
}

// -----------------------------------------------------------------------------
// Sub-Assembly 4.2: Four-Section Ontological Unit Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[allow(clippy::items_after_test_module)]
mod tests {
    use super::*;

    // -------------------------------------------------------------------------
    // Section 1: Always Pass (Nominal Golden Path Integration)
    // -------------------------------------------------------------------------

    #[test]
    fn test_bedrock_sec1_always_pass_version_and_canonical_abi() {
        assert_eq!(TRACK0_CRATE_VERSION, "0.1.3");
        assert!(TRACK0_COORDINATE.contains("v0.1.3-dev"));
        assert!(SentinelTable::canonical().validate_invariants().is_ok());
        assert!(RegisterTable::canonical().validate_invariants().is_ok());
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fault Inversion & Trap Alignment)
    // -------------------------------------------------------------------------

    #[test]
    fn test_bedrock_sec2_never_fail_trap_sentinel_alignment() {
        assert_eq!(
            ScanError::ExecutableViolation(1).trap_sentinel(),
            SentinelCode::Halt as u8
        );
        assert_eq!(
            ScanError::WallFracture(1).trap_sentinel(),
            SentinelCode::TrapBounds as u8
        );
        assert_eq!(
            ScanError::ParityMismatch.trap_sentinel(),
            SentinelCode::TrapParityCrc as u8
        );
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Cross-Module Sector & Disjointness Guards)
    // -------------------------------------------------------------------------

    #[test]
    fn test_bedrock_sec3_invariants_regbank_and_submodules_ready() {
        assert_eq!(core::mem::size_of::<RegBank>(), 208);
        assert!(crate::scan::is_scan_ready());
        assert!(crate::sentinels::is_sentinels_ready());
        assert!(crate::sentinels::reader::is_sentinel_reader_ready());
        assert!(crate::registers::is_registers_ready());
        assert!(crate::registers::reader::is_register_reader_ready());
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (Cascading Self-Audit & Epilogue Readiness)
    // -------------------------------------------------------------------------

    #[test]
    fn test_bedrock_sec4_emergence_self_audit_and_readiness() {
        assert!(bedrock_self_audit().is_ok());
        assert!(is_bedrock_ready());
        assert_eq!(bedrock_status(), "READY");
        assert_eq!(BEDROCK_MODULE_ID, "omnicode.track0.bedrock");
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe, Status Handshake & Bedrock Identity Seal )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe & Status Handshake
// -----------------------------------------------------------------------------

/// Returns `true` when every `bedrock/` module passes [`bedrock_self_audit`].
pub fn is_bedrock_ready() -> bool {
    bedrock_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for Track 0 Layer 1 health checks.
pub fn bedrock_status() -> &'static str {
    if is_bedrock_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 5.2: Canonical Track 0 Bedrock Crate Identity Seal
// -----------------------------------------------------------------------------

/// Canonical identifier for the Track 0 Layer 1 silicon ABI bedrock crate.
pub const BEDROCK_MODULE_ID: &str = "omnicode.track0.bedrock";
