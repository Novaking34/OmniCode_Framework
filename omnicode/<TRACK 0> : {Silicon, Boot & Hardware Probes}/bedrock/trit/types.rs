// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 2C Leaf 0 Dual-Rail & Bit-Trit Silicon Types (Rust)     | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/bedrock/trit/types.rs                              | || [M.1] FILE      ||
// || | @id            omnicode.track0.bedrock.trit.types                                                               | || [M.2] IDENTITY  ||
// || | @group         track0.bedrock.rust                                                                              | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 2C Leaf 0 (Dual-Rail 2b Atoms, Pack Tags, Walls & DualRail8..64 PODs)    | || [M.2] LAYER     ||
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
// || | @system        OmniCode Track 0 Balanced Ternary Silicon Substrate                                              | || [M.4] SYSTEM    ||
// || | @role          1:1 Rust no_std Mirror of trit/types.h (Bit-Trit Tower, DualRail8..64, WallPolicy & T4Trit)      | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; no_std pure core Floor 2C Leaf 0)                             | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 #![no_std] pure core | zero_unsafe | ALLOC_ZERO_HEAP                       | || [M.5] CHASSIS   ||
// || | @scale         O(1) stack-only repr(C) PODs & branchless 2b dual-rail helpers matching trit/types.h 1:1         | || [M.5] SCALE     ||
// || | @seams         in: sentinels/codes.rs | out: trit/{codec,arith,mod}.rs, registers/, trit/types.h                | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | || [M.6] INVAR 1   ||
// || |                2. Strictly pure core:: only (#![no_std], zero std, zero unsafe, ZERO higher libtrit deps).      | || [M.6] INVAR 2   ||
// || |                3. DualRail{8,16,32,64} are #[repr(C)] with sizes 2/4/8/16B and `(pos & neg) == 0` NULL guards.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv 2 Samuel 14:27                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "And unto Absalom there were born three sons, and one daughter, whose name was Tamar: she was a woman of"   : || [Z:-1] ANCHOR   ||
// ||   :   "a fair countenance." [C34.121[00000]]                                                                      : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web 1 Timothy 6:16                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "who alone has immortality, dwelling in unapproachable light; whom no man has seen, nor can see: to whom"   : || [Z:-1] LIGHT    ||
// ||   :   "be honor and eternal power. Amen." [C122.158[0++0+]]                                                       : || [Z:-1] LIGHT+   ||
// ||   : @principle     Mirror dual-rail POD representations and Bit-Trit Tower bounds 1:1 in safe no_std Rust         : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:7913b5967a353bd7ac84d5b9:c7d576700088f70e3956ff21d562c7a351b7c503c2d94f4b      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Holds dual-rail wire labels (-1/0/+1/NULL), pack mode names, and fixed ternary word  : || [Z:-1] HUMAN    ||
// ||   :     containers in safe pure Rust matching C headers byte-for-byte.                                            : || [Z:-1] HUMAN2   ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2C Leaf 0 exporting T4Trit, PackMode, WallPolicy,        : || [Z:-1] ENGINE   ||
// ||   :     TritError, and #[repr(C)] DualRail{8,16,32,64} PODs atop sentinels::codes without cyclic imports.         : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Dual-Rail Atoms, Bounds & PODs  | [Z:+1] OPN       || [Z:+1] OPENING  ||
// || Chambers: O.1 Docs | O.2 Firewall | O.3 Tower Pins | O.4 DualRail Enums/PODs | O.5 Model | O.6 Gate                 || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Module Documentation & Pure Core Contract | Z=0 MACHINE SURFACE ]--------------------------------------+ || [O.1] Z=0 BOX   ||
/*! Floor 2C Leaf 0 dual-rail balanced ternary atoms, Bit-Trit Tower bounds & POD structs. */                        // | || [O.1] DOC_1     ||
/*! */                                                                                                               // | || [O.1] DOC_SP    ||
/*! ### For Systems Programmers & Engine Architects */                                                               // | || [O.1] DOC_SYS   ||
/*! Pure `core` 1:1 mirror of `include/bedrock/trit/types.h` cleanly. */                                             // | || [O.1] DOC_2     ||
use crate::sentinels::codes::SentinelCode;                                                                           // | || [O.1] USE_SENT  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Zero-Std, Zero-Dep & Zero-Unsafe Firewall | Z=0 FIREWALL ]---------------------------------------------+ || [O.2] Z=0 BOX   ||
// Pure Floor 2C types leaf: #![no_std], pure core, zero unsafe & zero allocations.                                  // | || [O.2] CORE_ONLY ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Bit-Trit Tower Rungs (1..8 Skip 6) & DualRail Bench Ceilings | Z=0 PINS ]------------------------------+ || [O.3] Z=0 BOX   ||
/** Track 0 Floor 2C balanced ternary ABI interface revision pinned to Rev 5. */                                     // | || [O.3] DOC_REV   ||
pub const TRIT_INTERFACE_REV: u8 = 5;                                                                                // | || [O.3] REV5      ||
/** Active binary rungs in the Bit-Trit Tower (`1, 2, 3, 4, 5, 7, 8`). */                                            // | || [O.3] DOC_RNG   ||
pub const TRIT_TOWER_ACTIVE_RUNGS: u8 = 7;                                                                           // | || [O.3] RUNGS     ||
/** Binary rung skipped cleanly (`3^3=27` fits 5b; `3^4=81` requires 7b). */                                         // | || [O.3] DOC_SKP   ||
pub const TRIT_TOWER_SKIP_RUNG: u8 = 6;                                                                              // | || [O.3] SKIP      ||
/** Number of binary wires forming one dual-rail balanced trit (`2`). */                                             // | || [O.3] DOC_WIR   ||
pub const TRIT_DUAL_RAIL_BITS: u8 = 2;                                                                               // | || [O.3] BITS      ||
/** Count of canonical 8-bit Silicon Packing Map layout modes (`8`). */                                              // | || [O.3] DOC_PKC   ||
pub const TRIT_PACK_MODE_COUNT: u8 = 8;                                                                              // | || [O.3] PACKS     ||
/** Count of arithmetic overflow wall enforcement policies (`4`). */                                                 // | || [O.3] DOC_WLC   ||
pub const TRIT_WALL_POLICY_COUNT: u8 = 4;                                                                            // | || [O.3] WALLS     ||
/** Dual-rail 2-bit code matching `OMNI_RAIL_ZERO` (`00` = Flux `0`). */                                             // | || [O.3] DOC_RZ    ||
pub const RAIL_ZERO: u8 = 0;                                                                                         // | || [O.3] RZ        ||
/** Dual-rail 2-bit code matching `OMNI_RAIL_POS1` (`01` = `+1`). */                                                 // | || [O.3] DOC_RP    ||
pub const RAIL_POS1: u8 = 1;                                                                                         // | || [O.3] RP        ||
/** Dual-rail 2-bit code matching `OMNI_RAIL_NEG1` (`10` = `-1`). */                                                 // | || [O.3] DOC_RN    ||
pub const RAIL_NEG1: u8 = 2;                                                                                         // | || [O.3] RN        ||
/** Dual-rail 2-bit code matching `OMNI_RAIL_NULL` (`11` = `NULL` fault). */                                         // | || [O.3] DOC_RX    ||
pub const RAIL_NULL: u8 = 3;                                                                                         // | || [O.3] RX        ||
/** Balanced trits in one 5-bit `Tribble3` (`3`). */                                                                 // | || [O.3] DOC_T3T   ||
pub const TRIBBLE3_TRITS: u8 = 3;                                                                                    // | || [O.3] T3_T      ||
/** Total states in one `Tribble3` (`3^3 = 27`). */                                                                  // | || [O.3] DOC_T3S   ||
pub const TRIBBLE3_STATES: u16 = 27;                                                                                 // | || [O.3] T3_S      ||
/** Minimum signed integer value in a 3-trit `Tribble3` (`-13`). */                                                  // | || [O.3] DOC_T3MN  ||
pub const TRIBBLE3_SIGNED_MIN: i8 = -13;                                                                             // | || [O.3] T3_MN     ||
/** Maximum signed integer value in a 3-trit `Tribble3` (`+13`). */                                                  // | || [O.3] DOC_T3MX  ||
pub const TRIBBLE3_SIGNED_MAX: i8 = 13;                                                                              // | || [O.3] T3_MX     ||
/** Canonical Word27 architectural trit count (`27`). */                                                             // | || [O.3] DOC_W27   ||
pub const WORD27_TRITS: u8 = 27;                                                                                     // | || [O.3] W27_T     ||
/** Maximum signed positive value of `Word27` (`3,812,798,742,493`). */                                              // | || [O.3] DOC_W27M  ||
pub const WORD27_SIGNED_MAX: i64 = 3_812_798_742_493;                                                                // | || [O.3] W27_M     ||
/** Signed ceiling of an 8-trit dual-rail word (`(3^8 - 1) / 2 = 3280`). */                                          // | || [O.3] DOC_DR8M  ||
pub const DUAL_RAIL8_SIGNED_MAX: i16 = 3280;                                                                         // | || [O.3] DR8_M     ||
/** Signed ceiling of a 16-trit dual-rail word (`(3^16 - 1) / 2 = 21,523,360`). */                                   // | || [O.3] DOC_DR16M ||
pub const DUAL_RAIL16_SIGNED_MAX: i32 = 21_523_360;                                                                  // | || [O.3] DR16_M    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: Dual-Rail Enums & #[repr(C)] DualRail8..64 PODs | Z=0 SURFACE ]----------------------------------------+ || [O.4] Z=0 BOX   ||
/** Four-state balanced ternary wire atom matching C `enum omnicode_t4_trit`. */                                     // | || [O.4] DOC_T4    ||
#[repr(u8)]                                                                                                          // | || [O.4] T4_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] T4_DRV    ||
pub enum T4Trit {                                                                                                    // | || [O.4] EN_T4     ||
    /** Balanced zero (`00` / Flux). */                                                                              // | || [O.4] T4_0_D    ||
    Zero = RAIL_ZERO,                                                                                                // | || [O.4] T4_0      ||
    /** Positive unit (`01` / `+1`). */                                                                              // | || [O.4] T4_P_D    ||
    Pos1 = RAIL_POS1,                                                                                                // | || [O.4] T4_P      ||
    /** Negative unit (`10` / `-1`). */                                                                              // | || [O.4] T4_N_D    ||
    Neg1 = RAIL_NEG1,                                                                                                // | || [O.4] T4_N      ||
    /** Hardware/semantic contradiction trap (`11` / `NULL`). */                                                     // | || [O.4] T4_X_D    ||
    Null = RAIL_NULL,                                                                                                // | || [O.4] T4_X      ||
}                                                                                                                    // | || [O.4] END_T4    ||
/** Eight canonical byte layouts across the Track 0 Bit-Trit Tower. */                                               // | || [O.4] DOC_PK    ||
#[repr(u8)]                                                                                                          // | || [O.4] PK_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PK_DRV    ||
pub enum PackMode {                                                                                                  // | || [O.4] EN_PK     ||
    /** Dense Tryte5 (`0..242`) + 13 control codes (`243..255`). */                                                  // | || [O.4] PK_8_D    ||
    Pack8 = 0,                                                                                                       // | || [O.4] PK_8      ||
    /** 7-bit W^X ASCII payload + 1 parity/lock bit. */                                                              // | || [O.4] PK_71_D   ||
    Pack7Plus1 = 1,                                                                                                  // | || [O.4] PK_71     ||
    /** 5-bit Tribble3 headroom + 3-bit `[d|b1 b0]` T3 packet. */                                                    // | || [O.4] PK_53_D   ||
    Pack5Plus3 = 2,                                                                                                  // | || [O.4] PK_53     ||
    /** Dual 4-bit T4 nibbles or hex lanes. */                                                                       // | || [O.4] PK_44_D   ||
    Pack4Plus4 = 3,                                                                                                  // | || [O.4] PK_44     ||
    /** 4-bit op/control tag + two 2-bit dual-rail trits. */                                                         // | || [O.4] PK_422_D  ||
    Pack4Plus2Plus2 = 4,                                                                                             // | || [O.4] PK_422    ||
    /** Two 3-bit `[d|b1 b0]` packets + one 2-bit dual-rail trit. */                                                 // | || [O.4] PK_332_D  ||
    Pack3Plus3Plus2 = 5,                                                                                             // | || [O.4] PK_332    ||
    /** Quad 2-bit dual-rail lanes (`4x2` = 4 trits per byte). */                                                    // | || [O.4] PK_4X2_D  ||
    Pack4x2 = 6,                                                                                                     // | || [O.4] PK_4X2    ||
    /** Eight single-bit switches / Track 0 limb bitmask. */                                                         // | || [O.4] PK_8X1_D  ||
    Pack8x1 = 7,                                                                                                     // | || [O.4] PK_8X1    ||
}                                                                                                                    // | || [O.4] END_PK    ||
/** Four explicit overflow wall enforcement policies matching C `enum omnicode_wall_policy`. */                      // | || [O.4] DOC_WL    ||
#[repr(u8)]                                                                                                          // | || [O.4] WL_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] WL_DRV    ||
pub enum WallPolicy {                                                                                                // | || [O.4] EN_WL     ||
    /** Fail closed with `TritError::Overflow` / `NULL` trap on boundary exit. */                                    // | || [O.4] WL_T_D    ||
    Trap = 0,                                                                                                        // | || [O.4] WL_T      ||
    /** Clamp saturated at `[-max..+max]` boundary edge. */                                                          // | || [O.4] WL_H_D    ||
    Hold = 1,                                                                                                        // | || [O.4] WL_H      ||
    /** Wrap modulo `3^trits` across balanced range. */                                                              // | || [O.4] WL_W_D    ||
    Wrap = 2,                                                                                                        // | || [O.4] WL_W      ||
    /** Wrap modulo `3^trits` while emitting signed carry trit out. */                                               // | || [O.4] WL_C_D    ||
    Carry = 3,                                                                                                       // | || [O.4] WL_C      ||
}                                                                                                                    // | || [O.4] END_WL    ||
/** Deterministic silicon fault variants mapped 1:1 onto Tryte5 trap sentinels. */                                   // | || [O.4] DOC_ER    ||
#[repr(u8)]                                                                                                          // | || [O.4] ER_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ER_DRV    ||
pub enum TritError {                                                                                                 // | || [O.4] EN_ER     ||
    /** Hardware or semantic `11=NULL` poison detected (`0xF3` HALT). */                                             // | || [O.4] ER_N_D    ||
    NullPoison = SentinelCode::Halt.as_byte(),                                                                       // | || [O.4] ER_N      ||
    /** Division by ternary zero (`0xF8` BUS). */                                                                    // | || [O.4] ER_D_D    ||
    DivideByZero = SentinelCode::TrapBus.as_byte(),                                                                  // | || [O.4] ER_D      ||
    /** Overflow under `WallPolicy::Trap` or range mismatch (`0xF9` BOUNDS). */                                      // | || [O.4] ER_O_D    ||
    Overflow = SentinelCode::TrapBounds.as_byte(),                                                                   // | || [O.4] ER_O      ||
    /** Out-of-band sentinel in payload lane or parity violation (`0xFB` PARITY_CRC). */                             // | || [O.4] ER_P_D    ||
    ParityViolation = SentinelCode::TrapParityCrc.as_byte(),                                                         // | || [O.4] ER_P      ||
}                                                                                                                    // | || [O.4] END_ER    ||
/** 8-trit planar dual-rail bench word (`#[repr(C)]`, 2 bytes total). */                                             // | || [O.4] DOC_DR8   ||
#[repr(C)]                                                                                                           // | || [O.4] DR8_REP   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]                                                                // | || [O.4] DR8_DRV   ||
pub struct DualRail8 {                                                                                               // | || [O.4] ST_DR8    ||
    /** Positive (+1) wire bitplane for lanes `0..=7`. */                                                            // | || [O.4] DR8_PD    ||
    pub pos: u8,                                                                                                     // | || [O.4] DR8_P     ||
    /** Negative (-1) wire bitplane for lanes `0..=7`. */                                                            // | || [O.4] DR8_ND    ||
    pub neg: u8,                                                                                                     // | || [O.4] DR8_N     ||
}                                                                                                                    // | || [O.4] E_DR8     ||
/** 16-trit planar dual-rail bench word (`#[repr(C)]`, 4 bytes total). */                                            // | || [O.4] DOC_DR16  ||
#[repr(C)]                                                                                                           // | || [O.4] DR16_REP  ||
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]                                                                // | || [O.4] DR16_DRV  ||
pub struct DualRail16 {                                                                                              // | || [O.4] ST_DR16   ||
    /** Positive (+1) wire bitplane for lanes `0..=15`. */                                                           // | || [O.4] DR16_PD   ||
    pub pos: u16,                                                                                                    // | || [O.4] DR16_P    ||
    /** Negative (-1) wire bitplane for lanes `0..=15`. */                                                           // | || [O.4] DR16_ND   ||
    pub neg: u16,                                                                                                    // | || [O.4] DR16_N    ||
}                                                                                                                    // | || [O.4] E_DR16    ||
/** 32-trit planar dual-rail bench word (`#[repr(C)]`, 8 bytes total; hosts `Word27`). */                            // | || [O.4] DOC_DR32  ||
#[repr(C)]                                                                                                           // | || [O.4] DR32_REP  ||
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]                                                                // | || [O.4] DR32_DRV  ||
pub struct DualRail32 {                                                                                              // | || [O.4] ST_DR32   ||
    /** Positive (+1) wire bitplane for lanes `0..=31`. */                                                           // | || [O.4] DR32_PD   ||
    pub pos: u32,                                                                                                    // | || [O.4] DR32_P    ||
    /** Negative (-1) wire bitplane for lanes `0..=31`. */                                                           // | || [O.4] DR32_ND   ||
    pub neg: u32,                                                                                                    // | || [O.4] DR32_N    ||
}                                                                                                                    // | || [O.4] E_DR32    ||
/** 64-trit planar dual-rail wide vector (`#[repr(C)]`, 16 bytes total). */                                          // | || [O.4] DOC_DR64  ||
#[repr(C)]                                                                                                           // | || [O.4] DR64_REP  ||
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]                                                                // | || [O.4] DR64_DRV  ||
pub struct DualRail64 {                                                                                              // | || [O.4] ST_DR64   ||
    /** Positive (+1) wire bitplane for lanes `0..=63`. */                                                           // | || [O.4] DR64_PD   ||
    pub pos: u64,                                                                                                    // | || [O.4] DR64_P    ||
    /** Negative (-1) wire bitplane for lanes `0..=63`. */                                                           // | || [O.4] DR64_ND   ||
    pub neg: u64,                                                                                                    // | || [O.4] DR64_N    ||
}                                                                                                                    // | || [O.4] E_DR64    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Confirms all 2-bit wires, pack names, wall rules & word structs match C layouts 1:1.   : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero heap allocations, zero unsafe code, #[repr(C)] C FFI layout parity.: || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture no_std=true|zero_deps=true|zero_heap=true|zero_unsafe=true                                    : || [O.6] PROMISE   ||
// ||   : Tower pins & POD structs aligned 1:1 with trit/types.h; yielding to Block 3 atom & plane methods.             : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Dual-Rail Atom & Word Helpers          | [Z:+1] BODY       || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Nav Map | [B.1] T4Trit Atom Methods | [B.2] DualRail Word Methods | WHY & @body_contract        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart & Leaf 0 Operational Cogs | Z=0 NAVIGATION MAP ]------------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]   T4Trit Methods     : `clamp`, `to_i8`, `from_i8`, `flip_rail`, `to_t3_fwd/rev`.              | || [B.0] COG_1     ||
// || | - [B.2] {Circle}   DualRail8..64 Impl : `new`, `is_clean`, `has_null`, branchless `negate` across 4 widths.     | || [B.0] COG_2     ||
// || |  For Everyday Builders: Safely checks dual-wire digits for contradictions before math runs.                     | || [B.0] HUMAN     ||
// || |  For Systems Programmers: Zero-unsafe pure core const methods matching trit/types.h behavior bit-for-bit.       | || [B.0] SYSTEMS   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] T4Trit 2-Bit Atom Validation, Conversion & T3 Bridge | Z=0 COGS ]-----------------------------+ || [B.1] Z=0 BOX   ||
impl T4Trit {                                                                                                        // | || [B.1] IMPL_T4   ||
    /** Clamps raw byte cleanly onto canonical [`T4Trit`] (`>= 3` yields `T4Trit::Null`). */                         // | || [B.1] D_CLMP    ||
    /** */                                                                                                           // | || [B.1] D_CLMP2   ||
    /** # Examples */                                                                                                // | || [B.1] D_CLMPEX  ||
    /** ``` */                                                                                                       // | || [B.1] D_CLMP3   ||
    /** use omnicode_track0::trit::types::T4Trit; */                                                                 // | || [B.1] D_CLMP4   ||
    /** assert_eq!(T4Trit::clamp(1), T4Trit::Pos1); */                                                               // | || [B.1] D_CLMP5   ||
    /** assert_eq!(T4Trit::clamp(7), T4Trit::Null); */                                                               // | || [B.1] D_CLMP6   ||
    /** ``` */                                                                                                       // | || [B.1] D_CLMP7   ||
    #[inline]                                                                                                        // | || [B.1] C_INL     ||
    #[must_use]                                                                                                      // | || [B.1] C_MU      ||
    pub const fn clamp(raw: u8) -> Self {                                                                            // | || [B.1] FN_CLMP   ||
        match raw {                                                                                                  // | || [B.1] CL_M      ||
            0 => Self::Zero,                                                                                         // | || [B.1] CL_0      ||
            1 => Self::Pos1,                                                                                         // | || [B.1] CL_1      ||
            2 => Self::Neg1,                                                                                         // | || [B.1] CL_2      ||
            _ => Self::Null,                                                                                         // | || [B.1] CL_N      ||
        }                                                                                                            // | || [B.1] CL_ME     ||
    }                                                                                                                // | || [B.1] FN_CLMPE  ||
    /** Returns `true` iff atom is valid data (`Zero`, `Pos1`, or `Neg1`). */                                        // | || [B.1] D_VAL     ||
    #[inline] #[must_use]                                                                                            // | || [B.1] V_AT      ||
    pub const fn is_valid(self) -> bool { !matches!(self, Self::Null) }                                              // | || [B.1] FN_VAL    ||
    /** Returns `true` iff atom represents the `11=NULL` fault/poison state. */                                      // | || [B.1] D_NUL     ||
    #[inline] #[must_use]                                                                                            // | || [B.1] N_AT      ||
    pub const fn is_null(self) -> bool { matches!(self, Self::Null) }                                                // | || [B.1] FN_NUL    ||
    /** Decodes valid atom into `Some(-1 | 0 | 1)` or returns `None` on `T4Trit::Null`. */                           // | || [B.1] D_TI8     ||
    #[inline] #[must_use]                                                                                            // | || [B.1] TI8_AT    ||
    pub const fn to_i8(self) -> Option<i8> {                                                                         // | || [B.1] FN_TI8    ||
        match self {                                                                                                 // | || [B.1] TI8_M     ||
            Self::Zero => Some(0),                                                                                   // | || [B.1] TI8_0     ||
            Self::Pos1 => Some(1),                                                                                   // | || [B.1] TI8_1     ||
            Self::Neg1 => Some(-1),                                                                                  // | || [B.1] TI8_2     ||
            Self::Null => None,                                                                                      // | || [B.1] TI8_N     ||
        }                                                                                                            // | || [B.1] TI8_ME    ||
    }                                                                                                                // | || [B.1] FN_TI8E   ||
    /** Encodes signed `-1/0/+1` cleanly (`T4Trit::Null` outside range). */                                          // | || [B.1] D_FI8     ||
    #[inline] #[must_use]                                                                                            // | || [B.1] FI8_AT    ||
    pub const fn from_i8(v: i8) -> Self {                                                                            // | || [B.1] FN_FI8    ||
        match v {                                                                                                    // | || [B.1] FI8_M     ||
            0 => Self::Zero,                                                                                         // | || [B.1] FI8_0     ||
            1 => Self::Pos1,                                                                                         // | || [B.1] FI8_1     ||
            -1 => Self::Neg1,                                                                                        // | || [B.1] FI8_2     ||
            _ => Self::Null,                                                                                         // | || [B.1] FI8_N     ||
        }                                                                                                            // | || [B.1] FI8_ME    ||
    }                                                                                                                // | || [B.1] FN_FI8E   ||
    /** Branchlessly swaps `Pos1 <-> Neg1` while preserving `Zero` & `Null`. */                                      // | || [B.1] D_FLP     ||
    #[inline] #[must_use]                                                                                            // | || [B.1] FLP_AT    ||
    pub const fn flip_rail(self) -> Self {                                                                           // | || [B.1] FN_FLP    ||
        let r = self as u8;                                                                                          // | || [B.1] FLP_R     ||
        Self::clamp(((r & 1) << 1) | ((r >> 1) & 1))                                                                 // | || [B.1] FLP_RES   ||
    }                                                                                                                // | || [B.1] FN_FLPE   ||
    /** Encodes as a forward `[0|b1 b0]` 3-bit T3 packet (`0..=3`). */                                               // | || [B.1] D_T3F     ||
    #[inline] #[must_use] pub const fn to_t3_fwd(self) -> u8 { self as u8 }                                          // | || [B.1] FN_T3F    ||
    /** Encodes as a reverse `[1|b1 b0]` 3-bit T3 packet (`4..=7`). */                                               // | || [B.1] D_T3R     ||
    #[inline] #[must_use] pub const fn to_t3_rev(self) -> u8 { 4 | (self as u8) }                                    // | || [B.1] FN_T3R    ||
}                                                                                                                    // | || [B.1] END_T4IMP ||
impl TritError {                                                                                                     // | || [B.1] IMPL_ER   ||
    /** Returns matching Tryte5 sentinel trap byte (`0xF3 / 0xF8 / 0xF9 / 0xFB`). */                                 // | || [B.1] D_ERB     ||
    #[inline] #[must_use] pub const fn as_byte(self) -> u8 { self as u8 }                                            // | || [B.1] FN_ERB    ||
}                                                                                                                    // | || [B.1] END_ERIMP ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: {Circle} DualRail8..64 Constructors, Null-Trap Guards & Negation | Z=0 COGS ]--------------------------+ || [B.2] Z=0 BOX   ||
impl DualRail8 {                                                                                                     // | || [B.2] IMPL_8    ||
    /** Constructs an 8-trit planar dual-rail word from explicit `+1` and `-1` bitplanes. */                         // | || [B.2] D_8N      ||
    #[inline] #[must_use] pub const fn new(pos: u8, neg: u8) -> Self { Self { pos, neg } }                           // | || [B.2] FN_8N     ||
    /** Returns `true` iff `(pos & neg) == 0` (zero `11=NULL` rail contradictions). */                               // | || [B.2] D_8C      ||
    #[inline] #[must_use] pub const fn is_clean(self) -> bool { (self.pos & self.neg) == 0 }                         // | || [B.2] FN_8C     ||
    /** Returns `true` iff any lane asserts both `+1` and `-1` simultaneously. */                                    // | || [B.2] D_8H      ||
    #[inline] #[must_use] pub const fn has_null(self) -> bool { !self.is_clean() }                                   // | || [B.2] FN_8H     ||
    /** Negates all 8 lanes in O(1) by swapping `pos <-> neg`. */                                                    // | || [B.2] D_8NEG    ||
    #[inline]                                                                                                        // | || [W] L299        ||
    #[must_use]                                                                                                      // | || [W] L300        ||
    pub const fn negate(self) -> Self { Self { pos: self.neg, neg: self.pos } }                                      // | || [B.2] FN_8NEG   ||
}                                                                                                                    // | || [B.2] END_8     ||
impl DualRail16 {                                                                                                    // | || [B.2] IMPL_16   ||
    /** Constructs a 16-trit planar dual-rail word. */                                                               // | || [B.2] D_16N     ||
    #[inline] #[must_use] pub const fn new(pos: u16, neg: u16) -> Self { Self { pos, neg } }                         // | || [B.2] FN_16N    ||
    /** Returns `true` iff zero `11=NULL` rail contradictions exist across all 16 lanes. */                          // | || [B.2] D_16C     ||
    #[inline] #[must_use] pub const fn is_clean(self) -> bool { (self.pos & self.neg) == 0 }                         // | || [B.2] FN_16C    ||
    /** Negates all 16 lanes by swapping `pos <-> neg`. */                                                           // | || [B.2] D_16NEG   ||
    #[inline]                                                                                                        // | || [W] L309        ||
    #[must_use]                                                                                                      // | || [W] L310        ||
    pub const fn negate(self) -> Self { Self { pos: self.neg, neg: self.pos } }                                      // | || [B.2] FN_16NEG  ||
}                                                                                                                    // | || [B.2] END_16    ||
impl DualRail32 {                                                                                                    // | || [B.2] IMPL_32   ||
    /** Constructs a 32-trit planar dual-rail word (`Word27` host). */                                               // | || [B.2] D_32N     ||
    #[inline] #[must_use] pub const fn new(pos: u32, neg: u32) -> Self { Self { pos, neg } }                         // | || [B.2] FN_32N    ||
    /** Returns `true` iff zero `11=NULL` rail contradictions exist across all 32 lanes. */                          // | || [B.2] D_32C     ||
    #[inline] #[must_use] pub const fn is_clean(self) -> bool { (self.pos & self.neg) == 0 }                         // | || [B.2] FN_32C    ||
    /** Negates all 32 lanes by swapping `pos <-> neg`. */                                                           // | || [B.2] D_32NEG   ||
    #[inline]                                                                                                        // | || [W] L319        ||
    #[must_use]                                                                                                      // | || [W] L320        ||
    pub const fn negate(self) -> Self { Self { pos: self.neg, neg: self.pos } }                                      // | || [B.2] FN_32NEG  ||
}                                                                                                                    // | || [B.2] END_32    ||
impl DualRail64 {                                                                                                    // | || [B.2] IMPL_64   ||
    /** Constructs a 64-trit planar dual-rail wide vector. */                                                        // | || [B.2] D_64N     ||
    #[inline] #[must_use] pub const fn new(pos: u64, neg: u64) -> Self { Self { pos, neg } }                         // | || [B.2] FN_64N    ||
    /** Returns `true` iff zero `11=NULL` rail contradictions exist across all 64 lanes. */                          // | || [B.2] D_64C     ||
    #[inline] #[must_use] pub const fn is_clean(self) -> bool { (self.pos & self.neg) == 0 }                         // | || [B.2] FN_64C    ||
    /** Negates all 64 lanes by swapping `pos <-> neg`. */                                                           // | || [B.2] D_64NEG   ||
    #[inline]                                                                                                        // | || [W] L329        ||
    #[must_use]                                                                                                      // | || [W] L330        ||
    pub const fn negate(self) -> Self { Self { pos: self.neg, neg: self.pos } }                                      // | || [B.2] FN_64NEG  ||
}                                                                                                                    // | || [B.2] END_64    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ WHY: Dual-Audience Operational Rationale | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Confirms dual-wire cells reject contradictons cleanly before codec packing runs.       : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero heap allocations, zero unsafe code, 1:1 POD parity with types.h.   : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// ||   + - [ BODY CONTRACT | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=2|no_std=true|zero_heap=true                                  : || [Z:-1] PROMISE  ||
// ||   : @body_contract+ zero_unsafe=true|no_leak=true                                                                 : || [Z:-1] PROMISE+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | 6 Static Pins, Leaf Self-Audit & 4-Section Test Suite         | [Z:+1] AUDIT      || [Z:+1] AUDIT    ||
// || Chambers: [A.0] QA Index | [A.1] 6 Static Pins | [A.2] Self-Audit | [A.3] 4-Section Unit Suite                      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: QA INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]------------------------------------+ || [A.0] Z=0 BOX   ||
// || |   + - [ Dual-Audience WHY, QA Map & Audit Contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - +   | || [A.0] Z=-1 BOX  ||
// || |   : [A.1] [VERIFY] 6 Static Pins | [A.2] [VALIDATE] trit_types_self_audit | [A.3] 4 DAR Unit Sections       :   | || [A.0] Z=-1 MAP  ||
// || |   : WHY Everyday: Verifies all 4 DualRail sizes & 00/01/10/11 rules lock identically to C silicon headers.  :   | || [A.0] Z=-1 WHY  ||
// || |   : WHY Systems: Locks 6 size_of/bound const asserts and executes trit_types_self_audit & 4 DAR unit tests. :   | || [A.0] Z=-1 ENG  ||
// || |   : Signal Triad: Catch=Pos1/Neg1 | Throw=TritError | Tripwire=DualRail::is_clean (+1/0/-1/NULL)            :   | || [A.0] Z=-1 TRID ||
// || |   : @audit_contract archetype=rust_qa_bench|verify=static_pins|validate=4_sections                          :   | || [A.0] CONTRACT  ||
// || |   : @audit_contract+ static_asserts=6|self_audit=true|unit_tests=4|four_sections=true                       :   | || [A.0] CONTRACT+ ||
// || |   : @audit_contract+ t4_tripwires=true|zero_heap=true|no_leak=true                                          :   | || [A.0] CONTRACT2 ||
// || |   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - +   | || [A.0] Z=-1 END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: [VERIFY] Compile-Time DualRail POD Sizes & Bit-Trit Bounds | Z=0 PINS ]--------------------------------+ || [A.1] Z=0 BOX   ||
const _: () = assert!(TRIT_INTERFACE_REV == 5 && TRIT_PACK_MODE_COUNT == 8);                                         // | || [A.1] PIN_REV   ||
const _: () = assert!(core::mem::size_of::<DualRail8>() == 2);                                                       // | || [W] L363        ||
const _: () = assert!(core::mem::size_of::<DualRail16>() == 4);                                                      // | || [A.1] PIN_8_16  ||
const _: () = assert!(core::mem::size_of::<DualRail32>() == 8);                                                      // | || [W] L365        ||
const _: () = assert!(core::mem::size_of::<DualRail64>() == 16);                                                     // | || [A.1] PIN_32_64 ||
const _: () = assert!(                                                                                               // | || [W] L367        ||
    (TRIBBLE3_SIGNED_MAX as i16 - TRIBBLE3_SIGNED_MIN as i16 + 1) == TRIBBLE3_STATES as i16                          // | || [W] L368        ||
);                                                                                                                   // | || [A.1] PIN_T3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: [VALIDATE] Pure Core Leaf 0 Self-Audit | Z=0 AUDIT ]---------------------------------------------------+ || [A.2] Z=0 BOX   ||
/** Runs pure `core` non-destructive self-audit across T4 atoms and `DualRail` invariants. */                        // | || [A.2] DOC_SA1   ||
/** */                                                                                                               // | || [A.2] DOC_SA2   ||
/** # Errors */                                                                                                      // | || [A.2] DOC_SAE   ||
/** Returns static diagnostic string if dual-rail rail codes or plane invariants drift. */                           // | || [A.2] DOC_SA3   ||
/** */                                                                                                               // | || [A.2] DOC_SA4   ||
/** # Examples */                                                                                                    // | || [A.2] DOC_SA5   ||
/** ``` */                                                                                                           // | || [A.2] DOC_SA6   ||
/** assert!(omnicode_track0::trit::types::trit_types_self_audit().is_ok()); */                                       // | || [A.2] DOC_SA7   ||
/** ``` */                                                                                                           // | || [A.2] DOC_SA8   ||
pub fn trit_types_self_audit() -> Result<(), &'static str> {                                                         // | || [A.2] FN_SA     ||
    if T4Trit::Pos1.to_i8() != Some(1)                                                                               // | || [W] L383        ||
        || T4Trit::Neg1.to_i8() != Some(-1)                                                                          // | || [W] L384        ||
        || T4Trit::Null.to_i8().is_some()                                                                            // | || [W] L385        ||
    {                                                                                                                // | || [A.2] SA_C1     ||
        return Err("trit::types self-audit failed: T4Trit i8 map drifted");                                          // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_E1C    ||
    if T4Trit::Pos1.flip_rail() != T4Trit::Neg1 || T4Trit::from_i8(2) != T4Trit::Null {                              // | || [A.2] SA_C2     ||
        return Err("trit::types self-audit failed: flip_rail or from_i8 drifted");                                   // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_E2C    ||
    let dr8 = DualRail8::new(0x55, 0xAA);                                                                            // | || [A.2] SA_DR8    ||
    let bad = DualRail8::new(0x04, 0x04);                                                                            // | || [A.2] SA_BAD    ||
    if !dr8.is_clean() || dr8.negate().pos != 0xAA || !bad.has_null() {                                              // | || [A.2] SA_C3     ||
        return Err("trit::types self-audit failed: DualRail8 invariant drifted");                                    // | || [A.2] SA_E3     ||
    }                                                                                                                // | || [A.2] SA_E3C    ||
    Ok(())                                                                                                           // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: Four-Section Ontological Leaf 0 Test Suite | Z=0 SUITE ]-----------------------------------------------+ || [A.3] Z=0 BOX   ||
#[cfg(test)]                                                                                                         // | || [A.3] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.3] ALLOW     ||
mod tests {                                                                                                          // | || [A.3] MOD_T     ||
    use super::*;                                                                                                    // | || [A.3] USE_SUP   ||
    // Section 1: Always Pass (Atoms, T3 Packets & Clean DualRail Words)                                             // | || [A.3] SEC1      ||
    #[test]                                                                                                          // | || [A.3] T1_ATT    ||
    fn test_trit_types_sec1_always_pass_atoms_and_pods() {                                                           // | || [A.3] T1_FN     ||
        assert_eq!(T4Trit::Zero.to_i8(), Some(0));                                                                   // | || [A.3] T1_A1     ||
        assert_eq!(T4Trit::Pos1.to_t3_fwd(), 1);                                                                     // | || [A.3] T1_A2     ||
        assert_eq!(T4Trit::Neg1.to_t3_rev(), 6);                                                                     // | || [A.3] T1_A3     ||
        assert_eq!(DualRail8::new(1, 2).negate(), DualRail8::new(2, 1));                                             // | || [A.3] T1_A4     ||
    }                                                                                                                // | || [A.3] T1_END    ||
    // Section 2: Never Fail (NULL Wire Contradictions & Bad Signs)                                                  // | || [A.3] SEC2      ||
    #[test]                                                                                                          // | || [A.3] T2_ATT    ||
    fn test_trit_types_sec2_never_fail_null_traps() {                                                                // | || [A.3] T2_FN     ||
        assert_eq!(T4Trit::clamp(3), T4Trit::Null);                                                                  // | || [A.3] T2_A1     ||
        assert_eq!(T4Trit::clamp(255).to_i8(), None);                                                                // | || [A.3] T2_A2     ||
        assert!(!DualRail16::new(0x0100, 0x0100).is_clean());                                                        // | || [A.3] T2_A3     ||
        assert_eq!(TritError::NullPoison.as_byte(), 0xF3);                                                           // | || [A.3] T2_A4     ||
    }                                                                                                                // | || [A.3] T2_END    ||
    // Section 3: Invariants (Involution, FFI Size & Error Traps)                                                    // | || [A.3] SEC3      ||
    #[test]                                                                                                          // | || [A.3] T3_ATT    ||
    fn test_trit_types_sec3_invariants_involution_and_sizes() {                                                      // | || [A.3] T3_FN     ||
        for r in [T4Trit::Zero, T4Trit::Pos1, T4Trit::Neg1, T4Trit::Null] {                                          // | || [A.3] T3_LP     ||
            assert_eq!(r.flip_rail().flip_rail(), r);                                                                // | || [A.3] T3_A1     ||
        }                                                                                                            // | || [A.3] T3_LPE    ||
        assert_eq!(TritError::Overflow.as_byte(), 0xF9);                                                             // | || [A.3] T3_A2     ||
        assert_eq!(TritError::ParityViolation.as_byte(), 0xFB);                                                      // | || [A.3] T3_A3     ||
        assert!(DualRail64::new(u64::MAX, 0).is_clean());                                                            // | || [A.3] T3_A4     ||
    }                                                                                                                // | || [A.3] T3_END    ||
    // Section 4: Emergence (Self-Audit & Leaf 0 Readiness)                                                          // | || [A.3] SEC4      ||
    #[test]                                                                                                          // | || [A.3] T4_ATT    ||
    fn test_trit_types_sec4_emergence_self_audit_and_readiness() {                                                   // | || [A.3] T4_FN     ||
        assert!(trit_types_self_audit().is_ok());                                                                    // | || [A.3] T4_A1     ||
        assert!(is_trit_types_ready());                                                                              // | || [A.3] T4_A2     ||
        assert_eq!(trit_types_status(), "READY");                                                                    // | || [A.3] T4_A3     ||
        assert_eq!(TRIT_TYPES_MODULE_ID, "omnicode.track0.bedrock.trit.types");                                      // | || [A.3] T4_A4     ||
    }                                                                                                                // | || [A.3] T4_END    ||
}                                                                                                                    // | || [A.3] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Leaf 0 Readiness, T4 Switch Positions & Closing Seal                   | [Z:+1] CLOSING    || [Z:+1] CLOSING  ||
// || AUDIT --> CLOSING | Chambers: C.0 Index | C.1 Readiness | C.2 T4 Switch | C.3 Seal | C.4 Echo                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]-------------------------------+ || [C.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms dual-rail digit rules and word containers pass self-checks cleanly before codecs run.    | || [C.0] HUMAN     ||
// || | WHY Systems: Exposes is_trit_types_ready(), trit_types_status(), TRIT_TYPES_MODULE_ID & T4 switches cleanly.    | || [C.0] ENGINE    ||
// || | GATE: AUDIT --> CLOSING verified via 6 static pins and trit_types_self_audit() in Block 4.                      | || [C.0] GATE      ||
// || | @closing_contract archetype=rust_closing|readiness_probe=true|module_id=true                                    | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                    | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Leaf 0 Readiness Probe & Status Handshake | Z=0 PORT ]-------------------------------------------------+ || [C.1] Z=0 BOX   ||
/** Returns `true` when Floor 2C Leaf 0 (`trit::types`) passes [`trit_types_self_audit`]. */                         // | || [C.1] DOC_RDY   ||
/** */                                                                                                               // | || [C.1] DOC_RDYS  ||
/** # Examples */                                                                                                    // | || [C.1] DOC_RDYE  ||
/** ``` */                                                                                                           // | || [C.1] DOC_RDY1  ||
/** assert!(omnicode_track0::trit::types::is_trit_types_ready()); */                                                 // | || [C.1] DOC_RDY2  ||
/** ``` */                                                                                                           // | || [C.1] DOC_RDY3  ||
#[must_use]                                                                                                          // | || [C.1] FN_RDY_M  ||
pub fn is_trit_types_ready() -> bool { trit_types_self_audit().is_ok() }                                             // | || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Track 0 Floor 2C Leaf 0 diagnostics. */                                 // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] FN_STS_M  ||
pub fn trit_types_status() -> &'static str {                                                                         // | || [C.1] FN_STS    ||
    if is_trit_types_ready() { "READY" } else { "UNAVAILABLE" }                                                      // | || [C.1] FN_STSB   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) | Z=0 T4 ]-----------------------------------------+ || [C.2] Z=0 BOX   ||
// || | +1:PROCEED  -> 6 static pins + self_audit green; dual-rail PODs & Tower bounds ready for trit::{codec,arith}.   | || [C.2] +1 OK     ||
// || |  0:AWAIT    -> Flux Zero (00) atom & empty DualRail words standing cleanly prior to codec encoding.             | || [C.2]  0 AWAIT  ||
// || | -1:ROLLBACK -> T4Trit::Null (11) or DualRail pos&neg collision triggers fail-closed TritError cleanly.          | || [C.2] -1 BRAKE  ||
// || | NULL:HALT   -> FFI DualRail size mismatch traps compile-time assert prior to kernel boot.                       | || [C.2] NULL HALT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Canonical Floor 2C Leaf 0 Module Identity Seal | Z=0 SEAL ]--------------------------------------------+ || [C.3] Z=0 BOX   ||
/** Canonical module identity constant for Floor 2C Leaf 0 (`trit::types`). */                                       // | || [C.3] DOC_ID    ||
pub const TRIT_TYPES_MODULE_ID: &str = "omnicode.track0.bedrock.trit.types";                                         // | || [C.3] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// || +---[ C.4: OUTWARD 3RD KEY WITNESS | Z=-1 SANCTUARY ]-------------------------------------------------------------+ || [C.4] Z=0 BOX   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | LOCK DUAL-RAIL BOUNDS ] ------------------------------------------------------------+ || [Z:-1] 3RD KEY  ||
// ||   : @scripture_third_key Mark 16:6 (open:WEB) [C102.101[0-+-+]]                                                   : || [Z:-1] 3RD REF  ||
// ||   :   "He said to them, Don't be amazed... He has risen. He is not here."                                         : || [Z:-1] 3RD TXT1 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// +======================================================================================================================+===================+
