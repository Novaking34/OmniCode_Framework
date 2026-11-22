// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 0 Unified Tryte5 Control & Hardware Trap Sentinels 243..255 )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          bedrock/sentinels/mod.rs
// @id            omnicode.track0.bedrock.sentinels
// @layer         Track 0 Layer 1 - Silicon ABI Bedrock (Sentinels)
// @archetype     bedrock | tryte5_control_and_trap_abi
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Tryte5 Control Plane (`243..255` / `0xF3..0xFF`)
// @role          Pin Compiled 13-Slot Sentinel Table & Invariants (no_std)
// @maturity      Leg 0 Pass 1 Bedrock Implementation (ALLOC_ZERO_HEAP)
// @chassis       zero-deps | Rust 2024 no_std pure core
// @scale         O(1) byte-to-sentinel dispatch; O(13) static parity check
// @seams         in: data/abi/sentinels.{toml,tablet} | out: Track 1/3/4
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Payload bytes 0..=242 (3^5 = 243) stay disjoint from 243..=255.
//                3. Byte 255 (0xFF) stays locked 1:1 to FaithNet TritNullSentinel.
//                4. Zero heap allocations (`FixedStr` POD structs only).
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Translates `data/abi/sentinels.{toml,tablet}` into zero-heap compiled Rust
//   structures and exposes the `.toml`/`.tablet` dual-reader module so tests
//   can prove `from_toml == from_tablet == compiled_bedrock`.
//
//   ### For Everyday Builders & Non-Programmers:
//   Packing 5 balanced three-way trits (`-1`, `0`, `+1`) into an 8-bit byte uses
//   slots `0..242`, leaving `13` unassigned bytes (`243..255`). This module locks
//   those 13 slots to unambiguous verdict tokens, stream escape, and HW traps.
//
//   ### For Systems Programmers & Crate Architects:
//   Provides `#[repr(u8)]` ABI enums ([`T4State`], [`SentinelBand`],
//   [`SentinelCode`]), fixed POD specs ([`BandSpec`], [`SentinelSpec`]), and
//   compile-time verified [`SentinelTable::canonical`] parity constants.
// =============================================================================

//! Unified `Tryte5` sentinel control plane (`243..=255` / `0xF3..=0xFF`) and
//! dual `.toml`/`.tablet` readers.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Dual-Reader Submodule, Tryte5 Radix Constants & Typed Sentinel Ontology )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Submodule Declarations & Tryte5 Radix Constants
// -----------------------------------------------------------------------------

pub mod reader;

use crate::scan::{FixedStr, ScanError, SourceFormat, SourceOrigin};

/// Number of balanced trits packed into one byte under `Tryte5` (`3^5 = 243`).
pub const TRITS_PER_TRYTE: u8 = 5;

/// Total payload states represented by one `Tryte5` (`3^5 = 243`).
pub const RADIX_STATES: u16 = 243;

/// Minimum signed balanced integer value of `5` trits (`-121`).
pub const SIGNED_MIN: i16 = -121;

/// Maximum signed balanced integer value of `5` trits (`+121`).
pub const SIGNED_MAX: i16 = 121;

/// Lowest byte encoding valid `Tryte5` payload data (`0x00`).
pub const DATA_BYTE_MIN: u8 = 0;

/// Highest byte encoding valid `Tryte5` payload data (`242` / `0xF2`).
pub const DATA_BYTE_MAX: u8 = 242;

/// Lowest reserved sentinel control byte (`243` / `0xF3`).
pub const SENTINEL_BYTE_MIN: u8 = 243;

/// Highest reserved sentinel control byte (`255` / `0xFF`, `TritNullSentinel`).
pub const SENTINEL_BYTE_MAX: u8 = 255;

/// Exact count of contiguous non-ternary control/trap bytes (`243..=255`).
pub const SENTINEL_COUNT: usize = 13;

