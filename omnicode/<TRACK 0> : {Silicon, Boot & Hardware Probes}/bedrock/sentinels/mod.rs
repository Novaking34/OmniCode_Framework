// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Tryte5 Control & Trap Sentinels (243..255 / 0xF3..0xFF)       | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/bedrock/sentinels/mod.rs                           | || [M.1] FILE      ||
// || | @id            omnicode.track0.bedrock.sentinels                                                                | || [M.2] IDENTITY  ||
// || | @group         track0.bedrock.rust                                                                              | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Silicon ABI Bedrock (Tryte5 Control & Trap Sentinels)                          | || [M.2] LAYER     ||
// || | @archetype     bedrock | tryte5_control_and_trap_abi                                                            | || [M.2] KIND      ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-11-25                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [Z:0] M.4..M.6  ||
// || | @system        OmniCode Tryte5 Control Plane (`243..255` / `0xF3..0xFF` / FaithNet `0xFF` Void Anchor)          | || [M.4] SYSTEM    ||
// || | @role          Pin Compiled 13-Slot SentinelTable, 4 Sub-Bands, O(1) Dispatch & Dual Readers (no_std)           | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP 13-Slot Sentinel ABI)                         | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 no_std pure core | C sentinels.h ABI parity                                | || [M.5] CHASSIS   ||
// || | @scale         O(1) byte-to-sentinel dispatch (`b - 243`); O(13) canonical parity & uniqueness proof            | || [M.5] SCALE     ||
// || | @seams         in: data/abi/sentinels.{toml,tablet} | peers: include/bedrock/sentinels/ | out: lib.rs           | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | || [M.6] INVAR 1   ||
// || |                2. Payload bytes 0..=242 (3^5 = 243) stay disjoint from out-of-band sentinels 243..=255.         | || [M.6] INVAR 2   ||
// || |                3. Byte 255 (0xFF) locks 1:1 to TRIT_NULL_SENTINEL / OMNI_SENTINEL_NULL / T4State::Halt.         | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Isaiah 26:1                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "In that day shall this song be sung in the land of Judah; We have a strong city; salvation                 : || [Z:-1] ANCHOR   ||
// ||   :    will God appoint for walls and bulwarks."                                                                  : || [Z:-1] ANCHOR2  ||
// ||   : @scripture_web Psalms 119:160                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "All of your words are truth. Every one of your righteous ordinances endures forever."                      : || [Z:-1] LIGHT    ||
// ||   : @principle Out-of-band Tryte5 control bytes separate cleanly from payload data and anchor 0xFF null           : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:4629be0fdc41ffdf931a6316:c2fe726145691c97806474cf53567e5aab3995d92cdb7357      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Packing 5 three-way trits into 8-bit bytes fills 0..242 and leaves 13 top slots      : || [Z:-1] HUMAN    ||
// ||   :     (243..255) as hardware circuit-breaker signals that payload text can never spoof or disguise itself as.   : || [Z:-1] HUMAN2   ||
// ||   :   For Systems Programmers & Architects: Pins #[repr(u8)] enums, #[repr(C)] 13-slot POD SentinelTable, O(1)    : || [Z:-1] ENGINE   ||
// ||   :     dispatch matching sentinels.h, and dual .toml/.tablet reader parity in zero-heap #![no_std] core.         : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Dual Reader, Radix Bounds & POD Schema             || [Z:+1] OPENING  ||
// || Chambers: O.1 Docs/Mod | O.2 Imports+Enums | O.3 Radix+Band Consts | O.4 POD Structs | O.5 Model | O.6 Posture      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Module Documentation & Dual Reader Mount | Z=0 MACHINE SURFACE ]---------------------------------------+ || [O.1] Z=0 BOX   ||
/*! Unified `Tryte5` sentinel control plane (`243..=255` / `0xF3..=0xFF`), */                                        // | || [O.1] DOC_M1A   ||
/*! [`crate::sentinels::BandSpec`] partition descriptors, O(1) dispatch, and dual readers. */                        // | || [O.1] DOC_M1B   ||
/*! */                                                                                                               // | || [O.1] DOC_M2    ||
/*! # Examples */                                                                                                    // | || [O.1] DOC_M3    ||
/*! */                                                                                                               // | || [O.1] DOC_M4    ||
/*! ``` */                                                                                                           // | || [O.1] DOC_M5    ||
/*! use omnicode_track0::sentinels::{ */                                                                             // | || [O.1] DOC_M6    ||
/*!     SentinelCode, SentinelTable, T4State, is_recoverable_sentinel, */                                            // | || [O.1] DOC_M7    ||
/*!     is_tryte5_data, sentinel_t4_state, */                                                                        // | || [O.1] DOC_M8    ||
/*! }; */                                                                                                            // | || [O.1] DOC_M9    ||
/*! let table = SentinelTable::canonical(); */                                                                       // | || [O.1] DOC_M10   ||
/*! assert!(table.validate_invariants().is_ok()); */                                                                 // | || [O.1] DOC_M11   ||
/*! assert!(is_tryte5_data(242) && !is_tryte5_data(243)); */                                                         // | || [O.1] DOC_M12   ||
/*! assert_eq!(sentinel_t4_state(0xFF), T4State::Halt); */                                                           // | || [O.1] DOC_M13   ||
/*! assert!(!is_recoverable_sentinel(0xFF)); */                                                                      // | || [O.1] DOC_M14   ||
/*! assert_eq!(table.entry_for_byte(SentinelCode::Proceed.as_byte()).unwrap().byte_dec, 0xF6); */                    // | || [O.1] DOC_M15   ||
/*! ``` */                                                                                                           // | || [O.1] DOC_M16   ||
/** Dual zero-heap `.toml` and `.tablet` sentinel table parser submodule. */                                         // | || [O.1] DOC_RDR   ||
pub mod reader;                                                                                                      // | || [O.1] MOD_RDR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Pure Core Imports & Sentinel Ontology Enums | Z=0 FIREWALL ]-------------------------------------------+ || [O.2] Z=0 BOX   ||
use crate::scan::{FixedStr, ScanError, SourceFormat, SourceOrigin};                                                  // | || [O.2] USE_SCN   ||
/** Balanced ternary quad-state execution verdict (`T4`). */                                                         // | || [O.2] DOC_T4E   ||
#[repr(u8)]                                                                                                          // | || [O.2] T4_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.2] T4_DRV    ||
pub enum T4State {                                                                                                   // | || [O.2] EN_T4     ||
    /** Unrecoverable tripwire or void absence (`NULL:HALT`, `OMNI_T4_HALT`). */                                     // | || [O.2] T4_HD     ||
    Halt = 0,                                                                                                        // | || [O.2] T4_HALT   ||
    /** Active contradiction or invariant breach (`-1:ROLLBACK`, `OMNI_T4_ROLLBACK`). */                             // | || [O.2] T4_RD     ||
    Rollback = 1,                                                                                                    // | || [O.2] T4_ROLL   ||
    /** Neutral pause awaiting review or clock alignment (`0:AWAIT`, `OMNI_T4_AWAIT`). */                            // | || [O.2] T4_AD     ||
    Await = 2,                                                                                                       // | || [O.2] T4_AWAIT  ||
    /** All prerequisites verified forward (`+1:PROCEED`, `OMNI_T4_PROCEED`). */                                     // | || [O.2] T4_PD     ||
    Proceed = 3,                                                                                                     // | || [O.2] T4_PROC   ||
}                                                                                                                    // | || [O.2] EN_T4_END ||
/** Contiguous functional sub-band classification inside `243..=255`. */                                             // | || [O.2] DOC_BND   ||
#[repr(u8)]                                                                                                          // | || [O.2] BN_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.2] BN_DRV    ||
pub enum SentinelBand {                                                                                              // | || [O.2] EN_BND    ||
    /** Bytes `243..=246`: quad-state verdict tokens (`t4_verdicts`). */                                             // | || [O.2] BN_T4D    ||
    T4Verdicts = 0,                                                                                                  // | || [O.2] BN_T4     ||
    /** Byte `247`: typed stream escape preventing `VX02`/UTF-8 collision (`domain_escape`). */                      // | || [O.2] BN_ESCD   ||
    DomainEscape = 1,                                                                                                // | || [O.2] BN_ESC    ||
    /** Bytes `248..=254`: seven silicon/host probe hardware traps (`hardware_traps`). */                            // | || [O.2] BN_TRPD   ||
    HardwareTraps = 2,                                                                                               // | || [O.2] BN_TRAP   ||
    /** Byte `255` (`0xFF`): universal `TritNullSentinel` matching FaithNet (`null_anchor`). */                      // | || [O.2] BN_NULD   ||
    NullAnchor = 3,                                                                                                  // | || [O.2] BN_NULL   ||
}                                                                                                                    // | || [O.2] EN_BND_EN ||
/** All 13 canonical out-of-band `Tryte5` sentinel byte codes (`0xF3..=0xFF`). */                                    // | || [O.2] DOC_SC    ||
#[repr(u8)]                                                                                                          // | || [O.2] SC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.2] SC_DRV    ||
pub enum SentinelCode {                                                                                              // | || [O.2] EN_SC     ||
    /** `243` (`0xF3`) -- Immediate protective halt on unrecoverable breach. */                                      // | || [O.2] SC_F3D    ||
    Halt = 0xF3,                                                                                                     // | || [O.2] SC_F3     ||
    /** `244` (`0xF4`) -- Revert step and repair on active contradiction. */                                         // | || [O.2] SC_F4D    ||
    Rollback = 0xF4,                                                                                                 // | || [O.2] SC_F4     ||
    /** `245` (`0xF5`) -- Neutral pause awaiting review or clock alignment. */                                       // | || [O.2] SC_F5D    ||
    Await = 0xF5,                                                                                                    // | || [O.2] SC_F5     ||
    /** `246` (`0xF6`) -- All prerequisites verified; forward flow cleared. */                                       // | || [O.2] SC_F6D    ||
    Proceed = 0xF6,                                                                                                  // | || [O.2] SC_F6     ||
    /** `247` (`0xF7`) -- Stream prefix guarding `VX02`/UTF-8 boundaries. */                                         // | || [O.2] SC_F7D    ||
    EscapeDomain = 0xF7,                                                                                             // | || [O.2] SC_F7     ||
    /** `248` (`0xF8`) -- MMIO, PCI, UART, or peripheral bus alignment fault. */                                     // | || [O.2] SC_F8D    ||
    TrapBus = 0xF8,                                                                                                  // | || [O.2] SC_F8     ||
    /** `249` (`0xF9`) -- Arena, buffer, ring-queue, or register ceiling breach. */                                  // | || [O.2] SC_F9D    ||
    TrapBounds = 0xF9,                                                                                               // | || [O.2] SC_F9     ||
    /** `250` (`0xFA`) -- Asynchronous hardware IRQ or cooperative yield signal. */                                  // | || [O.2] SC_FAD    ||
    TrapIrqPreempt = 0xFA,                                                                                           // | || [O.2] SC_FA     ||
    /** `251` (`0xFB`) -- FNV-1a checksum, ECC, or wire-sector integrity fault. */                                   // | || [O.2] SC_FBD    ||
    TrapParityCrc = 0xFB,                                                                                            // | || [O.2] SC_FB     ||
    /** `252` (`0xFC`) -- Monotonic `clock` (`@[-6]`) stall or infinite loop trip. */                                // | || [O.2] SC_FCD    ||
    TrapWatchdog = 0xFC,                                                                                             // | || [O.2] SC_FC     ||
    /** `253` (`0xFD`) -- Battery critical, thermal ceiling, or power throttle. */                                   // | || [O.2] SC_FDD    ||
    TrapThermalPower = 0xFD,                                                                                         // | || [O.2] SC_FD     ||
    /** `254` (`0xFE`) -- Reserved hardware trap slot preventing ad-hoc magic bytes. */                              // | || [O.2] SC_FED    ||
    TrapReserved = 0xFE,                                                                                             // | || [O.2] SC_FE     ||
    /** `255` (`0xFF`) -- Universal Void/NULL locked 1:1 to FaithNet `0xFF`. */                                      // | || [O.2] SC_FFD    ||
    TritNullSentinel = 0xFF,                                                                                         // | || [O.2] SC_FF     ||
}                                                                                                                    // | || [O.2] EN_SC_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Tryte5 Radix, Partition & C-Header Band Bounds Constants | Z=0 BOUNDS ]--------------------------------+ || [O.3] Z=0 BOX   ||
/** Number of balanced trits packed into one byte under `Tryte5` (`3^5 = 243`). */                                   // | || [O.3] DOC_TRITS ||
pub const TRITS_PER_TRYTE: u8 = 5;                                                                                   // | || [O.3] TRITS     ||
/** Total payload states represented by one `Tryte5` (`3^5 = 243`). */                                               // | || [O.3] DOC_RADIX ||
pub const RADIX_STATES: u16 = 243;                                                                                   // | || [O.3] RADIX     ||
/** Minimum signed balanced integer value of `5` trits (`-121`). */                                                  // | || [O.3] DOC_SMIN  ||
pub const SIGNED_MIN: i16 = -121;                                                                                    // | || [O.3] SMIN      ||
/** Maximum signed balanced integer value of `5` trits (`+121`). */                                                  // | || [O.3] DOC_SMAX  ||
pub const SIGNED_MAX: i16 = 121;                                                                                     // | || [O.3] SMAX      ||
/** Lowest byte encoding valid `Tryte5` payload data (`0x00`). */                                                    // | || [O.3] DOC_DMIN  ||
pub const DATA_BYTE_MIN: u8 = 0;                                                                                     // | || [O.3] DMIN      ||
/** Highest byte encoding valid `Tryte5` payload data (`242` / `0xF2`). */                                           // | || [O.3] DOC_DMAX  ||
pub const DATA_BYTE_MAX: u8 = 242;                                                                                   // | || [O.3] DMAX      ||
/** Lowest reserved sentinel control byte (`243` / `0xF3`). */                                                       // | || [O.3] DOC_SMN   ||
pub const SENTINEL_BYTE_MIN: u8 = 243;                                                                               // | || [O.3] S_MIN     ||
/** Highest reserved sentinel control byte (`255` / `0xFF`, `TritNullSentinel`). */                                  // | || [O.3] DOC_SMX   ||
pub const SENTINEL_BYTE_MAX: u8 = 255;                                                                               // | || [O.3] S_MAX     ||
/** Exact count of contiguous non-ternary control/trap bytes (`243..=255`). */                                       // | || [O.3] DOC_SCNT  ||
pub const SENTINEL_COUNT: usize = 13;                                                                                // | || [O.3] S_CNT     ||
/** Exact count of contiguous sentinel sub-bands (`t4`, `escape`, `traps`, `null`). */                               // | || [O.3] DOC_BCNT  ||
pub const BAND_COUNT: usize = 4;                                                                                     // | || [O.3] B_CNT     ||
/** Universal `0xFF` NULL/Void sentinel matched 1:1 to FaithNet `TritNullSentinel`. */                               // | || [O.3] DOC_FNULL ||
pub const FAITHNET_NULL_BYTE: u8 = 0xFF;                                                                             // | || [O.3] FN_NULL   ||
/** Balanced trits needed for lossless binary-byte bridge (`3^6 = 729 > 256`). */                                    // | || [O.3] DOC_BRTR  ||
pub const BINARY_BRIDGE_TRITS: u8 = 6;                                                                               // | || [O.3] BR_TRIT   ||
/** Radix states in the 6-trit lossless binary bridge (`3^6 = 729`). */                                              // | || [O.3] DOC_BRST  ||
pub const BINARY_BRIDGE_STATES: u16 = 729;                                                                           // | || [O.3] BR_STAT   ||
/** Fixed capacity (`24` B) for sentinel symbolic identifier (`OMNI_SENTINEL_SYMBOL_CAP`). */                        // | || [O.3] DOC_SYMC  ||
pub const SENTINEL_SYMBOL_CAP: usize = 24;                                                                           // | || [O.3] SYM_CAP   ||
/** Fixed capacity (`32` B) for sentinel C macro identifier (`OMNI_SENTINEL_MACRO_CAP`). */                          // | || [O.3] DOC_MACC  ||
pub const SENTINEL_MACRO_CAP: usize = 32;                                                                            // | || [O.3] MAC_CAP   ||
/** First byte of `T4Verdicts` sub-band (`243` / `OMNI_BAND_T4_MIN`). */                                             // | || [O.3] DOC_BT40  ||
pub const BAND_T4_MIN: u8 = 243;                                                                                     // | || [O.3] BT4_MIN   ||
/** Last byte of `T4Verdicts` sub-band (`246` / `OMNI_BAND_T4_MAX`). */                                              // | || [O.3] DOC_BT41  ||
pub const BAND_T4_MAX: u8 = 246;                                                                                     // | || [O.3] BT4_MAX   ||
/** Slot count inside `T4Verdicts` sub-band (`4` / `OMNI_BAND_T4_COUNT`). */                                         // | || [O.3] DOC_BT4C  ||
pub const BAND_T4_COUNT: u8 = 4;                                                                                     // | || [O.3] BT4_CNT   ||
/** Byte assigned to `DomainEscape` sub-band (`247` / `OMNI_BAND_ESCAPE_BYTE`). */                                   // | || [O.3] DOC_BESC  ||
pub const BAND_ESCAPE_BYTE: u8 = 247;                                                                                // | || [O.3] BESC_BYT  ||
/** Slot count inside `DomainEscape` sub-band (`1` / `OMNI_BAND_ESCAPE_COUNT`). */                                   // | || [O.3] DOC_BESCC ||
pub const BAND_ESCAPE_COUNT: u8 = 1;                                                                                 // | || [O.3] BESC_CNT  ||
/** First byte of `HardwareTraps` sub-band (`248` / `OMNI_BAND_TRAPS_MIN`). */                                       // | || [O.3] DOC_BTR0  ||
pub const BAND_TRAPS_MIN: u8 = 248;                                                                                  // | || [O.3] BTR_MIN   ||
/** Last byte of `HardwareTraps` sub-band (`254` / `OMNI_BAND_TRAPS_MAX`). */                                        // | || [O.3] DOC_BTR1  ||
pub const BAND_TRAPS_MAX: u8 = 254;                                                                                  // | || [O.3] BTR_MAX   ||
/** Slot count inside `HardwareTraps` sub-band (`7` / `OMNI_BAND_TRAPS_COUNT`). */                                   // | || [O.3] DOC_BTRC  ||
pub const BAND_TRAPS_COUNT: u8 = 7;                                                                                  // | || [O.3] BTR_CNT   ||
/** Byte assigned to universal FaithNet NULL sub-band (`255` / `OMNI_BAND_NULL_BYTE`). */                            // | || [O.3] DOC_BNUL  ||
pub const BAND_NULL_BYTE: u8 = 255;                                                                                  // | || [O.3] BNUL_BYT  ||
/** Slot count inside universal NULL anchor sub-band (`1` / `OMNI_BAND_NULL_COUNT`). */                              // | || [O.3] DOC_BNULC ||
pub const BAND_NULL_COUNT: u8 = 1;                                                                                   // | || [O.3] BNUL_CNT  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: Zero-Heap POD BandSpec, SentinelSpec, SentinelTable & SentinelTrace | Z=0 SURFACE ]--------------------+ || [O.4] Z=0 BOX   ||
/** Declarative sub-band partition inside `243..=255`. */                                                            // | || [O.4] DOC_BSPEC ||
#[repr(C)]                                                                                                           // | || [O.4] BS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] BS_DRV    ||
pub struct BandSpec {                                                                                                // | || [O.4] ST_BSPEC  ||
    /** Logical band classification. */                                                                              // | || [O.4] BS_BNDD   ||
    pub band: SentinelBand,                                                                                          // | || [O.4] BS_BND    ||
    /** Inclusive starting byte (`243..=255`). */                                                                    // | || [O.4] BS_MIND   ||
    pub byte_min: u8,                                                                                                // | || [O.4] BS_MIN    ||
    /** Inclusive ending byte (`243..=255`). */                                                                      // | || [O.4] BS_MAXD   ||
    pub byte_max: u8,                                                                                                // | || [O.4] BS_MAX    ||
    /** Slot count enclosed by `[byte_min, byte_max]`. */                                                            // | || [O.4] BS_CNTD   ||
    pub slot_count: u8,                                                                                              // | || [O.4] BS_CNT    ||
}                                                                                                                    // | || [O.4] ST_BS_END ||
/** Complete fixed-size specification record for one `Tryte5` sentinel slot. */                                      // | || [O.4] DOC_SSPEC ||
#[repr(C)]                                                                                                           // | || [O.4] SS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] SS_DRV    ||
pub struct SentinelSpec {                                                                                            // | || [O.4] ST_SSPEC  ||
    /** Raw byte code (`243..=255`). */                                                                              // | || [O.4] SS_DECD   ||
    pub byte_dec: u8,                                                                                                // | || [O.4] SS_DEC    ||
    /** Owning functional sub-band. */                                                                               // | || [O.4] SS_BNDD   ||
    pub band: SentinelBand,                                                                                          // | || [O.4] SS_BND    ||
    /** Symbolic OmniCode/Rust identifier (`"HALT"`, `"TRAP_BUS"`, etc.). */                                         // | || [O.4] SS_SYMD   ||
    pub symbol: FixedStr<SENTINEL_SYMBOL_CAP>,                                                                       // | || [O.4] SS_SYM    ||
    /** Exact C/C++ macro identifier (`"OMNI_SENTINEL_HALT"`, etc.). */                                              // | || [O.4] SS_MACD   ||
    pub c_macro: FixedStr<SENTINEL_MACRO_CAP>,                                                                       // | || [O.4] SS_MAC    ||
    /** Associated `T4` judgment state. */                                                                           // | || [O.4] SS_T4D    ||
    pub t4_state: T4State,                                                                                           // | || [O.4] SS_T4     ||
    /** Whether runtime DAR can recover/rollback cleanly without halting. */                                         // | || [O.4] SS_RECD   ||
    pub recoverable: bool,                                                                                           // | || [O.4] SS_REC    ||
}                                                                                                                    // | || [O.4] ST_SS_END ||
/** Complete 13-slot `Tryte5` sentinel contract shared across `.toml`, `.tablet`, and Track 0. */                    // | || [O.4] DOC_STBL  ||
#[repr(C)]                                                                                                           // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub struct SentinelTable {                                                                                           // | || [O.4] ST_STBL   ||
    /** Balanced trits packed per `Tryte5` byte (`5`). */                                                            // | || [O.4] ST_TRD    ||
    pub trits_per_tryte: u8,                                                                                         // | || [O.4] ST_TRIT   ||
    /** Data radix states (`243`). */                                                                                // | || [O.4] ST_RDD    ||
    pub radix_states: u16,                                                                                           // | || [O.4] ST_RAD    ||
    /** Lowest data payload byte (`0`). */                                                                           // | || [O.4] ST_DMND   ||
    pub data_byte_min: u8,                                                                                           // | || [O.4] ST_DMIN   ||
    /** Highest data payload byte (`242`). */                                                                        // | || [O.4] ST_DMXD   ||
    pub data_byte_max: u8,                                                                                           // | || [O.4] ST_DMAX   ||
    /** Lowest sentinel control byte (`243`). */                                                                     // | || [O.4] ST_SMND   ||
    pub sentinel_byte_min: u8,                                                                                       // | || [O.4] ST_SMIN   ||
    /** Highest sentinel control byte (`255`). */                                                                    // | || [O.4] ST_SMXD   ||
    pub sentinel_byte_max: u8,                                                                                       // | || [O.4] ST_SMAX   ||
    /** Lossless binary bridge trits per octet (`6`). */                                                             // | || [O.4] ST_BTD    ||
    pub binary_bridge_trits: u8,                                                                                     // | || [O.4] ST_BTR    ||
    /** Lossless binary bridge radix states (`729`). */                                                              // | || [O.4] ST_BSD    ||
    pub binary_bridge_states: u16,                                                                                   // | || [O.4] ST_BST    ||
    /** Contiguous four-band partition table. */                                                                     // | || [O.4] ST_BND    ||
    pub bands: [BandSpec; BAND_COUNT],                                                                               // | || [O.4] ST_BNDS   ||
    /** Contiguous `13` sentinel entries ordered `243..=255`. */                                                     // | || [O.4] ST_END    ||
    pub entries: [SentinelSpec; SENTINEL_COUNT],                                                                     // | || [O.4] ST_ENTS   ||
}                                                                                                                    // | || [O.4] ST_TB_END ||
/** Zero-heap provenance trace recording *where* every sentinel record loaded. */                                    // | || [O.4] DOC_STR   ||
#[repr(C)]                                                                                                           // | || [O.4] SR_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] SR_DRV    ||
pub struct SentinelTrace {                                                                                           // | || [O.4] ST_STR    ||
    /** Format parsed (`Toml` or `Tablet`). */                                                                       // | || [O.4] SR_FMTD   ||
    pub format: SourceFormat,                                                                                        // | || [O.4] SR_FMT    ||
    /** Total source lines scanned across the input buffer. */                                                       // | || [O.4] SR_LND    ||
    pub lines_scanned: u16,                                                                                          // | || [O.4] SR_LNS    ||
    /** Provenance span for `[tryte5]` / `ROOM 2.2` radix metadata. */                                               // | || [O.4] SR_HDRD   ||
    pub header_origin: SourceOrigin,                                                                                 // | || [O.4] SR_HDR    ||
    /** Provenance spans for all `4` `[[bands]]` / `ROOM 2.3` rows. */                                               // | || [O.4] SR_BNDD   ||
    pub band_origins: [SourceOrigin; BAND_COUNT],                                                                    // | || [O.4] SR_BND    ||
    /** Provenance spans for all `13` sentinel rows (`243..=255`). */                                                // | || [O.4] SR_ENTD   ||
    pub entry_origins: [SourceOrigin; SENTINEL_COUNT],                                                               // | || [O.4] SR_ENT    ||
}                                                                                                                    // | || [O.4] ST_SR_END ||
impl SentinelTrace {                                                                                                 // | || [O.4] IMPL_STR  ||
    /** Initializes an empty zeroed trace stamped with `format`. */                                                  // | || [O.4] STR_EDOC  ||
    #[must_use]                                                                                                      // | || [O.4] STR_EMU   ||
    pub const fn empty(format: SourceFormat) -> Self {                                                               // | || [O.4] STR_EMP   ||
        Self {                                                                                                       // | || [O.4] STR_BD1   ||
            format,                                                                                                  // | || [O.4] STR_BD2   ||
            lines_scanned: 0,                                                                                        // | || [O.4] STR_BD3   ||
            header_origin: SourceOrigin::empty(format),                                                              // | || [O.4] STR_BD4   ||
            band_origins: [SourceOrigin::empty(format); BAND_COUNT],                                                 // | || [O.4] STR_BD5   ||
            entry_origins: [SourceOrigin::empty(format); SENTINEL_COUNT],                                            // | || [O.4] STR_BD6   ||
        }                                                                                                            // | || [O.4] STR_BDE   ||
    }                                                                                                                // | || [O.4] STR_EMPE  ||
}                                                                                                                    // | || [O.4] END_ISTR  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: 0..242 holds Tryte5 data, leaving 243..255 as clean warning lights above any payload.  : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero-heap #[repr(C)] ABI PODs + sub-band bounds lock C header parity.   : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture no_std=true|zero_deps=true|zero_heap=true|zero_unsafe=true                                    : || [O.6] PROMISE   ||
// ||   : Radix bounds, enum discriminants, and #[repr(C)] PODs anchored cleanly; entering Block 3 sentinel dispatch.   : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [EXEC] SYNTYNE | BODY --> AUDIT | Dispatch, Canonical Table & Invariants                      || [Z:+1] BODY     ||
// || Org Map: [B.0] Index | [B.1] O(1) Predicates & Codecs | [B.2] Canonical Table | [B.3] Invariant Verifier            || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart & Operational Sentinels Cogs | Z=0 NAVIGATION MAP ]---------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]   O(1) Tryte5 Partition Predicates, Enum Decoders & Recoverability Dispatch                    | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> Compiled Canonical 13-Slot SentinelTable & O(1) Slot Lookup                                  | || [B.0] COG_2     ||
// || | - [B.3] (Circle)   Full Contiguity, Band Sum, Uniqueness & 0xFF Halt/Macro Invariant Prover                     | || [B.0] COG_3     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: {Square} O(1) Partition Predicates, T4/Band Codecs & Dispatch | Z=0 COGS ]-----------------------------+ || [B.1] Z=0 BOX   ||
impl T4State {                                                                                                       // | || [B.1] IMPL_T4   ||
    /** Parses a canonical `T4` token such as `"NULL:HALT"` or `"+1:PROCEED"`. */                                    // | || [B.1] T4_FDOC   ||
    #[must_use]                                                                                                      // | || [B.1] T4_FMU    ||
    pub fn from_token(token: &str) -> Option<Self> {                                                                 // | || [B.1] T4_FROM   ||
        match token.trim() {                                                                                         // | || [B.1] T4_MAT    ||
            "NULL:HALT" => Some(Self::Halt),                                                                         // | || [B.1] T4_M0     ||
            "-1:ROLLBACK" => Some(Self::Rollback),                                                                   // | || [B.1] T4_M1     ||
            "0:AWAIT" => Some(Self::Await),                                                                          // | || [B.1] T4_M2     ||
            "+1:PROCEED" => Some(Self::Proceed),                                                                     // | || [B.1] T4_M3     ||
            _ => None,                                                                                               // | || [B.1] T4_MD     ||
        }                                                                                                            // | || [B.1] T4_MEND   ||
    }                                                                                                                // | || [B.1] T4_FRME   ||
    /** Returns the canonical ASCII verdict string (`"+1:PROCEED"`, etc.). */                                        // | || [B.1] T4_ADOC   ||
    #[must_use]                                                                                                      // | || [B.1] T4_AMU    ||
    pub const fn as_token(self) -> &'static str {                                                                    // | || [B.1] T4_AS     ||
        match self {                                                                                                 // | || [B.1] T4_AM     ||
            Self::Halt => "NULL:HALT",                                                                               // | || [B.1] T4_A0     ||
            Self::Rollback => "-1:ROLLBACK",                                                                         // | || [B.1] T4_A1     ||
            Self::Await => "0:AWAIT",                                                                                // | || [B.1] T4_A2     ||
            Self::Proceed => "+1:PROCEED",                                                                           // | || [B.1] T4_A3     ||
        }                                                                                                            // | || [B.1] T4_AME    ||
    }                                                                                                                // | || [B.1] T4_ASE    ||
}                                                                                                                    // | || [B.1] END_T4    ||
impl SentinelBand {                                                                                                  // | || [B.1] IMPL_BN   ||
    /** Parses a schema band identifier (`"t4_verdicts"`, `"domain_escape"`, etc.). */                               // | || [B.1] BN_IDDOC  ||
    #[must_use]                                                                                                      // | || [B.1] BN_IDMU   ||
    pub fn from_id(id: &str) -> Option<Self> {                                                                       // | || [B.1] BN_FRID   ||
        match id.trim() {                                                                                            // | || [B.1] BN_MAT    ||
            "t4_verdicts" => Some(Self::T4Verdicts),                                                                 // | || [B.1] BN_M0     ||
            "domain_escape" => Some(Self::DomainEscape),                                                             // | || [B.1] BN_M1     ||
            "hardware_traps" => Some(Self::HardwareTraps),                                                           // | || [B.1] BN_M2     ||
            "null_anchor" => Some(Self::NullAnchor),                                                                 // | || [B.1] BN_M3     ||
            _ => None,                                                                                               // | || [B.1] BN_MD     ||
        }                                                                                                            // | || [B.1] BN_ME     ||
    }                                                                                                                // | || [B.1] BN_FRIDE  ||
    /** Maps a Room index in `BLOCK 3` of `sentinels.tablet` (`3.1..3.4`) to band. */                                // | || [B.1] BN_RMDOC  ||
    #[must_use]                                                                                                      // | || [B.1] BN_RMMU   ||
    pub const fn from_body_room(room_minor: u8) -> Option<Self> {                                                    // | || [B.1] BN_FRRM   ||
        match room_minor {                                                                                           // | || [B.1] BN_RMAT   ||
            1 => Some(Self::T4Verdicts),                                                                             // | || [B.1] BN_R1     ||
            2 => Some(Self::DomainEscape),                                                                           // | || [B.1] BN_R2     ||
            3 => Some(Self::HardwareTraps),                                                                          // | || [B.1] BN_R3     ||
            4 => Some(Self::NullAnchor),                                                                             // | || [B.1] BN_R4     ||
            _ => None,                                                                                               // | || [B.1] BN_RD     ||
        }                                                                                                            // | || [B.1] BN_RME    ||
    }                                                                                                                // | || [B.1] BN_FRRME  ||
    /** Maps a raw sentinel byte (`243..=255`) to its owning sub-band in O(1). */                                    // | || [B.1] BN_BYTD   ||
    #[must_use]                                                                                                      // | || [B.1] BN_BYTMU  ||
    pub const fn for_byte(b: u8) -> Option<Self> {                                                                   // | || [B.1] BN_FBYT   ||
        match b {                                                                                                    // | || [B.1] BN_BMAT   ||
            BAND_T4_MIN..=BAND_T4_MAX => Some(Self::T4Verdicts),                                                     // | || [B.1] BN_B0     ||
            BAND_ESCAPE_BYTE => Some(Self::DomainEscape),                                                            // | || [B.1] BN_B1     ||
            BAND_TRAPS_MIN..=BAND_TRAPS_MAX => Some(Self::HardwareTraps),                                            // | || [B.1] BN_B2     ||
            BAND_NULL_BYTE => Some(Self::NullAnchor),                                                                // | || [B.1] BN_B3     ||
            _ => None,                                                                                               // | || [B.1] BN_BD     ||
        }                                                                                                            // | || [B.1] BN_BME    ||
    }                                                                                                                // | || [B.1] BN_FBYTE  ||
    /** Returns the canonical snake-case band identifier matching `.toml`. */                                        // | || [B.1] BN_ASDOC  ||
    #[must_use]                                                                                                      // | || [B.1] BN_ASMU   ||
    pub const fn as_id(self) -> &'static str {                                                                       // | || [B.1] BN_AS     ||
        match self {                                                                                                 // | || [B.1] BN_ASMAT  ||
            Self::T4Verdicts => "t4_verdicts",                                                                       // | || [B.1] BN_AS0    ||
            Self::DomainEscape => "domain_escape",                                                                   // | || [B.1] BN_AS1    ||
            Self::HardwareTraps => "hardware_traps",                                                                 // | || [B.1] BN_AS2    ||
            Self::NullAnchor => "null_anchor",                                                                       // | || [B.1] BN_AS3    ||
        }                                                                                                            // | || [B.1] BN_ASME   ||
    }                                                                                                                // | || [B.1] BN_ASE    ||
}                                                                                                                    // | || [B.1] END_BN    ||
impl SentinelCode {                                                                                                  // | || [B.1] IMPL_SC   ||
    /** Decodes a raw byte into a [`SentinelCode`] if inside `243..=255`. */                                         // | || [B.1] SC_FBDOC  ||
    #[must_use]                                                                                                      // | || [B.1] SC_FBMU   ||
    pub const fn from_byte(b: u8) -> Option<Self> {                                                                  // | || [B.1] SC_FROM   ||
        match b {                                                                                                    // | || [B.1] SC_MAT    ||
            0xF3 => Some(Self::Halt),                                                                                // | || [B.1] SC_M3     ||
            0xF4 => Some(Self::Rollback),                                                                            // | || [B.1] SC_M4     ||
            0xF5 => Some(Self::Await),                                                                               // | || [B.1] SC_M5     ||
            0xF6 => Some(Self::Proceed),                                                                             // | || [B.1] SC_M6     ||
            0xF7 => Some(Self::EscapeDomain),                                                                        // | || [B.1] SC_M7     ||
            0xF8 => Some(Self::TrapBus),                                                                             // | || [B.1] SC_M8     ||
            0xF9 => Some(Self::TrapBounds),                                                                          // | || [B.1] SC_M9     ||
            0xFA => Some(Self::TrapIrqPreempt),                                                                      // | || [B.1] SC_MA     ||
            0xFB => Some(Self::TrapParityCrc),                                                                       // | || [B.1] SC_MB     ||
            0xFC => Some(Self::TrapWatchdog),                                                                        // | || [B.1] SC_MC     ||
            0xFD => Some(Self::TrapThermalPower),                                                                    // | || [B.1] SC_MD     ||
            0xFE => Some(Self::TrapReserved),                                                                        // | || [B.1] SC_ME     ||
            0xFF => Some(Self::TritNullSentinel),                                                                    // | || [B.1] SC_MF     ||
            _ => None,                                                                                               // | || [B.1] SC_MDEF   ||
        }                                                                                                            // | || [B.1] SC_MEND   ||
    }                                                                                                                // | || [B.1] SC_FROME  ||
    /** Returns the raw `u8` byte value (`243..=255`). */                                                            // | || [B.1] SC_ABDOC  ||
    #[must_use]                                                                                                      // | || [B.1] SC_ABMU   ||
    pub const fn as_byte(self) -> u8 { self as u8 }                                                                  // | || [B.1] SC_AB     ||
    /** Returns the owning [`SentinelBand`] for this sentinel code in O(1). */                                       // | || [B.1] SC_BNDOC  ||
    #[must_use]                                                                                                      // | || [B.1] SC_BNMU   ||
    pub const fn band(self) -> SentinelBand {                                                                        // | || [B.1] SC_BN     ||
        match self {                                                                                                 // | || [B.1] SC_BMAT   ||
            Self::Halt | Self::Rollback | Self::Await | Self::Proceed => SentinelBand::T4Verdicts,                   // | || [B.1] SC_B0     ||
            Self::EscapeDomain => SentinelBand::DomainEscape,                                                        // | || [B.1] SC_B1     ||
            Self::TritNullSentinel => SentinelBand::NullAnchor,                                                      // | || [B.1] SC_B3     ||
            _ => SentinelBand::HardwareTraps,                                                                        // | || [B.1] SC_B2     ||
        }                                                                                                            // | || [B.1] SC_BME    ||
    }                                                                                                                // | || [B.1] SC_BNE    ||
    /** Maps this sentinel code to its associated [`T4State`] matching `omni_sentinel_t4_state`. */                  // | || [B.1] SC_T4DOC  ||
    #[must_use]                                                                                                      // | || [B.1] SC_T4MU   ||
    pub const fn t4_state(self) -> T4State {                                                                         // | || [B.1] SC_T4     ||
        match self {                                                                                                 // | || [B.1] SC_T4MAT  ||
            Self::Halt | Self::TrapWatchdog | Self::TritNullSentinel => T4State::Halt,                               // | || [B.1] SC_T4H    ||
            Self::Rollback                                                                                           // | || [B.1] SC_T4R1   ||
            | Self::TrapBus                                                                                          // | || [B.1] SC_T4R2   ||
            | Self::TrapBounds                                                                                       // | || [B.1] SC_T4R3   ||
            | Self::TrapParityCrc => T4State::Rollback,                                                              // | || [B.1] SC_T4R4   ||
            Self::Await                                                                                              // | || [B.1] SC_T4A1   ||
            | Self::EscapeDomain                                                                                     // | || [B.1] SC_T4A2   ||
            | Self::TrapIrqPreempt                                                                                   // | || [B.1] SC_T4A3   ||
            | Self::TrapThermalPower                                                                                 // | || [B.1] SC_T4A4   ||
            | Self::TrapReserved => T4State::Await,                                                                  // | || [B.1] SC_T4A5   ||
            Self::Proceed => T4State::Proceed,                                                                       // | || [B.1] SC_T4P    ||
        }                                                                                                            // | || [B.1] SC_T4ME   ||
    }                                                                                                                // | || [B.1] SC_T4E    ||
    /** Returns `true` when this sentinel admits recovery/rollback without hard `HALT`. */                           // | || [B.1] SC_RCDOC  ||
    #[must_use]                                                                                                      // | || [B.1] SC_RCMU   ||
    pub const fn is_recoverable(self) -> bool {                                                                      // | || [B.1] SC_RC     ||
        !matches!(self, Self::Halt | Self::TrapWatchdog | Self::TritNullSentinel)                                    // | || [B.1] SC_RCB    ||
    }                                                                                                                // | || [B.1] SC_RCE    ||
}                                                                                                                    // | || [B.1] END_SC    ||
/** Returns `true` when `b` carries valid packed `Tryte5` data (`0..=242`). */                                       // | || [B.1] DOC_DATA  ||
#[must_use]                                                                                                          // | || [B.1] MU_DATA   ||
pub const fn is_data_byte(b: u8) -> bool { b <= DATA_BYTE_MAX }                                                      // | || [B.1] FN_DATA   ||
/** C-header parity alias for [`is_data_byte`] matching `omni_is_tryte5_data`. */                                    // | || [B.1] DOC_TRY5  ||
#[must_use]                                                                                                          // | || [B.1] MU_TRY5   ||
pub const fn is_tryte5_data(b: u8) -> bool { is_data_byte(b) }                                                       // | || [B.1] FN_TRY5   ||
/** Returns `true` when `b` belongs to the out-of-band sentinel plane (`243..=255`). */                              // | || [B.1] DOC_SENT  ||
#[must_use]                                                                                                          // | || [B.1] MU_SENT   ||
pub const fn is_sentinel_byte(b: u8) -> bool { b >= SENTINEL_BYTE_MIN }                                              // | || [B.1] FN_SENT   ||
/** Returns `true` when `b` admits recovery/rollback matching `omni_sentinel_is_recoverable`. */                     // | || [B.1] DOC_RECF  ||
#[must_use]                                                                                                          // | || [B.1] MU_RECF   ||
pub const fn is_recoverable_sentinel(b: u8) -> bool {                                                                // | || [B.1] FN_RECF   ||
    match SentinelCode::from_byte(b) {                                                                               // | || [B.1] RECF_M    ||
        Some(code) => code.is_recoverable(),                                                                         // | || [B.1] RECF_S    ||
        None => false,                                                                                               // | || [B.1] RECF_N    ||
    }                                                                                                                // | || [B.1] RECF_E    ||
}                                                                                                                    // | || [B.1] FN_RECFE  ||
/** Maps sentinel byte `b` (`243..=255`) to its `T4State` in O(1), or `Halt` on payload bytes. */                    // | || [B.1] DOC_ST4F  ||
#[must_use]                                                                                                          // | || [B.1] MU_ST4F   ||
pub const fn sentinel_t4_state(b: u8) -> T4State {                                                                   // | || [B.1] FN_ST4F   ||
    match SentinelCode::from_byte(b) {                                                                               // | || [B.1] ST4F_M    ||
        Some(code) => code.t4_state(),                                                                               // | || [B.1] ST4F_S    ||
        None => T4State::Halt,                                                                                       // | || [B.1] ST4F_N    ||
    }                                                                                                                // | || [B.1] ST4F_E    ||
}                                                                                                                    // | || [B.1] FN_ST4FE  ||
/** Maps byte `b` to its owning [`SentinelBand`] in O(1), or `None` on payload bytes `0..=242`. */                   // | || [B.1] DOC_SBNF  ||
#[must_use]                                                                                                          // | || [B.1] MU_SBNF   ||
pub const fn sentinel_band_for_byte(b: u8) -> Option<SentinelBand> { SentinelBand::for_byte(b) }                     // | || [B.1] FN_SBNF   ||
const fn entry(                                                                                                      // | || [B.1] FN_ENT    ||
    byte_dec: u8,                                                                                                    // | || [B.1] ENT_P1    ||
    band: SentinelBand,                                                                                              // | || [B.1] ENT_P2    ||
    symbol: &str,                                                                                                    // | || [B.1] ENT_P3    ||
    c_macro: &str,                                                                                                   // | || [B.1] ENT_P4    ||
    t4_state: T4State,                                                                                               // | || [B.1] ENT_P5    ||
    recoverable: bool,                                                                                               // | || [B.1] ENT_P6    ||
) -> SentinelSpec {                                                                                                  // | || [B.1] ENT_RET   ||
    SentinelSpec {                                                                                                   // | || [B.1] ENT_BD1   ||
        byte_dec,                                                                                                    // | || [B.1] ENT_BD2   ||
        band,                                                                                                        // | || [B.1] ENT_BD3   ||
        symbol: FixedStr::from_str_trunc(symbol),                                                                    // | || [B.1] ENT_BD4   ||
        c_macro: FixedStr::from_str_trunc(c_macro),                                                                  // | || [B.1] ENT_BD5   ||
        t4_state,                                                                                                    // | || [B.1] ENT_BD6   ||
        recoverable,                                                                                                 // | || [B.1] ENT_BD7   ||
    }                                                                                                                // | || [B.1] ENT_BDE   ||
}                                                                                                                    // | || [B.1] FN_ENTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: <Triangle> Compiled Canonical 13-Slot SentinelTable & O(1) Slot Lookup | Z=0 COGS ]--------------------+ || [B.2] Z=0 BOX   ||
impl SentinelTable {                                                                                                 // | || [B.2] IMPL_TB1  ||
    /** Returns the empty zeroed placeholder used only by incremental parsers. */                                    // | || [B.2] EZ_DOC    ||
    #[must_use]                                                                                                      // | || [B.2] EZ_MU     ||
    pub const fn empty_zeroed() -> Self {                                                                            // | || [B.2] FN_EZ     ||
        let zero_band = BandSpec {                                                                                   // | || [B.2] EZ_BND    ||
            band: SentinelBand::T4Verdicts, byte_min: 0, byte_max: 0, slot_count: 0,                                 // | || [B.2] EZ_BND2   ||
        };                                                                                                           // | || [B.2] EZ_BNDE   ||
        let zero_entry = SentinelSpec {                                                                              // | || [B.2] EZ_ENT    ||
            byte_dec: 0, band: SentinelBand::T4Verdicts, symbol: FixedStr::empty(),                                  // | || [B.2] EZ_ENT1   ||
            c_macro: FixedStr::empty(), t4_state: T4State::Halt, recoverable: false,                                 // | || [B.2] EZ_ENT2   ||
        };                                                                                                           // | || [B.2] EZ_ENTE   ||
        Self {                                                                                                       // | || [B.2] EZ_SLF    ||
            trits_per_tryte: 0, radix_states: 0, data_byte_min: 0, data_byte_max: 0,                                 // | || [B.2] EZ_F1     ||
            sentinel_byte_min: 0, sentinel_byte_max: 0,                                                              // | || [B.2] EZ_F2A    ||
            binary_bridge_trits: 0, binary_bridge_states: 0,                                                         // | || [B.2] EZ_F2B    ||
            bands: [zero_band; BAND_COUNT], entries: [zero_entry; SENTINEL_COUNT],                                   // | || [B.2] EZ_F3     ||
        }                                                                                                            // | || [B.2] EZ_SLFE   ||
    }                                                                                                                // | || [B.2] FN_EZE    ||
    /** Returns the compile-time pinned canonical 13-slot `Tryte5` sentinel table. */                                // | || [B.2] CN_DOC    ||
    #[must_use]                                                                                                      // | || [B.2] CN_MU     ||
    pub const fn canonical() -> Self {                                                                               // | || [B.2] FN_CN     ||
        Self {                                                                                                       // | || [B.2] CN_SLF    ||
            trits_per_tryte: TRITS_PER_TRYTE,                                                                        // | || [B.2] CN_TRIT   ||
            radix_states: RADIX_STATES,                                                                              // | || [B.2] CN_RAD    ||
            data_byte_min: DATA_BYTE_MIN,                                                                            // | || [B.2] CN_DMIN   ||
            data_byte_max: DATA_BYTE_MAX,                                                                            // | || [B.2] CN_DMAX   ||
            sentinel_byte_min: SENTINEL_BYTE_MIN,                                                                    // | || [B.2] CN_SMIN   ||
            sentinel_byte_max: SENTINEL_BYTE_MAX,                                                                    // | || [B.2] CN_SMAX   ||
            binary_bridge_trits: BINARY_BRIDGE_TRITS,                                                                // | || [B.2] CN_BRTR   ||
            binary_bridge_states: BINARY_BRIDGE_STATES,                                                              // | || [B.2] CN_BRST   ||
            bands: [                                                                                                 // | || [B.2] CN_BNDS   ||
                BandSpec {                                                                                           // | || [B.2] CN_B0     ||
                    band: SentinelBand::T4Verdicts, byte_min: BAND_T4_MIN,                                           // | || [B.2] CN_B0A    ||
                    byte_max: BAND_T4_MAX, slot_count: BAND_T4_COUNT,                                                // | || [B.2] CN_B0B    ||
                },                                                                                                   // | || [B.2] CN_B0E    ||
                BandSpec {                                                                                           // | || [B.2] CN_B1     ||
                    band: SentinelBand::DomainEscape, byte_min: BAND_ESCAPE_BYTE,                                    // | || [B.2] CN_B1A    ||
                    byte_max: BAND_ESCAPE_BYTE, slot_count: BAND_ESCAPE_COUNT,                                       // | || [B.2] CN_B1B    ||
                },                                                                                                   // | || [B.2] CN_B1E    ||
                BandSpec {                                                                                           // | || [B.2] CN_B2     ||
                    band: SentinelBand::HardwareTraps, byte_min: BAND_TRAPS_MIN,                                     // | || [B.2] CN_B2A    ||
                    byte_max: BAND_TRAPS_MAX, slot_count: BAND_TRAPS_COUNT,                                          // | || [B.2] CN_B2B    ||
                },                                                                                                   // | || [B.2] CN_B2E    ||
                BandSpec {                                                                                           // | || [B.2] CN_B3     ||
                    band: SentinelBand::NullAnchor, byte_min: BAND_NULL_BYTE,                                        // | || [B.2] CN_B3A    ||
                    byte_max: BAND_NULL_BYTE, slot_count: BAND_NULL_COUNT,                                           // | || [B.2] CN_B3B    ||
                },                                                                                                   // | || [B.2] CN_B3E    ||
            ],                                                                                                       // | || [B.2] CN_BNDSE  ||
            entries: [                                                                                               // | || [B.2] CN_ENTS   ||
                entry(                                                                                               // | || [B.2] CN_F3A    ||
                    243, SentinelBand::T4Verdicts, "HALT",                                                           // | || [B.2] CN_F3B    ||
                    "OMNI_SENTINEL_HALT", T4State::Halt, false,                                                      // | || [B.2] CN_F3C    ||
                ),                                                                                                   // | || [B.2] CN_F3E    ||
                entry(                                                                                               // | || [B.2] CN_F4A    ||
                    244, SentinelBand::T4Verdicts, "ROLLBACK",                                                       // | || [B.2] CN_F4B    ||
                    "OMNI_SENTINEL_ROLLBACK", T4State::Rollback, true,                                               // | || [B.2] CN_F4C    ||
                ),                                                                                                   // | || [B.2] CN_F4E    ||
                entry(                                                                                               // | || [B.2] CN_F5A    ||
                    245, SentinelBand::T4Verdicts, "AWAIT",                                                          // | || [B.2] CN_F5B    ||
                    "OMNI_SENTINEL_AWAIT", T4State::Await, true,                                                     // | || [B.2] CN_F5C    ||
                ),                                                                                                   // | || [B.2] CN_F5E    ||
                entry(                                                                                               // | || [B.2] CN_F6A    ||
                    246, SentinelBand::T4Verdicts, "PROCEED",                                                        // | || [B.2] CN_F6B    ||
                    "OMNI_SENTINEL_PROCEED", T4State::Proceed, true,                                                 // | || [B.2] CN_F6C    ||
                ),                                                                                                   // | || [B.2] CN_F6E    ||
                entry(                                                                                               // | || [B.2] CN_F7A    ||
                    247, SentinelBand::DomainEscape, "ESCAPE_DOMAIN",                                                // | || [B.2] CN_F7B    ||
                    "OMNI_SENTINEL_ESCAPE_DOMAIN", T4State::Await, true,                                             // | || [B.2] CN_F7C    ||
                ),                                                                                                   // | || [B.2] CN_F7E    ||
                entry(                                                                                               // | || [B.2] CN_F8A    ||
                    248, SentinelBand::HardwareTraps, "TRAP_BUS",                                                    // | || [B.2] CN_F8B    ||
                    "OMNI_TRAP_BUS", T4State::Rollback, true,                                                        // | || [B.2] CN_F8C    ||
                ),                                                                                                   // | || [B.2] CN_F8E    ||
                entry(                                                                                               // | || [B.2] CN_F9A    ||
                    249, SentinelBand::HardwareTraps, "TRAP_BOUNDS",                                                 // | || [B.2] CN_F9B    ||
                    "OMNI_TRAP_BOUNDS", T4State::Rollback, true,                                                     // | || [B.2] CN_F9C    ||
                ),                                                                                                   // | || [B.2] CN_F9E    ||
                entry(                                                                                               // | || [B.2] CN_FAA    ||
                    250, SentinelBand::HardwareTraps, "TRAP_IRQ_PREEMPT",                                            // | || [B.2] CN_FAB    ||
                    "OMNI_TRAP_IRQ_PREEMPT", T4State::Await, true,                                                   // | || [B.2] CN_FAC    ||
                ),                                                                                                   // | || [B.2] CN_FAE    ||
                entry(                                                                                               // | || [B.2] CN_FBA    ||
                    251, SentinelBand::HardwareTraps, "TRAP_PARITY_CRC",                                             // | || [B.2] CN_FBB    ||
                    "OMNI_TRAP_PARITY_CRC", T4State::Rollback, true,                                                 // | || [B.2] CN_FBC    ||
                ),                                                                                                   // | || [B.2] CN_FBE    ||
                entry(                                                                                               // | || [B.2] CN_FCA    ||
                    252, SentinelBand::HardwareTraps, "TRAP_WATCHDOG",                                               // | || [B.2] CN_FCB    ||
                    "OMNI_TRAP_WATCHDOG", T4State::Halt, false,                                                      // | || [B.2] CN_FCC    ||
                ),                                                                                                   // | || [B.2] CN_FCE    ||
                entry(                                                                                               // | || [B.2] CN_FDA    ||
                    253, SentinelBand::HardwareTraps, "TRAP_THERMAL_POWER",                                          // | || [B.2] CN_FDB    ||
                    "OMNI_TRAP_THERMAL_POWER", T4State::Await, true,                                                 // | || [B.2] CN_FDC    ||
                ),                                                                                                   // | || [B.2] CN_FDE    ||
                entry(                                                                                               // | || [B.2] CN_FEA    ||
                    254, SentinelBand::HardwareTraps, "TRAP_RESERVED",                                               // | || [B.2] CN_FEB    ||
                    "OMNI_TRAP_RESERVED", T4State::Await, true,                                                      // | || [B.2] CN_FEC    ||
                ),                                                                                                   // | || [B.2] CN_FEE    ||
                entry(                                                                                               // | || [B.2] CN_FFA    ||
                    255, SentinelBand::NullAnchor, "TRIT_NULL_SENTINEL",                                             // | || [B.2] CN_FFB    ||
                    "OMNI_SENTINEL_NULL", T4State::Halt, false,                                                      // | || [B.2] CN_FFC    ||
                ),                                                                                                   // | || [B.2] CN_FFE    ||
            ],                                                                                                       // | || [B.2] CN_ENTSE  ||
        }                                                                                                            // | || [B.2] CN_SLFE   ||
    }                                                                                                                // | || [B.2] FN_CNE    ||
    /** Returns the descriptor for sentinel byte `b` (`243..=255`) in O(1), or `None` on payload. */                 // | || [B.2] EF_DOC    ||
    #[must_use]                                                                                                      // | || [B.2] EF_MU     ||
    pub const fn entry_for_byte(&self, b: u8) -> Option<&SentinelSpec> {                                             // | || [B.2] FN_EF     ||
        if is_sentinel_byte(b) {                                                                                     // | || [B.2] EF_IF     ||
            Some(&self.entries[(b - SENTINEL_BYTE_MIN) as usize])                                                    // | || [B.2] EF_BD     ||
        } else { None }                                                                                              // | || [B.2] EF_EL     ||
    }                                                                                                                // | || [B.2] FN_EFE    ||
}                                                                                                                    // | || [B.2] END_TB1   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||                                                                                                                     || [B.3] OPEN      ||
// || +---[ B.3: (Circle) SentinelTable Contiguity, Uniqueness & 0xFF Halt Invariant Verifier | Z=0 COGS ]--------------+ || [B.3] Z=0 BOX   ||
impl SentinelTable {                                                                                                 // | || [B.3] IMPL_TB2  ||
    /** Validates radix math, disjointness, band contiguity, uniqueness, and `0xFF` Halt parity. */                  // | || [B.3] VAL_DOC1  ||
    /** */                                                                                                           // | || [B.3] VAL_DOC2  ||
    /** # Errors */                                                                                                  // | || [B.3] VAL_DOC3  ||
    /** Returns [`ScanError::ParityMismatch`] on any structural ABI drift. */                                        // | || [B.3] VAL_DOC4  ||
    pub fn validate_invariants(&self) -> Result<(), ScanError> {                                                     // | || [B.3] FN_VAL    ||
        if self.trits_per_tryte != TRITS_PER_TRYTE                                                                   // | || [B.3] VL_H1     ||
            || self.radix_states != RADIX_STATES                                                                     // | || [B.3] VL_H2     ||
            || self.data_byte_min != DATA_BYTE_MIN                                                                   // | || [B.3] VL_H3     ||
            || self.data_byte_max != DATA_BYTE_MAX                                                                   // | || [B.3] VL_H4     ||
            || self.sentinel_byte_min != SENTINEL_BYTE_MIN                                                           // | || [B.3] VL_H5     ||
            || self.sentinel_byte_max != SENTINEL_BYTE_MAX                                                           // | || [B.3] VL_H6     ||
            || self.binary_bridge_trits != BINARY_BRIDGE_TRITS                                                       // | || [B.3] VL_H7     ||
            || self.binary_bridge_states != BINARY_BRIDGE_STATES                                                     // | || [B.3] VL_H8     ||
        { return Err(ScanError::ParityMismatch); }                                                                   // | || [B.3] VL_HERR   ||
        let mut cursor = SENTINEL_BYTE_MIN;                                                                          // | || [B.3] VL_CUR    ||
        let mut band_slot_sum: u8 = 0;                                                                               // | || [B.3] VL_BSUM   ||
        for (i, band) in self.bands.iter().enumerate() {                                                             // | || [B.3] VL_BLP    ||
            if band.band as usize != i || band.byte_min != cursor || band.byte_max < band.byte_min {                 // | || [B.3] VL_B1     ||
                return Err(ScanError::ParityMismatch);                                                               // | || [B.3] VL_B1R    ||
            }                                                                                                        // | || [B.3] VL_B1E    ||
            let span = (band.byte_max - band.byte_min) + 1;                                                          // | || [B.3] VL_SPN    ||
            if span != band.slot_count { return Err(ScanError::ParityMismatch); }                                    // | || [B.3] VL_SPNR   ||
            band_slot_sum = band_slot_sum.saturating_add(band.slot_count);                                           // | || [B.3] VL_BADD   ||
            if i + 1 < BAND_COUNT {                                                                                  // | || [B.3] VL_BADV   ||
                cursor = band.byte_max.checked_add(1).ok_or(ScanError::ParityMismatch)?;                             // | || [B.3] VL_BNXT   ||
            } else if band.byte_max != SENTINEL_BYTE_MAX {                                                           // | || [B.3] VL_BMAX   ||
                return Err(ScanError::ParityMismatch);                                                               // | || [B.3] VL_BMXR   ||
            }                                                                                                        // | || [B.3] VL_BADE   ||
        }                                                                                                            // | || [B.3] VL_BLPE   ||
        if usize::from(band_slot_sum) != SENTINEL_COUNT { return Err(ScanError::ParityMismatch); }                   // | || [B.3] VL_BSCHK  ||
        for i in 0..SENTINEL_COUNT {                                                                                 // | || [B.3] VL_ELP    ||
            let expected_byte = SENTINEL_BYTE_MIN + i as u8;                                                         // | || [B.3] VL_EEXP   ||
            let e = &self.entries[i];                                                                                // | || [B.3] VL_EPTR   ||
            if e.byte_dec != expected_byte || e.symbol.is_empty() || e.c_macro.is_empty()                            // | || [B.3] VL_E1     ||
                || expected_byte < self.bands[e.band as usize].byte_min                                              // | || [B.3] VL_E2     ||
                || expected_byte > self.bands[e.band as usize].byte_max                                              // | || [B.3] VL_E3     ||
            { return Err(ScanError::ParityMismatch); }                                                               // | || [B.3] VL_ERET   ||
            for other in self.entries.iter().skip(i + 1) {                                                           // | || [B.3] VL_ULP    ||
                if e.c_macro == other.c_macro || e.symbol == other.symbol {                                          // | || [B.3] VL_U1     ||
                    return Err(ScanError::ParityMismatch);                                                           // | || [B.3] VL_UR     ||
                }                                                                                                    // | || [B.3] VL_U1E    ||
            }                                                                                                        // | || [B.3] VL_ULPE   ||
        }                                                                                                            // | || [B.3] VL_ELPE   ||
        let null_slot = &self.entries[SENTINEL_COUNT - 1];                                                           // | || [B.3] VL_NGET   ||
        if null_slot.byte_dec != FAITHNET_NULL_BYTE                                                                  // | || [B.3] VL_N1     ||
            || null_slot.symbol.as_str() != "TRIT_NULL_SENTINEL"                                                     // | || [B.3] VL_N2     ||
            || null_slot.c_macro.as_str() != "OMNI_SENTINEL_NULL"                                                    // | || [B.3] VL_N3     ||
            || null_slot.t4_state != T4State::Halt                                                                   // | || [B.3] VL_N4     ||
            || null_slot.recoverable                                                                                 // | || [B.3] VL_N5     ||
        { return Err(ScanError::ParityMismatch); }                                                                   // | || [B.3] VL_NR     ||
        Ok(())                                                                                                       // | || [B.3] VL_OK     ||
    }                                                                                                                // | || [B.3] FN_VALE   ||
}                                                                                                                    // | || [B.3] END_TB2   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ WHY: Dual-Audience Operational Rationale | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Keeps one checked 13-slot table so every trap and T4 verdict shares exact codes.       : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: O(1) const dispatch mirrors sentinels.h with zero heap allocations.     : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ BODY CONTRACT | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=3|no_std=true|zero_heap=true|zero_unsafe=true|no_leak=true    : || [Z:-1] PROMISE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | Compile-Time Radix Pins, Self-Audit & 4-Section Tests                             || [Z:+1] AUDIT    ||
// || Chambers: [A.0] QA Index | [A.1] 7 Static Pins | [A.2] Self-Audit | [A.3] 4-Section Suite                           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: QA INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]------------------------------------+ || [A.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms at compile and wake-up time that control codes never collide with Tryte5 data bytes.     | || [A.0] HUMAN     ||
// || | WHY Systems: Verification locks 7 const asserts; Validation runs sentinels_self_audit() + 4-section unit suite. | || [A.0] ENGINE    ||
// || | Signal Triad: Catch=Option::None | Throw=ParityMismatch | Tripwire=7 const pins & self-audit (+1/0/-1/NULL T4)  | || [A.0] TRIAD     ||
// || | @audit_contract archetype=rust_qa_bench|verify=static_pins|validate=4_sections                                  | || [A.0] CONTRACT  ||
// || | @audit_contract+ static_asserts=7|self_audit=true|unit_tests=4|four_sections=true                               | || [A.0] CONTRACT+ ||
// || | @audit_contract+ t4_tripwires=true|zero_heap=true|no_leak=true                                                  | || [A.0] CONTRACT2 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: Compile-Time Tryte5 Partition, Band Sum & FaithNet 0xFF Pins | Z=0 PINS ]------------------------------+ || [A.1] Z=0 BOX   ||
const _: () = assert!(DATA_BYTE_MAX as u16 + 1 == SENTINEL_BYTE_MIN as u16);                                         // | || [A.1] PIN_SPLIT ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_SPN1  ||
    SENTINEL_BYTE_MAX as usize - SENTINEL_BYTE_MIN as usize + 1 == SENTINEL_COUNT                                    // | || [A.1] PIN_SPN2  ||
);                                                                                                                   // | || [A.1] PIN_SPN3  ||
const _: () = assert!(FAITHNET_NULL_BYTE == SENTINEL_BYTE_MAX);                                                      // | || [A.1] PIN_0XFF  ||
const _: () = assert!(RADIX_STATES + SENTINEL_COUNT as u16 == 256);                                                  // | || [A.1] PIN_256   ||
const _: () = assert!((SIGNED_MAX - SIGNED_MIN + 1) as u16 == RADIX_STATES);                                         // | || [A.1] PIN_SYM   ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_BSUM1 ||
    (BAND_T4_COUNT + BAND_ESCAPE_COUNT                                                                               // | || [A.1] PIN_BSUM2 ||
        + BAND_TRAPS_COUNT + BAND_NULL_COUNT) as usize == SENTINEL_COUNT                                             // | || [A.1] PIN_BSUM3 ||
);                                                                                                                   // | || [A.1] PIN_BSUM4 ||
const _: () = assert!(BAND_COUNT == 4);                                                                              // | || [A.1] PIN_BCNT  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: Pure In-Memory Sentinels Self-Audit Probe | Z=0 AUDIT ]------------------------------------------------+ || [A.2] Z=0 BOX   ||
/** Verifies compiled sentinel invariants, O(1) dispatch parity, and `0xFF` halt anchor. */                          // | || [A.2] DOC_SA1   ||
/** */                                                                                                               // | || [A.2] DOC_SA2   ||
/** # Errors */                                                                                                      // | || [A.2] DOC_SA3   ||
/** Returns a static diagnostic if constants, O(1) helpers, or `0xFF` invariants drift. */                           // | || [A.2] DOC_SA4   ||
pub fn sentinels_self_audit() -> Result<(), &'static str> {                                                          // | || [A.2] FN_SA     ||
    let table = SentinelTable::canonical();                                                                          // | || [A.2] SA_TBL    ||
    if table.validate_invariants().is_err() {                                                                        // | || [A.2] SA_VAL    ||
        return Err("sentinels self-audit failed: canonical table failed invariants");                                // | || [A.2] SA_VERR   ||
    }                                                                                                                // | || [A.2] SA_VEND   ||
    if !is_tryte5_data(242) || is_tryte5_data(243)                                                                   // | || [A.2] SA_SP1    ||
        || !is_sentinel_byte(255) || is_sentinel_byte(242)                                                           // | || [A.2] SA_SP2    ||
    { return Err("sentinels self-audit failed: payload/sentinel split broken"); }                                    // | || [A.2] SA_SERR   ||
    if SentinelCode::from_byte(FAITHNET_NULL_BYTE) != Some(SentinelCode::TritNullSentinel) {                         // | || [A.2] SA_FF     ||
        return Err("sentinels self-audit failed: 0xFF null sentinel mapping drifted");                               // | || [A.2] SA_FFER   ||
    }                                                                                                                // | || [A.2] SA_FFEND  ||
    for e in &table.entries {                                                                                        // | || [A.2] SA_LP     ||
        let Some(code) = SentinelCode::from_byte(e.byte_dec) else {                                                  // | || [A.2] SA_CD     ||
            return Err("sentinels self-audit failed: canonical byte missing SentinelCode");                          // | || [A.2] SA_CDERR  ||
        };                                                                                                           // | || [A.2] SA_CDE    ||
        if code.as_byte() != e.byte_dec                                                                              // | || [A.2] SA_P1     ||
            || code.band() != e.band                                                                                 // | || [A.2] SA_P2     ||
            || code.t4_state() != e.t4_state                                                                         // | || [A.2] SA_P3     ||
            || code.is_recoverable() != e.recoverable                                                                // | || [A.2] SA_P4     ||
            || sentinel_band_for_byte(e.byte_dec) != Some(e.band)                                                    // | || [A.2] SA_P5     ||
            || sentinel_t4_state(e.byte_dec) != e.t4_state                                                           // | || [A.2] SA_P6     ||
            || is_recoverable_sentinel(e.byte_dec) != e.recoverable                                                  // | || [A.2] SA_P7     ||
            || table.entry_for_byte(e.byte_dec) != Some(e)                                                           // | || [A.2] SA_P8     ||
        { return Err("sentinels self-audit failed: O(1) dispatch helper mismatch"); }                                // | || [A.2] SA_PERR   ||
    }                                                                                                                // | || [A.2] SA_LPE    ||
    let mut bad = table;                                                                                             // | || [A.2] SA_BAD    ||
    bad.entries[SENTINEL_COUNT - 1].recoverable = true;                                                              // | || [A.2] SA_MUT    ||
    if bad.validate_invariants().is_ok() {                                                                           // | || [A.2] SA_MCHK   ||
        return Err("sentinels self-audit failed: recoverable 0xFF mutation accepted");                               // | || [A.2] SA_MERR   ||
    }                                                                                                                // | || [A.2] SA_MEND   ||
    Ok(())                                                                                                           // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: Four-Section Ontological Unit Tests (Always Pass..Emergence) | Z=0 SUITE ]-----------------------------+ || [A.3] Z=0 BOX   ||
