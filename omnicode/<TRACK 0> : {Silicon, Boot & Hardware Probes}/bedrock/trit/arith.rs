// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 2C Leaf 2 Strict T4 Logic, Adders & Wall Math (Rust)    | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/bedrock/trit/arith.rs                              | || [M.1] FILE      ||
// || | @id            omnicode.track0.bedrock.trit.arith                                                               | || [M.2] IDENTITY  ||
// || | @group         track0.bedrock.rust                                                                              | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 2C Leaf 2 (Fail-Closed T4 Connectives, Adders, Mul & 4 Wall Policies)    | || [M.2] LAYER     ||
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
// || | @role          1:1 Rust no_std Mirror of trit/arith.h (T4 Connectives, Adders, Mul & Trap/Hold/Wrap/Carry)      | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; no_std pure core Floor 2C Leaf 2)                             | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 #![no_std] pure core | zero_unsafe | ALLOC_ZERO_HEAP                       | || [M.5] CHASSIS   ||
// || | @scale         O(1) T4 logic & 1-trit ALU + O(K) DualRail8/bounded arithmetic across 4 wall policies            | || [M.5] SCALE     ||
// || | @seams         in: trit/{types,codec}.rs | out: trit/mod.rs, registers/, trit/arith.h                           | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | || [M.6] INVAR 1   ||
// || |                2. Strict T4 NULL propagation: any T4Trit::Null operand poisons output to Null strictly.         | || [M.6] INVAR 2   ||
// || |                3. Overflow handling is explicit across WallPolicy::{Trap,Hold,Wrap,Carry} matching C arith.h.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Jeremiah 51:26                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "And they shall not take of thee a stone for a corner, nor a stone for foundations; but thou shalt be"      : || [Z:-1] ANCHOR   ||
// ||   :   "desolate for ever, saith the LORD." [C83.69[-+0+-]]                                                        : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Ephesians 1:13                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "in whom you also, having heard the word of the truth, the Good News of your salvation,--in whom, having"   : || [Z:-1] LIGHT    ||
// ||   :   "also believed, you were sealed with the Holy Spirit of promise," [C120.59[-+-0+]]                          : || [Z:-1] LIGHT+   ||
// ||   : @principle     Evaluate strict balanced ternary arithmetic, T4 logic, and wall guards identically in C & Rust : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:59ee17f825c55da037bb08c8:97f2fcc826104e70c4986e27d8c31952eb6d8166dae74d20      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Runs ternary logic gates & checked integer math with explicit overflow behavior.     : || [Z:-1] HUMAN    ||
// ||   :   For Systems Programmers & Architects: Pure core 1:1 mirror of trit/arith.h owning strict T4 connectives     : || [Z:-1] ENGINE   ||
// ||   :     (`!`, `&`, `|`, `&!`, `!&`, `|!`, `!|`), adders, mul, and 4-wall DualRail8/bounded arithmetic.            : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Strict T4 ALU & Wall Intake     | [Z:+1] OPN       || [Z:+1] OPENING  ||
// || Chambers: O.1 Docs | O.2 Firewall | O.3 Arith Rev Pin | O.4 OMIT | O.5 Model | O.6 Gate                             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Module Documentation & Leaf 0/1 Imports | Z=0 MACHINE SURFACE ]----------------------------------------+ || [O.1] Z=0 BOX   ||
/*! Floor 2C Leaf 2 pure `core` strict T4 connectives, balanced adders & 4-wall arithmetic. */                       // | || [O.1] DOC_1     ||
/*! */                                                                                                               // | || [O.1] DOC_SP    ||
/*! ### For Systems Programmers & Engine Architects */                                                               // | || [O.1] DOC_SYS   ||
/*! Pure `core` 1:1 mirror of `include/bedrock/trit/arith.h` cleanly. */                                             // | || [O.1] DOC_2     ||
use super::codec::pow3;                                                                                              // | || [O.1] USE_C1    ||
use super::types::{DualRail8, T4Trit, TritError, WallPolicy};                                                        // | || [O.1] USE_T1    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Zero-Std, Zero-Dep & Zero-Unsafe Firewall | Z=0 FIREWALL ]---------------------------------------------+ || [O.2] Z=0 BOX   ||
// Pure Floor 2C arith leaf: #![no_std], zero std, zero unsafe & strict NULL trapping.                               // | || [O.2] CORE_ONLY ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Leaf 2 T4 Arithmetic Revision Pin | Z=0 PINS ]---------------------------------------------------------+ || [O.3] Z=0 BOX   ||
/** Floor 2C Leaf 2 strict T4 arithmetic ABI revision pinned to Rev 5. */                                            // | || [O.3] DOC_REV   ||
pub const TRIT_ARITH_INTERFACE_REV: u8 = 5;                                                                          // | || [O.3] REV5      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: [OMITTED] Atom PODs & Codecs Owned by Leaf 0/1 | Z=0 OMITTED ]-----------------------------------------+ || [O.4] Z=0 BOX   ||
// || | NOTE: DualRail8..64, WallPolicy, TritError & Tryte5 codecs live cleanly below in trit::{types,codec}.           | || [O.4] NOTE      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Confirms logic gates poison cleanly on NULL and never silently wrap overflow.          : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero heap allocations, zero unsafe code, pure Leaf 2 above codec/types. : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture no_std=true|zero_deps=true|zero_heap=true|zero_unsafe=true                                    : || [O.6] PROMISE   ||
// ||   : Leaf 0 types & Leaf 1 codecs locked; yielding to Block 3 T4 connectives, adders & wall arithmetic.            : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Strict T4 Gates, Adders & 4 Wall Modes | [Z:+1] BODY       || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Nav Map | [B.1] T4 Connectives | [B.2] 1-Trit ALU | [B.3] 4-Wall Bounded & DualRail8 Math       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart & Leaf 2 Operational Cogs | Z=0 NAVIGATION MAP ]------------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]   T4 Connectives     : `t4_{negate,with,or,without,not_both,either,neither}` (`! & | ..`).     | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> 1-Trit ALU         : `t4_half_add`, `t4_full_add`, and strict balanced `t4_mul`.             | || [B.0] COG_2     ||
// || | - [B.3] {Circle}   4-Wall Arithmetic  : `wall_apply_i64` & `dual_rail8_add` across Trap/Hold/Wrap/Carry.        | || [B.0] COG_3     ||
// || |  For Everyday Builders: Evaluates strict 4-state ternary logic and explicit overflow boundaries safely.         | || [B.0] HUMAN     ||
// || |  For Systems Programmers: Pure const/safe core implementations matching C trit/arith.h verbatim.                | || [B.0] SYSTEMS   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] Strict Fail-Closed T4 Connectives (!, &, |, &!, !&, |!, !|) | Z=0 COGS ]----------------------+ || [B.1] Z=0 BOX   ||
/** Strict T4 `NEGATE` / `NOT` (`!`): flips `Pos1 <-> Neg1`, preserves `Zero` & `Null`. */                           // | || [B.1] D_NEG     ||
#[inline] #[must_use]                                                                                                // | || [B.1] NEG_AT    ||
pub const fn t4_negate(a: T4Trit) -> T4Trit { a.flip_rail() }                                                        // | || [B.1] FN_NEG    ||
/** Strict T4 `WITH` / `AND` (`&`): `min(a, b)`, trapping on any `Null`. */                                          // | || [B.1] D_WTH     ||
#[inline] #[must_use]                                                                                                // | || [B.1] WTH_AT    ||
pub const fn t4_with(a: T4Trit, b: T4Trit) -> T4Trit {                                                               // | || [B.1] FN_WTH    ||
    match (a.to_i8(), b.to_i8()) {                                                                                   // | || [B.1] WTH_M     ||
        (Some(x), Some(y)) => T4Trit::from_i8(if x < y { x } else { y }),                                            // | || [B.1] WTH_OK    ||
        _ => T4Trit::Null,                                                                                           // | || [B.1] WTH_NUL   ||
    }                                                                                                                // | || [B.1] WTH_ME    ||
}                                                                                                                    // | || [B.1] FN_WTHE   ||
/** Strict T4 `OR` (`|`): `max(a, b)`, trapping on any `Null`. */                                                    // | || [B.1] D_OR      ||
#[inline] #[must_use]                                                                                                // | || [B.1] OR_AT     ||
pub const fn t4_or(a: T4Trit, b: T4Trit) -> T4Trit {                                                                 // | || [B.1] FN_OR     ||
    match (a.to_i8(), b.to_i8()) {                                                                                   // | || [B.1] OR_M      ||
        (Some(x), Some(y)) => T4Trit::from_i8(if x > y { x } else { y }),                                            // | || [B.1] OR_OK     ||
        _ => T4Trit::Null,                                                                                           // | || [B.1] OR_NUL    ||
    }                                                                                                                // | || [B.1] OR_ME     ||
}                                                                                                                    // | || [B.1] FN_ORE    ||
/** Strict T4 `WITHOUT` / `ANDN` (`&!`): `a & (!b)` ("A without B"). */                                              // | || [B.1] D_WTO     ||
#[inline] #[must_use]                                                                                                // | || [B.1] WTO_AT    ||
pub const fn t4_without(a: T4Trit, b: T4Trit) -> T4Trit { t4_with(a, t4_negate(b)) }                                 // | || [B.1] FN_WTO    ||
/** Strict T4 `NOT_BOTH` / `NAND` (`!&`): `!(a & b)`. */                                                             // | || [B.1] D_NB      ||
#[inline] #[must_use]                                                                                                // | || [B.1] NB_AT     ||
pub const fn t4_not_both(a: T4Trit, b: T4Trit) -> T4Trit { t4_negate(t4_with(a, b)) }                                // | || [B.1] FN_NB     ||
/** Strict T4 `EITHER` / `XOR` (`|!`): `(a | b) & !(a & b)` balanced opposition. */                                  // | || [B.1] D_EIT     ||
#[inline] #[must_use]                                                                                                // | || [B.1] EIT_AT    ||
pub const fn t4_either(a: T4Trit, b: T4Trit) -> T4Trit {                                                             // | || [W] L127        ||
    t4_with(t4_or(a, b), t4_not_both(a, b))                                                                          // | || [W] L128        ||
}                                                                                                                    // | || [B.1] FN_EIT    ||
/** Strict T4 `NEITHER` / `NOR` (`!|`): `!(a | b)`. */                                                               // | || [B.1] D_NEI     ||
#[inline] #[must_use]                                                                                                // | || [B.1] NEI_AT    ||
pub const fn t4_neither(a: T4Trit, b: T4Trit) -> T4Trit { t4_negate(t4_or(a, b)) }                                   // | || [B.1] FN_NEI    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: <Triangle> Fail-Closed 1-Trit Full-Adder, Half-Adder & Multiplier | Z=0 COGS ]-------------------------+ || [B.2] Z=0 BOX   ||
/** Balanced ternary full adder returning `(sum, carry_out)`; traps strictly on any `Null`. */                       // | || [B.2] D_FA      ||
/** */                                                                                                               // | || [B.2] D_FA2     ||
/** # Examples */                                                                                                    // | || [B.2] D_FAEX    ||
/** ``` */                                                                                                           // | || [B.2] D_FA3     ||
/** use omnicode_track0::trit::{arith::t4_full_add, types::T4Trit}; */                                               // | || [B.2] D_FA4     ||
/** let p = T4Trit::Pos1; */                                                                                         // | || [W] L141        ||
/** assert_eq!(t4_full_add(p, p, p), (T4Trit::Zero, p)); */                                                          // | || [B.2] D_FA5     ||
/** ``` */                                                                                                           // | || [B.2] D_FA6     ||
#[inline] #[must_use]                                                                                                // | || [B.2] FA_AT     ||
pub const fn t4_full_add(a: T4Trit, b: T4Trit, cin: T4Trit) -> (T4Trit, T4Trit) {                                    // | || [B.2] FN_FA     ||
    match (a.to_i8(), b.to_i8(), cin.to_i8()) {                                                                      // | || [B.2] FA_M      ||
        (Some(x), Some(y), Some(c)) => {                                                                             // | || [B.2] FA_OK     ||
            let sum = x + y + c;                                                                                     // | || [B.2] FA_S      ||
            if sum > 1 { (T4Trit::from_i8(sum - 3), T4Trit::Pos1) }                                                  // | || [B.2] FA_P      ||
            else if sum < -1 { (T4Trit::from_i8(sum + 3), T4Trit::Neg1) }                                            // | || [B.2] FA_N      ||
            else { (T4Trit::from_i8(sum), T4Trit::Zero) }                                                            // | || [B.2] FA_Z      ||
        }                                                                                                            // | || [B.2] FA_OKE    ||
        _ => (T4Trit::Null, T4Trit::Null),                                                                           // | || [B.2] FA_NUL    ||
    }                                                                                                                // | || [B.2] FA_ME     ||
}                                                                                                                    // | || [B.2] FN_FAE    ||
/** Balanced ternary half adder (`cin = T4Trit::Zero`). */                                                           // | || [B.2] D_HA      ||
#[inline] #[must_use]                                                                                                // | || [B.2] HA_AT     ||
pub const fn t4_half_add(a: T4Trit, b: T4Trit) -> (T4Trit, T4Trit) {                                                 // | || [W] L158        ||
    t4_full_add(a, b, T4Trit::Zero)                                                                                  // | || [W] L159        ||
}                                                                                                                    // | || [B.2] FN_HA     ||
/** Strict balanced 1-trit multiplication (`0 * Null` yields `Null` cleanly). */                                     // | || [B.2] D_MUL     ||
#[inline] #[must_use]                                                                                                // | || [B.2] MUL_AT    ||
pub const fn t4_mul(a: T4Trit, b: T4Trit) -> T4Trit {                                                                // | || [B.2] FN_MUL    ||
    match (a.to_i8(), b.to_i8()) {                                                                                   // | || [B.2] MUL_M     ||
        (Some(x), Some(y)) => T4Trit::from_i8(x * y),                                                                // | || [B.2] MUL_OK    ||
        _ => T4Trit::Null,                                                                                           // | || [B.2] MUL_NUL   ||
    }                                                                                                                // | || [B.2] MUL_ME    ||
}                                                                                                                    // | || [B.2] FN_MULE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||                                                                                                                     || [B.3] OPEN      ||
// || +---[ B.3: {Circle} 4-Wall Overflow Enforcement & DualRail8 Addition | Z=0 COGS ]---------------------------------+ || [B.3] Z=0 BOX   ||
/** Applies explicit [`WallPolicy`] to `val` over `trits` in `1..=27`. */                                            // | || [B.3] D_WLL     ||
/** */                                                                                                               // | || [B.3] D_WLL2    ||
/** # Errors */                                                                                                      // | || [B.3] D_WLLE    ||
/** Returns [`TritError::Overflow`] on bad width or `WallPolicy::Trap`. */                                           // | || [B.3] D_WLL3    ||
pub const fn wall_apply_i64(                                                                                         // | || [W] L176        ||
    val: i64, trits: u8, policy: WallPolicy                                                                          // | || [W] L177        ||
) -> Result<(i64, i8), TritError> {                                                                                  // | || [B.3] FN_WLL    ||
    if trits == 0 || trits > 27 { return Err(TritError::Overflow); }                                                 // | || [B.3] WLL_BAD   ||
    let span = match pow3(trits) { Some(p) => p as i64, None => 7_625_597_484_987 };                                 // | || [B.3] WLL_SPN   ||
    let max_abs = (span - 1) / 2;                                                                                    // | || [B.3] WLL_MAX   ||
    if val >= -max_abs && val <= max_abs { return Ok((val, 0)); }                                                    // | || [B.3] WLL_FIT   ||
    match policy {                                                                                                   // | || [B.3] WLL_M     ||
        WallPolicy::Trap => Err(TritError::Overflow),                                                                // | || [B.3] WLL_TRP   ||
        WallPolicy::Hold => Ok((if val > max_abs { max_abs } else { -max_abs }, 0)),                                 // | || [B.3] WLL_HLD   ||
        WallPolicy::Wrap | WallPolicy::Carry => {                                                                    // | || [B.3] WLL_WC    ||
            let mut rem = (val + max_abs) % span;                                                                    // | || [B.3] WLL_REM   ||
            if rem < 0 { rem += span; }                                                                              // | || [B.3] WLL_REMP  ||
            let wrapped = rem - max_abs;                                                                             // | || [B.3] WLL_WRP   ||
            let cry = if matches!(policy, WallPolicy::Carry) {                                                       // | || [B.3] WLL_CRY   ||
                if (val - wrapped) > 0 { 1 } else { -1 }                                                             // | || [B.3] WLL_CRYS  ||
            } else { 0 };                                                                                            // | || [B.3] WLL_CRYZ  ||
            Ok((wrapped, cry))                                                                                       // | || [B.3] WLL_OK    ||
        }                                                                                                            // | || [B.3] WLL_WCE   ||
    }                                                                                                                // | || [B.3] WLL_ME    ||
}                                                                                                                    // | || [B.3] FN_WLLE   ||
/** Adds two [`DualRail8`] words cleanly under an explicit overflow [`WallPolicy`]. */                               // | || [B.3] D_D8A     ||
/** */                                                                                                               // | || [B.3] D_D8A2    ||
/** # Errors */                                                                                                      // | || [B.3] D_D8AE    ||
/** Errors on dirty `NullPoison` or `WallPolicy::Trap` `Overflow`. */                                                // | || [B.3] D_D8A3    ||
pub fn dual_rail8_add(                                                                                               // | || [W] L201        ||
    a: DualRail8, b: DualRail8, policy: WallPolicy                                                                   // | || [W] L202        ||
) -> Result<(DualRail8, i8), TritError> {                                                                            // | || [B.3] FN_D8A    ||
    let va = i64::from(a.decode_i16()?);                                                                             // | || [B.3] D8A_VA    ||
    let vb = i64::from(b.decode_i16()?);                                                                             // | || [B.3] D8A_VB    ||
    let (adj, cry) = wall_apply_i64(va + vb, 8, policy)?;                                                            // | || [B.3] D8A_WL    ||
    Ok((DualRail8::encode_i16(adj as i16)?, cry))                                                                    // | || [B.3] D8A_OK    ||
}                                                                                                                    // | || [B.3] FN_D8AE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ WHY: Dual-Audience Operational Rationale | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Confirms logic connectives and math never silently lose errors or hardware traps.      : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero heap allocations, zero unsafe code, exact C trit/arith.h parity.   : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// ||   + - [ BODY CONTRACT | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=3|no_std=true|zero_heap=true                                  : || [Z:-1] PROMISE  ||
// ||   : @body_contract+ zero_unsafe=true|no_leak=true                                                                 : || [Z:-1] PROMISE+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | 1 Static Pin, Leaf Self-Audit & 4-Section Test Suite          | [Z:+1] AUDIT      || [Z:+1] AUDIT    ||
// || Chambers: [A.0] QA Index | [A.1] 1 Static Pin | [A.2] Self-Audit | [A.3] 4-Section Unit Suite                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: QA INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]------------------------------------+ || [A.0] Z=0 BOX   ||
// || |   + - [ Dual-Audience WHY, QA Map & Audit Contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - +   | || [A.0] Z=-1 BOX  ||
// || |   : [A.1] [VERIFY] 1 Static Pin | [A.2] [VALIDATE] trit_arith_self_audit | [A.3] 4 DAR Unit Sections        :   | || [A.0] Z=-1 MAP  ||
// || |   : WHY Everyday: Confirms all logic connectives, adders & boundary walls match C behavior without surprises. : | || [A.0] Z=-1 WHY  ||
// || |   : WHY Systems: Locks Rev 5 const assert and verifies T4 connectives, NULL trapping, full_add & 4 walls.   :   | || [A.0] Z=-1 ENG  ||
// || |   : Signal Triad: Catch=Ok | Throw=TritError | Tripwire=T4Trit::Null (+1/0/-1/NULL)                         :   | || [A.0] Z=-1 TRID ||
// || |   : @audit_contract archetype=rust_qa_bench|verify=static_pins|validate=4_sections                          :   | || [A.0] CONTRACT  ||
// || |   : @audit_contract+ static_asserts=1|self_audit=true|unit_tests=4|four_sections=true                       :   | || [A.0] CONTRACT+ ||
// || |   : @audit_contract+ t4_tripwires=true|zero_heap=true|no_leak=true                                          :   | || [A.0] CONTRACT2 ||
// || |   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - +   | || [A.0] Z=-1 END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: [VERIFY] Compile-Time Leaf 2 Arithmetic Pin | Z=0 PINS ]-----------------------------------------------+ || [A.1] Z=0 BOX   ||
const _: () = assert!(TRIT_ARITH_INTERFACE_REV == 5);                                                                // | || [A.1] PIN_REV   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: [VALIDATE] Pure Core Leaf 2 Arithmetic Self-Audit | Z=0 AUDIT ]----------------------------------------+ || [A.2] Z=0 BOX   ||
/** Audits T4 connectives, balanced adders & all 4 wall policies. */                                                 // | || [A.2] DOC_SA1   ||
/** */                                                                                                               // | || [A.2] DOC_SA2   ||
/** # Errors */                                                                                                      // | || [A.2] DOC_SAE   ||
/** Returns static diagnostic string if any T4 gate, adder, or wall rule drifts. */                                  // | || [A.2] DOC_SA3   ||
/** */                                                                                                               // | || [A.2] DOC_SA4   ||
/** # Examples */                                                                                                    // | || [A.2] DOC_SA5   ||
/** ``` */                                                                                                           // | || [A.2] DOC_SA6   ||
/** assert!(omnicode_track0::trit::arith::trit_arith_self_audit().is_ok()); */                                       // | || [A.2] DOC_SA7   ||
/** ``` */                                                                                                           // | || [A.2] DOC_SA8   ||
pub fn trit_arith_self_audit() -> Result<(), &'static str> {                                                         // | || [A.2] FN_SA     ||
    if t4_without(T4Trit::Pos1, T4Trit::Neg1) != T4Trit::Pos1                                                        // | || [A.2] SA_L1     ||
        || t4_not_both(T4Trit::Pos1, T4Trit::Pos1) != T4Trit::Neg1                                                   // | || [A.2] SA_L2     ||
        || t4_either(T4Trit::Pos1, T4Trit::Pos1) != T4Trit::Neg1                                                     // | || [A.2] SA_L3     ||
        || t4_either(T4Trit::Pos1, T4Trit::Neg1) != T4Trit::Pos1                                                     // | || [A.2] SA_L4     ||
        || t4_neither(T4Trit::Neg1, T4Trit::Neg1) != T4Trit::Pos1                                                    // | || [A.2] SA_L5     ||
    {                                                                                                                // | || [A.2] SA_LB     ||
        return Err("trit::arith self-audit failed: T4 connective table drifted");                                    // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_LE     ||
    if t4_with(T4Trit::Pos1, T4Trit::Null) != T4Trit::Null                                                           // | || [W] L260        ||
        || t4_mul(T4Trit::Zero, T4Trit::Null) != T4Trit::Null                                                        // | || [W] L261        ||
    {                                                                                                                // | || [A.2] SA_NP     ||
        return Err("trit::arith self-audit failed: NULL trap leaked");                                               // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_NPE    ||
    if t4_full_add(T4Trit::Pos1, T4Trit::Pos1, T4Trit::Pos1) != (T4Trit::Zero, T4Trit::Pos1) {                       // | || [A.2] SA_FA     ||
        return Err("trit::arith self-audit failed: full_add drifted");                                               // | || [A.2] SA_E3     ||
    }                                                                                                                // | || [A.2] SA_FAE    ||
    if wall_apply_i64(14, 3, WallPolicy::Trap) != Err(TritError::Overflow)                                           // | || [A.2] SA_W1     ||
        || wall_apply_i64(14, 3, WallPolicy::Hold) != Ok((13, 0))                                                    // | || [A.2] SA_W2     ||
        || wall_apply_i64(14, 3, WallPolicy::Wrap) != Ok((-13, 0))                                                   // | || [A.2] SA_W3     ||
        || wall_apply_i64(14, 3, WallPolicy::Carry) != Ok((-13, 1))                                                  // | || [A.2] SA_W4     ||
    {                                                                                                                // | || [A.2] SA_WB     ||
        return Err("trit::arith self-audit failed: wall policy drifted");                                            // | || [A.2] SA_E4     ||
    }                                                                                                                // | || [A.2] SA_WE     ||
    Ok(())                                                                                                           // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: Four-Section Ontological Leaf 2 Test Suite | Z=0 SUITE ]-----------------------------------------------+ || [A.3] Z=0 BOX   ||
#[cfg(test)]                                                                                                         // | || [A.3] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.3] ALLOW     ||
mod tests {                                                                                                          // | || [A.3] MOD_T     ||
    use super::*;                                                                                                    // | || [A.3] USE_SUP   ||
    // Section 1: Always Pass (Logic Truth Tables, Adders & DualRail8 Add)                                           // | || [A.3] SEC1      ||
    #[test]                                                                                                          // | || [A.3] T1_ATT    ||
    fn test_trit_arith_sec1_always_pass_logic_and_walls() {                                                          // | || [A.3] T1_FN     ||
        assert_eq!(t4_half_add(T4Trit::Neg1, T4Trit::Neg1), (T4Trit::Pos1, T4Trit::Neg1));                           // | || [A.3] T1_A1     ||
        assert_eq!(t4_mul(T4Trit::Neg1, T4Trit::Neg1), T4Trit::Pos1);                                                // | || [A.3] T1_A2     ||
        let a = DualRail8::encode_i16(3000).unwrap();                                                                // | || [A.3] T1_D8A    ||
        let b = DualRail8::encode_i16(500).unwrap();                                                                 // | || [A.3] T1_D8B    ||
        let (clamped, _) = dual_rail8_add(a, b, WallPolicy::Hold).unwrap();                                          // | || [A.3] T1_D8H    ||
        assert_eq!(clamped.decode_i16(), Ok(3280));                                                                  // | || [A.3] T1_A3     ||
    }                                                                                                                // | || [A.3] T1_END    ||
    // Section 2: Never Fail (Strict NULL Propagation & Trap Overflow)                                               // | || [A.3] SEC2      ||
    #[test]                                                                                                          // | || [A.3] T2_ATT    ||
    fn test_trit_arith_sec2_never_fail_null_and_trap() {                                                             // | || [A.3] T2_FN     ||
        let vals = [T4Trit::Neg1, T4Trit::Zero, T4Trit::Pos1, T4Trit::Null];                                         // | || [A.3] T2_V      ||
        for x in vals {                                                                                              // | || [A.3] T2_LP     ||
            assert_eq!(t4_with(x, T4Trit::Null), T4Trit::Null);                                                      // | || [A.3] T2_A1     ||
            assert_eq!(t4_or(T4Trit::Null, x), T4Trit::Null);                                                        // | || [A.3] T2_A2     ||
            assert_eq!(t4_either(x, T4Trit::Null), T4Trit::Null);                                                    // | || [A.3] T2_A3     ||
            assert_eq!(t4_neither(T4Trit::Null, x), T4Trit::Null);                                                   // | || [A.3] T2_A4     ||
            assert_eq!(t4_without(x, T4Trit::Null), T4Trit::Null);                                                   // | || [A.3] T2_A5     ||
            assert_eq!(t4_not_both(T4Trit::Null, x), T4Trit::Null);                                                  // | || [A.3] T2_A6     ||
        }                                                                                                            // | || [A.3] T2_LPE    ||
        let max = DualRail8::encode_i16(3280).unwrap();                                                              // | || [A.3] T2_MAX    ||
        let one = DualRail8::encode_i16(1).unwrap();                                                                 // | || [W] L307        ||
        assert_eq!(dual_rail8_add(max, one, WallPolicy::Trap), Err(TritError::Overflow));                            // | || [A.3] T2_A7     ||
    }                                                                                                                // | || [A.3] T2_END    ||
    // Section 3: Invariants (De Morgan Laws & Carry/Wrap Congruence)                                                // | || [A.3] SEC3      ||
    #[test]                                                                                                          // | || [A.3] T3_ATT    ||
    fn test_trit_arith_sec3_invariants_de_morgan_and_walls() {                                                       // | || [A.3] T3_FN     ||
        for a in [T4Trit::Neg1, T4Trit::Zero, T4Trit::Pos1, T4Trit::Null] {                                          // | || [A.3] T3_LPA    ||
            for b in [T4Trit::Neg1, T4Trit::Zero, T4Trit::Pos1, T4Trit::Null] {                                      // | || [A.3] T3_LPB    ||
                assert_eq!(t4_neither(a, b), t4_with(t4_negate(a), t4_negate(b)));                                   // | || [A.3] T3_A1     ||
                assert_eq!(t4_not_both(a, b), t4_or(t4_negate(a), t4_negate(b)));                                    // | || [A.3] T3_A2     ||
            }                                                                                                        // | || [A.3] T3_LPBE   ||
        }                                                                                                            // | || [A.3] T3_LPAE   ||
        assert_eq!(wall_apply_i64(-14, 3, WallPolicy::Carry), Ok((13, -1)));                                         // | || [A.3] T3_A3     ||
    }                                                                                                                // | || [A.3] T3_END    ||
    // Section 4: Emergence (Self-Audit & Leaf 2 Readiness)                                                          // | || [A.3] SEC4      ||
    #[test]                                                                                                          // | || [A.3] T4_ATT    ||
    fn test_trit_arith_sec4_emergence_self_audit_and_readiness() {                                                   // | || [A.3] T4_FN     ||
        assert!(trit_arith_self_audit().is_ok());                                                                    // | || [A.3] T4_A1     ||
        assert!(is_trit_arith_ready());                                                                              // | || [A.3] T4_A2     ||
        assert_eq!(trit_arith_status(), "READY");                                                                    // | || [A.3] T4_A3     ||
        assert_eq!(TRIT_ARITH_MODULE_ID, "omnicode.track0.bedrock.trit.arith");                                      // | || [A.3] T4_A4     ||
    }                                                                                                                // | || [A.3] T4_END    ||
}                                                                                                                    // | || [A.3] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Leaf 2 Readiness, T4 Switch Positions & Closing Seal                   | [Z:+1] CLOSING    || [Z:+1] CLOSING  ||
// || AUDIT --> CLOSING | Chambers: C.0 Index | C.1 Readiness | C.2 T4 Switch | C.3 Seal | C.4 Echo                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]-------------------------------+ || [C.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms logic connectives and overflow boundaries pass all tests before modules mount them.      | || [C.0] HUMAN     ||
// || | WHY Systems: Exposes is_trit_arith_ready(), trit_arith_status(), TRIT_ARITH_MODULE_ID & T4 switches cleanly.    | || [C.0] ENGINE    ||
// || | GATE: AUDIT --> CLOSING verified via 1 static pin and trit_arith_self_audit() in Block 4.                       | || [C.0] GATE      ||
// || | @closing_contract archetype=rust_closing|readiness_probe=true|module_id=true                                    | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                    | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Leaf 2 Readiness Probe & Status Handshake | Z=0 PORT ]-------------------------------------------------+ || [C.1] Z=0 BOX   ||
/** Returns `true` when Floor 2C Leaf 2 (`trit::arith`) passes [`trit_arith_self_audit`]. */                         // | || [C.1] DOC_RDY   ||
/** */                                                                                                               // | || [C.1] DOC_RDYS  ||
/** # Examples */                                                                                                    // | || [C.1] DOC_RDYE  ||
/** ``` */                                                                                                           // | || [C.1] DOC_RDY1  ||
/** assert!(omnicode_track0::trit::arith::is_trit_arith_ready()); */                                                 // | || [C.1] DOC_RDY2  ||
/** ``` */                                                                                                           // | || [C.1] DOC_RDY3  ||
#[must_use]                                                                                                          // | || [C.1] FN_RDY_M  ||
pub fn is_trit_arith_ready() -> bool { trit_arith_self_audit().is_ok() }                                             // | || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Track 0 Floor 2C Leaf 2 diagnostics. */                                 // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] FN_STS_M  ||
pub fn trit_arith_status() -> &'static str {                                                                         // | || [C.1] FN_STS    ||
    if is_trit_arith_ready() { "READY" } else { "UNAVAILABLE" }                                                      // | || [C.1] FN_STSB   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) | Z=0 T4 ]-----------------------------------------+ || [C.2] Z=0 BOX   ||
// || | +1:PROCEED  -> Rev 5 pin & De Morgan / adder / 4-wall self-audits green for Floor 2C mod.rs & registers/.       | || [C.2] +1 OK     ||
// || |  0:AWAIT    -> Flux zero or HOLD/WRAP/CARRY bounded result awaiting consumer commitment cleanly.                | || [C.2]  0 AWAIT  ||
// || | -1:ROLLBACK -> WallPolicy::Trap boundary exceedance triggers TritError::Overflow deterministically.             | || [C.2] -1 BRAKE  ||
// || | NULL:HALT   -> Strict 11=NULL input propagates Null or TritError::NullPoison fail-closed across ALU.            | || [C.2] NULL HALT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Canonical Floor 2C Leaf 2 Module Identity Seal | Z=0 SEAL ]--------------------------------------------+ || [C.3] Z=0 BOX   ||
/** Canonical module identity constant for Floor 2C Leaf 2 (`trit::arith`). */                                       // | || [C.3] DOC_ID    ||
pub const TRIT_ARITH_MODULE_ID: &str = "omnicode.track0.bedrock.trit.arith";                                         // | || [C.3] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// || +---[ C.4: OUTWARD 3RD KEY WITNESS | Z=-1 SANCTUARY ]-------------------------------------------------------------+ || [C.4] Z=0 BOX   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | STRICT T4 GATES & WALLS ] ----------------------------------------------------------+ || [Z:-1] 3RD KEY  ||
// ||   : @scripture_third_key Exodus 8:10 (open:WEB) [C7.19[--+-0]]                                                    : || [Z:-1] 3RD REF  ||
// ||   :   "He said, Tomorrow. He said, Be it according to your word, that there is none like Yahweh our God."         : || [Z:-1] 3RD TXT1 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// +======================================================================================================================+===================+