/// Exact count of contiguous sentinel sub-bands (`t4`, `escape`, `traps`, `null`).
pub const BAND_COUNT: usize = 4;

/// Balanced trits needed for lossless binary-byte bridge (`3^6 = 729 > 256`).
pub const BINARY_BRIDGE_TRITS: u8 = 6;

/// Radix states in the 6-trit lossless binary bridge (`3^6 = 729`).
pub const BINARY_BRIDGE_STATES: u16 = 729;

const _: () = assert!(DATA_BYTE_MAX as u16 + 1 == SENTINEL_BYTE_MIN as u16);
const _: () = assert!(
    SENTINEL_BYTE_MAX as usize - SENTINEL_BYTE_MIN as usize + 1 == SENTINEL_COUNT
);
const _: () = assert!(RADIX_STATES + SENTINEL_COUNT as u16 == 256);

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Quad-State Verdict, Sub-Band & Sentinel Byte Enums
// -----------------------------------------------------------------------------

/// Balanced ternary quad-state execution verdict (`T4`).
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum T4State {
    /// Unrecoverable tripwire or void absence (`NULL:HALT`).
    Halt = 0,
    /// Active contradiction or invariant breach (`-1:ROLLBACK`).
    Rollback = 1,
    /// Neutral pause awaiting review or clock alignment (`0:AWAIT`).
    Await = 2,
    /// All prerequisites verified forward (`+1:PROCEED`).
    Proceed = 3,
}

impl T4State {
    /// Parses a canonical `T4` token such as `"NULL:HALT"` or `"+1:PROCEED"`.
    pub fn from_token(token: &str) -> Option<Self> {
        match token.trim() {
            "NULL:HALT" => Some(Self::Halt),
            "-1:ROLLBACK" => Some(Self::Rollback),
            "0:AWAIT" => Some(Self::Await),
            "+1:PROCEED" => Some(Self::Proceed),
            _ => None,
        }
    }

    /// Returns the canonical ASCII verdict string (`"+1:PROCEED"`, etc.).
    pub const fn as_token(self) -> &'static str {
        match self {
            Self::Halt => "NULL:HALT",
            Self::Rollback => "-1:ROLLBACK",
            Self::Await => "0:AWAIT",
            Self::Proceed => "+1:PROCEED",
        }
    }
}

/// Contiguous functional sub-band classification inside `243..=255`.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SentinelBand {
    /// Bytes `243..=246`: quad-state verdict tokens.
    T4Verdicts = 0,
    /// Byte `247`: typed stream escape preventing `VX02` scripture collision.
    DomainEscape = 1,
    /// Bytes `248..=254`: seven silicon/host probe hardware traps.
    HardwareTraps = 2,
    /// Byte `255` (`0xFF`): universal `TritNullSentinel` matching FaithNet.
    NullAnchor = 3,
}

impl SentinelBand {
    /// Parses a schema band identifier (`"t4_verdicts"`, `"domain_escape"`, etc.).
    pub fn from_id(id: &str) -> Option<Self> {
        match id.trim() {
            "t4_verdicts" => Some(Self::T4Verdicts),
            "domain_escape" => Some(Self::DomainEscape),
            "hardware_traps" => Some(Self::HardwareTraps),
            "null_anchor" => Some(Self::NullAnchor),
            _ => None,
        }
    }

    /// Maps a Room index in `BLOCK 3` of `sentinels.tablet` (`3.1..3.4`) to band.
    pub const fn from_body_room(room_minor: u8) -> Option<Self> {
        match room_minor {
            1 => Some(Self::T4Verdicts),
            2 => Some(Self::DomainEscape),
            3 => Some(Self::HardwareTraps),
            4 => Some(Self::NullAnchor),
            _ => None,
        }
    }