#[cfg(test)]                                                                                                         // | || [A.3] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.3] ALLOW     ||
mod tests {                                                                                                          // | || [A.3] MOD_T     ||
    use super::*;                                                                                                    // | || [A.3] USE_SUP   ||
    // Section 1: Always Pass (Canonical Table, O(1) Dispatch & Band Constants)                                      // | || [A.3] SEC1      ||
    #[test]                                                                                                          // | || [A.3] T1_ATT    ||
    fn test_sentinels_sec1_always_pass_canonical_table() {                                                           // | || [A.3] T1_FN     ||
        let table = SentinelTable::canonical();                                                                      // | || [A.3] T1_TBL    ||
        assert!(table.validate_invariants().is_ok());                                                                // | || [A.3] T1_A1     ||
        assert_eq!(table.entries[0].byte_dec, BAND_T4_MIN);                                                          // | || [A.3] T1_A2     ||
        assert_eq!(table.entries[0].symbol.as_str(), "HALT");                                                        // | || [A.3] T1_A3     ||
        assert_eq!(table.entries[12].byte_dec, FAITHNET_NULL_BYTE);                                                  // | || [A.3] T1_A4     ||
        assert_eq!(table.entries[12].symbol.as_str(), "TRIT_NULL_SENTINEL");                                         // | || [A.3] T1_A5     ||
        assert_eq!(SENTINEL_SYMBOL_CAP, 24);                                                                         // | || [A.3] T1_A6     ||
        assert_eq!(SENTINEL_MACRO_CAP, 32);                                                                          // | || [A.3] T1_A7     ||
        assert_eq!(table.entry_for_byte(0xF6), Some(&table.entries[3]));                                             // | || [A.3] T1_A8     ||
        assert_eq!(table.entry_for_byte(0xF2), None);                                                                // | || [A.3] T1_A9     ||
    }                                                                                                                // | || [A.3] T1_END    ||
    // Section 2: Never Fail (Fault Inversion on Duplicate Macro, Gap & 0xFF Tampering)                              // | || [A.3] SEC2      ||
    #[test]                                                                                                          // | || [A.3] T2_ATT    ||
    fn test_sentinels_sec2_never_fail_rejects_duplicate_macro_gap_or_ff_tamper() {                                   // | || [A.3] T2_FN     ||
        let mut broken = SentinelTable::canonical();                                                                 // | || [A.3] T2_BRK    ||
        broken.entries[1].c_macro = broken.entries[0].c_macro;                                                       // | || [A.3] T2_MUT1   ||
        assert_eq!(broken.validate_invariants(), Err(ScanError::ParityMismatch));                                    // | || [A.3] T2_A1     ||
        let mut gapped = SentinelTable::canonical();                                                                 // | || [A.3] T2_GAP    ||
        gapped.entries[4].byte_dec = 242;                                                                            // | || [A.3] T2_MUT2   ||
        assert_eq!(gapped.validate_invariants(), Err(ScanError::ParityMismatch));                                    // | || [A.3] T2_A2     ||
        let mut bad_t4 = SentinelTable::canonical();                                                                 // | || [A.3] T2_BT4    ||
        bad_t4.entries[12].t4_state = T4State::Await;                                                                // | || [A.3] T2_MUT3   ||
        assert_eq!(bad_t4.validate_invariants(), Err(ScanError::ParityMismatch));                                    // | || [A.3] T2_A3     ||
        let mut bad_mac = SentinelTable::canonical();                                                                // | || [A.3] T2_BMC    ||
        bad_mac.entries[12].c_macro = FixedStr::from_str_trunc("OMNI_FAKE_NULL");                                    // | || [A.3] T2_MUT4   ||
        assert_eq!(bad_mac.validate_invariants(), Err(ScanError::ParityMismatch));                                   // | || [A.3] T2_A4     ||
    }                                                                                                                // | || [A.3] T2_END    ||
    // Section 3: Invariants (Partition Disjointness, Sub-Band Dispatch & FaithNet Parity)                           // | || [A.3] SEC3      ||
    #[test]                                                                                                          // | || [A.3] T3_ATT    ||
    fn test_sentinels_sec3_invariants_partition_bounds() {                                                           // | || [A.3] T3_FN     ||
        for b in 0u8..=242 {                                                                                         // | || [A.3] T3_LP1    ||
            assert!(is_data_byte(b) && is_tryte5_data(b) && !is_sentinel_byte(b));                                   // | || [A.3] T3_D1     ||
            assert_eq!(SentinelCode::from_byte(b), None);                                                            // | || [A.3] T3_D2     ||
            assert_eq!(sentinel_band_for_byte(b), None);                                                             // | || [A.3] T3_D3     ||
            assert_eq!(sentinel_t4_state(b), T4State::Halt);                                                         // | || [A.3] T3_D4     ||
            assert!(!is_recoverable_sentinel(b));                                                                    // | || [A.3] T3_D5     ||
        }                                                                                                            // | || [A.3] T3_LP1E   ||
        for b in 243u8..=255 {                                                                                       // | || [A.3] T3_LP2    ||
            assert!(!is_data_byte(b) && !is_tryte5_data(b) && is_sentinel_byte(b));                                  // | || [A.3] T3_S1     ||
            let code = SentinelCode::from_byte(b).unwrap();                                                          // | || [A.3] T3_S2     ||
            assert_eq!(sentinel_band_for_byte(b), Some(code.band()));                                                // | || [A.3] T3_S3     ||
            assert_eq!(sentinel_t4_state(b), code.t4_state());                                                       // | || [A.3] T3_S4     ||
            assert_eq!(is_recoverable_sentinel(b), code.is_recoverable());                                           // | || [A.3] T3_S5     ||
        }                                                                                                            // | || [A.3] T3_LP2E   ||
        assert_eq!(SentinelCode::TritNullSentinel as u8, 0xFF);                                                      // | || [A.3] T3_FF     ||
        assert!(!SentinelCode::TrapWatchdog.is_recoverable());                                                       // | || [A.3] T3_WD     ||
    }                                                                                                                // | || [A.3] T3_END    ||
    // Section 4: Emergence (Self-Audit & Epilogue Readiness)                                                        // | || [A.3] SEC4      ||
    #[test]                                                                                                          // | || [A.3] T4_ATT    ||
    fn test_sentinels_sec4_emergence_self_audit_and_readiness() {                                                    // | || [A.3] T4_FN     ||
        assert!(sentinels_self_audit().is_ok());                                                                     // | || [A.3] T4_A1     ||
        assert!(is_sentinels_ready());                                                                               // | || [A.3] T4_A2     ||
        assert_eq!(sentinels_status(), "READY");                                                                     // | || [A.3] T4_A3     ||
        assert_eq!(SENTINELS_MODULE_ID, "omnicode.track0.bedrock.sentinels");                                        // | || [A.3] T4_A4     ||
    }                                                                                                                // | || [A.3] T4_END    ||
}                                                                                                                    // | || [A.3] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Readiness Probes, 4 T4 Switch Positions & Psalms 119:160 Seal                              || [Z:+1] CLOSING  ||
// || AUDIT --> CLOSING | Chambers: C.0 Index | C.1 Readiness | C.2 T4 Switch | C.3 Seal | C.4 Echo                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]-------------------------------+ || [C.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms all 13 control signals stay strictly separated from 0..242 Tryte5 text before OS boot.   | || [C.0] HUMAN     ||
// || | WHY Systems: Exposes is_sentinels_ready(), sentinels_status(), SENTINELS_MODULE_ID & 4 T4 switch states.        | || [C.0] ENGINE    ||
// || | GATE: AUDIT --> CLOSING verified via 7 static asserts, sentinels_self_audit(), and 4 test sections.             | || [C.0] GATE      ||
// || | @closing_contract archetype=rust_closing|readiness_probe=true|module_id=true                                    | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                    | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]-----------------------------------------------+ || [C.1] Z=0 BOX   ||
/** Returns `true` when compiled sentinel tables and O(1) dispatch pass preflight. */                                // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_sentinels_ready() -> bool { sentinels_self_audit().is_ok() }                                               // | || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Track 0 bedrock sentinel status queries. */                             // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn sentinels_status() -> &'static str {                                                                          // | || [C.1] FN_STS1   ||
    if is_sentinels_ready() { "READY" } else { "UNAVAILABLE" }                                                       // | || [C.1] FN_STS2   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) | Z=0 T4 ]-----------------------------------------+ || [C.2] Z=0 BOX   ||
