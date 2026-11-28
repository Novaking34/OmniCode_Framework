// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 2A Leaf 0 Tryte5 Alphabet & Sentinel Codes (Rust)       | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/bedrock/sentinels/codes.rs                         | || [M.1] FILE      ||
// || | @id            omnicode.track0.bedrock.sentinels.codes                                                          | || [M.2] IDENTITY  ||
// || | @group         track0.bedrock.rust                                                                              | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 2A Leaf 0 Tryte5 Alphabet & 0xF3..0xFF Sentinel Codes                    | || [M.2] LAYER     ||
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
// || | @role          1:1 Rust no_std Mirror of sentinels/codes.h (0..242 Payload vs 0xF3..0xFF Control Byte Alphabet) | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 2A Leaf 0)                              | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 bare_metal no_std + std | C sentinels/codes.h ABI parity                   | || [M.5] CHASSIS   ||
// || | @scale         O(1) const Tryte5 byte predicate & SentinelCode 0xF3..=0xFF mapping                              | || [M.5] SCALE     ||
// || | @seams         peers: include/bedrock/sentinels/codes.h | out: sentinels/{dispatch,table}, crate::scan          | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | || [M.6] INVAR 1   ||
// || |                2. Strictly pure core:: only (#![no_std], zero std, zero unsafe, ZERO crate::scan dependency).   | || [M.6] INVAR 2   ||
// || |                3. Enforces 0..=242 payload, 243..=255 sentinels & 0xFF == TritNullSentinel parity with codes.h. | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Psalms 127:5                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "Happy is the man that hath his quiver full of them: they shall not be ashamed, but they shall speak with"  : || [Z:-1] ANCHOR   ||
// ||   :   "the enemies in the gate." [C66.88[0--+0]]                                                                  : || [Z:-1] ANCHOR2  ||
// ||   : @scripture_web Acts 12:14                                                                                     : || [Z:-1] WEB (+1) ||
// ||   :   "When she recognized Peter's voice, she didn't open the gate for joy, but ran in, and reported that Peter"  : || [Z:-1] LIGHT    ||
// ||   :   "was standing in front of the gate." [C112.135[0+---]]                                                      : || [Z:-1] LIGHT2   ||
// ||   : @principle     Tryte5 byte codes 0xF3..0xFF mirror C sentinel codes 1:1 with zero upstream parser deps        : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:aad65e6a61e490643ddb4361:33221460d1d73f220af550ab4d0720de8243b6145718906a      : || [SEAL] V2:OPEN  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Defines all 13 reserved stop-code byte values and separates them cleanly from data.  : || [Z:-1] HUMAN    ||
// ||   :   For Systems Programmers & Architects: Pure core-only 1:1 mirror of sentinels/codes.h with zero crate::scan  : || [Z:-1] ENGINE   ||
// ||   :     imports so scan can cite SentinelCode::* trap bytes acyclically without circular dependency entanglement. : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tryte5 Radix & 0xF3..0xFF Enum   | [Z:+1] OPN      || [Z:+1] OPENING  ||
// || Chambers: O.1 Docs | O.2 Firewall | O.3 Radix Consts | O.4 SentinelCode | O.5 Model | O.6 Gate                      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Module Documentation & Pure Core Contract | Z=0 MACHINE SURFACE ]--------------------------------------+ || [O.1] Z=0 BOX   ||
/*! Floor 2A Leaf 0 `Tryte5` radix bounds and out-of-band sentinel codes (`0xF3..=0xFF`). */                         // | || [O.1] MOD_D1    ||
/*! */                                                                                                               // | || [O.1] MOD_D2    ||
/*! ### For Everyday Builders & Non-Programmers */                                                                   // | || [O.1] MOD_D3    ||
/*! Reserves byte values `243..=255` as unambiguous stop lights above regular data `0..=242`. */                     // | || [O.1] MOD_D4    ||
/*! */                                                                                                               // | || [O.1] MOD_D5    ||
/*! ### For Systems Programmers & Engine Architects */                                                               // | || [O.1] MOD_D6    ||
/*! Pure `core` 1:1 mirror of `sentinels/codes.h` with zero `crate::scan` imports. */                                // | || [O.1] MOD_D7    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Zero-Std, Zero-Dep & Zero-Cycle Firewall | Z=0 FIREWALL ]----------------------------------------------+ || [O.2] Z=0 BOX   ||
// Pure Floor 2A codes leaf: #![no_std], zero std, zero unsafe & zero scan deps.                                     // | || [O.2] CORE_ONLY ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Tryte5 Radix, Bridge & Boundary Constants | Z=0 PINS ]-------------------------------------------------+ || [O.3] Z=0 BOX   ||
/** Track 0 Floor 2A sentinels ABI interface revision pinned to Rev 5. */                                            // | || [O.3] DOC_REV   ||
pub const SENTINELS_INTERFACE_REV: u8 = 5;                                                                           // | || [O.3] REV5      ||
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
/** Universal `0xFF` NULL/Void sentinel matched 1:1 to FaithNet `TritNullSentinel`. */                               // | || [O.3] DOC_FNULL ||
pub const FAITHNET_NULL_BYTE: u8 = 0xFF;                                                                             // | || [O.3] FN_NULL   ||
/** Balanced trits needed for lossless binary-byte bridge (`3^6 = 729 > 256`). */                                    // | || [O.3] DOC_BRTR  ||
pub const BINARY_BRIDGE_TRITS: u8 = 6;                                                                               // | || [O.3] BR_TRIT   ||
/** Radix states in the 6-trit lossless binary bridge (`3^6 = 729`). */                                              // | || [O.3] DOC_BRST  ||
pub const BINARY_BRIDGE_STATES: u16 = 729;                                                                           // | || [O.3] BR_STAT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: Out-of-Band Tryte5 Sentinel Code Alphabet (0xF3..=0xFF) | Z=0 SURFACE ]--------------------------------+ || [O.4] Z=0 BOX   ||
/** All 13 canonical out-of-band `Tryte5` sentinel byte codes (`0xF3..=0xFF`). */                                    // | || [O.4] DOC_SC    ||
#[repr(u8)]                                                                                                          // | || [O.4] SC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] SC_DRV    ||
pub enum SentinelCode {                                                                                              // | || [O.4] EN_SC     ||
    /** `243` (`0xF3`) -- Immediate protective halt on unrecoverable breach. */                                      // | || [O.4] SC_F3D    ||
    Halt = 0xF3,                                                                                                     // | || [O.4] SC_F3     ||
    /** `244` (`0xF4`) -- Revert step and repair on active contradiction. */                                         // | || [O.4] SC_F4D    ||
    Rollback = 0xF4,                                                                                                 // | || [O.4] SC_F4     ||
    /** `245` (`0xF5`) -- Neutral pause awaiting review or clock alignment. */                                       // | || [O.4] SC_F5D    ||
    Await = 0xF5,                                                                                                    // | || [O.4] SC_F5     ||
    /** `246` (`0xF6`) -- All prerequisites verified; forward flow cleared. */                                       // | || [O.4] SC_F6D    ||
    Proceed = 0xF6,                                                                                                  // | || [O.4] SC_F6     ||
    /** `247` (`0xF7`) -- Stream prefix guarding `VX02`/UTF-8 boundaries. */                                         // | || [O.4] SC_F7D    ||
    EscapeDomain = 0xF7,                                                                                             // | || [O.4] SC_F7     ||
    /** `248` (`0xF8`) -- MMIO, PCI, UART, or peripheral bus alignment fault. */                                     // | || [O.4] SC_F8D    ||
    TrapBus = 0xF8,                                                                                                  // | || [O.4] SC_F8     ||
    /** `249` (`0xF9`) -- Arena, buffer, ring-queue, or register ceiling breach. */                                  // | || [O.4] SC_F9D    ||
    TrapBounds = 0xF9,                                                                                               // | || [O.4] SC_F9     ||
    /** `250` (`0xFA`) -- Asynchronous hardware IRQ or cooperative yield signal. */                                  // | || [O.4] SC_FAD    ||
    TrapIrqPreempt = 0xFA,                                                                                           // | || [O.4] SC_FA     ||
    /** `251` (`0xFB`) -- FNV-1a checksum, ECC, or wire-sector integrity fault. */                                   // | || [O.4] SC_FBD    ||
    TrapParityCrc = 0xFB,                                                                                            // | || [O.4] SC_FB     ||
    /** `252` (`0xFC`) -- Monotonic `clock` (`@[-6]`) stall or infinite loop trip. */                                // | || [O.4] SC_FCD    ||
    TrapWatchdog = 0xFC,                                                                                             // | || [O.4] SC_FC     ||
    /** `253` (`0xFD`) -- Battery critical, thermal ceiling, or power throttle. */                                   // | || [O.4] SC_FDD    ||
    TrapThermalPower = 0xFD,                                                                                         // | || [O.4] SC_FD     ||
    /** `254` (`0xFE`) -- Reserved hardware trap slot preventing ad-hoc magic bytes. */                              // | || [O.4] SC_FED    ||
    TrapReserved = 0xFE,                                                                                             // | || [O.4] SC_FE     ||
    /** `255` (`0xFF`) -- Universal Void/NULL locked 1:1 to FaithNet `0xFF`. */                                      // | || [O.4] SC_FFD    ||
    TritNullSentinel = 0xFF,                                                                                         // | || [O.4] SC_FF     ||
}                                                                                                                    // | || [O.4] EN_SC_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: 0..=242 carries data while 243..=255 acts as dedicated out-of-band hardware lights.    : || [O.5] HUMAN     ||
// ||   : For Systems Programmers & Architects: Pure #[repr(u8)] SentinelCode enum lets scan cite traps without cycles. : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture no_std=true|zero_deps=true|zero_heap=true|repr_c=true|zero_unsafe=true                        : || [O.6] PROMISE   ||
// ||   : Tryte5 radix pins and SentinelCode discriminants locked; entering Block 3 alphabet predicates.                : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Byte Codecs & Plane Predicates           | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Org Map: [B.0] Index | [B.1] SentinelCode Decode/Encode | [B.2] Plane Predicates | [B.3] WHY & Contract             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart & Operational Cogs | Z=0 NAVIGATION MAP ]-------------------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]   Code Decode  : `SentinelCode::from_byte` and `SentinelCode::as_byte`.                        | || [B.0] COG_1     ||
// || | - [B.2] {Circle}   Plane Checks : `is_data_byte`, `is_tryte5_data`, `is_sentinel_byte`.                         | || [B.0] COG_2     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] O(1) SentinelCode Byte Codec | Z=0 COGS ]-----------------------------------------------------+ || [B.1] Z=0 BOX   ||
impl SentinelCode {                                                                                                  // | || [B.1] IMPL_SC   ||
    /** Decodes a raw byte into a [`SentinelCode`] if inside `243..=255`. */                                         // | || [B.1] SC_FBDOC  ||
    /** */                                                                                                           // | || [B.1] SC_FBD2   ||
    /** # Examples */                                                                                                // | || [B.1] SC_FBD3   ||
    /** ``` */                                                                                                       // | || [B.1] SC_FBD4   ||
    /** use omnicode_track0::sentinels::codes::SentinelCode; */                                                      // | || [B.1] SC_FBD5   ||
    /** assert_eq!(SentinelCode::from_byte(0xFF), Some(SentinelCode::TritNullSentinel)); */                          // | || [B.1] SC_FBD6   ||
    /** assert_eq!(SentinelCode::from_byte(242), None); */                                                           // | || [B.1] SC_FBD7   ||
    /** ``` */                                                                                                       // | || [B.1] SC_FBD8   ||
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
    /** */                                                                                                           // | || [B.1] SC_ABD2   ||
    /** # Examples */                                                                                                // | || [B.1] SC_ABD3   ||
    /** ``` */                                                                                                       // | || [B.1] SC_ABD4   ||
    /** use omnicode_track0::sentinels::codes::SentinelCode; */                                                      // | || [B.1] SC_ABD5   ||
    /** assert_eq!(SentinelCode::Halt.as_byte(), 0xF3); */                                                           // | || [B.1] SC_ABD6   ||
    /** ``` */                                                                                                       // | || [B.1] SC_ABD7   ||
    #[must_use]                                                                                                      // | || [B.1] SC_ABMU   ||
    pub const fn as_byte(self) -> u8 { self as u8 }                                                                  // | || [B.1] SC_AB     ||
}                                                                                                                    // | || [B.1] END_SC    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: {Circle} O(1) Payload vs Sentinel Control Plane Predicates | Z=0 COGS ]--------------------------------+ || [B.2] Z=0 BOX   ||
/** Returns `true` when `b` carries valid packed `Tryte5` data (`0..=242`). */                                       // | || [B.2] DOC_DATA  ||
/** */                                                                                                               // | || [B.2] DOC_DT2   ||
/** # Examples */                                                                                                    // | || [B.2] DOC_DT3   ||
/** ``` */                                                                                                           // | || [B.2] DOC_DT4   ||
/** assert!(omnicode_track0::sentinels::codes::is_data_byte(242)); */                                                // | || [B.2] DOC_DT5   ||
/** ``` */                                                                                                           // | || [B.2] DOC_DT6   ||
#[must_use]                                                                                                          // | || [B.2] MU_DATA   ||
pub const fn is_data_byte(b: u8) -> bool { b <= DATA_BYTE_MAX }                                                      // | || [B.2] FN_DATA   ||
/** C-header parity alias for [`is_data_byte`] matching `omni_is_tryte5_data`. */                                    // | || [B.2] DOC_TRY5  ||
#[must_use]                                                                                                          // | || [B.2] MU_TRY5   ||
pub const fn is_tryte5_data(b: u8) -> bool { is_data_byte(b) }                                                       // | || [B.2] FN_TRY5   ||
/** Returns `true` when `b` belongs to the out-of-band sentinel plane (`243..=255`). */                              // | || [B.2] DOC_SENT  ||
#[must_use]                                                                                                          // | || [B.2] MU_SENT   ||
pub const fn is_sentinel_byte(b: u8) -> bool { b >= SENTINEL_BYTE_MIN }                                              // | || [B.2] FN_SENT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||                                                                                                                     || [Z:-1] OPEN     ||
// ||   + - [ WHY: Dual-Audience Leaf 0 Sentinel Code Rationale | Z=-1 RECESSED SANCTUARY ] ----------------------------+ || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Groups Tryte5 data bounds and stop-byte codes cleanly on one self-contained card.      : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Pure leaf matching sentinels/codes.h 1:1 with zero crate::scan imports. : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [Z:-1] GATE     ||
// ||   + - [ Contract & Block 4 Handoff (BODY --> AUDIT) | Z=-1 SANCTUARY ] -------------------------------------------+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=2|no_std=true|zero_heap=true                                  : || [Z:-1] PROMISE  ||
// ||   : @body_contract+ zero_unsafe=true|no_leak=true                                                                 : || [Z:-1] PROMISE+ ||
// ||   : BODY --> AUDIT hands Tryte5 radix bounds & SentinelCode codecs cleanly to Block 4 pins.                       : || [Z:-1] READY    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | 5 Static Alphabet Pins, Self-Audit & 4-Section Suite         | [Z:+1] AUDIT       || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] QA Index | [A.1] Static Pins | [A.2] Self-Audit | [A.3] Signal Triad | [A.4] Suite             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: QA INDEX & AUDIT --> CLOSING GATE | Z=0 ATRIUM ]-------------------------------------------------------+ || [A.0] Z=0 BOX   ||
// ||   + - [ A.0 SANCTUARY: Dual WHY, Signal Triad & Contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - + || [Z:-1] SANCTUARY||
// ||   : WHY Everyday: Confirms regular bytes 0..=242 and sentinel bytes 243..=255 never collide cleanly.              : || [A.0] HUMAN     ||
// ||   : WHY Systems: Verification locks 5 const asserts; Validation exercises codes_self_audit() plus 4 test sections.: || [A.0] ENGINE    ||
// ||   : Signal Triad: Catch=Option::None | Throw=Err(...) on codes_self_audit | Tripwire=5 const partition pins.      : || [A.0] TRIAD     ||
// ||   : T4 Tripwires: +1:PROCEED | 0:AWAIT (code active) | -1:ROLLBACK (Err) | NULL:HALT (static assert panic).       : || [A.0] T4_GATE   ||
// ||   : @audit_contract archetype=rust_qa_bench|verify=static_pins|validate=4_sections                                : || [A.0] CONTRACT  ||
// ||   : @audit_contract+ static_asserts=5|self_audit=true|unit_tests=4|four_sections=true                             : || [A.0] CONTRACT+ ||
// ||   : @audit_contract+ t4_tripwires=true|zero_heap=true|no_leak=true                                                : || [A.0] CONTRACT2 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: [VERIFY] Five Compile-Time Tryte5 & 0xFF Pins | Z=0 PINS ]---------------------------------------------+ || [A.1] Z=0 BOX   ||
const _: () = assert!(DATA_BYTE_MAX as u16 + 1 == SENTINEL_BYTE_MIN as u16);                                         // | || [A.1] PIN_SPLIT ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_SPN1  ||
    SENTINEL_BYTE_MAX as usize - SENTINEL_BYTE_MIN as usize + 1 == SENTINEL_COUNT                                    // | || [A.1] PIN_SPN2  ||
);                                                                                                                   // | || [A.1] PIN_SPN3  ||
const _: () = assert!(FAITHNET_NULL_BYTE == SENTINEL_BYTE_MAX);                                                      // | || [A.1] PIN_0XFF  ||
const _: () = assert!(RADIX_STATES + SENTINEL_COUNT as u16 == 256);                                                  // | || [A.1] PIN_256   ||
const _: () = assert!((SIGNED_MAX - SIGNED_MIN + 1) as u16 == RADIX_STATES);                                         // | || [A.1] PIN_SYM   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: [VALIDATE] Pure In-Memory Codes Self-Audit Probe | Z=0 AUDIT ]-----------------------------------------+ || [A.2] Z=0 BOX   ||
/** Verifies Tryte5 byte partitioning, codecs, and FaithNet `0xFF` null mapping cleanly. */                          // | || [A.2] DOC_SA1   ||
/** */                                                                                                               // | || [A.2] DOC_SA2   ||
/** # Returns */                                                                                                     // | || [A.2] DOC_SA3   ||
/** `Ok(())` when data `0..=242`, sentinels `243..=255` & `0xFF` decode match cleanly. */                            // | || [A.2] DOC_SA4   ||
/** */                                                                                                               // | || [A.2] DOC_SA5   ||
/** # Errors */                                                                                                      // | || [A.2] DOC_SA6   ||
/** Returns static diagnostic string if byte boundary predicates or codes drift. */                                  // | || [A.2] DOC_SA7   ||
/** */                                                                                                               // | || [A.2] DOC_SA8   ||
/** # Examples */                                                                                                    // | || [A.2] DOC_SA9   ||
/** ``` */                                                                                                           // | || [A.2] DOC_SA10  ||
/** assert!(omnicode_track0::sentinels::codes::codes_self_audit().is_ok()); */                                       // | || [A.2] DOC_SA11  ||
/** ``` */                                                                                                           // | || [A.2] DOC_SA12  ||
pub fn codes_self_audit() -> Result<(), &'static str> {                                                              // | || [A.2] FN_SA     ||
    if !is_data_byte(0)                                                                                              // | || [A.2] SA_D0     ||
        || !is_tryte5_data(242)                                                                                      // | || [A.2] SA_D242   ||
        || is_tryte5_data(243)                                                                                       // | || [A.2] SA_S243   ||
        || !is_sentinel_byte(243)                                                                                    // | || [A.2] SA_SN243  ||
        || !is_sentinel_byte(255)                                                                                    // | || [A.2] SA_SN255  ||
    {                                                                                                                // | || [A.2] SA_BRK    ||
        return Err("codes self-audit failed: payload/sentinel partition drifted");                                   // | || [A.2] SA_ERR1   ||
    }                                                                                                                // | || [A.2] SA_EBRK   ||
    if SentinelCode::from_byte(FAITHNET_NULL_BYTE) != Some(SentinelCode::TritNullSentinel)                           // | || [A.2] SA_FF     ||
        || SentinelCode::from_byte(242).is_some()                                                                    // | || [A.2] SA_242    ||
    {                                                                                                                // | || [A.2] SA_BRK2   ||
        return Err("codes self-audit failed: 0xFF or payload SentinelCode decode drifted");                          // | || [A.2] SA_ERR2   ||
    }                                                                                                                // | || [A.2] SA_EBRK2  ||
    Ok(())                                                                                                           // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: [TRIAD] Leaf 0 Alphabet Signal Triad Summary | Z=0 TRIAD ]---------------------------------------------+ || [A.3] Z=0 BOX   ||
