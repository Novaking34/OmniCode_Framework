// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 2C Leaf 2 Strict T4 Logic, Adders & Wall Arithmetic (C/C++)| OUTER HULL     || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | Track 0 Floor 2C Leaf 2 Strict T4 Gates, Adders & 4 Wall Policies (arith.h) ]===============+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/trit/arith.h                       | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.track0.bedrock.trit.arith.h                                                             | ||                 ||
// || | @group         track0.bedrock.headers                                                                           | ||                 ||
// || | @layer         Track 0 Layer 1 - Floor 2C Leaf 2 (Fail-Closed T4 Connectives, Adders, Mul & 4 Wall Policies)    | ||                 ||
// || | @archetype     bedrock_header | atomic_trit_leaf_2                                                              | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.3 VER   ||
// || | @version       0.1.3-dev                                                                                        | ||                 ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | ||                 ||
// || | @interface_rev Rev 5                                                                                            | ||                 ||
// || | @created       2026-11-27                                                                                       | ||                 ||
// || | @updated       2026-11-27                                                                                       | ||                 ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | ||                 ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Balanced Ternary Silicon Substrate                                              | ||                 ||
// || | @role          Implement Strict T4 Gates (!,&,|,&!,!&,|!,!|), Half/Full Adders, Mul & Trap/Hold/Wrap/Carry      | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 2C Leaf 2)                              | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | ASM + C99..C23 + C++20..23 Freestanding (#ifndef __ASSEMBLER__ guarded arith body)   | ||                 ||
// || | @scale         O(1) T4 logic & adder primitives + O(K) DualRail8/bounded arithmetic under 4 explicit wall modes | ||                 ||
// || | @format        c_header_leaf | freestanding_t4_alu | asm_safe                                                   | || [EXT] FORMAT    ||
// || | @width_ladder  1-trit T4 ALU + 8-trit DualRail8 ripple adder + Tryte5/Tribble3/Word27 overflow wall enforcement | || [EXT] LADDER    ||
// || | @envelope      Any 11=NULL input poisons strictly to OMNI_T4_NULL | Trap/Hold/Wrap/Carry explicit on overflow   | || [EXT] ENVELOPE  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.6 SEAMS ||
// || | @seams         in: prelude.h, sentinels/codes.h, trit/{types,codec}.h | out: bedrock/trit/trit.h, arith.rs      | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | ||                 ||
// || |                2. Strict T4 fail-closed propagation: OMNI_T4_NULL in any operand returns OMNI_T4_NULL.          | ||                 ||
// || |                3. Overflow wall policy is NEVER implicit; Trap/Hold/Wrap/Carry select exact saturation/trap.    | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - --+ || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Isaiah 40:15                                                                                   : || [KJV 0] ANCHOR  ||
// ||   :   "Behold, the nations are as a drop of a bucket, and are counted as the small dust of the balance: behold,"  : ||                 ||
// ||   :   "he taketh up the isles as a very little thing."                                                            : ||                 ||
// ||   : @scripture_web 1 John 2:8                                                                                     : || [WEB +1] LIGHT  ||
// ||   :   "Again, I write a new commandment to you, which is true in him and in you; because the darkness is passing" : ||                 ||
// ||   :   "away, and the true light already shines."                                                                  : ||                 ||
// ||   :   Coordinates: [C75.210[+0+0-]] (Isaiah 40:15) | [C125.183[+-+0-]] (1 John 2:8) dual-witness anchor           : ||                 ||
// ||   : @principle     Enforce strict fail-closed T4 logic and explicit overflow wall policies on every ternary gate  : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:3e07aaa91dee7c8a55ce68d2:a22e9b76a48ee48897c51aec281036d55274584e0515c4da      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Provides safe ternary logic (AND/OR/XOR/NAND/NOR/ANDN), adders, and 4 clear rules    : || [M.8] HUMAN     ||
// ||   :     for when math hits the ceiling (trap error, clamp at edge, wrap around, or pass carry forward).           : ||                 ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2C Leaf 2 owning pure inline strict T4 connectives,      : || [M.8] ENGINE    ||
// ||   :     balanced half/full-adders, Tryte5/Tribble3/DualRail8 bounded arithmetic & Trap/Hold/Wrap/Carry policies.  : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Strict T4 ALU & Wall Intake     | [Z:+1] THRESHOLD || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Guard | O.2 Firewall | O.3 Pins | O.4 OMIT | O.5 Model | O.6 Gate                             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Header Once-Guard | Z=0 THRESHOLD ]--------------------------------------------------------------------+ || [O.1] GUARD     ||
#ifndef OMNICODE_TRACK0_BEDROCK_TRIT_ARITH_H                                                                         // | || [O.1] ONCE      ||
#define OMNICODE_TRACK0_BEDROCK_TRIT_ARITH_H                                                                       // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Prelude, Codes, Types, Codec & Extern C Firewall | Z=0 FIREWALL ]--------------------------------------+ || [O.2] FIREWALL  ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
#include "bedrock/trit/types.h"                                                                                      // | || [O.2] TYPES     ||
#include "bedrock/trit/codec.h"                                                                                      // | || [O.2] CODEC     ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
extern "C" {                                                                                                       // ==| || [C++] LINKAGE   ||
#endif                                                                                                               // | || [C++] END_IF    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] END_GUARD   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: ASM-Safe Immutable Leaf 2 T4 Arith ABI Revision Pin | Z=0 PINS ]---------------------------------------+ || [REQ] O.3 PINS  ||
/** @brief Track 0 Floor 2C Leaf 2 strict T4 arithmetic ABI revision pinned to Rev 5. */                             // | || [O.3] DOC_REV   ||
#define OMNI_TRIT_ARITH_INTERFACE_REV OMNI_U_CONST(5)                                                              // ==| || [PIN] REV=5     ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: [OMITTED] Owned by Leaf 0 types.h & Leaf 1 codec.h | Z=0 OMITTED ]-------------------------------------+ || [O.4] OMITTED   ||
// || | NOTE: Enums, DualRail PODs, 3^K powers & Tryte5 codecs live cleanly below in types.h and codec.h.               | || [O.4] NOTE      ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.5 MODEL||
// ||   : For Everyday Builders: Confirms all logic gates & adders treat NULL as poison and enforce explicit wall modes.: || [O.5] HUMAN     ||
// ||   : For Systems Programmers & Architects: Pure inline fail-closed T4 gates and ripple/bounded adders atop codec.h.: || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.6 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.6] POSTURE1  ||
// ||   : @intake_posture+ polyglot=true|extern_c=true|asm_safe=true|chambers=O.1..O.6                                  : || [O.6] POSTURE2  ||
// ||   : Leaf 0 types & Leaf 1 codecs mounted; yielding across OPENING --> BODY to strict T4 gates, adders & walls.    : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Strict T4 Gates, Adders & 4 Wall Modes | [Z:+1] BODY       || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] T4 Connectives | [B.2] Half/Full Adder & Mul | [B.3] Wall Arithmetic & DualRail8    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Org Chart & Operational Leaf 2 Cogs (B.0 -> B.1..B.3) | Z=0 NAVIGATION MAP ]------------------+ || [B.0] ORG_CHART ||
// || | - [B.1] [Square]   Strict T4 Gates      : `negate`, `with(&)`, `or(|)`, `without(&!)`, `not_both(!&)`,          | || [B.0] COG_1A    ||
// || |                                           `either(|!)` (XOR) and `neither(!|)` (NOR) propagating NULL strictly. | || [B.0] COG_1B    ||
// || | - [B.2] <Triangle> 1-Trit ALU           : `omni_t4_half_add`, `omni_t4_full_add`, and balanced `omni_t4_mul`.   | || [B.0] COG_2     ||
// || | - [B.3] {Circle}   4-Wall Bounded Math  : `omni_wall_apply_i64` + `omni_dual_rail8_add` across all 4 walls.     | || [B.0] COG_3     ||
// || |  For Everyday Builders: Computes exact ternary logic and math cleanly while catching overflow under 4 clear rules || [B.0] HUMAN     ||
// || |  For Systems Programmers: Pure C99..C++23 inline T4 primitives honoring strict NULL & OMNI_WALL_* semantics.    | || [B.0] SYSTEMS   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Strict T4 Fail-Closed Logic Connectives (!, &, |, &!, !&, |!, !|) | Z=0 COGS ]----------------+ || [B.1] T4_LOGIC  ||
/** @brief Strict T4 NEGATE (`!`): swaps `+1<->-1`, preserves `0`/`NULL`. */                                         // | || [B.1] DOC_NEG   ||
OMNI_NODISCARD static inline enum omnicode_t4_trit omni_t4_negate(uint8_t a) OMNI_NOEXCEPT {                         // | || [B.1] FN_NEG    ||
  return omni_t4_flip_rail((uint8_t)omni_t4_clamp(a));                                                               // | || [B.1] NEG_RET   ||
}                                                                                                                    // | || [B.1] END_NEG   ||
/** @brief Strict T4 WITH (`&`): `min(a,b)`, poisoning on `NULL`. */                                                 // | || [B.1] DOC_WTH   ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [W] L126        ||
omni_t4_with(uint8_t a, uint8_t b) OMNI_NOEXCEPT {                                                                   // | || [B.1] FN_WTH    ||
  bool ok_a = false;                                                                                                 // | || [B.1] WTH_OA    ||
  bool ok_b = false;                                                                                                 // | || [B.1] WTH_OB    ||
  const int va = (int)omni_t4_to_i8(a, &ok_a);                                                                       // | || [B.1] WTH_VA    ||
  const int vb = (int)omni_t4_to_i8(b, &ok_b);                                                                       // | || [B.1] WTH_VB    ||
  if (!ok_a || !ok_b) { return OMNI_T4_NULL; }                                                                       // | || [B.1] WTH_NUL   ||
  return omni_t4_from_i8((va < vb) ? va : vb);                                                                       // | || [B.1] WTH_MIN   ||
}                                                                                                                    // | || [B.1] END_WTH   ||
/** @brief Strict T4 OR (`|`): `max(a,b)`, poisoning on `NULL`. */                                                   // | || [B.1] DOC_OR    ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [W] L136        ||
omni_t4_or(uint8_t a, uint8_t b) OMNI_NOEXCEPT {                                                                     // | || [B.1] FN_OR     ||
  bool ok_a = false;                                                                                                 // | || [B.1] OR_OA     ||
  bool ok_b = false;                                                                                                 // | || [B.1] OR_OB     ||
  const int va = (int)omni_t4_to_i8(a, &ok_a);                                                                       // | || [B.1] OR_VA     ||
  const int vb = (int)omni_t4_to_i8(b, &ok_b);                                                                       // | || [B.1] OR_VB     ||
  if (!ok_a || !ok_b) { return OMNI_T4_NULL; }                                                                       // | || [B.1] OR_NUL    ||
  return omni_t4_from_i8((va > vb) ? va : vb);                                                                       // | || [B.1] OR_MAX    ||
}                                                                                                                    // | || [B.1] END_OR    ||
/** @brief Strict T4 WITHOUT (`&!`): `a & (!b)`, poisoning on `NULL`. */                                             // | || [B.1] DOC_WTO   ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [W] L146        ||
omni_t4_without(uint8_t a, uint8_t b) OMNI_NOEXCEPT {                                                                // | || [B.1] FN_WTO    ||
  return omni_t4_with(a, (uint8_t)omni_t4_negate(b));                                                                // | || [B.1] WTO_RET   ||
}                                                                                                                    // | || [B.1] END_WTO   ||
/** @brief Strict T4 NOT_BOTH (`!&`): `!(a & b)`, poisoning on `NULL`. */                                            // | || [B.1] DOC_NB    ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [W] L151        ||
omni_t4_not_both(uint8_t a, uint8_t b) OMNI_NOEXCEPT {                                                               // | || [B.1] FN_NB     ||
  return omni_t4_negate((uint8_t)omni_t4_with(a, b));                                                                // | || [B.1] NB_RET    ||
}                                                                                                                    // | || [B.1] END_NB    ||
/** @brief Strict T4 EITHER (`|!`): balanced opposition XOR on T4. */                                                // | || [B.1] DOC_EIT   ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [W] L156        ||
omni_t4_either(uint8_t a, uint8_t b) OMNI_NOEXCEPT {                                                                 // | || [B.1] FN_EIT    ||
  return omni_t4_with((uint8_t)omni_t4_or(a, b), (uint8_t)omni_t4_not_both(a, b));                                   // | || [B.1] EIT_RET   ||
}                                                                                                                    // | || [B.1] END_EIT   ||
/** @brief Strict T4 NEITHER (`!|`): `!(a | b)`, poisoning on `NULL`. */                                             // | || [B.1] DOC_NEI   ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [W] L161        ||
omni_t4_neither(uint8_t a, uint8_t b) OMNI_NOEXCEPT {                                                                // | || [B.1] FN_NEI    ||
  return omni_t4_negate((uint8_t)omni_t4_or(a, b));                                                                  // | || [B.1] NEI_RET   ||
}                                                                                                                    // | || [B.1] END_NEI   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: <Triangle> Fail-Closed 1-Trit Half-Adder, Full-Adder & Multiplier | Z=0 COGS ]-------------------------+ || [B.2] ALU       ||
/** @brief Balanced full adder `(a,b,cin)`; poisons strictly on `NULL`. */                                           // | || [B.2] DOC_FA    ||
static inline void omni_t4_full_add(                                                                                 // | || [B.2] FN_FA     ||
    uint8_t a, uint8_t b, uint8_t cin, uint8_t *out_sum, uint8_t *out_cout) OMNI_NOEXCEPT {                          // | || [B.2] FA_ARGS   ||
  bool ok_a = false;                                                                                                 // | || [B.2] FA_OA     ||
  bool ok_b = false;                                                                                                 // | || [B.2] FA_OB     ||
  bool ok_c = false;                                                                                                 // | || [B.2] FA_OC     ||
  const int va = (int)omni_t4_to_i8(a, &ok_a);                                                                       // | || [W] L174        ||
  const int vb = (int)omni_t4_to_i8(b, &ok_b);                                                                       // | || [W] L175        ||
  const int s = va + vb + (int)omni_t4_to_i8(cin, &ok_c);                                                            // | || [B.2] FA_SUM    ||
  int carry = 0;                                                                                                     // | || [B.2] FA_CRY    ||
  int rem = s;                                                                                                       // | || [B.2] FA_REM    ||
  if (!ok_a || !ok_b || !ok_c) {                                                                                     // | || [B.2] FA_CHK    ||
    if (out_sum != OMNI_NULL) { *out_sum = (uint8_t)OMNI_T4_NULL; }                                                  // | || [B.2] FA_NS     ||
    if (out_cout != OMNI_NULL) { *out_cout = (uint8_t)OMNI_T4_NULL; }                                                // | || [B.2] FA_NC     ||
    return;                                                                                                          // | || [B.2] FA_NRET   ||
  }                                                                                                                  // | || [B.2] FA_ECHK   ||
  if (rem > 1) { carry = 1; rem -= 3; }                                                                              // | || [B.2] FA_POSC   ||
  else if (rem < -1) { carry = -1; rem += 3; }                                                                       // | || [B.2] FA_NEGC   ||
  if (out_sum != OMNI_NULL) { *out_sum = (uint8_t)omni_t4_from_i8(rem); }                                            // | || [B.2] FA_OUTS   ||
  if (out_cout != OMNI_NULL) { *out_cout = (uint8_t)omni_t4_from_i8(carry); }                                        // | || [B.2] FA_OUTC   ||
}                                                                                                                    // | || [B.2] END_FA    ||
/** @brief Balanced half adder (`cin = ZERO`), propagating `NULL`. */                                                // | || [B.2] DOC_HA    ||
static inline void omni_t4_half_add(                                                                                 // | || [B.2] FN_HA     ||
    uint8_t a, uint8_t b, uint8_t *out_sum, uint8_t *out_carry) OMNI_NOEXCEPT {                                      // | || [B.2] HA_ARGS   ||
  omni_t4_full_add(a, b, (uint8_t)OMNI_T4_ZERO, out_sum, out_carry);                                                 // | || [B.2] HA_FWD    ||
}                                                                                                                    // | || [B.2] END_HA    ||
/** @brief Strict 1-trit multiply (`a*b`), never absorbing `NULL` silently. */                                       // | || [B.2] DOC_MUL   ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [W] L195        ||
omni_t4_mul(uint8_t a, uint8_t b) OMNI_NOEXCEPT {                                                                    // | || [B.2] FN_MUL    ||
  bool ok_a = false;                                                                                                 // | || [B.2] MUL_OA    ||
  bool ok_b = false;                                                                                                 // | || [B.2] MUL_OB    ||
  const int va = (int)omni_t4_to_i8(a, &ok_a);                                                                       // | || [B.2] MUL_VA    ||
  const int vb = (int)omni_t4_to_i8(b, &ok_b);                                                                       // | || [B.2] MUL_VB    ||
  if (!ok_a || !ok_b) { return OMNI_T4_NULL; }                                                                       // | || [B.2] MUL_NUL   ||
  return omni_t4_from_i8(va * vb);                                                                                   // | || [B.2] MUL_RET   ||
}                                                                                                                    // | || [B.2] END_MUL   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.3: {Circle} Explicit 4-Wall Overflow Enforcement & DualRail8 Ripple Adder | Z=0 COGS ]--------------------+ || [B.3] WALLS     ||
/// @brief Apply wall policy (`Trap/Hold/Wrap/Carry`) over `1..=27` trits.                                           // | || [B.3] DOC_WLL   ||
/// @param[in] val Candidate signed balanced integer before boundary check (`trits` in `1..27`).                     // | || [B.3] DOC_WLL1  ||
/// @param[in] trits Number of balanced trits in target window (`1..27`).                                            // | || [B.3] DOC_WLL2  ||
/// @param[in] policy Explicit overflow wall policy (`Trap, Hold, Wrap, Carry`).                                     // | || [B.3] DOC_WLL3  ||
/// @param[out] out_val Policy-adjusted result (`0` on `Trap`).                                                      // | || [B.3] DOC_WLL4  ||
/// @param[out] out_carry Optional carry trit (`-1/0/+1`, non-null opt).                                             // | || [B.3] DOC_WLL5  ||
/// @return `OMNI_TRIT_OK` or `OMNI_TRIT_ERR_OVERFLOW` on trap/bad width.                                            // | || [B.3] DOC_WLL6  ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_wall_apply_i64(                                          // | || [B.3] FN_WLL    ||
    int64_t val, uint8_t trits, enum omnicode_wall_policy policy,                                                    // | || [B.3] WLL_ARG1  ||
    int64_t *out_val, int8_t *out_carry) OMNI_NOEXCEPT {                                                             // | || [B.3] WLL_ARG2  ||
  bool ok_p = false;                                                                                                 // | || [B.3] WLL_OKP   ||
  int64_t span = 0;                                                                                                  // | || [B.3] WLL_SPN   ||
  int64_t max_abs = 0;                                                                                               // | || [B.3] WLL_MAX   ||
  int64_t wrapped = 0;                                                                                               // | || [B.3] WLL_WRP   ||
  int64_t q = 0;                                                                                                     // | || [B.3] WLL_QUO   ||
  if (out_val == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                           // | || [B.3] WLL_NUL   ||
  if (out_carry != OMNI_NULL) { *out_carry = 0; }                                                                    // | || [B.3] WLL_ZCR   ||
  if (trits == 0U || trits > 27U) { *out_val = 0; return OMNI_TRIT_ERR_OVERFLOW; }                                   // | || [B.3] WLL_TRB   ||
  span = (trits < 27U) ? (int64_t)omni_pow3(trits, &ok_p) : 7625597484987LL;                                         // | || [B.3] WLL_SPAN  ||
  max_abs = (span - 1LL) / 2LL;                                                                                      // | || [B.3] WLL_MAB   ||
  if (val >= -max_abs && val <= max_abs) { *out_val = val; return OMNI_TRIT_OK; }                                    // | || [B.3] WLL_FIT   ||
  if (policy == OMNI_WALL_TRAP) { *out_val = 0; return OMNI_TRIT_ERR_OVERFLOW; }                                     // | || [B.3] WLL_TRP   ||
  if (policy == OMNI_WALL_HOLD) {                                                                                    // | || [B.3] WLL_HLD   ||
    *out_val = (val > max_abs) ? max_abs : -max_abs;                                                                 // | || [B.3] WLL_HC    ||
    return OMNI_TRIT_OK;                                                                                             // | || [B.3] WLL_HOK   ||
  }                                                                                                                  // | || [B.3] WLL_EHLD  ||
  wrapped = (val + max_abs) % span;                                                                                  // | || [B.3] WLL_MOD   ||
  if (wrapped < 0) { wrapped += span; }                                                                              // | || [B.3] WLL_MODP  ||
  wrapped -= max_abs;                                                                                                // | || [B.3] WLL_WFIN  ||
  *out_val = wrapped;                                                                                                // | || [B.3] WLL_WOUT  ||
  if (policy == OMNI_WALL_CARRY && out_carry != OMNI_NULL) {                                                         // | || [B.3] WLL_CRY   ||
    q = (val - wrapped) / span;                                                                                      // | || [B.3] WLL_QUOC  ||
    *out_carry = (q > 0) ? 1 : -1;                                                                                   // | || [B.3] WLL_COUT  ||
  }                                                                                                                  // | || [B.3] WLL_ECRY  ||
  return OMNI_TRIT_OK;                                                                                               // | || [B.3] WLL_OK    ||
}                                                                                                                    // | || [B.3] END_WLL   ||
/// @brief Add two `DualRail8` words under an explicit wall policy.                                                  // | || [B.3] DOC_D8A   ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_dual_rail8_add(                                          // | || [B.3] FN_D8A    ||
    omnicode_dual_rail8_t a, omnicode_dual_rail8_t b, enum omnicode_wall_policy policy,                              // | || [B.3] D8A_ARG1  ||
    omnicode_dual_rail8_t *out, int8_t *out_carry) OMNI_NOEXCEPT {                                                   // | || [B.3] D8A_ARG2  ||
  int16_t va = 0;                                                                                                    // | || [B.3] D8A_VA    ||
  int16_t vb = 0;                                                                                                    // | || [B.3] D8A_VB    ||
  int64_t adj = 0;                                                                                                   // | || [B.3] D8A_ADJ   ||
  enum omnicode_trit_status st;                                                                                      // | || [B.3] D8A_ST    ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.3] D8A_NUL   ||
  if (omni_dual_rail8_decode_i16(a, &va) != OMNI_TRIT_OK                                                             // | || [W] L252        ||
      || omni_dual_rail8_decode_i16(b, &vb) != OMNI_TRIT_OK) {                                                       // | || [B.3] D8A_DEC   ||
    *out = omni_dual_rail8_make(0xFFU, 0xFFU);                                                                       // | || [B.3] D8A_TRP   ||
    return OMNI_TRIT_ERR_NULL;                                                                                       // | || [B.3] D8A_RNUL  ||
  }                                                                                                                  // | || [B.3] D8A_EDEC  ||
  st = omni_wall_apply_i64((int64_t)va + (int64_t)vb, 8U, policy, &adj, out_carry);                                  // | || [B.3] D8A_WLL   ||
  if (st != OMNI_TRIT_OK) { *out = omni_dual_rail8_make(0xFFU, 0xFFU); return st; }                                  // | || [B.3] D8A_WERR  ||
  return omni_dual_rail8_encode_i16((int16_t)adj, out);                                                              // | || [B.3] D8A_ENC   ||
}                                                                                                                    // | || [B.3] END_D8A   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ Dual-Audience Body WHY & @body_contract Sanctuary | BODY --> AUDIT | Z=-1 SANCTUARY ] - - - - - - - - - --+ || [Z:-1] CONTRACT ||
// ||   : For Everyday Builders: Combines safe 4-state ternary logic gates with clear overflow protection policies.     : || [BODY] HUMAN    ||
// ||   : For Systems Programmers & Architects: Inline fail-closed T4 gates, ripple/wall math & zero silent truncation. : || [BODY] ENGINE   ||
// ||   : @body_contract archetype=operational|subsystems=3|zero_heap=true|omni_null=true|no_leak=true                  : || [BODY] PROMISE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [A.0..A.4] T4 Logic & Wall Policy Self-Audit                    | OUTER HULL      || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static Pins | [A.2] Self-Audit | [A.3] Triad Gate | [A.4] Contract            || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & AUDIT HANDSHAKE (AUDIT --> CLOSING) | Z=0 BENCH ]-------------------------------------------+ || [A.0] INDEX     ||
// || | - [A.1] [VERIFY] Static Rev Pin            : OMNI_STATIC_ASSERT locks OMNI_TRIT_ARITH_INTERFACE_REV == 5.       | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Non-Destructive Audit   : Audits all 7 T4 connectives, NULL poison, full_add & 4 wall modes. | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Catch/Throw/Tripwire    : OMNI_TRIPWIRE & omni_trit_arith_triad_gate (+1/0/-1/-2).           | || [A.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Leaf 2 Arithmetic ABI Revision Pin | Z=0 STATIC PINS ]----------------------------------------+ || [A.1] PINS      ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA1_OPEN  ||
    OMNI_TRIT_ARITH_INTERFACE_REV == OMNI_U_CONST(5),                                                                // | || [A.1] SA1_COND  ||
    trit_arith_rev5_pin,                                                                                             // | || [A.1] SA1_NAME  ||
    "trit/arith.h ABI revision must remain pinned to Rev 5"                                                          // | || [A.1] SA1_MSG   ||
);                                                                                                                 // ==| || [A.1] SA1_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] T4 Logic, Adder & Wall Self-Audit | Z=0 RUNTIME PROBE ]-------------------------------------+ || [A.2] AUDIT     ||
/** @brief Audit all 7 T4 connectives, NULL traps, adder & 4 walls. */                                               // | || [A.2] DOC_SA1   ||
OMNI_NODISCARD static inline bool omni_trit_arith_self_audit(void) OMNI_NOEXCEPT {                                   // | || [A.2] FN_SA     ||
  uint8_t sum = 0U;                                                                                                  // | || [A.2] SA_S      ||
  uint8_t cry = 0U;                                                                                                  // | || [A.2] SA_C      ||
  int64_t adj = 0;                                                                                                   // | || [A.2] SA_ADJ    ||
  int8_t wcry = 0;                                                                                                   // | || [A.2] SA_WC     ||
  const omnicode_dual_rail8_t hi = omni_dual_rail8_make(0xFFU, 0x00U);                                               // | || [A.2] SA_HI     ||
  omnicode_dual_rail8_t res;                                                                                         // | || [A.2] SA_RES    ||
  if (omni_t4_without((uint8_t)OMNI_T4_POS1, (uint8_t)OMNI_T4_NEG1) != OMNI_T4_POS1 ||                               // | || [A.2] SA_L1     ||
      omni_t4_not_both((uint8_t)OMNI_T4_POS1, (uint8_t)OMNI_T4_POS1) != OMNI_T4_NEG1 ||                              // | || [A.2] SA_L2     ||
      omni_t4_either((uint8_t)OMNI_T4_POS1, (uint8_t)OMNI_T4_POS1) != OMNI_T4_NEG1 ||                                // | || [A.2] SA_L3     ||
      omni_t4_either((uint8_t)OMNI_T4_POS1, (uint8_t)OMNI_T4_NEG1) != OMNI_T4_POS1 ||                                // | || [A.2] SA_L4     ||
      omni_t4_neither((uint8_t)OMNI_T4_NEG1, (uint8_t)OMNI_T4_NEG1) != OMNI_T4_POS1)                                 // | || [W] L304        ||
  { return false; }                                                                                                  // | || [A.2] SA_L5     ||
  if (omni_t4_with((uint8_t)OMNI_T4_POS1, (uint8_t)OMNI_T4_NULL) != OMNI_T4_NULL ||                                  // | || [A.2] SA_NP1    ||
      omni_t4_mul((uint8_t)OMNI_T4_ZERO, (uint8_t)OMNI_T4_NULL) != OMNI_T4_NULL)                                     // | || [W] L307        ||
  { return false; }                                                                                                  // | || [A.2] SA_NP2    ||
  omni_t4_full_add((uint8_t)OMNI_T4_POS1, (uint8_t)OMNI_T4_POS1,                                                     // | || [W] L309        ||
                   (uint8_t)OMNI_T4_POS1, &sum, &cry);                                                               // | || [A.2] SA_FA     ||
  if (sum != (uint8_t)OMNI_T4_ZERO || cry != (uint8_t)OMNI_T4_POS1) { return false; }                                // | || [A.2] SA_FA_CHK ||
  if (omni_wall_apply_i64(14, 3U, OMNI_WALL_TRAP, &adj, OMNI_NULL)                                                   // | || [W] L312        ||
      != OMNI_TRIT_ERR_OVERFLOW) { return false; }                                                                   // | || [A.2] SA_W1     ||
  if (omni_wall_apply_i64(14, 3U, OMNI_WALL_HOLD, &adj, OMNI_NULL)                                                   // | || [W] L314        ||
      != OMNI_TRIT_OK || adj != 13) { return false; }                                                                // | || [A.2] SA_W2     ||
  if (omni_wall_apply_i64(14, 3U, OMNI_WALL_CARRY, &adj, &wcry) != OMNI_TRIT_OK ||                                   // | || [A.2] SA_W3     ||
      adj != -13 || wcry != 1) { return false; }                                                                     // | || [A.2] SA_W3B    ||
  return omni_dual_rail8_add(hi, hi, OMNI_WALL_TRAP, &res, &wcry) == OMNI_TRIT_ERR_OVERFLOW;                         // | || [A.2] SA_W4     ||
}                                                                                                                    // | || [A.2] END_SA    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Arithmetic Result Catch / Throw / Tripwire Interlock | AUDIT --> CLOSING ]---------------------+ || [A.3] TRIAD     ||
// ||   + - [ Signal Triad & DAR Cell (+1/0/-1/NULL) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] TRIAD    ||
// ||   : Catch: TRIT_OK (+1) | Await: unused (0) | Throw: OVERFLOW/PARITY (-1) | Tripwire: ERR_NULL / audit (-2)       : || [A.3] SIGNALS   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    OMNI_TRIT_ARITH_INTERFACE_REV == OMNI_U_CONST(5),                                                                // | || [A.3] WIRE_2    ||
    trit_arith_rev5_wire,                                                                                            // | || [A.3] WIRE_3    ||
    "Tripwire: Floor 2C trit/arith.h must pin Rev 5 cleanly"                                                         // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/// @brief Rate `enum omnicode_trit_status` through Catch / Throw / Tripwire (+1, 0, -1, -2).                        // | || [A.3] DOC_TG1   ||