// || | +1:PROCEED  -> 7 static pins + sentinels_self_audit + 4 test sections green; 13 sentinels disjoint from 0..242. | || [C.2] +1 OK     ||
// || |  0:AWAIT    -> EscapeDomain (0xF7) or AWAIT (0xF5) paused cleanly awaiting stream frame or DAR review.          | || [C.2]  0 AWAIT  ||
// || | -1:ROLLBACK -> Recoverable traps (Bus, Bounds, ParityCrc) or ParityMismatch trigger bounded transaction retry.  | || [C.2] -1 BRAKE  ||
// || | NULL:HALT   -> Unrecoverable Halt (0xF3), Watchdog (0xFC), or FaithNet NULL (0xFF) locks execution immediately. | || [C.2] NULL HALT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Canonical Track 0 Sentinels Module Identity Seal | Z=0 SEAL ]------------------------------------------+ || [C.3] Z=0 BOX   ||
/** Canonical identifier for the Track 0 `Tryte5` sentinel ABI bedrock module. */                                    // | || [C.3] DOC_ID    ||
pub const SENTINELS_MODULE_ID: &str = "omnicode.track0.bedrock.sentinels";                                           // | || [C.3] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// || +---[ C.4: WEB Decrypting Echo (Unsealed by Psalms 119:160) | Z=-1 SANCTUARY ]------------------------------------+ || [C.4] Z=0 BOX   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | ALL OF YOUR WORDS ARE TRUTH ] ------------------------------------------------------+ || [Z:-1] 3RD KEY  ||
// ||   : @scripture_third_key Exodus 4:27 (open:WEB) [C6.170[+--++]]                                                   : || [Z:-1] 3RD KEY  ||
// ||   :   "Yahweh said to Aaron, "Go into the wilderness to meet Moses." He went, and met him on God's mountain, and  : || [Z:-1] VERSE    ||
// ||   :    kissed him."                                                                                               : || [Z:-1] VERSE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// +======================================================================================================================+===================+
