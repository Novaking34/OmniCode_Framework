// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 2A Leaf 2 13-Slot SentinelTable & Verifier (Rust)       | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/bedrock/sentinels/table.rs                         | || [M.1] FILE      ||
// || | @id            omnicode.track0.bedrock.sentinels.table                                                          | || [M.2] IDENTITY  ||
// || | @group         track0.bedrock.rust                                                                              | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 2A Leaf 2 13-Slot SentinelTable POD, Canonical Init & Verifier           | || [M.2] LAYER     ||
// || | @archetype     bedrock_module | zero_heap_nostd_leaf                                                            | || [M.2] KIND      ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-27                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-11-27                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [Z:0] M.4..M.6  ||
// || | @system        OmniCode Track 0 Tryte5 Out-of-Band Control Plane                                                | || [M.4] SYSTEM    ||
// || | @role          1:1 Rust no_std Mirror of sentinels/table.h (SentinelSpec, SentinelTable, Trace & Self-Audit)    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 2A Leaf 2)                              | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 bare_metal no_std + std | C sentinels/table.h ABI parity                   | || [M.5] CHASSIS   ||
// || | @scale         O(1) entry_for_byte lookup (`b - 243`); O(13^2) contiguity, uniqueness & 0xFF Halt prover        | || [M.5] SCALE     ||
// || | @seams         in: codes.rs, dispatch.rs, crate::scan | peers: sentinels/table.h | out: readers::sentinels & mod| || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | || [M.6] INVAR 1   ||
// || |                2. Strictly pure core:: only (#![no_std], zero std, zero alloc, zero unsafe).                    | || [M.6] INVAR 2   ||
// || |                3. #[repr(C)] POD parity with C omnicode_sentinel_table_t; byte 255 locks OMNI_SENTINEL_NULL.    | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Genesis 43:16                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "And when Joseph saw Benjamin with them, he said to the ruler of his house, Bring these men home, and"      : || [Z:-1] ANCHOR   ||
// ||   :   "slay, and make ready; for these men shall dine with me at noon." [C5.91[0-0-0]]                            : || [Z:-1] ANCHOR2  ||
// ||   : @scripture_web Deuteronomy 24:5                                                                               : || [Z:-1] WEB (+1) ||
// ||   :   "When a man takes a new wife, he shall not go out in the army, neither shall he be charged with any"        : || [Z:-1] LIGHT    ||
// ||   :   "business: he shall be free at home one year..." [C22.184[+-+00]]                                           : || [Z:-1] LIGHT2   ||
// ||   : @principle     Complete 13-slot SentinelTable invariants prove unique bands, slots & 0xFF Halt in zero heap   : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:a4488f9985f7a328ea99e989:ca99f6f5c239ed852cb12532eeb3997f8b79d63afb0c6056      : || [SEAL] V2:OPEN  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Builds and verifies the full 13-row control-code ledger in fixed memory so config    : || [Z:-1] HUMAN    ||
// ||   :     files read from disk always match compiled hardware stop rules slot for slot cleanly.                     : || [Z:-1] HUMAN2   ||
// ||   :   For Systems Programmers & Architects: Leaf 2 owning SentinelSpec, SentinelTable, SentinelTrace PODs plus    : || [Z:-1] ENGINE   ||
// ||   :     canonical(), validate_invariants(), and sentinels_self_audit() mirroring sentinels/table.h 1:1.           : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Caps & SentinelTable PODs        | [Z:+1] OPN      || [Z:+1] OPENING  ||
// || Chambers: O.1 Docs | O.2 Imports | O.3 Caps | O.4 POD Structs | O.5 Model | O.6 Gate                                || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Module Documentation & Pure Core Contract | Z=0 MACHINE SURFACE ]--------------------------------------+ || [O.1] Z=0 BOX   ||
/*! Floor 2A Leaf 2 13-slot [`SentinelTable`], [`SentinelSpec`], [`SentinelTrace`], and prover. */                   // | || [O.1] MOD_D1    ||
/*! */                                                                                                               // | || [O.1] MOD_D2    ||
/*! ### For Everyday Builders & Non-Programmers */                                                                   // | || [O.1] MOD_D3    ||
/*! Holds the fixed 13-slot ledger book of `Tryte5` signals and verifies nothing drifted. */                         // | || [O.1] MOD_D4    ||
/*! */                                                                                                               // | || [O.1] MOD_D5    ||
/*! ### For Systems Programmers & Engine Architects */                                                               // | || [O.1] MOD_D6    ||
/*! Zero-heap `#[repr(C)]` POD twin of `sentinels/table.h` consumed by `readers::sentinels`. */                      // | || [O.1] MOD_D7    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Leaf 0..1 & Scan POD Intake Firewall | Z=0 FIREWALL ]--------------------------------------------------+ || [O.2] Z=0 BOX   ||
use super::codes::{                                                                                                  // | || [O.2] USE_CD1   ||
    BINARY_BRIDGE_STATES, BINARY_BRIDGE_TRITS, DATA_BYTE_MAX, DATA_BYTE_MIN, FAITHNET_NULL_BYTE,                     // | || [O.2] USE_CD2   ||
    RADIX_STATES, SENTINEL_BYTE_MAX, SENTINEL_BYTE_MIN, SENTINEL_COUNT, SentinelCode,                                // | || [O.2] USE_CD3   ||
    TRITS_PER_TRYTE, codes_self_audit, is_data_byte, is_sentinel_byte, is_tryte5_data,                               // | || [O.2] USE_CD4   ||
};                                                                                                                   // | || [O.2] USE_CDE   ||
use super::dispatch::{                                                                                               // | || [O.2] USE_DS1   ||
    BAND_COUNT, BAND_ESCAPE_BYTE, BAND_ESCAPE_COUNT, BAND_NULL_BYTE, BAND_NULL_COUNT,                                // | || [O.2] USE_DS2   ||
    BAND_T4_COUNT, BAND_T4_MAX, BAND_T4_MIN, BAND_TRAPS_COUNT, BAND_TRAPS_MAX, BAND_TRAPS_MIN,                       // | || [O.2] USE_DS3   ||
    BandSpec, SentinelBand, T4State, dispatch_self_audit, is_recoverable_sentinel,                                   // | || [O.2] USE_DS4   ||
    sentinel_band_for_byte, sentinel_t4_state,                                                                       // | || [O.2] USE_DS5   ||
};                                                                                                                   // | || [O.2] USE_DSE   ||
use crate::scan::{FixedStr, ScanError, SourceFormat, SourceOrigin};                                                  // | || [O.2] USE_SCN   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Fixed String Identifier Capacity Pins | Z=0 PINS ]-----------------------------------------------------+ || [O.3] Z=0 BOX   ||
/** Fixed capacity (`24` B) for sentinel symbolic identifier (`OMNI_SENTINEL_SYMBOL_CAP`). */                        // | || [O.3] DOC_SYMC  ||
pub const SENTINEL_SYMBOL_CAP: usize = 24;                                                                           // | || [O.3] SYM_CAP   ||
/** Fixed capacity (`32` B) for sentinel C macro identifier (`OMNI_SENTINEL_MACRO_CAP`). */                          // | || [O.3] DOC_MACC  ||
pub const SENTINEL_MACRO_CAP: usize = 32;                                                                            // | || [O.3] MAC_CAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: Zero-Heap POD SentinelSpec, SentinelTable & SentinelTrace | Z=0 SURFACE ]------------------------------+ || [O.4] Z=0 BOX   ||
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
// ||   : For Everyday Builders: Fixed postcard-size slots hold all 13 sentinel definitions cleanly with zero heap.     : || [O.5] HUMAN     ||
// ||   : For Systems Programmers & Architects: #[repr(C)] PODs lock layout parity directly with sentinels/table.h.     : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture no_std=true|zero_deps=true|zero_heap=true|repr_c=true|zero_unsafe=true                        : || [O.6] PROMISE   ||
// ||   : Caps and SentinelSpec/SentinelTable/SentinelTrace PODs anchored; entering Block 3 builders & verifier.        : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [EXEC] SYNTYNE | BODY --> AUDIT | Canonical Table & Invariants              | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Org Map: [B.0] Index | [B.1] Canonical Constructors & O(1) Lookup | [B.2] Full Table Invariant Verifier             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart & Operational Cogs | Z=0 NAVIGATION MAP ]-------------------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]   Table Builders : `empty_zeroed`, `canonical` & `entry_for_byte`.                             | || [B.0] COG_1     ||
// || | - [B.2] {Circle}   Table Verifier : `validate_invariants` checking contiguity, uniqueness & 0xFF Halt.          | || [B.0] COG_2     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] Zero-Heap Table Constructors & O(1) Slot Lookup | Z=0 COGS ]----------------------------------+ || [B.1] Z=0 BOX   ||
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
impl SentinelTable {                                                                                                 // | || [B.1] IMPL_TB1  ||
    /** Returns the empty zeroed placeholder used only by incremental parsers. */                                    // | || [B.1] EZ_DOC    ||
    #[must_use]                                                                                                      // | || [B.1] EZ_MU     ||
    pub const fn empty_zeroed() -> Self {                                                                            // | || [B.1] FN_EZ     ||
        let zero_band = BandSpec {                                                                                   // | || [B.1] EZ_BND    ||
            band: SentinelBand::T4Verdicts, byte_min: 0, byte_max: 0, slot_count: 0,                                 // | || [B.1] EZ_BND2   ||
        };                                                                                                           // | || [B.1] EZ_BNDE   ||
        let zero_entry = SentinelSpec {                                                                              // | || [B.1] EZ_ENT    ||
            byte_dec: 0, band: SentinelBand::T4Verdicts, symbol: FixedStr::empty(),                                  // | || [B.1] EZ_ENT1   ||
            c_macro: FixedStr::empty(), t4_state: T4State::Halt, recoverable: false,                                 // | || [B.1] EZ_ENT2   ||
        };                                                                                                           // | || [B.1] EZ_ENTE   ||
        Self {                                                                                                       // | || [B.1] EZ_SLF    ||
            trits_per_tryte: 0, radix_states: 0, data_byte_min: 0, data_byte_max: 0,                                 // | || [B.1] EZ_F1     ||
            sentinel_byte_min: 0, sentinel_byte_max: 0,                                                              // | || [B.1] EZ_F2A    ||
            binary_bridge_trits: 0, binary_bridge_states: 0,                                                         // | || [B.1] EZ_F2B    ||
            bands: [zero_band; BAND_COUNT], entries: [zero_entry; SENTINEL_COUNT],                                   // | || [B.1] EZ_F3     ||
        }                                                                                                            // | || [B.1] EZ_SLFE   ||
    }                                                                                                                // | || [B.1] FN_EZE    ||
    /** Returns the compile-time pinned canonical 13-slot `Tryte5` sentinel table. */                                // | || [B.1] CN_DOC    ||
    #[must_use]                                                                                                      // | || [B.1] CN_MU     ||
    pub const fn canonical() -> Self {                                                                               // | || [B.1] FN_CN     ||
        Self {                                                                                                       // | || [B.1] CN_SLF    ||
            trits_per_tryte: TRITS_PER_TRYTE,                                                                        // | || [B.1] CN_TRIT   ||
            radix_states: RADIX_STATES,                                                                              // | || [B.1] CN_RAD    ||
            data_byte_min: DATA_BYTE_MIN,                                                                            // | || [B.1] CN_DMIN   ||
            data_byte_max: DATA_BYTE_MAX,                                                                            // | || [B.1] CN_DMAX   ||
            sentinel_byte_min: SENTINEL_BYTE_MIN,                                                                    // | || [B.1] CN_SMIN   ||
            sentinel_byte_max: SENTINEL_BYTE_MAX,                                                                    // | || [B.1] CN_SMAX   ||
            binary_bridge_trits: BINARY_BRIDGE_TRITS,                                                                // | || [B.1] CN_BRTR   ||
            binary_bridge_states: BINARY_BRIDGE_STATES,                                                              // | || [B.1] CN_BRST   ||
            bands: [                                                                                                 // | || [B.1] CN_BNDS   ||
                BandSpec {                                                                                           // | || [B.1] CN_B0     ||
                    band: SentinelBand::T4Verdicts, byte_min: BAND_T4_MIN,                                           // | || [B.1] CN_B0A    ||
                    byte_max: BAND_T4_MAX, slot_count: BAND_T4_COUNT,                                                // | || [B.1] CN_B0B    ||
                },                                                                                                   // | || [B.1] CN_B0E    ||
                BandSpec {                                                                                           // | || [B.1] CN_B1     ||
                    band: SentinelBand::DomainEscape, byte_min: BAND_ESCAPE_BYTE,                                    // | || [B.1] CN_B1A    ||
                    byte_max: BAND_ESCAPE_BYTE, slot_count: BAND_ESCAPE_COUNT,                                       // | || [B.1] CN_B1B    ||
                },                                                                                                   // | || [B.1] CN_B1E    ||
                BandSpec {                                                                                           // | || [B.1] CN_B2     ||
                    band: SentinelBand::HardwareTraps, byte_min: BAND_TRAPS_MIN,                                     // | || [B.1] CN_B2A    ||
                    byte_max: BAND_TRAPS_MAX, slot_count: BAND_TRAPS_COUNT,                                          // | || [B.1] CN_B2B    ||
                },                                                                                                   // | || [B.1] CN_B2E    ||
                BandSpec {                                                                                           // | || [B.1] CN_B3     ||
                    band: SentinelBand::NullAnchor, byte_min: BAND_NULL_BYTE,                                        // | || [B.1] CN_B3A    ||
                    byte_max: BAND_NULL_BYTE, slot_count: BAND_NULL_COUNT,                                           // | || [B.1] CN_B3B    ||
                },                                                                                                   // | || [B.1] CN_B3E    ||
            ],                                                                                                       // | || [B.1] CN_BNDSE  ||
            entries: [                                                                                               // | || [B.1] CN_ENTS   ||
                entry(                                                                                               // | || [B.1] CN_F3A    ||
                    243, SentinelBand::T4Verdicts, "HALT",                                                           // | || [B.1] CN_F3B    ||
                    "OMNI_SENTINEL_HALT", T4State::Halt, false,                                                      // | || [B.1] CN_F3C    ||
                ),                                                                                                   // | || [B.1] CN_F3E    ||
                entry(                                                                                               // | || [B.1] CN_F4A    ||
                    244, SentinelBand::T4Verdicts, "ROLLBACK",                                                       // | || [B.1] CN_F4B    ||
                    "OMNI_SENTINEL_ROLLBACK", T4State::Rollback, true,                                               // | || [B.1] CN_F4C    ||
                ),                                                                                                   // | || [B.1] CN_F4E    ||
                entry(                                                                                               // | || [B.1] CN_F5A    ||
                    245, SentinelBand::T4Verdicts, "AWAIT",                                                          // | || [B.1] CN_F5B    ||
                    "OMNI_SENTINEL_AWAIT", T4State::Await, true,                                                     // | || [B.1] CN_F5C    ||
                ),                                                                                                   // | || [B.1] CN_F5E    ||
                entry(                                                                                               // | || [B.1] CN_F6A    ||
                    246, SentinelBand::T4Verdicts, "PROCEED",                                                        // | || [B.1] CN_F6B    ||
                    "OMNI_SENTINEL_PROCEED", T4State::Proceed, true,                                                 // | || [B.1] CN_F6C    ||
                ),                                                                                                   // | || [B.1] CN_F6E    ||
                entry(                                                                                               // | || [B.1] CN_F7A    ||
                    247, SentinelBand::DomainEscape, "ESCAPE_DOMAIN",                                                // | || [B.1] CN_F7B    ||
                    "OMNI_SENTINEL_ESCAPE_DOMAIN", T4State::Await, true,                                             // | || [B.1] CN_F7C    ||
                ),                                                                                                   // | || [B.1] CN_F7E    ||
                entry(                                                                                               // | || [B.1] CN_F8A    ||
                    248, SentinelBand::HardwareTraps, "TRAP_BUS",                                                    // | || [B.1] CN_F8B    ||
                    "OMNI_TRAP_BUS", T4State::Rollback, true,                                                        // | || [B.1] CN_F8C    ||
                ),                                                                                                   // | || [B.1] CN_F8E    ||
                entry(                                                                                               // | || [B.1] CN_F9A    ||
                    249, SentinelBand::HardwareTraps, "TRAP_BOUNDS",                                                 // | || [B.1] CN_F9B    ||
                    "OMNI_TRAP_BOUNDS", T4State::Rollback, true,                                                     // | || [B.1] CN_F9C    ||
                ),                                                                                                   // | || [B.1] CN_F9E    ||
                entry(                                                                                               // | || [B.1] CN_FAA    ||
                    250, SentinelBand::HardwareTraps, "TRAP_IRQ_PREEMPT",                                            // | || [B.1] CN_FAB    ||
                    "OMNI_TRAP_IRQ_PREEMPT", T4State::Await, true,                                                   // | || [B.1] CN_FAC    ||
                ),                                                                                                   // | || [B.1] CN_FAE    ||
                entry(                                                                                               // | || [B.1] CN_FBA    ||
                    251, SentinelBand::HardwareTraps, "TRAP_PARITY_CRC",                                             // | || [B.1] CN_FBB    ||
                    "OMNI_TRAP_PARITY_CRC", T4State::Rollback, true,                                                 // | || [B.1] CN_FBC    ||
                ),                                                                                                   // | || [B.1] CN_FBE    ||
                entry(                                                                                               // | || [B.1] CN_FCA    ||
                    252, SentinelBand::HardwareTraps, "TRAP_WATCHDOG",                                               // | || [B.1] CN_FCB    ||
                    "OMNI_TRAP_WATCHDOG", T4State::Halt, false,                                                      // | || [B.1] CN_FCC    ||
                ),                                                                                                   // | || [B.1] CN_FCE    ||
                entry(                                                                                               // | || [B.1] CN_FDA    ||
                    253, SentinelBand::HardwareTraps, "TRAP_THERMAL_POWER",                                          // | || [B.1] CN_FDB    ||
                    "OMNI_TRAP_THERMAL_POWER", T4State::Await, true,                                                 // | || [B.1] CN_FDC    ||
                ),                                                                                                   // | || [B.1] CN_FDE    ||
                entry(                                                                                               // | || [B.1] CN_FEA    ||
                    254, SentinelBand::HardwareTraps, "TRAP_RESERVED",                                               // | || [B.1] CN_FEB    ||
                    "OMNI_TRAP_RESERVED", T4State::Await, true,                                                      // | || [B.1] CN_FEC    ||
                ),                                                                                                   // | || [B.1] CN_FEE    ||
                entry(                                                                                               // | || [B.1] CN_FFA    ||
                    255, SentinelBand::NullAnchor, "TRIT_NULL_SENTINEL",                                             // | || [B.1] CN_FFB    ||
                    "OMNI_SENTINEL_NULL", T4State::Halt, false,                                                      // | || [B.1] CN_FFC    ||
                ),                                                                                                   // | || [B.1] CN_FFE    ||
            ],                                                                                                       // | || [B.1] CN_ENTSE  ||
        }                                                                                                            // | || [B.1] CN_SLFE   ||
    }                                                                                                                // | || [B.1] FN_CNE    ||
    /** Returns the descriptor for sentinel byte `b` (`243..=255`) in O(1), or `None` on payload. */                 // | || [B.1] EF_DOC    ||
    #[must_use]                                                                                                      // | || [B.1] EF_MU     ||
    pub const fn entry_for_byte(&self, b: u8) -> Option<&SentinelSpec> {                                             // | || [B.1] FN_EF     ||
        if is_sentinel_byte(b) {                                                                                     // | || [B.1] EF_IF     ||
            Some(&self.entries[(b - SENTINEL_BYTE_MIN) as usize])                                                    // | || [B.1] EF_BD     ||
        } else { None }                                                                                              // | || [B.1] EF_EL     ||
    }                                                                                                                // | || [B.1] FN_EFE    ||
}                                                                                                                    // | || [B.1] END_TB1   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: {Circle} SentinelTable Contiguity, Uniqueness & 0xFF Halt Verifier | Z=0 COGS ]------------------------+ || [B.2] Z=0 BOX   ||
impl SentinelTable {                                                                                                 // | || [B.2] IMPL_TB2  ||
    /** Validates radix math, disjointness, band contiguity, uniqueness, and `0xFF` Halt parity. */                  // | || [B.2] VAL_DOC1  ||
    /** */                                                                                                           // | || [B.2] VAL_DOC2  ||
    /** # Errors */                                                                                                  // | || [B.2] VAL_DOC3  ||
    /** Returns [`ScanError::ParityMismatch`] on any structural ABI drift. */                                        // | || [B.2] VAL_DOC4  ||
    pub fn validate_invariants(&self) -> Result<(), ScanError> {                                                     // | || [B.2] FN_VAL    ||
        if self.trits_per_tryte != TRITS_PER_TRYTE                                                                   // | || [B.2] VL_H1     ||
            || self.radix_states != RADIX_STATES                                                                     // | || [B.2] VL_H2     ||
            || self.data_byte_min != DATA_BYTE_MIN                                                                   // | || [B.2] VL_H3     ||
            || self.data_byte_max != DATA_BYTE_MAX                                                                   // | || [B.2] VL_H4     ||
            || self.sentinel_byte_min != SENTINEL_BYTE_MIN                                                           // | || [B.2] VL_H5     ||
            || self.sentinel_byte_max != SENTINEL_BYTE_MAX                                                           // | || [B.2] VL_H6     ||
            || self.binary_bridge_trits != BINARY_BRIDGE_TRITS                                                       // | || [B.2] VL_H7     ||
            || self.binary_bridge_states != BINARY_BRIDGE_STATES                                                     // | || [B.2] VL_H8     ||
        { return Err(ScanError::ParityMismatch); }                                                                   // | || [B.2] VL_HERR   ||
        let mut cursor = SENTINEL_BYTE_MIN;                                                                          // | || [B.2] VL_CUR    ||
        let mut band_slot_sum: u8 = 0;                                                                               // | || [B.2] VL_BSUM   ||
        for (i, band) in self.bands.iter().enumerate() {                                                             // | || [B.2] VL_BLP    ||
            if band.band as usize != i || band.byte_min != cursor || band.byte_max < band.byte_min {                 // | || [B.2] VL_B1     ||
                return Err(ScanError::ParityMismatch);                                                               // | || [B.2] VL_B1R    ||
            }                                                                                                        // | || [B.2] VL_B1E    ||
            let span = (band.byte_max - band.byte_min) + 1;                                                          // | || [B.2] VL_SPN    ||
            if span != band.slot_count { return Err(ScanError::ParityMismatch); }                                    // | || [B.2] VL_SPNR   ||
            band_slot_sum = band_slot_sum.saturating_add(band.slot_count);                                           // | || [B.2] VL_BADD   ||
            if i + 1 < BAND_COUNT {                                                                                  // | || [B.2] VL_BADV   ||
                cursor = band.byte_max.checked_add(1).ok_or(ScanError::ParityMismatch)?;                             // | || [B.2] VL_BNXT   ||
            } else if band.byte_max != SENTINEL_BYTE_MAX {                                                           // | || [B.2] VL_BMAX   ||
                return Err(ScanError::ParityMismatch);                                                               // | || [B.2] VL_BMXR   ||
            }                                                                                                        // | || [B.2] VL_BADE   ||
        }                                                                                                            // | || [B.2] VL_BLPE   ||
        if usize::from(band_slot_sum) != SENTINEL_COUNT { return Err(ScanError::ParityMismatch); }                   // | || [B.2] VL_BSCHK  ||
        for i in 0..SENTINEL_COUNT {                                                                                 // | || [B.2] VL_ELP    ||
            let expected_byte = SENTINEL_BYTE_MIN + i as u8;                                                         // | || [B.2] VL_EEXP   ||
            let e = &self.entries[i];                                                                                // | || [B.2] VL_EPTR   ||
            if e.byte_dec != expected_byte || e.symbol.is_empty() || e.c_macro.is_empty()                            // | || [B.2] VL_E1     ||
                || expected_byte < self.bands[e.band as usize].byte_min                                              // | || [B.2] VL_E2     ||
                || expected_byte > self.bands[e.band as usize].byte_max                                              // | || [B.2] VL_E3     ||
            { return Err(ScanError::ParityMismatch); }                                                               // | || [B.2] VL_ERET   ||
            for other in self.entries.iter().skip(i + 1) {                                                           // | || [B.2] VL_ULP    ||
                if e.c_macro == other.c_macro || e.symbol == other.symbol {                                          // | || [B.2] VL_U1     ||
                    return Err(ScanError::ParityMismatch);                                                           // | || [B.2] VL_UR     ||
                }                                                                                                    // | || [B.2] VL_U1E    ||
            }                                                                                                        // | || [B.2] VL_ULPE   ||
        }                                                                                                            // | || [B.2] VL_ELPE   ||
        let null_slot = &self.entries[SENTINEL_COUNT - 1];                                                           // | || [B.2] VL_NGET   ||
        if null_slot.byte_dec != FAITHNET_NULL_BYTE                                                                  // | || [B.2] VL_N1     ||
            || null_slot.symbol.as_str() != "TRIT_NULL_SENTINEL"                                                     // | || [B.2] VL_N2     ||
            || null_slot.c_macro.as_str() != "OMNI_SENTINEL_NULL"                                                    // | || [B.2] VL_N3     ||
            || null_slot.t4_state != T4State::Halt                                                                   // | || [B.2] VL_N4     ||
            || null_slot.recoverable                                                                                 // | || [B.2] VL_N5     ||
        { return Err(ScanError::ParityMismatch); }                                                                   // | || [B.2] VL_NR     ||
        Ok(())                                                                                                       // | || [B.2] VL_OK     ||
    }                                                                                                                // | || [B.2] FN_VALE   ||
}                                                                                                                    // | || [B.2] END_TB2   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||                                                                                                                     || [Z:-1] OPEN     ||
// ||   + - [ WHY: Dual-Audience Leaf 2 SentinelTable Rationale | Z=-1 RECESSED SANCTUARY ] ----------------------------+ || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Keeps canonical builder and table tamper verifier side by side in zero heap.           : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Reuses codes.rs + dispatch.rs cleanly before readers::sentinels mounts. : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [Z:-1] GATE     ||
// ||   + - [ Contract & Block 4 Handoff (BODY --> AUDIT) | Z=-1 SANCTUARY ] -------------------------------------------+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=2|no_std=true|zero_heap=true                                  : || [Z:-1] PROMISE  ||
// ||   : @body_contract+ zero_unsafe=true|no_leak=true                                                                 : || [Z:-1] PROMISE+ ||
// ||   : BODY --> AUDIT hands SentinelTable::canonical & validate_invariants cleanly to Block 4 self-audit.            : || [Z:-1] READY    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | 5 Static Table Pins, Self-Audit & 4-Section Suite           | [Z:+1] AUDIT        || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] QA Index | [A.1] Static Pins | [A.2] Self-Audit | [A.3] Signal Triad | [A.4] Suite             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: QA INDEX & AUDIT --> CLOSING GATE | Z=0 ATRIUM ]-------------------------------------------------------+ || [A.0] Z=0 BOX   ||
// ||   + - [ A.0 SANCTUARY: Dual WHY, Signal Triad & Contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - + || [Z:-1] SANCTUARY||
// ||   : WHY Everyday: Checks all 13 control-table rows build, verify, and catch tampering cleanly before boot.        : || [A.0] HUMAN     ||
// ||   : WHY Systems: Locks 5 cap/count/null const pins; runs composite sentinels_self_audit() across all 3 leaves.    : || [A.0] ENGINE    ||
// ||   : Signal Triad: Catch=Option::None | Throw=ParityMismatch / Err | Tripwire=5 const pins & 0xFF Halt lock.       : || [A.0] TRIAD     ||
// ||   : T4 Tripwires: +1:PROCEED | 0:AWAIT (table idle) | -1:ROLLBACK (ParityMismatch/Err) | NULL:HALT (0xFF drift).  : || [A.0] T4_GATE   ||
// ||   : @audit_contract archetype=rust_qa_bench|verify=static_pins|validate=4_sections                                : || [A.0] CONTRACT  ||
// ||   : @audit_contract+ static_asserts=5|self_audit=true|unit_tests=4|four_sections=true                             : || [A.0] CONTRACT+ ||
// ||   : @audit_contract+ t4_tripwires=true|zero_heap=true|no_leak=true                                                : || [A.0] CONTRACT2 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: [VERIFY] Five Compile-Time Cap, Slot Count & 0xFF Pins | Z=0 PINS ]------------------------------------+ || [A.1] Z=0 BOX   ||
const _: () = assert!(SENTINEL_SYMBOL_CAP == 24);                                                                    // | || [A.1] PIN_SYMC  ||
const _: () = assert!(SENTINEL_MACRO_CAP == 32);                                                                     // | || [A.1] PIN_MACC  ||
const _: () = assert!(SENTINEL_COUNT == 13);                                                                         // | || [A.1] PIN_CNT   ||
const _: () = assert!(BAND_COUNT == 4);                                                                              // | || [A.1] PIN_BCNT  ||
const _: () = assert!(FAITHNET_NULL_BYTE == 0xFF);                                                                   // | || [A.1] PIN_0XFF  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: [VALIDATE] Composite Leaf 0..2 Sentinels Self-Audit Probe | Z=0 AUDIT ]--------------------------------+ || [A.2] Z=0 BOX   ||
/** Verifies compiled sentinel tables, O(1) dispatch parity, and `0xFF` halt anchor. */                              // | || [A.2] DOC_SA1   ||
/** */                                                                                                               // | || [A.2] DOC_SA2   ||
/** # Returns */                                                                                                     // | || [A.2] DOC_SA3   ||
/** `Ok(())` when Leaf 0..2 audits, canonical table & 0xFF tamper rejection pass cleanly. */                         // | || [A.2] DOC_SA4   ||
/** */                                                                                                               // | || [A.2] DOC_SA5   ||
/** # Errors */                                                                                                      // | || [A.2] DOC_SA6   ||
/** Returns a static diagnostic if Leaf 0/1, O(1) helpers, or `0xFF` invariants drift. */                            // | || [A.2] DOC_SA7   ||
/** */                                                                                                               // | || [A.2] DOC_SA8   ||
/** # Examples */                                                                                                    // | || [A.2] DOC_SA9   ||
/** ``` */                                                                                                           // | || [A.2] DOC_SA10  ||
/** assert!(omnicode_track0::sentinels::sentinels_self_audit().is_ok()); */                                          // | || [A.2] DOC_SA11  ||
/** ``` */                                                                                                           // | || [A.2] DOC_SA12  ||
pub fn sentinels_self_audit() -> Result<(), &'static str> {                                                          // | || [A.2] FN_SA     ||
    codes_self_audit()?;                                                                                             // | || [A.2] SA_L0     ||
    dispatch_self_audit()?;                                                                                          // | || [A.2] SA_L1     ||
    let table = SentinelTable::canonical();                                                                          // | || [A.2] SA_TBL    ||
    if table.validate_invariants().is_err() {                                                                        // | || [A.2] SA_VAL    ||
        return Err("sentinels self-audit failed: canonical table failed invariants");                                // | || [A.2] SA_VERR   ||
    }                                                                                                                // | || [A.2] SA_VEND   ||
    if !is_tryte5_data(242) || is_tryte5_data(243)                                                                   // | || [A.2] SA_SP1    ||
        || !is_data_byte(0)                                                                                          // | || [A.2] SA_SP1B   ||
        || !is_sentinel_byte(255) || is_sentinel_byte(242)                                                           // | || [A.2] SA_SP2    ||
    { return Err("sentinels self-audit failed: payload/sentinel split broken"); }                                    // | || [A.2] SA_SERR   ||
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
// || +---[ A.3: [TRIAD] Leaf 2 Table Signal Triad Summary | Z=0 TRIAD ]------------------------------------------------+ || [A.3] Z=0 BOX   ||
// Catch: Option::None on payload lookup | Throw: ParityMismatch / Err on tampered table.                            // | || [A.3] NOTE1     ||
// Tripwire: 5 const assert pins & 0xFF FaithNet non-recoverable Halt anchor.                                        // | || [A.3] NOTE2     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// ||                                                                                                                     || [A.4] OPEN      ||
// || +---[ A.4: [EMERGE] Four-Section Ontological Unit Tests (Always Pass..Emergence) | Z=0 SUITE ]--------------------+ || [A.4] Z=0 BOX   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW     ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_SUP   ||
    #[test]                                                                                                          // | || [A.4] T1_ATT    ||
    fn test_table_sec1_always_pass_canonical_and_trace() {                                                           // | || [A.4] T1_FN     ||
        let table = SentinelTable::canonical();                                                                      // | || [A.4] T1_TBL    ||
        let trace = SentinelTrace::empty(SourceFormat::Toml);                                                        // | || [A.4] T1_TR     ||
        assert!(table.validate_invariants().is_ok());                                                                // | || [A.4] T1_A1     ||
        assert_eq!(trace.lines_scanned, 0);                                                                          // | || [A.4] T1_A2     ||
        assert_eq!(table.entries[0].symbol.as_str(), "HALT");                                                        // | || [A.4] T1_A3     ||
        assert_eq!(table.entries[12].symbol.as_str(), "TRIT_NULL_SENTINEL");                                         // | || [A.4] T1_A4     ||
        assert_eq!(table.entry_for_byte(0xF6), Some(&table.entries[3]));                                             // | || [A.4] T1_A5     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    #[test]                                                                                                          // | || [A.4] T2_ATT    ||
    fn test_table_sec2_never_fail_rejects_zero_dup_gap_and_ff_tamper() {                                             // | || [A.4] T2_FN     ||
        assert_eq!(                                                                                                  // | || [A.4] T2_A0A    ||
            SentinelTable::empty_zeroed().validate_invariants(),                                                     // | || [A.4] T2_A0B    ||
            Err(ScanError::ParityMismatch),                                                                          // | || [A.4] T2_A0C    ||
        );                                                                                                           // | || [A.4] T2_A0D    ||
        assert_eq!(SentinelTable::canonical().entry_for_byte(242), None);                                            // | || [A.4] T2_A1     ||
        let mut dup = SentinelTable::canonical();                                                                    // | || [A.4] T2_DP     ||
        dup.entries[1].c_macro = dup.entries[0].c_macro;                                                             // | || [A.4] T2_DPM    ||
        assert_eq!(dup.validate_invariants(), Err(ScanError::ParityMismatch));                                       // | || [A.4] T2_A2     ||
        let mut bad_ff = SentinelTable::canonical();                                                                 // | || [A.4] T2_BF     ||
        bad_ff.entries[12].t4_state = T4State::Await;                                                                // | || [A.4] T2_BFM    ||
        assert_eq!(bad_ff.validate_invariants(), Err(ScanError::ParityMismatch));                                    // | || [A.4] T2_A3     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    #[test]                                                                                                          // | || [A.4] T3_ATT    ||
    fn test_table_sec3_invariants_caps_and_band_coverage() {                                                         // | || [A.4] T3_FN     ||
        assert_eq!(SENTINEL_SYMBOL_CAP, 24);                                                                         // | || [A.4] T3_A1     ||
        assert_eq!(SENTINEL_MACRO_CAP, 32);                                                                          // | || [A.4] T3_A2     ||
        let table = SentinelTable::canonical();                                                                      // | || [A.4] T3_TBL    ||
        for (i, entry) in table.entries.iter().enumerate() {                                                         // | || [A.4] T3_LP     ||
            assert_eq!(entry.byte_dec, SENTINEL_BYTE_MIN + i as u8);                                                 // | || [A.4] T3_EQ     ||
        }                                                                                                            // | || [A.4] T3_ELP    ||
    }                                                                                                                // | || [A.4] T3_END    ||
    #[test]                                                                                                          // | || [A.4] T4_ATT    ||
    fn test_table_sec4_emergence_self_audit_and_seal() {                                                             // | || [A.4] T4_FN     ||
        assert!(sentinels_self_audit().is_ok());                                                                     // | || [A.4] T4_A1     ||
        assert!(is_sentinels_ready());                                                                               // | || [A.4] T4_A2     ||
        assert_eq!(sentinels_status(), "READY");                                                                     // | || [A.4] T4_A3     ||
        assert_eq!(SENTINELS_TABLE_MODULE_ID, "omnicode.track0.bedrock.sentinels.table");                            // | || [A.4] T4_A4     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Table Port, Readiness, T4 Switch & Seal                          | [Z:+1] CLOSING          || [Z:+1] CLOSING  ||
// || AUDIT --> CLOSING | Chambers: C.0 Index | C.1 Exec | C.2 Readiness | C.3 T4 Switch | C.4 Seal & WEB                 || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX (C.0 -> C.1..C.4), GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]-------------------------------+ || [C.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms all 13 sentinel table rows build, validate & match hardware codes without drift.         | || [C.0] HUMAN     ||
// || | WHY Systems: Exposes is_sentinels_ready(), sentinels_status(), SENTINELS_TABLE_MODULE_ID & 4 T4 switches.       | || [C.0] ENGINE    ||
// || | - [C.1] [EXEC] Composite Audit    : Runs Leaf 0..2 checks inside `sentinels_self_audit()` cleanly.              | || [C.0] ITEM_1    ||
// || | - [C.2] Readiness Handshake       : `is_sentinels_ready()` & `sentinels_status()` probe for hub & readers.      | || [C.0] ITEM_2    ||
// || | - [C.3] Quad-State T4 Switch      : Explicit +1:PROCEED | 0:AWAIT | -1:ROLLBACK | NULL:HALT verdicts.           | || [C.0] ITEM_3    ||
// || | - [C.4] Canonical Module Seal     : `SENTINELS_TABLE_MODULE_ID` & Triadic 3rd Key Witness.                      | || [C.0] ITEM_4    ||
// || | GATE: AUDIT --> CLOSING verified via sentinels_self_audit & 4 ontological sections.                             | || [C.0] GATE      ||
// || | @closing_contract archetype=rust_closing|readiness_probe=true|module_id=true                                    | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                    | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: [EXEC] Table Self-Audit Delegation Note | Z=0 PORT ]---------------------------------------------------+ || [C.1] Z=0 BOX   ||
// Executes full Leaf 0..2 validation via sentinels_self_audit() prior to reporting readiness.                       // | || [C.1] EXEC_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Readiness Handshake Marker | Z=0 PORT ]----------------------------------------------------------------+ || [C.2] Z=0 BOX   ||
/** Returns `true` when compiled sentinel tables and O(1) dispatch pass preflight. */                                // | || [C.2] DOC_RDY   ||
/** */                                                                                                               // | || [C.2] DOC_R2    ||
/** # Examples */                                                                                                    // | || [C.2] DOC_R3    ||
/** ``` */                                                                                                           // | || [C.2] DOC_R4    ||
/** assert!(omnicode_track0::sentinels::is_sentinels_ready()); */                                                    // | || [C.2] DOC_R5    ||
/** ``` */                                                                                                           // | || [C.2] DOC_R6    ||
#[must_use]                                                                                                          // | || [C.2] MU_RDY    ||
pub fn is_sentinels_ready() -> bool {                                                                                // | || [C.2] FN_RDY    ||
    sentinels_self_audit().is_ok()                                                                                   // | || [C.2] RET_RDY   ||
}                                                                                                                    // | || [C.2] END_RDY   ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Track 0 bedrock sentinel status queries. */                             // | || [C.2] DOC_STS   ||
/** */                                                                                                               // | || [C.2] DOC_S2    ||
/** # Examples */                                                                                                    // | || [C.2] DOC_S3    ||
/** ``` */                                                                                                           // | || [C.2] DOC_S4    ||
/** assert_eq!(omnicode_track0::sentinels::sentinels_status(), "READY"); */                                          // | || [C.2] DOC_S5    ||
/** ``` */                                                                                                           // | || [C.2] DOC_S6    ||
#[must_use]                                                                                                          // | || [C.2] MU_STS    ||
pub fn sentinels_status() -> &'static str {                                                                          // | || [C.2] FN_STS1   ||
    if is_sentinels_ready() { "READY" } else { "UNAVAILABLE" }                                                       // | || [C.2] FN_STS2   ||
}                                                                                                                    // | || [C.2] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Quad-State T4 Execution Switch | Z=0 SWITCH ]----------------------------------------------------------+ || [C.3] Z=0 BOX   ||
// || | - proceed  : +1:PROCEED   ( Leaf 0..2 audits, 13-slot canonical table & 0xFF anchor verified cleanly )          | || [C.3] POS_1     ||
// || | - await    : 0:AWAIT      ( EscapeDomain 0xF7 or AWAIT 0xF5 paused cleanly for dual-reader disk validation )    | || [C.3] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Band gap, duplicate macro/symbol, or ParityMismatch rolls back cleanly )            | || [C.3] POS_3     ||
// || | - halt     : NULL:HALT    ( Unrecoverable Halt 0xF3, Watchdog 0xFC, or FaithNet 0xFF tamper halts boot )        | || [C.3] POS_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// || +---[ C.4: Canonical Module Seal & Triadic 3rd Key Witness | Z=-1 SANCTUARY ]-------------------------------------+ || [C.4] Z=0 BOX   ||
/** Canonical Track 0 Floor 2A Leaf 2 module identifier matching Block 1 `@id`. */                                   // | || [C.4] DOC_MID   ||
pub const SENTINELS_TABLE_MODULE_ID: &str = "omnicode.track0.bedrock.sentinels.table";                               // | || [C.4] MID_VAL   ||
// ||   : @scripture_third_key Acts 12:5 (open:WEB) [C112.134[00+++]]                                                   : || [C.4] 3RD_KEY   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// +======================================================================================================================+===================+