    /// Returns the canonical snake-case band identifier matching `.toml`.
    pub const fn as_id(self) -> &'static str {
        match self {
            Self::T4Verdicts => "t4_verdicts",
            Self::DomainEscape => "domain_escape",
            Self::HardwareTraps => "hardware_traps",
            Self::NullAnchor => "null_anchor",
        }
    }
}

/// All 13 canonical out-of-band `Tryte5` sentinel byte codes (`0xF3..=0xFF`).
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SentinelCode {
    /// `243` (`0xF3`) -- Immediate protective halt on unrecoverable breach.
    Halt = 0xF3,
    /// `244` (`0xF4`) -- Revert step and repair on active contradiction.
    Rollback = 0xF4,
    /// `245` (`0xF5`) -- Neutral pause awaiting review or clock alignment.
    Await = 0xF5,
    /// `246` (`0xF6`) -- All prerequisites verified; forward flow cleared.
    Proceed = 0xF6,
    /// `247` (`0xF7`) -- Stream prefix guarding `VX02`/UTF-8 boundaries.
    EscapeDomain = 0xF7,
    /// `248` (`0xF8`) -- MMIO, PCI, UART, or peripheral bus alignment fault.
    TrapBus = 0xF8,
    /// `249` (`0xF9`) -- Arena, buffer, ring-queue, or register ceiling breach.
    TrapBounds = 0xF9,
    /// `250` (`0xFA`) -- Asynchronous hardware IRQ or cooperative yield signal.
    TrapIrqPreempt = 0xFA,
    /// `251` (`0xFB`) -- FNV-1a checksum, ECC, or wire-sector integrity fault.
    TrapParityCrc = 0xFB,
    /// `252` (`0xFC`) -- Monotonic `clock` (`@[-6]`) stall or infinite loop trip.
    TrapWatchdog = 0xFC,
    /// `253` (`0xFD`) -- Battery critical, thermal ceiling, or power throttle.
    TrapThermalPower = 0xFD,
    /// `254` (`0xFE`) -- Reserved hardware trap slot preventing ad-hoc magic bytes.
    TrapReserved = 0xFE,
    /// `255` (`0xFF`) -- Universal Void/NULL locked 1:1 to FaithNet `0xFF`.
    TritNullSentinel = 0xFF,
}

impl SentinelCode {
    /// Decodes a raw byte into a [`SentinelCode`] if inside `243..=255`.
    pub const fn from_byte(b: u8) -> Option<Self> {
        match b {
            0xF3 => Some(Self::Halt),
            0xF4 => Some(Self::Rollback),
            0xF5 => Some(Self::Await),
            0xF6 => Some(Self::Proceed),
            0xF7 => Some(Self::EscapeDomain),
            0xF8 => Some(Self::TrapBus),
            0xF9 => Some(Self::TrapBounds),
            0xFA => Some(Self::TrapIrqPreempt),
            0xFB => Some(Self::TrapParityCrc),
            0xFC => Some(Self::TrapWatchdog),
            0xFD => Some(Self::TrapThermalPower),
            0xFE => Some(Self::TrapReserved),
            0xFF => Some(Self::TritNullSentinel),
            _ => None,
        }
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 2.3: Zero-Heap POD Table & Band Specifications
// -----------------------------------------------------------------------------

/// Declarative sub-band partition inside `243..=255`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BandSpec {
    /// Logical band classification.
    pub band: SentinelBand,
    /// Inclusive starting byte (`243..=255`).
    pub byte_min: u8,
    /// Inclusive ending byte (`243..=255`).
    pub byte_max: u8,
    /// Slot count enclosed by `[byte_min, byte_max]`.
    pub slot_count: u8,
}

/// Complete fixed-size specification record for one `Tryte5` sentinel slot.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SentinelSpec {
    /// Raw byte code (`243..=255`).
    pub byte_dec: u8,
    /// Owning functional sub-band.
    pub band: SentinelBand,
    /// Symbolic OmniCode/Rust identifier (`"HALT"`, `"TRAP_BUS"`, etc.).
    pub symbol: FixedStr<24>,
    /// Exact C/C++ macro identifier (`"OMNI_SENTINEL_HALT"`, etc.).
    pub c_macro: FixedStr<32>,
    /// Associated `T4` judgment state.
    pub t4_state: T4State,
    /// Whether runtime DAR can recover/rollback cleanly without halting.
    pub recoverable: bool,
}