// Catch: Option::None on 0..=242 payload | Throw: Err(...) on codes_self_audit.                                     // | || [A.3] NOTE1     ||
// Tripwire: 5 compile-time const assert partition pins & FaithNet 0xFF parity.                                      // | || [A.3] NOTE2     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// ||                                                                                                                     || [A.4] OPEN      ||
// || +---[ A.4: [EMERGE] Four-Section Ontological Unit Tests (Always Pass..Emergence) | Z=0 SUITE ]--------------------+ || [A.4] Z=0 BOX   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW     ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_SUP   ||
    #[test]                                                                                                          // | || [A.4] T1_ATT    ||
    fn test_codes_sec1_always_pass_decode_and_radix() {                                                              // | || [A.4] T1_FN     ||
        assert_eq!(SentinelCode::Halt.as_byte(), 0xF3);                                                              // | || [A.4] T1_A1     ||
        assert_eq!(SentinelCode::TritNullSentinel.as_byte(), FAITHNET_NULL_BYTE);                                    // | || [A.4] T1_A2     ||
        assert!(is_tryte5_data(242));                                                                                // | || [A.4] T1_A3     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    #[test]                                                                                                          // | || [A.4] T2_ATT    ||
    fn test_codes_sec2_never_fail_rejects_payload_bytes() {                                                          // | || [A.4] T2_FN     ||
        for b in 0u8..=242 {                                                                                         // | || [A.4] T2_LP     ||
            assert!(is_data_byte(b) && !is_sentinel_byte(b));                                                        // | || [A.4] T2_A1     ||
            assert_eq!(SentinelCode::from_byte(b), None);                                                            // | || [A.4] T2_A2     ||
        }                                                                                                            // | || [A.4] T2_ELP    ||
    }                                                                                                                // | || [A.4] T2_END    ||
    #[test]                                                                                                          // | || [A.4] T3_ATT    ||
    fn test_codes_sec3_invariants_exact_13_sentinels() {                                                             // | || [A.4] T3_FN     ||
        let mut count = 0usize;                                                                                      // | || [A.4] T3_CNT    ||
        for b in 243u8..=255 {                                                                                       // | || [A.4] T3_LP     ||
            let code = SentinelCode::from_byte(b).unwrap();                                                          // | || [A.4] T3_GET    ||
            assert_eq!(code.as_byte(), b);                                                                           // | || [A.4] T3_EQ     ||
            assert!(is_sentinel_byte(b) && !is_tryte5_data(b));                                                      // | || [A.4] T3_CHK    ||
            count += 1;                                                                                              // | || [A.4] T3_INC    ||
        }                                                                                                            // | || [A.4] T3_ELP    ||
        assert_eq!(count, SENTINEL_COUNT);                                                                           // | || [A.4] T3_A1     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    #[test]                                                                                                          // | || [A.4] T4_ATT    ||
    fn test_codes_sec4_emergence_self_audit_and_seal() {                                                             // | || [A.4] T4_FN     ||
        assert!(codes_self_audit().is_ok());                                                                         // | || [A.4] T4_A1     ||
        assert!(is_codes_ready());                                                                                   // | || [A.4] T4_A2     ||
        assert_eq!(codes_status(), "READY");                                                                         // | || [A.4] T4_A3     ||
        assert_eq!(SENTINELS_CODES_MODULE_ID, "omnicode.track0.bedrock.sentinels.codes");                            // | || [A.4] T4_A4     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Codes Port, Readiness, T4 Switch & Seal                          | [Z:+1] CLOSING          || [Z:+1] CLOSING  ||
// || AUDIT --> CLOSING | Chambers: C.0 Index | C.1 Exec [OMIT] | C.2 Readiness | C.3 T4 Switch | C.4 Seal & WEB          || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX (C.0 -> C.1..C.4), GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]-------------------------------+ || [C.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms Tryte5 data bytes and sentinel stop bytes lock cleanly without colliding anywhere.       | || [C.0] HUMAN     ||
// || | WHY Systems: Exposes is_codes_ready(), codes_status(), SENTINELS_CODES_MODULE_ID & 4 T4 switch states cleanly.  | || [C.0] ENGINE    ||
// || | - [C.1] [EXEC] [OMITTED]          : Leaf 0 alphabet only; composite execution lives in table.rs & sentinels/mod.| || [C.0] ITEM_1    ||
// || | - [C.2] Readiness Handshake       : `is_codes_ready()` & `codes_status()` probe for dispatch.rs, table & scan.  | || [C.0] ITEM_2    ||
// || | - [C.3] Quad-State T4 Switch      : Explicit +1:PROCEED | 0:AWAIT | -1:ROLLBACK | NULL:HALT verdicts.           | || [C.0] ITEM_3    ||
// || | - [C.4] Canonical Module Seal     : `SENTINELS_CODES_MODULE_ID` & Triadic 3rd Key Witness.                      | || [C.0] ITEM_4    ||
// || | GATE: AUDIT --> CLOSING verified via codes_self_audit & 4 ontological sections.                                 | || [C.0] GATE      ||
// || | @closing_contract archetype=rust_closing|readiness_probe=true|module_id=true                                    | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                    | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: [EXEC] [OMITTED] Codes Leaf Readiness Anchor | Z=0 PORT ]----------------------------------------------+ || [C.1] Z=0 BOX   ||
// Pure Leaf 0 codes module: no [EXEC] side effects; execution probes dwell in table.rs / mod.rs.                    // | || [C.1] LEAF_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Readiness Handshake Marker | Z=0 PORT ]----------------------------------------------------------------+ || [C.2] Z=0 BOX   ||
/** Returns `true` when Leaf 0 Tryte5 sentinel codes self-audit passes cleanly. */                                   // | || [C.2] DOC_RD1   ||
/** */                                                                                                               // | || [C.2] DOC_RD2   ||
/** # Examples */                                                                                                    // | || [C.2] DOC_RD3   ||
/** ``` */                                                                                                           // | || [C.2] DOC_RD4   ||
/** assert!(omnicode_track0::sentinels::codes::is_codes_ready()); */                                                 // | || [C.2] DOC_RD5   ||
/** ``` */                                                                                                           // | || [C.2] DOC_RD6   ||
#[must_use]                                                                                                          // | || [C.2] RD_MU     ||
pub fn is_codes_ready() -> bool {                                                                                    // | || [C.2] RD_FN     ||
    codes_self_audit().is_ok()                                                                                       // | || [C.2] RD_RET    ||
}                                                                                                                    // | || [C.2] RD_END    ||
/** Returns `"READY"` when Leaf 0 alphabet checks pass, or `"UNAVAILABLE"` on drift. */                              // | || [C.2] DOC_ST1   ||
/** */                                                                                                               // | || [C.2] DOC_ST2   ||
/** # Examples */                                                                                                    // | || [C.2] DOC_ST3   ||
/** ``` */                                                                                                           // | || [C.2] DOC_ST4   ||
/** assert_eq!(omnicode_track0::sentinels::codes::codes_status(), "READY"); */                                       // | || [C.2] DOC_ST5   ||
/** ``` */                                                                                                           // | || [C.2] DOC_ST6   ||
#[must_use]                                                                                                          // | || [C.2] ST_MU     ||
pub fn codes_status() -> &'static str {                                                                              // | || [C.2] ST_FN     ||
    if is_codes_ready() { "READY" } else { "UNAVAILABLE" }                                                           // | || [C.2] ST_RET    ||
}                                                                                                                    // | || [C.2] ST_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Quad-State T4 Execution Switch | Z=0 SWITCH ]----------------------------------------------------------+ || [C.3] Z=0 BOX   ||
// || | - proceed  : +1:PROCEED   ( Validated 0..=242 vs 243..=255 split, 0xF3..=0xFF codes & 0xFF NULL anchor )        | || [C.3] POS_1     ||
// || | - await    : 0:AWAIT      ( Sentinel codes loaded; awaiting O(1) dispatch.rs & table.rs layer mount )           | || [C.3] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Out-of-bounds byte decoded to Option::None cleanly without panicking )              | || [C.3] POS_3     ||
// || | - halt     : NULL:HALT    ( Compile-time 256-slot radix or FaithNet 0xFF static assertion failed )              | || [C.3] POS_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// || +---[ C.4: Canonical Module Seal & Triadic 3rd Key Witness | Z=-1 SANCTUARY ]-------------------------------------+ || [C.4] Z=0 BOX   ||
/** Canonical Track 0 Floor 2A Leaf 0 module identifier matching Block 1 `@id`. */                                   // | || [C.4] DOC_MID   ||
pub const SENTINELS_CODES_MODULE_ID: &str = "omnicode.track0.bedrock.sentinels.codes";                               // | || [C.4] MID_VAL   ||
// ||   : @scripture_third_key Romans 16:15 (open:WEB) [C116.171[+-0--]]                                                : || [C.4] 3RD_KEY   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// +======================================================================================================================+===================+