/// @return +1 (`OK`), -1 (`OVERFLOW/PARITY/DIV_ZERO`), or -2 (`ERR_NULL` or audit failure).                         // | || [A.3] DOC_TG2   ||
OMNI_NODISCARD static inline int                                                                                     // | || [W] L333        ||
omni_trit_arith_triad_gate(enum omnicode_trit_status st) OMNI_NOEXCEPT {                                             // | || [A.3] FN_TG     ||
  OMNI_TRIPWIRE_GATE(omni_trit_arith_self_audit(), -2);                                                              // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(st == OMNI_TRIT_ERR_NULL, -2);                                                                       // | || [A.3] TG_HALT   ||
  return OMNI_CATCH_OR(st == OMNI_TRIT_OK, 1, -1);                                                                   // | || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] END_TG    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] Dual WHY & @audit_contract Handshake | Z=0 EMERGENCE ]----------------------------------------+ || [A.4] EMERGE    ||
// ||   : For Everyday Builders: Confirms every logic gate, adder & boundary wall passes its integrity test cleanly.    : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Locks Rev 5, all 7 T4 gates, 4 walls & Leaf 2 self-audit cleanly.       : || [A.4] ENGINE    ||
// ||   : @audit_contract archetype=c_header_abi|verify=static_asserts|validate=self_audit|static_asserts=2             : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                              : || [A.4] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & T4 WEB ECHO | AUDIT --> CLOSING | Trit Arith Epilogue  | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Closing Index | [C.1] [OMIT] | [C.2] Seal & T4 | [C.3] Polyglot | [C.4] WHY | [C.5] 3rd Key    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Form-Aware Output Map (C.0 -> C.1..C.5) | Z=0 BENCH ]----------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] [EXEC] [OMITTED] Pure Atomic Leaf  : Leaf exports pure inline T4 logic & bounded ALU (no main()).       | || [C.0] ITEM_1    ||
// || | - [C.2] Header Seal & Quad-State T4 Switch : OMNI_TRIT_ARITH_HEADER_ID & +1/0/-1/NULL switch states.            | || [C.0] ITEM_2    ||
// || | - [C.3] Polyglot Extern-C & ASM Guard Pop  : Closes O.2 !__ASSEMBLER__ & extern "C" cleanly before trit.h hub.  | || [C.0] ITEM_3    ||
// || | - [C.4] Dual WHY & @closing_contract       : Readable sign-off & zero Block 1..4 leakage.                       | || [C.0] ITEM_4    ||
// || | - [C.5] Outward 3rd Key & EOF Guard Close  : Final #endif closes OMNICODE_TRACK0_BEDROCK_TRIT_ARITH_H cleanly.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: [EXEC] [OMITTED] Pure Atomic Floor 2C Leaf 2 | Z=0 EXEC ]----------------------------------------------+ || [C.1] OMITTED   ||
// || | NOTE (Drivers & Pure Headers): Pure Floor 2C Leaf 2 omits runtime entrypoints & passes cleanly to trit.h hub.   | || [C.1] FORM_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: Header Identity Seal, Quad-State T4 Switch & Batons | Z=0 PORT ]---------------------------------------+ || [C.2] PORT      ||
/** @brief Canonical Track 0 Floor 2C Leaf 2 identity seal matching Block 1 @id. */                                  // | || [C.2] DOC_ID    ||
#define OMNI_TRIT_ARITH_HEADER_ID "omnicode.track0.bedrock.trit.arith.h"                                             // | || [C.2] SEAL_ID   ||
// || | - proceed  : +1:PROCEED   ( Verified all 7 T4 connectives, full-adder, mul & 4 explicit overflow walls )        | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Flux 0 or non-overflow HOLD/WRAP/CARRY result handed cleanly up to registers )      | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( OMNI_WALL_TRAP overflow or out-of-range trit window width rolled back safely )      | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Strict 11=NULL poison or failed arith self-audit locks ternary ALU cleanly )        | || [C.2] POS_4     ||
// || | - batons   : bedrock/trit/trit.h | registers/ | bedrock.h | trit/arith.rs                                       | || [C.2] CONSUMERS ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.3: Polyglot Extern-C & Assembler Firewall Closure | Z=0 CLOSURE ]-----------------------------------------+ || [C.3] CPP_ASM   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_OPEN    ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
}                                                                                                                    // | || [C++] EXTERN_CL ||
#endif /* __cplusplus */                                                                                             // | || [C++] EXTERN_EN ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_CLOSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.4: Dual-Audience Closing WHY & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - --+ || [C.4] WHY_SEAL  ||
// ||   : For Everyday Builders: Confirms ternary arithmetic & wall protections seal cleanly for register modules above.: || [C.4] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Pops extern "C" + !__ASSEMBLER__ cleanly ahead of trit/trit.h hub.       : || [C.4] ENGINE    ||
// ||   : @closing_contract archetype=c_header|seal_macro=true|guard_close=true|extern_c_close=true                     : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                  : || [C.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.5: OUTWARD 3RD KEY WITNESS (FROM M.7 KJV+WEB) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - -+ || [C.5] THIRD_KEY ||
// ||   : @scripture_third_key Leviticus 7:26 (open:WEB) [C11.232[++0+0]]                                               : || [C.5] THIRD_REF ||
// ||   :   "You shall not eat any blood, whether it is of bird or of animal, in any of your dwellings."                : || [C.5] THIRD_TXT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_TRIT_ARITH_H */