/// Complete 13-slot `Tryte5` sentinel contract shared across `.toml`, `.tablet`,
/// and compiled Track 0 bedrock.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SentinelTable {
    /// Balanced trits packed per `Tryte5` byte (`5`).
    pub trits_per_tryte: u8,
    /// Data radix states (`243`).
    pub radix_states: u16,
    /// Lowest data payload byte (`0`).
    pub data_byte_min: u8,
    /// Highest data payload byte (`242`).
    pub data_byte_max: u8,
    /// Lowest sentinel control byte (`243`).
    pub sentinel_byte_min: u8,
    /// Highest sentinel control byte (`255`).
    pub sentinel_byte_max: u8,
    /// Lossless binary bridge trits per octet (`6`).
    pub binary_bridge_trits: u8,
    /// Lossless binary bridge radix states (`729`).
    pub binary_bridge_states: u16,
    /// Contiguous four-band partition table.
    pub bands: [BandSpec; BAND_COUNT],
    /// Contiguous `13` sentinel entries ordered `243..=255`.
    pub entries: [SentinelSpec; SENTINEL_COUNT],
}

/// Zero-heap provenance trace recording *where* every sentinel record loaded.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SentinelTrace {
    /// Format parsed (`Toml` or `Tablet`).
    pub format: SourceFormat,
    /// Total source lines scanned across the input buffer.
    pub lines_scanned: u16,
    /// Provenance span for `[tryte5]` / `ROOM 2.2` radix metadata.
    pub header_origin: SourceOrigin,
    /// Provenance spans for all `4` `[[bands]]` / `ROOM 2.3` rows.
    pub band_origins: [SourceOrigin; BAND_COUNT],
    /// Provenance spans for all `13` sentinel rows (`243..=255`).
    pub entry_origins: [SourceOrigin; SENTINEL_COUNT],
}

impl SentinelTrace {
    /// Initializes an empty zeroed trace stamped with `format`.
    pub const fn empty(format: SourceFormat) -> Self {
        Self {
            format,
            lines_scanned: 0,
            header_origin: SourceOrigin::empty(format),
            band_origins: [SourceOrigin::empty(format); BAND_COUNT],
            entry_origins: [SourceOrigin::empty(format); SENTINEL_COUNT],
        }
    }
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Pure Predicates, Compiled Canonical SentinelTable & Invariant Proofs )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: O(1) Payload vs Sentinel Disjointness Predicates
// -----------------------------------------------------------------------------

/// Returns `true` when `b` carries valid packed `Tryte5` data (`0..=242`).
pub const fn is_data_byte(b: u8) -> bool {
    b <= DATA_BYTE_MAX
}

/// Returns `true` when `b` belongs to the out-of-band sentinel plane (`243..=255`).
pub const fn is_sentinel_byte(b: u8) -> bool {
    b >= SENTINEL_BYTE_MIN
}

