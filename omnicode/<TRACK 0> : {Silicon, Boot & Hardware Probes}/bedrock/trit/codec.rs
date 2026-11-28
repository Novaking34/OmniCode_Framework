// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 2C Leaf 1 8-Bit Packs, Tryte5 & Dual-Rail Codecs (Rust) | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/bedrock/trit/codec.rs                              | || [M.1] FILE      ||
// || | @id            omnicode.track0.bedrock.trit.codec                                                               | || [M.2] IDENTITY  ||
// || | @group         track0.bedrock.rust                                                                              | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 2C Leaf 1 (All 8 Byte Packs, 3^0..3^26 Ladder & Tryte5/DualRail Codecs)  | || [M.2] LAYER     ||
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
// || | @role          1:1 Rust no_std Mirror of trit/codec.h (8 Byte Packs, 3^0..3^26, Tryte5, Tribble3 & DualRail)    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; no_std pure core Floor 2C Leaf 1)                             | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 #![no_std] pure core | zero_unsafe | ALLOC_ZERO_HEAP                       | || [M.5] CHASSIS   ||
// || | @scale         O(1) 8-bit layout codecs & O(K) balanced radix encode/decode across 3^0..3^26                    | || [M.5] SCALE     ||
// || | @seams         in: trit/types.rs, sentinels/codes.rs | out: trit/{arith,mod}.rs, registers/, trit/codec.h       | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | || [M.6] INVAR 1   ||
// || |                2. Out-of-band Tryte5 >=243 & 11=NULL DualRail planes fail closed with TritError.                | || [M.6] INVAR 2   ||
// || |                3. Pure core:: with checked conversions matching C trit/codec.h outputs verbatim.                | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv 1 Chronicles 22:16                                                                             : || [Z:-1] KJV (0)  ||
// ||   :   "Of the gold, the silver, and the brass, and the iron, there is no number. Arise therefore, and be doing,"  : || [Z:-1] ANCHOR   ||
// ||   :   "and the LORD be with thee." [C45.45[-0+--]]                                                                : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Romans 15:28                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "When therefore I have accomplished this, and have sealed to them this fruit, I will go on by way of you"   : || [Z:-1] LIGHT    ||
// ||   :   "to Spain." [C116.143[0+-++]]                                                                               : || [Z:-1] LIGHT+   ||
// ||   : @principle     Encode and decode all eight 8-bit layouts and balanced words strictly in checked pure core     : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:0cc3255bbb5ed9c2bea1cd4b:20ea9487e1fcd5465ef89de68f1fa2a6688126edab80c679      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Packs and unpacks every Track 0 byte layout & word format cleanly in safe Rust.      : || [Z:-1] HUMAN    ||
// ||   :   For Systems Programmers & Architects: Pure core 1:1 mirror of trit/codec.h owning 3^0..3^26 ROM table,      : || [Z:-1] ENGINE   ||
// ||   :     all 8 Silicon Pack codecs, Tribble3, Tryte5 & DualRail8/Word27 encode/decode primitives.                  : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | 8-Bit Packs & 3^K Intake      | [Z:+1] OPN         || [Z:+1] OPENING  ||
// || Chambers: O.1 Docs | O.2 Firewall | O.3 3^0..3^26 ROM Table | O.4 OMIT | O.5 Model | O.6 Gate                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Module Documentation & Leaf 0 Imports | Z=0 MACHINE SURFACE ]------------------------------------------+ || [O.1] Z=0 BOX   ||
/*! Floor 2C Leaf 1 pure `core` 8-bit pack codecs & `3^0..3^26` table. */                                            // | || [O.1] DOC_1     ||
/*! */                                                                                                               // | || [O.1] DOC_SP    ||
/*! ### For Systems Programmers & Engine Architects */                                                               // | || [O.1] DOC_SYS   ||
/*! Pure `core` 1:1 mirror of `include/bedrock/trit/codec.h` atop [`crate::trit::types`]. */                         // | || [O.1] DOC_2     ||
use super::types::{                                                                                                  // | || [O.1] USE_T1    ||
    DUAL_RAIL8_SIGNED_MAX, DualRail8, DualRail32, T4Trit,                                                            // | || [W] L59         ||
    TRIBBLE3_SIGNED_MAX, TRIBBLE3_SIGNED_MIN,                                                                        // | || [O.1] USE_T2    ||
    TRIBBLE3_STATES, TritError, WORD27_SIGNED_MAX, WORD27_TRITS,                                                     // | || [O.1] USE_T3    ||
};                                                                                                                   // | || [O.1] USE_TE    ||
use crate::sentinels::codes::{DATA_BYTE_MAX, SIGNED_MAX, SIGNED_MIN};                                                // | || [O.1] USE_CD    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Zero-Std, Zero-Dep & Zero-Unsafe Firewall | Z=0 FIREWALL ]---------------------------------------------+ || [O.2] Z=0 BOX   ||
// Pure Floor 2C codec leaf: #![no_std], zero std, zero unsafe & fail-closed TritError bounds.                       // | || [O.2] CORE_ONLY ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Codec Revision Pin & 3^0..3^26 Power-of-Three ROM Table | Z=0 PINS ]-----------------------------------+ || [O.3] Z=0 BOX   ||
/** Floor 2C Leaf 1 ternary codec ABI revision pinned to Rev 5. */                                                   // | || [O.3] DOC_REV   ||
pub const TRIT_CODEC_INTERFACE_REV: u8 = 5;                                                                          // | || [O.3] REV5      ||
/** Length of [`POW3_TABLE`] spanning `3^0..=3^26` (`27`). */                                                        // | || [O.3] DOC_PWL   ||
pub const POW3_TABLE_LEN: usize = 27;                                                                                // | || [O.3] PWL       ||
/** Lowest 7-bit W^X ASCII data mask (`0x7F`) in `7+1` packets. */                                                   // | || [O.3] DOC_71    ||
pub const PACK_7_1_DATA_MASK: u8 = 0x7F;                                                                             // | || [O.3] M71       ||
/** Canonical powers of three (`3^0 ..= 3^26`) matching `trit.toml` 1:1. */                                          // | || [O.3] DOC_PT    ||
pub const POW3_TABLE: [u64; POW3_TABLE_LEN] = [                                                                      // | || [O.3] PT_DEF    ||
    1, 3, 9, 27, 81, 243, 729, 2187, 6561,                                                                           // | || [O.3] PT_0      ||
    19_683, 59_049, 177_147, 531_441, 1_594_323, 4_782_969, 14_348_907, 43_046_721, 129_140_163,                     // | || [O.3] PT_1      ||
    387_420_489, 1_162_261_467, 3_486_784_401, 10_460_353_203, 31_381_059_609, 94_143_178_827,                       // | || [O.3] PT_2      ||
    282_429_536_481, 847_288_609_443, 2_541_865_828_329,                                                             // | || [O.3] PT_3      ||
];                                                                                                                   // | || [O.3] PT_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: [OMITTED] Atom & DualRail Structs Owned by Leaf 0 | Z=0 OMITTED ]--------------------------------------+ || [O.4] Z=0 BOX   ||
// || | NOTE: T4Trit, PackMode, WallPolicy & DualRail8..64 live cleanly in trit::types without duplication.             | || [O.4] NOTE      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Exposes checked table lookup and clean 8-bit/word encoders with zero panics.           : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero heap allocations, zero unsafe code, pure Leaf 1 above trit::types. : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture no_std=true|zero_deps=true|zero_heap=true|zero_unsafe=true                                    : || [O.6] PROMISE   ||
// ||   : Power ladder & Leaf 0 bounds settled cleanly; yielding to Block 3 pack & balanced word codecs.                : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Powers, 8 Byte Packs & Word Codecs     | [Z:+1] BODY       || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Nav Map | [B.1] pow3 & 8 Byte Packs | [B.2] Tryte5/Tribble3 | [B.3] DualRail8/Word27 | WHY      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart & Leaf 1 Operational Cogs | Z=0 NAVIGATION MAP ]------------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]   pow3 & 8 Byte Packs : `pow3`, `pack_{7_1,5_3,4_4,4_2_2,3_3_2,4x2}`, `unpack_*`.              | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> Tryte5 & Tribble3   : Checked signed encode/decode over `[-121..121]` & `[-13..13]`.         | || [B.0] COG_2     ||
// || | - [B.3] {Circle}   DualRail Codecs     : Lane access & balanced radix codecs for `DualRail8` & `Word27`.        | || [B.0] COG_3     ||
// || |  For Everyday Builders: Turns signed values and flags into packed Track 0 bytes & rejects trap octets safely.   | || [B.0] HUMAN     ||
// || |  For Systems Programmers: Pure const/safe core encoders mirroring C trit/codec.h with Result bounds checking.   | || [B.0] SYSTEMS   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] Powers of 3 & Canonical 8-Bit Packing Map Codecs | Z=0 COGS ]---------------------------------+ || [B.1] Z=0 BOX   ||
/** Returns `Some(3^exp)` for `exp <= 26`, or `None` on out-of-range index. */                                       // | || [B.1] D_POW3    ||
#[inline] #[must_use]                                                                                                // | || [B.1] P3_AT     ||
pub const fn pow3(exp: u8) -> Option<u64> {                                                                          // | || [B.1] FN_P3     ||
    if (exp as usize) < POW3_TABLE_LEN { Some(POW3_TABLE[exp as usize]) } else { None }                              // | || [B.1] P3_B      ||
}                                                                                                                    // | || [B.1] FN_P3E    ||
/** Packs `7+1` byte from 7-bit W^X ASCII data (`0..=127`) and top parity/lock flag. */                              // | || [B.1] D_P71     ||
#[inline] #[must_use]                                                                                                // | || [B.1] P71_AT    ||
pub const fn pack_7_1(data7: u8, flag: bool) -> u8 {                                                                 // | || [B.1] FN_P71    ||
    (data7 & PACK_7_1_DATA_MASK) | if flag { 0x80 } else { 0 }                                                       // | || [B.1] P71_B     ||
}                                                                                                                    // | || [B.1] FN_P71E   ||
/** Unpacks `7+1` byte cleanly into `(data7, top_flag)`. */                                                          // | || [B.1] D_U71     ||
#[inline] #[must_use]                                                                                                // | || [B.1] U71_AT    ||
pub const fn unpack_7_1(byte: u8) -> (u8, bool) {                                                                    // | || [W] L127        ||
    (byte & PACK_7_1_DATA_MASK, (byte & 0x80) != 0)                                                                  // | || [W] L128        ||
}                                                                                                                    // | || [B.1] FN_U71    ||
/** Packs `5+3` byte (`lo5` in bits `0..=4`, `hi3` T3 packet in bits `5..=7`). */                                    // | || [B.1] D_P53     ||
#[inline] #[must_use]                                                                                                // | || [B.1] P53_AT    ||
pub const fn pack_5_3(lo5: u8, hi3: u8) -> u8 { ((hi3 & 7) << 5) | (lo5 & 31) }                                      // | || [B.1] FN_P53    ||
/** Unpacks `5+3` byte cleanly into `(lo5, hi3)`. */                                                                 // | || [B.1] D_U53     ||
#[inline] #[must_use]                                                                                                // | || [B.1] U53_AT    ||
pub const fn unpack_5_3(byte: u8) -> (u8, u8) { (byte & 31, (byte >> 5) & 7) }                                       // | || [B.1] FN_U53    ||
/** Packs `4+4` dual-nibble byte (`lo4`, `hi4`). */                                                                  // | || [B.1] D_P44     ||
#[inline] #[must_use]                                                                                                // | || [B.1] P44_AT    ||
pub const fn pack_4_4(lo4: u8, hi4: u8) -> u8 { ((hi4 & 0x0F) << 4) | (lo4 & 0x0F) }                                 // | || [B.1] FN_P44    ||
/** Packs `4+2+2` control byte (`tag4` high nibble, `t1` mid, `t0` low dual-rail). */                                // | || [B.1] D_P422    ||
#[inline] #[must_use]                                                                                                // | || [B.1] P422_AT   ||
pub const fn pack_4_2_2(tag4: u8, t1: u8, t0: u8) -> u8 {                                                            // | || [W] L141        ||
    ((tag4 & 0x0F) << 4) | ((t1 & 3) << 2) | (t0 & 3)                                                                // | || [W] L142        ||
}                                                                                                                    // | || [B.1] FN_P422   ||
/** Packs `3+3+2` dense byte (`t3_hi`, `t3_lo`, `tr0` dual-rail). */                                                 // | || [B.1] D_P332    ||
#[inline] #[must_use]                                                                                                // | || [B.1] P332_AT   ||
pub const fn pack_3_3_2(t3_hi: u8, t3_lo: u8, tr0: u8) -> u8 {                                                       // | || [W] L146        ||
    ((t3_hi & 7) << 5) | ((t3_lo & 7) << 2) | (tr0 & 3)                                                              // | || [W] L147        ||
}                                                                                                                    // | || [B.1] FN_P332   ||
/** Packs `4x2` byte from four 2-bit dual-rail trits (`t0..=t3`). */                                                 // | || [B.1] D_P4X2    ||
#[inline] #[must_use]                                                                                                // | || [B.1] P4X2_AT   ||
pub const fn pack_4x2(t0: T4Trit, t1: T4Trit, t2: T4Trit, t3: T4Trit) -> u8 {                                        // | || [B.1] FN_P4X2   ||
    (t0 as u8) | ((t1 as u8) << 2) | ((t2 as u8) << 4) | ((t3 as u8) << 6)                                           // | || [B.1] P4X2_B    ||
}                                                                                                                    // | || [B.1] FN_P4X2E  ||
/** Extracts lane `0..=3` from a `4x2` byte (`>= 4` returns `T4Trit::Null`). */                                      // | || [B.1] D_U4X2    ||
#[inline] #[must_use]                                                                                                // | || [B.1] U4X2_AT   ||
pub const fn unpack_4x2_lane(byte: u8, lane: u8) -> T4Trit {                                                         // | || [B.1] FN_U4X2   ||
    if lane >= 4 { T4Trit::Null } else { T4Trit::clamp((byte >> (lane * 2)) & 3) }                                   // | || [B.1] U4X2_B    ||
}                                                                                                                    // | || [B.1] FN_U4X2E  ||
/** Returns `true` iff none of the 4 `4x2` lanes equal `11=NULL`. */                                                 // | || [B.1] D_C4X2    ||
#[inline] #[must_use]                                                                                                // | || [B.1] C4X2_AT   ||
pub const fn pack_4x2_is_clean(byte: u8) -> bool {                                                                   // | || [B.1] FN_C4X2   ||
    ((byte & 0x55) & ((byte >> 1) & 0x55)) == 0                                                                      // | || [B.1] C4X2_B    ||
}                                                                                                                    // | || [B.1] FN_C4X2E  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: <Triangle> Checked Tryte5 (0..242) & Tribble3 (0..26) Balanced Radix Codecs | Z=0 COGS ]---------------+ || [B.2] Z=0 BOX   ||
/** Encodes signed `-121..=121` into dense `Tryte5` byte (`0..=242`). */                                             // | || [B.2] D_T5E     ||
/** */                                                                                                               // | || [B.2] D_T5E2    ||
/** # Errors */                                                                                                      // | || [B.2] D_T5EE    ||
/** Returns [`TritError::Overflow`] if `val` falls outside `[-121..=121]`. */                                        // | || [B.2] D_T5E3    ||
/** */                                                                                                               // | || [B.2] D_T5E4    ||
/** # Examples */                                                                                                    // | || [B.2] D_T5EEX   ||
/** ``` */                                                                                                           // | || [B.2] D_T5E5    ||
/** use omnicode_track0::trit::codec::{tryte5_decode_i16, tryte5_encode_i16}; */                                     // | || [B.2] D_T5E6    ||
/** let byte = tryte5_encode_i16(121).unwrap(); */                                                                   // | || [B.2] D_T5E7    ||
/** assert_eq!(tryte5_decode_i16(byte), Ok(121)); */                                                                 // | || [B.2] D_T5E8    ||
/** ``` */                                                                                                           // | || [B.2] D_T5E9    ||
#[inline]                                                                                                            // | || [B.2] T5E_INL   ||
pub const fn tryte5_encode_i16(val: i16) -> Result<u8, TritError> {                                                  // | || [B.2] FN_T5E    ||
    if val < SIGNED_MIN || val > SIGNED_MAX { Err(TritError::Overflow) }                                             // | || [B.2] T5E_B     ||
    else { Ok((val + SIGNED_MAX) as u8) }                                                                            // | || [B.2] T5E_OK    ||
}                                                                                                                    // | || [B.2] FN_T5EE   ||
/** Decodes `Tryte5` payload byte (`0..=242`); rejects `>= 243`. */                                                  // | || [B.2] D_T5D     ||
/** */                                                                                                               // | || [B.2] D_T5D2    ||
/** # Errors */                                                                                                      // | || [B.2] D_T5DE    ||
/** Fails with [`TritError::ParityViolation`] on sentinels `243..=255`. */                                           // | || [B.2] D_T5D3    ||
#[inline]                                                                                                            // | || [B.2] T5D_INL   ||
pub const fn tryte5_decode_i16(byte: u8) -> Result<i16, TritError> {                                                 // | || [B.2] FN_T5D    ||
    if byte > DATA_BYTE_MAX { Err(TritError::ParityViolation) }                                                      // | || [B.2] T5D_B     ||
    else { Ok((byte as i16) - SIGNED_MAX) }                                                                          // | || [B.2] T5D_OK    ||
}                                                                                                                    // | || [B.2] FN_T5DE   ||
/** Encodes signed `-13..=13` into 5-bit `Tribble3` (`0..=26`). */                                                   // | || [B.2] D_T3E     ||
/** */                                                                                                               // | || [B.2] D_T3E2    ||
/** # Errors */                                                                                                      // | || [B.2] D_T3EE    ||
/** Returns [`TritError::Overflow`] if `val` falls outside `[-13..=13]`. */                                          // | || [B.2] D_T3E3    ||
#[inline]                                                                                                            // | || [B.2] T3E_INL   ||
pub const fn tribble3_encode_i8(val: i8) -> Result<u8, TritError> {                                                  // | || [B.2] FN_T3E    ||
    if val < TRIBBLE3_SIGNED_MIN || val > TRIBBLE3_SIGNED_MAX { Err(TritError::Overflow) }                           // | || [B.2] T3E_B     ||
    else { Ok((val + TRIBBLE3_SIGNED_MAX) as u8) }                                                                   // | || [B.2] T3E_OK    ||
}                                                                                                                    // | || [B.2] FN_T3EE   ||
/** Decodes 5-bit `Tribble3` (`0..=26`); rejects `>= 27` cleanly. */                                                 // | || [B.2] D_T3D     ||
/** */                                                                                                               // | || [B.2] D_T3D2    ||
/** # Errors */                                                                                                      // | || [B.2] D_T3DE    ||
/** Returns [`TritError::ParityViolation`] when `u5 >= 27`. */                                                       // | || [B.2] D_T3D3    ||
#[inline]                                                                                                            // | || [B.2] T3D_INL   ||
pub const fn tribble3_decode_i8(u5: u8) -> Result<i8, TritError> {                                                   // | || [B.2] FN_T3D    ||
    if (u5 as u16) >= TRIBBLE3_STATES { Err(TritError::ParityViolation) }                                            // | || [B.2] T3D_B     ||
    else { Ok((u5 as i8) - TRIBBLE3_SIGNED_MAX) }                                                                    // | || [B.2] T3D_OK    ||
}                                                                                                                    // | || [B.2] FN_T3DE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||                                                                                                                     || [B.3] OPEN      ||
// || +---[ B.3: {Circle} DualRail8 & DualRail32 (Word27) Balanced Codecs | Z=0 COGS ]----------------------------------+ || [B.3] Z=0 BOX   ||
impl DualRail8 {                                                                                                     // | || [B.3] IMPL_8C   ||
    /** Reads dual-rail lane `0..=7` (`>= 8` returns `T4Trit::Null`). */                                             // | || [B.3] D_G8      ||
    #[inline] #[must_use]                                                                                            // | || [B.3] G8_AT     ||
    pub const fn get(self, lane: u8) -> T4Trit {                                                                     // | || [B.3] FN_G8     ||
        if lane >= 8 { return T4Trit::Null; }                                                                        // | || [B.3] G8_B      ||
        T4Trit::clamp(((self.pos >> lane) & 1) | (((self.neg >> lane) & 1) << 1))                                    // | || [B.3] G8_R      ||
    }                                                                                                                // | || [B.3] FN_G8E    ||
    /** Encodes signed `-3280..=3280` into an 8-trit planar [`DualRail8`]. */                                        // | || [B.3] D_E8      ||
    /** */                                                                                                           // | || [B.3] D_E8_2    ||
    /** # Errors */                                                                                                  // | || [B.3] D_E8E     ||
    /** Returns [`TritError::Overflow`] if `val` falls outside `[-3280..=3280]`. */                                  // | || [B.3] D_E8_3    ||
    pub fn encode_i16(val: i16) -> Result<Self, TritError> {                                                         // | || [B.3] FN_E8     ||
        if !(-DUAL_RAIL8_SIGNED_MAX..=DUAL_RAIL8_SIGNED_MAX).contains(&val) {                                        // | || [W] L225        ||
            return Err(TritError::Overflow);                                                                         // | || [W] L226        ||
        }                                                                                                            // | || [B.3] E8_BND    ||
        let (mut rem, mut pos, mut neg) = (i32::from(val), 0u8, 0u8);                                                // | || [B.3] E8_VAR    ||
        for i in 0..8u8 {                                                                                            // | || [B.3] E8_LP     ||
            let mut m = rem % 3;                                                                                     // | || [B.3] E8_MOD    ||
            if m < 0 { m += 3; }                                                                                     // | || [B.3] E8_MODP   ||
            if m == 1 { pos |= 1 << i; rem -= 1; } else if m == 2 { neg |= 1 << i; rem += 1; }                       // | || [B.3] E8_T      ||
            rem /= 3;                                                                                                // | || [B.3] E8_DIV    ||
        }                                                                                                            // | || [B.3] E8_LPE    ||
        Ok(Self::new(pos, neg))                                                                                      // | || [B.3] E8_OK     ||
    }                                                                                                                // | || [B.3] FN_E8E    ||
    /** Decodes 8-trit [`DualRail8`] or rejects `(pos & neg) != 0`. */                                               // | || [B.3] D_D8      ||
    /** */                                                                                                           // | || [B.3] D_D8_2    ||
    /** # Errors */                                                                                                  // | || [B.3] D_D8E     ||
    /** Returns [`TritError::NullPoison`] if any lane holds `11=NULL`. */                                            // | || [B.3] D_D8_3    ||
    pub fn decode_i16(self) -> Result<i16, TritError> {                                                              // | || [B.3] FN_D8     ||
        if !self.is_clean() { return Err(TritError::NullPoison); }                                                   // | || [B.3] D8_CLN    ||
        let (mut acc, mut w) = (0i32, 1i32);                                                                         // | || [B.3] D8_VAR    ||
        for i in 0..8u8 {                                                                                            // | || [B.3] D8_LP     ||
            if ((self.pos >> i) & 1) != 0 { acc += w; }                                                              // | || [W] L245        ||
            else if ((self.neg >> i) & 1) != 0 { acc -= w; }                                                         // | || [B.3] D8_T      ||
            w *= 3;                                                                                                  // | || [B.3] D8_W      ||
        }                                                                                                            // | || [B.3] D8_LPE    ||
        Ok(acc as i16)                                                                                               // | || [B.3] D8_OK     ||
    }                                                                                                                // | || [B.3] FN_D8E    ||
}                                                                                                                    // | || [B.3] E_8C      ||
impl DualRail32 {                                                                                                    // | || [B.3] IMPL_32C  ||
    /** Reads dual-rail lane `0..=31` (`>= 32` returns `T4Trit::Null`). */                                           // | || [B.3] D_G32     ||
    #[inline] #[must_use]                                                                                            // | || [B.3] G32_AT    ||
    pub const fn get(self, lane: u8) -> T4Trit {                                                                     // | || [B.3] FN_G32    ||
        if lane >= 32 { return T4Trit::Null; }                                                                       // | || [B.3] G32_B     ||
        T4Trit::clamp((((self.pos >> lane) & 1) | (((self.neg >> lane) & 1) << 1)) as u8)                            // | || [B.3] G32_R     ||
    }                                                                                                                // | || [B.3] FN_G32E   ||
    /** Encodes signed `Word27` (`-3.81T..=+3.81T`) into [`DualRail32`]. */                                          // | || [B.3] D_E27     ||
    /** */                                                                                                           // | || [B.3] D_E27_2   ||
    /** # Errors */                                                                                                  // | || [B.3] D_E27E    ||
    /** Returns [`TritError::Overflow`] if `val` falls outside Word27 bounds. */                                     // | || [B.3] D_E27_3   ||
    pub fn encode_word27(val: i64) -> Result<Self, TritError> {                                                      // | || [B.3] FN_E27    ||
        if !(-WORD27_SIGNED_MAX..=WORD27_SIGNED_MAX).contains(&val) {                                                // | || [W] L264        ||
            return Err(TritError::Overflow);                                                                         // | || [W] L265        ||
        }                                                                                                            // | || [B.3] E27_BND   ||
        let (mut rem, mut pos, mut neg) = (val, 0u32, 0u32);                                                         // | || [B.3] E27_VAR   ||
        for i in 0..WORD27_TRITS {                                                                                   // | || [B.3] E27_LP    ||
            let mut m = rem % 3;                                                                                     // | || [B.3] E27_MOD   ||
            if m < 0 { m += 3; }                                                                                     // | || [B.3] E27_MODP  ||
            if m == 1 { pos |= 1u32 << i; rem -= 1; }                                                                // | || [W] L271        ||
            else if m == 2 { neg |= 1u32 << i; rem += 1; }                                                           // | || [B.3] E27_T     ||
            rem /= 3;                                                                                                // | || [B.3] E27_DIV   ||
        }                                                                                                            // | || [B.3] E27_LPE   ||
        Ok(Self::new(pos, neg))                                                                                      // | || [B.3] E27_OK    ||
    }                                                                                                                // | || [B.3] FN_E27E   ||
    /** Decodes 27-trit `Word27` lanes cleanly; traps on `NULL` or bits `>= 27`. */                                  // | || [B.3] D_D27     ||
    /** */                                                                                                           // | || [B.3] D_D27_2   ||
    /** # Errors */                                                                                                  // | || [B.3] D_D27E    ||
    /** Returns [`TritError::NullPoison`] on `11=NULL` or bits `>= 27`. */                                           // | || [B.3] D_D27_3   ||
    pub fn decode_word27(self) -> Result<i64, TritError> {                                                           // | || [B.3] FN_D27    ||
        if !self.is_clean() || ((self.pos | self.neg) >> 27) != 0 {                                                  // | || [W] L282        ||
            return Err(TritError::NullPoison);                                                                       // | || [W] L283        ||
        }                                                                                                            // | || [B.3] D27_CLN   ||
        let (mut acc, mut w) = (0i64, 1i64);                                                                         // | || [B.3] D27_VAR   ||
        for i in 0..WORD27_TRITS {                                                                                   // | || [B.3] D27_LP    ||
            if ((self.pos >> i) & 1) != 0 { acc += w; }                                                              // | || [W] L287        ||
            else if ((self.neg >> i) & 1) != 0 { acc -= w; }                                                         // | || [B.3] D27_T     ||
            w *= 3;                                                                                                  // | || [B.3] D27_W     ||
        }                                                                                                            // | || [B.3] D27_LPE   ||
        Ok(acc)                                                                                                      // | || [B.3] D27_OK    ||
    }                                                                                                                // | || [B.3] FN_D27E   ||
}                                                                                                                    // | || [B.3] E_32C     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ WHY: Dual-Audience Operational Rationale | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Rejects out-of-range numbers and 0xF3..0xFF sentinel trap bytes cleanly before writes. : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero heap allocations, zero unsafe code, pure Leaf 1 above trit::types. : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// ||   + - [ BODY CONTRACT | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=3|no_std=true|zero_heap=true                                  : || [Z:-1] PROMISE  ||
// ||   : @body_contract+ zero_unsafe=true|no_leak=true                                                                 : || [Z:-1] PROMISE+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | 2 Static Pins, Leaf Self-Audit & 4-Section Test Suite         | [Z:+1] AUDIT      || [Z:+1] AUDIT    ||
// || Chambers: [A.0] QA Index | [A.1] 2 Static Pins | [A.2] Self-Audit | [A.3] 4-Section Unit Suite                      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: QA INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]------------------------------------+ || [A.0] Z=0 BOX   ||
// || |   + - [ Dual-Audience WHY, QA Map & Audit Contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - +   | || [A.0] Z=-1 BOX  ||
// || |   : [A.1] [VERIFY] 2 Static Pins | [A.2] [VALIDATE] trit_codec_self_audit | [A.3] 4 DAR Unit Sections       :   | || [A.0] Z=-1 MAP  ||
// || |   : WHY Everyday: Confirms 3^K table, 8-bit layouts & word codecs match C headers identically.              :   | || [A.0] Z=-1 WHY  ||
// || |   : WHY Systems: Locks 2 static asserts and executes round-trip & trap self-audits plus 4 DAR unit tests.   :   | || [A.0] Z=-1 ENG  ||
// || |   : Signal Triad: Catch=0..242 | Throw=TritError | Tripwire=POW3_TABLE[26] (+1/0/-1/NULL)                   :   | || [A.0] Z=-1 TRID ||
// || |   : @audit_contract archetype=rust_qa_bench|verify=static_pins|validate=4_sections                          :   | || [A.0] CONTRACT  ||
// || |   : @audit_contract+ static_asserts=2|self_audit=true|unit_tests=4|four_sections=true                       :   | || [A.0] CONTRACT+ ||
// || |   : @audit_contract+ t4_tripwires=true|zero_heap=true|no_leak=true                                          :   | || [A.0] CONTRACT2 ||
// || |   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - +   | || [A.0] Z=-1 END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: [VERIFY] Compile-Time Leaf 1 Codec & Power Pins | Z=0 PINS ]-------------------------------------------+ || [A.1] Z=0 BOX   ||
const _: () = assert!(TRIT_CODEC_INTERFACE_REV == 5 && POW3_TABLE_LEN == 27);                                        // | || [A.1] PIN_REV   ||
const _: () = assert!(POW3_TABLE[5] == 243 && POW3_TABLE[26] == 2_541_865_828_329);                                  // | || [A.1] PIN_POW   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: [VALIDATE] Pure Core Leaf 1 Codec Self-Audit | Z=0 AUDIT ]---------------------------------------------+ || [A.2] Z=0 BOX   ||
/** Verifies `pow3`, byte packs, `Tryte5`, `Tribble3` & `Word27` cleanly. */                                         // | || [A.2] DOC_SA1   ||
/** */                                                                                                               // | || [A.2] DOC_SA2   ||
/** # Errors */                                                                                                      // | || [A.2] DOC_SAE   ||
/** Returns static diagnostic string if any codec round-trip or trap check fails. */                                 // | || [A.2] DOC_SA3   ||
/** */                                                                                                               // | || [A.2] DOC_SA4   ||
/** # Examples */                                                                                                    // | || [A.2] DOC_SA5   ||
/** ``` */                                                                                                           // | || [A.2] DOC_SA6   ||
/** assert!(omnicode_track0::trit::codec::trit_codec_self_audit().is_ok()); */                                       // | || [A.2] DOC_SA7   ||
/** ``` */                                                                                                           // | || [A.2] DOC_SA8   ||
pub fn trit_codec_self_audit() -> Result<(), &'static str> {                                                         // | || [A.2] FN_SA     ||
    if pow3(26) != Some(2_541_865_828_329) || pow3(27).is_some() {                                                   // | || [A.2] SA_C1     ||
        return Err("trit::codec self-audit failed: pow3 ladder drifted");                                            // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_E1C    ||
    if tryte5_encode_i16(-121) != Ok(0)                                                                              // | || [W] L341        ||
        || tryte5_decode_i16(243) != Err(TritError::ParityViolation)                                                 // | || [W] L342        ||
    {                                                                                                                // | || [A.2] SA_C2     ||
        return Err("trit::codec self-audit failed: Tryte5 codec drifted");                                           // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_E2C    ||
    if tribble3_encode_i8(13).ok().and_then(|v| tribble3_decode_i8(v).ok()) != Some(13) {                            // | || [A.2] SA_C3     ||
        return Err("trit::codec self-audit failed: Tribble3 round-trip drifted");                                    // | || [A.2] SA_E3     ||
    }                                                                                                                // | || [A.2] SA_E3C    ||
    let dr8 = DualRail8::encode_i16(-2025).map_err(|_| "DualRail8 encode err")?;                                     // | || [A.2] SA_D8     ||
    let dr32 = DualRail32::encode_word27(WORD27_SIGNED_MAX).map_err(|_| "Word27 encode err")?;                       // | || [A.2] SA_D32    ||
    if dr8.decode_i16() != Ok(-2025) || dr32.decode_word27() != Ok(WORD27_SIGNED_MAX) {                              // | || [A.2] SA_C4     ||
        return Err("trit::codec self-audit failed: DualRail8/Word27 round-trip drifted");                            // | || [A.2] SA_E4     ||
    }                                                                                                                // | || [A.2] SA_E4C    ||
    let p4 = pack_4x2(T4Trit::Zero, T4Trit::Pos1, T4Trit::Neg1, T4Trit::Zero);                                       // | || [A.2] SA_P4     ||
    if !pack_4x2_is_clean(p4) || unpack_4x2_lane(p4, 2) != T4Trit::Neg1 {                                            // | || [A.2] SA_C5     ||
        return Err("trit::codec self-audit failed: 4x2 pack lane drifted");                                          // | || [A.2] SA_E5     ||
    }                                                                                                                // | || [A.2] SA_E5C    ||
    Ok(())                                                                                                           // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: Four-Section Ontological Leaf 1 Test Suite | Z=0 SUITE ]-----------------------------------------------+ || [A.3] Z=0 BOX   ||
#[cfg(test)]                                                                                                         // | || [A.3] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.3] ALLOW     ||
mod tests {                                                                                                          // | || [A.3] MOD_T     ||
    use super::*;                                                                                                    // | || [A.3] USE_SUP   ||
    use crate::sentinels::codes::FAITHNET_NULL_BYTE;                                                                 // | || [A.3] USE_FNB   ||
    // Section 1: Always Pass (All 8 Pack Modes & Word Codecs)                                                       // | || [A.3] SEC1      ||
    #[test]                                                                                                          // | || [A.3] T1_ATT    ||
    fn test_trit_codec_sec1_always_pass_packs_and_words() {                                                          // | || [A.3] T1_FN     ||
        assert_eq!(unpack_7_1(pack_7_1(b'A', true)), (b'A', true));                                                  // | || [A.3] T1_A1     ||
        assert_eq!(unpack_5_3(pack_5_3(26, 6)), (26, 6));                                                            // | || [A.3] T1_A2     ||
        assert_eq!(pack_4_4(0x5, 0xA), 0xA5);                                                                        // | || [A.3] T1_A3     ||
        assert_eq!(pack_4_2_2(0xC, 2, 1), 0xC9);                                                                     // | || [A.3] T1_A4     ||
        assert_eq!(pack_3_3_2(5, 3, 2), 0xAE);                                                                       // | || [A.3] T1_A5     ||
        let w = DualRail32::encode_word27(-WORD27_SIGNED_MAX).unwrap();                                              // | || [A.3] T1_W27    ||
        assert_eq!(w.decode_word27(), Ok(-WORD27_SIGNED_MAX));                                                       // | || [A.3] T1_A6     ||
    }                                                                                                                // | || [A.3] T1_END    ||
    // Section 2: Never Fail (Out-of-Band Sentinels & Overflow Bounds)                                               // | || [A.3] SEC2      ||
    #[test]                                                                                                          // | || [A.3] T2_ATT    ||
    fn test_trit_codec_sec2_never_fail_sentinels_and_overflow() {                                                    // | || [A.3] T2_FN     ||
        assert_eq!(tryte5_decode_i16(FAITHNET_NULL_BYTE), Err(TritError::ParityViolation));                          // | || [A.3] T2_A1     ||
        assert_eq!(tryte5_encode_i16(122), Err(TritError::Overflow));                                                // | || [A.3] T2_A2     ||
        assert_eq!(tribble3_decode_i8(27), Err(TritError::ParityViolation));                                         // | || [A.3] T2_A3     ||
        assert_eq!(DualRail8::encode_i16(3281), Err(TritError::Overflow));                                           // | || [A.3] T2_A4     ||
        assert_eq!(DualRail32::new(1 << 27, 0).decode_word27(), Err(TritError::NullPoison));                         // | || [A.3] T2_A5     ||
    }                                                                                                                // | || [A.3] T2_END    ||
    // Section 3: Invariants (Full 243-Element Tryte5 & 27-Element Tribble3 Bijection)                               // | || [A.3] SEC3      ||
    #[test]                                                                                                          // | || [A.3] T3_ATT    ||
    fn test_trit_codec_sec3_invariants_bijections() {                                                                // | || [A.3] T3_FN     ||
        for v in SIGNED_MIN..=SIGNED_MAX {                                                                           // | || [A.3] T3_LP1    ||
            let b = tryte5_encode_i16(v).unwrap();                                                                   // | || [A.3] T3_A1     ||
            assert_eq!(tryte5_decode_i16(b), Ok(v));                                                                 // | || [A.3] T3_A2     ||
        }                                                                                                            // | || [A.3] T3_LP1E   ||
        for v in TRIBBLE3_SIGNED_MIN..=TRIBBLE3_SIGNED_MAX {                                                         // | || [A.3] T3_LP2    ||
            let u5 = tribble3_encode_i8(v).unwrap();                                                                 // | || [A.3] T3_A3     ||
            assert_eq!(tribble3_decode_i8(u5), Ok(v));                                                               // | || [A.3] T3_A4     ||
        }                                                                                                            // | || [A.3] T3_LP2E   ||
        let dirty = pack_4x2(T4Trit::Zero, T4Trit::Null, T4Trit::Zero, T4Trit::Zero);                                // | || [W] L398        ||
        assert!(!pack_4x2_is_clean(dirty));                                                                          // | || [A.3] T3_A5     ||
    }                                                                                                                // | || [A.3] T3_END    ||
    // Section 4: Emergence (Self-Audit & Leaf 1 Readiness)                                                          // | || [A.3] SEC4      ||
    #[test]                                                                                                          // | || [A.3] T4_ATT    ||
    fn test_trit_codec_sec4_emergence_self_audit_and_readiness() {                                                   // | || [A.3] T4_FN     ||
        assert!(trit_codec_self_audit().is_ok());                                                                    // | || [A.3] T4_A1     ||
        assert!(is_trit_codec_ready());                                                                              // | || [A.3] T4_A2     ||
        assert_eq!(trit_codec_status(), "READY");                                                                    // | || [A.3] T4_A3     ||
        assert_eq!(TRIT_CODEC_MODULE_ID, "omnicode.track0.bedrock.trit.codec");                                      // | || [A.3] T4_A4     ||
    }                                                                                                                // | || [A.3] T4_END    ||
}                                                                                                                    // | || [A.3] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Leaf 1 Readiness, T4 Switch Positions & Closing Seal                   | [Z:+1] CLOSING    || [Z:+1] CLOSING  ||
// || AUDIT --> CLOSING | Chambers: C.0 Index | C.1 Readiness | C.2 T4 Switch | C.3 Seal | C.4 Echo                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]-------------------------------+ || [C.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms byte packs and signed encoders never mix data up with trap sentinels.                    | || [C.0] HUMAN     ||
// || | WHY Systems: Exposes is_trit_codec_ready(), trit_codec_status(), TRIT_CODEC_MODULE_ID & T4 switches cleanly.    | || [C.0] ENGINE    ||
// || | GATE: AUDIT --> CLOSING verified via 2 static pins and trit_codec_self_audit() in Block 4.                      | || [C.0] GATE      ||
// || | @closing_contract archetype=rust_closing|readiness_probe=true|module_id=true                                    | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                    | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Leaf 1 Readiness Probe & Status Handshake | Z=0 PORT ]-------------------------------------------------+ || [C.1] Z=0 BOX   ||
/** Returns `true` when Floor 2C Leaf 1 (`trit::codec`) passes [`trit_codec_self_audit`]. */                         // | || [C.1] DOC_RDY   ||
/** */                                                                                                               // | || [C.1] DOC_RDYS  ||
/** # Examples */                                                                                                    // | || [C.1] DOC_RDYE  ||
/** ``` */                                                                                                           // | || [C.1] DOC_RDY1  ||
/** assert!(omnicode_track0::trit::codec::is_trit_codec_ready()); */                                                 // | || [C.1] DOC_RDY2  ||
/** ``` */                                                                                                           // | || [C.1] DOC_RDY3  ||
#[must_use]                                                                                                          // | || [C.1] FN_RDY_M  ||
pub fn is_trit_codec_ready() -> bool { trit_codec_self_audit().is_ok() }                                             // | || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Track 0 Floor 2C Leaf 1 diagnostics. */                                 // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] FN_STS_M  ||
pub fn trit_codec_status() -> &'static str {                                                                         // | || [C.1] FN_STS    ||
    if is_trit_codec_ready() { "READY" } else { "UNAVAILABLE" }                                                      // | || [C.1] FN_STSB   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) | Z=0 T4 ]-----------------------------------------+ || [C.2] Z=0 BOX   ||
// || | +1:PROCEED  -> 2 static pins + 243/27 bijections pass cleanly across all 8 packs & DualRail8/Word27 words.      | || [C.2] +1 OK     ||
// || |  0:AWAIT    -> Out-of-band Tryte5 sentinel (243..254) paused safely for dispatch routing.                       | || [C.2]  0 AWAIT  ||
// || | -1:ROLLBACK -> Out-of-bounds integer or >242 sentinel payload rejects with Overflow/ParityViolation cleanly.    | || [C.2] -1 BRAKE  ||
// || | NULL:HALT   -> 11=NULL lane contradiction or dirty >27 Word27 bit trips NullPoison fail-closed.                 | || [C.2] NULL HALT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Canonical Floor 2C Leaf 1 Module Identity Seal | Z=0 SEAL ]--------------------------------------------+ || [C.3] Z=0 BOX   ||
/** Canonical module identity constant for Floor 2C Leaf 1 (`trit::codec`). */                                       // | || [C.3] DOC_ID    ||
pub const TRIT_CODEC_MODULE_ID: &str = "omnicode.track0.bedrock.trit.codec";                                         // | || [C.3] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// || +---[ C.4: OUTWARD 3RD KEY WITNESS | Z=-1 SANCTUARY ]-------------------------------------------------------------+ || [C.4] Z=0 BOX   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | CLEAN PACK BIJECTION ] -------------------------------------------------------------+ || [Z:-1] 3RD KEY  ||
// ||   : @scripture_third_key Proverbs 26:21 (open:WEB) [C70.156[0++0-]]                                               : || [Z:-1] 3RD REF  ||
// ||   :   "As coals are to hot embers, and wood to fire, so is a contentious man to kindling strife."                 : || [Z:-1] 3RD TXT1 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// +======================================================================================================================+===================+