const fn entry(
    byte_dec: u8,
    band: SentinelBand,
    symbol: &str,
    c_macro: &str,
    t4_state: T4State,
    recoverable: bool,
) -> SentinelSpec {
    SentinelSpec {
        byte_dec,
        band,
        symbol: FixedStr::from_str_trunc(symbol),
        c_macro: FixedStr::from_str_trunc(c_macro),
        t4_state,
        recoverable,
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Compiled Canonical SentinelTable & Parity Verifier
// -----------------------------------------------------------------------------

impl SentinelTable {
    /// Returns the empty zeroed placeholder used only by incremental parsers.
    pub const fn empty_zeroed() -> Self {
        let zero_band = BandSpec {
            band: SentinelBand::T4Verdicts,
            byte_min: 0,
            byte_max: 0,
            slot_count: 0,
        };
        let zero_entry = SentinelSpec {
            byte_dec: 0,
            band: SentinelBand::T4Verdicts,
            symbol: FixedStr::empty(),
            c_macro: FixedStr::empty(),
            t4_state: T4State::Halt,
            recoverable: false,
        };
        Self {
            trits_per_tryte: 0,
            radix_states: 0,
            data_byte_min: 0,
            data_byte_max: 0,
            sentinel_byte_min: 0,
            sentinel_byte_max: 0,
            binary_bridge_trits: 0,
            binary_bridge_states: 0,
            bands: [zero_band; BAND_COUNT],
            entries: [zero_entry; SENTINEL_COUNT],
        }
    }

    /// Returns the compile-time pinned canonical 13-slot `Tryte5` sentinel table
    /// matching `data/abi/sentinels.toml`, `data/abi/sentinels.tablet`, and
    /// `FaithNet/engine/trit.go`.
    pub const fn canonical() -> Self {
        Self {
            trits_per_tryte: TRITS_PER_TRYTE,
            radix_states: RADIX_STATES,
            data_byte_min: DATA_BYTE_MIN,
            data_byte_max: DATA_BYTE_MAX,
            sentinel_byte_min: SENTINEL_BYTE_MIN,
            sentinel_byte_max: SENTINEL_BYTE_MAX,
            binary_bridge_trits: BINARY_BRIDGE_TRITS,
            binary_bridge_states: BINARY_BRIDGE_STATES,
            bands: [
                BandSpec {
                    band: SentinelBand::T4Verdicts,
                    byte_min: 243,
                    byte_max: 246,
                    slot_count: 4,
                },
                BandSpec {
                    band: SentinelBand::DomainEscape,
                    byte_min: 247,
                    byte_max: 247,
                    slot_count: 1,
                },
                BandSpec {
                    band: SentinelBand::HardwareTraps,
                    byte_min: 248,
                    byte_max: 254,
                    slot_count: 7,
                },
                BandSpec {
                    band: SentinelBand::NullAnchor,
                    byte_min: 255,
                    byte_max: 255,
                    slot_count: 1,
                },
            ],
            entries: [
                entry(
                    243,
                    SentinelBand::T4Verdicts,
                    "HALT",
                    "OMNI_SENTINEL_HALT",
                    T4State::Halt,
                    false,
                ),
                entry(
                    244,
                    SentinelBand::T4Verdicts,
                    "ROLLBACK",
                    "OMNI_SENTINEL_ROLLBACK",
                    T4State::Rollback,
                    true,
                ),
                entry(
                    245,
                    SentinelBand::T4Verdicts,
                    "AWAIT",
                    "OMNI_SENTINEL_AWAIT",
                    T4State::Await,
                    true,
                ),
                entry(
                    246,
                    SentinelBand::T4Verdicts,
                    "PROCEED",
                    "OMNI_SENTINEL_PROCEED",
                    T4State::Proceed,
                    true,
                ),
                entry(
                    247,
                    SentinelBand::DomainEscape,
                    "ESCAPE_DOMAIN",
                    "OMNI_SENTINEL_ESCAPE_DOMAIN",
                    T4State::Await,
                    true,
                ),
                entry(
                    248,
                    SentinelBand::HardwareTraps,
                    "TRAP_BUS",
                    "OMNI_TRAP_BUS",
                    T4State::Rollback,
                    true,
                ),
                entry(
                    249,
                    SentinelBand::HardwareTraps,
                    "TRAP_BOUNDS",
                    "OMNI_TRAP_BOUNDS",
                    T4State::Rollback,
                    true,
                ),
                entry(
                    250,
                    SentinelBand::HardwareTraps,
                    "TRAP_IRQ_PREEMPT",
                    "OMNI_TRAP_IRQ_PREEMPT",
                    T4State::Await,
                    true,
                ),
                entry(
                    251,
                    SentinelBand::HardwareTraps,
                    "TRAP_PARITY_CRC",
                    "OMNI_TRAP_PARITY_CRC",
                    T4State::Rollback,
                    true,
                ),
                entry(
                    252,
                    SentinelBand::HardwareTraps,
                    "TRAP_WATCHDOG",
                    "OMNI_TRAP_WATCHDOG",
                    T4State::Halt,
                    false,
                ),
                entry(
                    253,
                    SentinelBand::HardwareTraps,
                    "TRAP_THERMAL_POWER",
                    "OMNI_TRAP_THERMAL_POWER",
                    T4State::Await,
                    true,
                ),
                entry(
                    254,
                    SentinelBand::HardwareTraps,
                    "TRAP_RESERVED",
                    "OMNI_TRAP_RESERVED",
                    T4State::Await,
                    true,
                ),
                entry(
                    255,
                    SentinelBand::NullAnchor,
                    "TRIT_NULL_SENTINEL",
                    "OMNI_SENTINEL_NULL",
                    T4State::Halt,
                    false,
                ),
            ],
        }
    }

    /// Validates radix math, data/sentinel disjointness, band contiguity,
    /// FaithNet `0xFF` alignment, and unique C macro names.
    ///
    /// # Errors
    /// Returns [`ScanError::ParityMismatch`] on any structural ABI drift.
    pub fn validate_invariants(&self) -> Result<(), ScanError> {
        if self.trits_per_tryte != TRITS_PER_TRYTE
            || self.radix_states != RADIX_STATES
            || self.data_byte_min != DATA_BYTE_MIN
            || self.data_byte_max != DATA_BYTE_MAX
            || self.sentinel_byte_min != SENTINEL_BYTE_MIN
            || self.sentinel_byte_max != SENTINEL_BYTE_MAX
            || self.binary_bridge_trits != BINARY_BRIDGE_TRITS
            || self.binary_bridge_states != BINARY_BRIDGE_STATES
        {
            return Err(ScanError::ParityMismatch);
        }

        let mut cursor = SENTINEL_BYTE_MIN;
        for (i, band) in self.bands.iter().enumerate() {
            if band.band as usize != i || band.byte_min != cursor || band.byte_max < band.byte_min {
                return Err(ScanError::ParityMismatch);
            }
            let span = (band.byte_max - band.byte_min) + 1;
            if span != band.slot_count {
                return Err(ScanError::ParityMismatch);
            }
            if i + 1 < BAND_COUNT {
                cursor = band.byte_max.checked_add(1).ok_or(ScanError::ParityMismatch)?;
            } else if band.byte_max != SENTINEL_BYTE_MAX {
                return Err(ScanError::ParityMismatch);
            }
        }

        for i in 0..SENTINEL_COUNT {
            let expected_byte = SENTINEL_BYTE_MIN + i as u8;
            let e = &self.entries[i];
            if e.byte_dec != expected_byte
                || e.symbol.len == 0
                || e.c_macro.len == 0
                || expected_byte < self.bands[e.band as usize].byte_min
                || expected_byte > self.bands[e.band as usize].byte_max
            {
                return Err(ScanError::ParityMismatch);
            }
            for other in self.entries.iter().skip(i + 1) {
                if e.c_macro == other.c_macro || e.symbol == other.symbol {
                    return Err(ScanError::ParityMismatch);
                }
            }
        }

        let null_slot = &self.entries[SENTINEL_COUNT - 1];
        if null_slot.byte_dec != SENTINEL_BYTE_MAX
            || null_slot.symbol.as_str() != "TRIT_NULL_SENTINEL"
            || null_slot.recoverable
        {
            return Err(ScanError::ParityMismatch);
        }

        Ok(())
    }
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Internal Self-Audit Probe & Four-Section Ontological Unit Tests )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Pure In-Memory Self-Audit Probe
// -----------------------------------------------------------------------------

/// Verifies compiled sentinel table invariants, disjointness, and `0xFF` parity.
///
/// # Errors
/// Returns a static diagnostic string if compiled constants violate invariants.
pub fn sentinels_self_audit() -> Result<(), &'static str> {
    let table = SentinelTable::canonical();
    if table.validate_invariants().is_err() {
        return Err("sentinels self-audit failed: canonical table failed invariants");
    }
    if is_data_byte(243) || !is_data_byte(242) || !is_sentinel_byte(255) {
        return Err("sentinels self-audit failed: payload/sentinel split broken");
    }
    if SentinelCode::from_byte(0xFF) != Some(SentinelCode::TritNullSentinel) {
        return Err("sentinels self-audit failed: 0xFF null sentinel mapping drifted");
    }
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
    // Section 1: Always Pass (Nominal Golden Surface Path)
    // -------------------------------------------------------------------------

    #[test]
    fn test_sentinels_sec1_always_pass_canonical_table() {
        let table = SentinelTable::canonical();
        assert!(table.validate_invariants().is_ok());
        assert_eq!(table.entries[0].byte_dec, 243);
        assert_eq!(table.entries[0].symbol.as_str(), "HALT");
        assert_eq!(table.entries[12].byte_dec, 255);
        assert_eq!(table.entries[12].symbol.as_str(), "TRIT_NULL_SENTINEL");
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fault Inversion & Graceful Degradation)
    // -------------------------------------------------------------------------

    #[test]
    fn test_sentinels_sec2_never_fail_rejects_duplicate_macro_or_gap() {
        let mut broken = SentinelTable::canonical();
        broken.entries[1].c_macro = broken.entries[0].c_macro;
        assert_eq!(broken.validate_invariants(), Err(ScanError::ParityMismatch));

        let mut gapped = SentinelTable::canonical();
        gapped.entries[4].byte_dec = 242;
        assert_eq!(gapped.validate_invariants(), Err(ScanError::ParityMismatch));
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Partition Disjointness & FaithNet Parity)
    // -------------------------------------------------------------------------

    #[test]
    fn test_sentinels_sec3_invariants_partition_bounds() {
        for b in 0u8..=242 {
            assert!(is_data_byte(b));
            assert!(!is_sentinel_byte(b));
            assert_eq!(SentinelCode::from_byte(b), None);
        }
        for b in 243u8..=255 {
            assert!(!is_data_byte(b));
            assert!(is_sentinel_byte(b));
            assert!(SentinelCode::from_byte(b).is_some());
        }
        assert_eq!(SentinelCode::TritNullSentinel as u8, 0xFF);
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (Self-Audit & Epilogue Readiness)
    // -------------------------------------------------------------------------

    #[test]
    fn test_sentinels_sec4_emergence_self_audit_and_readiness() {
        assert!(sentinels_self_audit().is_ok());
        assert!(is_sentinels_ready());
        assert_eq!(sentinels_status(), "READY");
        assert_eq!(SENTINELS_MODULE_ID, "omnicode.track0.bedrock.sentinels");
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe, Status Handshake & Sentinel Identity Seal )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe & Status Handshake
// -----------------------------------------------------------------------------

/// Returns `true` when compiled sentinel tables and predicates pass preflight.
pub fn is_sentinels_ready() -> bool {
    sentinels_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for Track 0 bedrock diagnostics.
pub fn sentinels_status() -> &'static str {
    if is_sentinels_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 5.2: Canonical Track 0 Sentinels Module Identity Seal
// -----------------------------------------------------------------------------

/// Canonical identifier for the Track 0 `Tryte5` sentinel ABI bedrock module.
pub const SENTINELS_MODULE_ID: &str = "omnicode.track0.bedrock.sentinels";
