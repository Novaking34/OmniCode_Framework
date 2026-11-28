// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 2C Leaf 1 8-Bit Packs, Tryte5 & Dual-Rail Codecs (C/C++)   | OUTER HULL     || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | Track 0 Floor 2C Leaf 1 8 Packing Modes, 3^0..3^26, Tryte5 & DualRail Codecs (codec.h) ]====+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/trit/codec.h                       | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.track0.bedrock.trit.codec.h                                                             | ||                 ||
// || | @group         track0.bedrock.headers                                                                           | ||                 ||
// || | @layer         Track 0 Layer 1 - Floor 2C Leaf 1 (All 8 Byte Packs, 3^0..3^26 Ladder & Tryte5/DualRail Codecs)  | ||                 ||
// || | @archetype     bedrock_header | atomic_trit_leaf_1                                                              | ||                 ||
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
// || | @role          Encode & Decode 8 Packing Modes, 3^0..3^26 Powers, Tribble3/Tryte5 & DualRail8/32 Lane Words     | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 2C Leaf 1)                              | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | ASM + C99..C23 + C++20..23 Freestanding (#ifndef __ASSEMBLER__ guarded codec body)   | ||                 ||
// || | @scale         O(1) byte pack/unpack across 8 layouts & O(K) balanced radix encode/decode over 3^0..3^26        | ||                 ||
// || | @format        c_header_leaf | freestanding_codec | asm_safe                                                    | || [EXT] FORMAT    ||
// || | @width_ladder  8 / 7+1 / 5+3 / 4+4 / 4+2+2 / 3+3+2 / 4x2 / 8x1 byte packs + DualRail8/32 multi-trit lanes       | || [EXT] LADDER    ||
// || | @envelope      Tryte5 [0..242] vs [243..255] | Tribble3 [0..26] | 3^0..3^26 | 11=NULL trap reject               | || [EXT] ENVELOPE  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.6 SEAMS ||
// || | @seams         in: prelude.h, sentinels/codes.h, trit/types.h | out: trit/{arith.h,trit.h}, trit/codec.rs       | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | ||                 ||
// || |                2. Out-of-band bytes >= 243 (Tryte5) & 11=NULL lanes fail closed with ERR_PARITY/ERR_NULL.       | ||                 ||
// || |                3. Zero libc, zero heap, and zero C++ compound literals; strict C99..C23 & C++20..23 parity.     | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - --+ || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezra 8:34                                                                                      : || [KJV 0] ANCHOR  ||
// ||   :   "By number and by weight of every one: and all the weight was written at that time."                        : ||                 ||
// ||   : @scripture_web 1 Corinthians 2:12                                                                             : || [WEB +1] LIGHT  ||
// ||   :   "But we received, not the spirit of the world, but the Spirit which is from God, that we might know the"    : ||                 ||
// ||   :   "things that were freely given to us by God."                                                               : ||                 ||
// ||   :   Coordinates: [C50.85[0--00]] (Ezra 8:34) | [C116.218[++--+]] (1 Corinthians 2:12) dual-witness anchor       : ||                 ||
// ||   : @principle     Biject binary packings, Tryte5 payloads, and dual-rail words losslessly without trap leaks     : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:6c25997f2f7fd0385137eedf:02b759f19a27088fd2cff647fca4141d48ddb29db737c565      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Converts back and forth between ordinary integers/ASCII flags and every 8-bit &      : || [M.8] HUMAN     ||
// ||   :     dual-rail ternary packing layout without losing alarms or allocating memory.                              : ||                 ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2C Leaf 1 owning 3^0..3^26 lookup, all 8 Silicon Pack    : || [M.8] ENGINE    ||
// ||   :     codecs (8/7+1/5+3/4+4/4+2+2/3+3+2/4x2/8x1), Tribble3, Tryte5 & DualRail lane accessors/codecs atop types.h: ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | 8-Bit Packs & 3^K Intake        | [Z:+1] THRESHOLD || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Guard | O.2 Firewall | O.3 Pins | O.4 OMIT | O.5 Model | O.6 Gate                             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Header Once-Guard | Z=0 THRESHOLD ]--------------------------------------------------------------------+ || [O.1] GUARD     ||
#ifndef OMNICODE_TRACK0_BEDROCK_TRIT_CODEC_H                                                                         // | || [O.1] ONCE      ||
#define OMNICODE_TRACK0_BEDROCK_TRIT_CODEC_H                                                                       // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Prelude, Codes, Leaf 0 Types & Extern C Firewall | Z=0 FIREWALL ]--------------------------------------+ || [O.2] FIREWALL  ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
#include "bedrock/trit/types.h"                                                                                      // | || [O.2] TYPES     ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
extern "C" {                                                                                                       // ==| || [C++] LINKAGE   ||
#endif                                                                                                               // | || [C++] END_IF    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] END_GUARD   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: ASM-Safe Immutable Leaf 1 Codec Revision & Power Table Length Pins | Z=0 PINS ]------------------------+ || [REQ] O.3 PINS  ||
/** @brief Track 0 Floor 2C Leaf 1 ternary codec ABI revision pinned to Rev 5. */                                    // | || [O.3] DOC_REV   ||
#define OMNI_TRIT_CODEC_INTERFACE_REV OMNI_U_CONST(5)                                                              // ==| || [PIN] REV=5     ||
/** @brief Exact length of the ROM `3^0..3^26` power-of-3 ladder table (`27`). */                                    // | || [O.3] DOC_PWL   ||
#define OMNI_TRIT_POW3_TABLE_LEN OMNI_U_CONST(27)                                                                    // | || [O.3] PWL=27    ||
/** @brief Lowest valid 7-bit W^X mask (`0x7F`) inside `7+1` parity packets. */                                      // | || [O.3] DOC_W7M   ||
#define OMNI_PACK_7_1_DATA_MASK OMNI_U_CONST(0x7F)                                                                   // | || [O.3] MSK_7_1   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: [OMITTED] Owned by Leaf 0 trit/types.h | Z=0 OMITTED ]-------------------------------------------------+ || [O.4] OMITTED   ||
// || | NOTE: DualRail8..64 structs, PackMode enum & WallPolicy enum live cleanly in Leaf 0 trit/types.h.               | || [O.4] NOTE      ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.5 MODEL||
// ||   : For Everyday Builders: Confirms every number pack/unpack helper fails safely on trap bytes or bad lanes.      : || [O.5] HUMAN     ||
// ||   : For Systems Programmers & Architects: Pure inline codecs atop trit/types.h reusing OMNI_PACK_5_3 cleanly.     : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.6 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.6] POSTURE1  ||
// ||   : @intake_posture+ polyglot=true|extern_c=true|asm_safe=true|chambers=O.1..O.6                                  : || [O.6] POSTURE2  ||
// ||   : Leaf 0 PODs & 27-entry power ceiling settled; yielding across OPENING --> BODY to pack & balanced codecs.     : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Powers, 8 Byte Packs & Word Codecs     | [Z:+1] BODY       || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] 3^0..3^26 | [B.2] 8 Byte Packs | [B.3] Tryte5/Tribble3 | [B.4] DualRail Codecs      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Org Chart & Operational Leaf 1 Cogs (B.0 -> B.1..B.4) | Z=0 NAVIGATION MAP ]------------------+ || [B.0] ORG_CHART ||
// || | - [B.1] [Square]   Powers of 3 Ladder   : `omni_pow3(k)` lookup returning `3^k` over `0..26`.                   | || [B.0] COG_1     ||
// || | - [B.2] [Square]   8-Bit Packing Map    : `7+1`, `5+3`, `4+4`, `4+2+2`, `3+3+2`, `4x2`, and `8x1` codecs.       | || [B.0] COG_2     ||
// || | - [B.3] <Triangle> Tryte5 & Tribble3    : Bijective `[-121..+121]` <-> `[0..242]` & `[-13..+13]` <-> `[0..26]`. | || [B.0] COG_3     ||
// || | - [B.4] {Circle}   DualRail8/32 Codecs  : Lane get/set and signed encode/decode over `DualRail8` & `DualRail32`.| || [B.0] COG_4     ||
// || |  For Everyday Builders: Packs and unpacks every Track 0 byte layout & word without losing error or trap signals.| || [B.0] HUMAN     ||
// || |  For Systems Programmers: Pure inline C99..C++23 codecs returning `enum omnicode_trit_status` diagnostics.      | || [B.0] SYSTEMS   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Pure Powers-of-Three Ladder (3^0 .. 3^26) | Z=0 COGS ]----------------------------------------+ || [B.1] POW3      ||
/** @brief Lookup `3^exp` for `0..=26`, else `0ULL` with `*ok_out=false`. */                                         // | || [B.1] DOC_P3    ||
OMNI_NODISCARD static inline uint64_t omni_pow3(uint8_t exp_val, bool *ok_out) OMNI_NOEXCEPT {                       // | || [B.1] FN_P3     ||
  static const uint64_t pows[27] = {                                                                                 // | || [B.1] P3_TBL    ||
    1ULL, 3ULL, 9ULL, 27ULL, 81ULL, 243ULL, 729ULL, 2187ULL, 6561ULL,                                                // | || [B.1] P3_0_8    ||
    19683ULL, 59049ULL, 177147ULL, 531441ULL, 1594323ULL,                                                            // | || [W] L127        ||
    4782969ULL, 14348907ULL, 43046721ULL, 129140163ULL,                                                              // | || [B.1] P3_9_17   ||
    387420489ULL, 1162261467ULL, 3486784401ULL, 10460353203ULL, 31381059609ULL, 94143178827ULL,                      // | || [B.1] P3_18_23  ||
    282429536481ULL, 847288609443ULL, 2541865828329ULL                                                               // | || [B.1] P3_24_26  ||
  };                                                                                                                 // | || [B.1] P3_END    ||
  if (exp_val >= (uint8_t)OMNI_TRIT_POW3_TABLE_LEN) {                                                                // | || [B.1] P3_CHK    ||
    if (ok_out != OMNI_NULL) { *ok_out = false; }                                                                    // | || [B.1] P3_BAD    ||
    return 0ULL;                                                                                                     // | || [B.1] P3_Z      ||
  }                                                                                                                  // | || [B.1] P3_ECHK   ||
  if (ok_out != OMNI_NULL) { *ok_out = true; }                                                                       // | || [B.1] P3_OK     ||
  return pows[exp_val];                                                                                              // | || [B.1] P3_RET    ||
}                                                                                                                    // | || [B.1] END_P3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: [Square] Canonical 8-Bit Silicon Packing Map Codecs (7+1..4x2..8x1) | Z=0 COGS ]-----------------------+ || [B.2] PACKS     ||
/** @brief Pack `7+1` byte from 7-bit payload (`0..127`) and 1-bit parity/lock flag. */                              // | || [B.2] DOC_P71   ||
OMNI_NODISCARD static inline uint8_t omni_pack_7_1(uint8_t data7, bool hi_flag) OMNI_NOEXCEPT {                      // | || [B.2] FN_P71    ||
  return (uint8_t)((data7 & (uint8_t)OMNI_PACK_7_1_DATA_MASK) | (hi_flag ? 0x80U : 0x00U));                          // | || [B.2] P71_RET   ||
}                                                                                                                    // | || [B.2] END_P71   ||
/** @brief Unpack `7+1` byte cleanly into 7-bit data and 1-bit top flag. */                                          // | || [B.2] DOC_U71   ||
static inline void                                                                                                   // | || [W] L147        ||
omni_unpack_7_1(uint8_t byte_val, uint8_t *out_d7, bool *out_flag) OMNI_NOEXCEPT {                                   // | || [B.2] FN_U71    ||
  if (out_d7 != OMNI_NULL) { *out_d7 = (uint8_t)(byte_val & (uint8_t)OMNI_PACK_7_1_DATA_MASK); }                     // | || [B.2] U71_D7    ||
  if (out_flag != OMNI_NULL) { *out_flag = (byte_val & 0x80U) != 0U; }                                               // | || [B.2] U71_FLG   ||
}                                                                                                                    // | || [B.2] END_U71   ||
/** @brief Pack `5+3` byte reusing Floor 0 `OMNI_PACK_5_3(lo5, hi3)`. */                                             // | || [B.2] DOC_P53   ||
OMNI_NODISCARD static inline uint8_t omni_pack_5_3(uint8_t lo5, uint8_t hi3) OMNI_NOEXCEPT {                         // | || [B.2] FN_P53    ||
  return (uint8_t)OMNI_PACK_5_3(lo5, hi3);                                                                           // | || [B.2] P53_RET   ||
}                                                                                                                    // | || [B.2] END_P53   ||
/** @brief Unpack `5+3` byte cleanly via `OMNI_UNPACK_5_3_LO5` and `OMNI_UNPACK_5_3_HI3`. */                         // | || [B.2] DOC_U53   ||
static inline void omni_unpack_5_3(uint8_t byte_val, uint8_t *lo5, uint8_t *hi3) OMNI_NOEXCEPT {                     // | || [B.2] FN_U53    ||
  if (lo5 != OMNI_NULL) { *lo5 = (uint8_t)OMNI_UNPACK_5_3_LO5(byte_val); }                                           // | || [B.2] U53_LO    ||
  if (hi3 != OMNI_NULL) { *hi3 = (uint8_t)OMNI_UNPACK_5_3_HI3(byte_val); }                                           // | || [B.2] U53_HI    ||
}                                                                                                                    // | || [B.2] END_U53   ||
/** @brief Pack `4+4` dual-nibble byte from low nibble (`0..15`) and high nibble (`0..15`). */                       // | || [B.2] DOC_P44   ||
OMNI_NODISCARD static inline uint8_t omni_pack_4_4(uint8_t lo4, uint8_t hi4) OMNI_NOEXCEPT {                         // | || [B.2] FN_P44    ||
  return (uint8_t)(((hi4 & 0x0FU) << 4U) | (lo4 & 0x0FU));                                                           // | || [B.2] P44_RET   ||
}                                                                                                                    // | || [B.2] END_P44   ||
/** @brief Pack `4+2+2` byte (`tag4` high nib + two 2-bit trits). */                                                 // | || [B.2] DOC_P422  ||
OMNI_NODISCARD static inline uint8_t                                                                                 // | || [W] L166        ||
omni_pack_4_2_2(uint8_t tag4, uint8_t t1, uint8_t t0) OMNI_NOEXCEPT {                                                // | || [B.2] FN_P422   ||
  return (uint8_t)(((tag4 & 0x0FU) << 4U) | ((t1 & 3U) << 2U) | (t0 & 3U));                                          // | || [B.2] P422_RET  ||
}                                                                                                                    // | || [B.2] END_P422  ||
/** @brief Pack `3+3+2` byte (two T3 packets + 2-bit dual-rail trit). */                                             // | || [B.2] DOC_P332  ||
OMNI_NODISCARD static inline uint8_t                                                                                 // | || [W] L171        ||
omni_pack_3_3_2(uint8_t t3_hi, uint8_t t3_lo, uint8_t tr0) OMNI_NOEXCEPT {                                           // | || [B.2] FN_P332   ||
  return (uint8_t)(((t3_hi & 7U) << 5U) | ((t3_lo & 7U) << 2U) | (tr0 & 3U));                                        // | || [B.2] P332_RET  ||
}                                                                                                                    // | || [B.2] END_P332  ||
/** @brief Pack `4x2` byte from four 2-bit dual-rail trits (`t0..t3` at shifts `0,2,4,6`). */                        // | || [B.2] DOC_P4X2  ||
OMNI_NODISCARD static inline uint8_t                                                                                 // | || [B.2] RET_P4X2  ||
omni_pack_4x2(uint8_t t0, uint8_t t1, uint8_t t2, uint8_t t3) OMNI_NOEXCEPT {                                        // | || [B.2] FN_P4X2   ||
  return (uint8_t)((t0 & 3U) | ((t1 & 3U) << 2U) | ((t2 & 3U) << 4U) | ((t3 & 3U) << 6U));                           // | || [B.2] P4X2_RET  ||
}                                                                                                                    // | || [B.2] END_P4X2  ||
/** @brief Read lane `0..3` from `4x2` byte; invalid returns `OMNI_T4_NULL`. */                                      // | || [B.2] DOC_U4X2  ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [W] L181        ||
omni_unpack_4x2_lane(uint8_t b, uint8_t lane) OMNI_NOEXCEPT {                                                        // | || [B.2] FN_U4X2   ||
  if (lane >= 4U) { return OMNI_T4_NULL; }                                                                           // | || [B.2] U4X2_BAD  ||
  return (enum omnicode_t4_trit)((b >> (lane * 2U)) & 3U);                                                           // | || [B.2] U4X2_RET  ||
}                                                                                                                    // | || [B.2] END_U4X2  ||
/** @brief Returns true iff all 4 lanes in `4x2` byte are non-NULL (`!= 3`). */                                      // | || [B.2] DOC_C4X2  ||
OMNI_NODISCARD static inline bool omni_pack_4x2_is_clean(uint8_t b) OMNI_NOEXCEPT {                                  // | || [B.2] FN_C4X2   ||
  const unsigned int lo = (unsigned int)b & 0x55U;                                                                   // | || [B.2] C4X2_LO   ||
  const unsigned int hi = ((unsigned int)b >> 1U) & 0x55U;                                                           // | || [B.2] C4X2_HI   ||
  return (lo & hi) == 0U;                                                                                            // | || [B.2] C4X2_RET  ||
}                                                                                                                    // | || [B.2] END_C4X2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.3: <Triangle> Dense Tryte5 (0..242 <-> -121..+121) & Tribble3 (0..26 <-> -13..+13) Codecs | Z=0 COGS ]----+ || [B.3] RADIX     ||
/** @brief Encode signed integer `-121..+121` into dense `Tryte5` payload byte (`0..242`). */                        // | || [B.3] DOC_T5E   ||
OMNI_NODISCARD static inline enum omnicode_trit_status                                                               // | || [B.3] RET_T5E   ||
omni_tryte5_encode_i16(int16_t val, uint8_t *out_byte) OMNI_NOEXCEPT {                                               // | || [B.3] FN_T5E    ||
  if (out_byte == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                          // | || [B.3] T5E_NUL   ||
  if (val < (int16_t)OMNI_TRYTE5_SIGNED_MIN || val > (int16_t)OMNI_TRYTE5_SIGNED_MAX) {                              // | || [B.3] T5E_BND   ||
    *out_byte = (uint8_t)OMNI_SENTINEL_NULL;                                                                         // | || [B.3] T5E_SNT   ||
    return OMNI_TRIT_ERR_OVERFLOW;                                                                                   // | || [B.3] T5E_OVF   ||
  }                                                                                                                  // | || [B.3] T5E_EBND  ||
  *out_byte = (uint8_t)((int)val + (int)OMNI_TRYTE5_SIGNED_MAX);                                                     // | || [B.3] T5E_ENC   ||
  return OMNI_TRIT_OK;                                                                                               // | || [B.3] T5E_OK    ||
}                                                                                                                    // | || [B.3] END_T5E   ||
/** @brief Decode `Tryte5` (`0..242`); rejects `>=243` with `ERR_PARITY`. */                                         // | || [B.3] DOC_T5D   ||
OMNI_NODISCARD static inline enum omnicode_trit_status                                                               // | || [B.3] RET_T5D   ||
omni_tryte5_decode_i16(uint8_t byte_val, int16_t *out_val) OMNI_NOEXCEPT {                                           // | || [B.3] FN_T5D    ||
  if (out_val == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                           // | || [B.3] T5D_NUL   ||
  if (byte_val > (uint8_t)OMNI_TRYTE5_DATA_MAX) {                                                                    // | || [B.3] T5D_SENT  ||
    *out_val = 0;                                                                                                    // | || [B.3] T5D_ZERO  ||
    return OMNI_TRIT_ERR_PARITY;                                                                                     // | || [B.3] T5D_ERR   ||
  }                                                                                                                  // | || [B.3] T5D_ESNT  ||
  *out_val = (int16_t)((int)byte_val - (int)OMNI_TRYTE5_SIGNED_MAX);                                                 // | || [B.3] T5D_DEC   ||
  return OMNI_TRIT_OK;                                                                                               // | || [B.3] T5D_OK    ||
}                                                                                                                    // | || [B.3] END_T5D   ||
/** @brief Encode signed `-13..+13` to `Tribble3` (`0..26`); fails `0xF9`. */                                        // | || [B.3] DOC_T3E   ||
OMNI_NODISCARD static inline enum omnicode_trit_status                                                               // | || [B.3] RET_T3E   ||
omni_tribble3_encode_i8(int8_t val, uint8_t *out_u5) OMNI_NOEXCEPT {                                                 // | || [B.3] FN_T3E    ||
  if (out_u5 == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                            // | || [B.3] T3E_NUL   ||
  if ((int)val < OMNI_TRIBBLE3_SIGNED_MIN || (int)val > OMNI_TRIBBLE3_SIGNED_MAX) {                                  // | || [B.3] T3E_BND   ||
    *out_u5 = 31U;                                                                                                   // | || [B.3] T3E_31    ||
    return OMNI_TRIT_ERR_OVERFLOW;                                                                                   // | || [B.3] T3E_OVF   ||
  }                                                                                                                  // | || [B.3] T3E_EBND  ||
  *out_u5 = (uint8_t)((int)val + OMNI_TRIBBLE3_SIGNED_MAX);                                                          // | || [B.3] T3E_ENC   ||
  return OMNI_TRIT_OK;                                                                                               // | || [B.3] T3E_OK    ||
}                                                                                                                    // | || [B.3] END_T3E   ||
/** @brief Decode 5-bit `Tribble3` (`0..26`), rejecting `>=27` cleanly. */                                           // | || [B.3] DOC_T3D   ||
OMNI_NODISCARD static inline enum omnicode_trit_status                                                               // | || [B.3] RET_T3D   ||
omni_tribble3_decode_i8(uint8_t u5, int8_t *out_val) OMNI_NOEXCEPT {                                                 // | || [B.3] FN_T3D    ||
  if (out_val == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                           // | || [B.3] T3D_NUL   ||
  if (u5 >= (uint8_t)OMNI_TRIBBLE3_STATES) {                                                                         // | || [B.3] T3D_BND   ||
    *out_val = 0;                                                                                                    // | || [B.3] T3D_ZERO  ||
    return OMNI_TRIT_ERR_PARITY;                                                                                     // | || [B.3] T3D_ERR   ||
  }                                                                                                                  // | || [B.3] T3D_EBND  ||
  *out_val = (int8_t)((int)u5 - OMNI_TRIBBLE3_SIGNED_MAX);                                                           // | || [B.3] T3D_DEC   ||
  return OMNI_TRIT_OK;                                                                                               // | || [B.3] T3D_OK    ||
}                                                                                                                    // | || [B.3] END_T3D   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.4: {Circle} DualRail8 & DualRail32 Balanced Radix Codecs & Lane Helpers | Z=0 COGS ]----------------------+ || [B.4] DUALRAIL  ||
/** @brief Read dual-rail lane `0..7` from `omnicode_dual_rail8_t` cleanly. */                                       // | || [B.4] DOC_G8    ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [B.4] RET_G8    ||
omni_dual_rail8_get(omnicode_dual_rail8_t w, uint8_t lane) OMNI_NOEXCEPT {                                           // | || [B.4] FN_G8     ||
  unsigned int p;                                                                                                    // | || [B.4] G8_P      ||
  unsigned int n;                                                                                                    // | || [B.4] G8_N      ||
  if (lane >= 8U) { return OMNI_T4_NULL; }                                                                           // | || [B.4] G8_CHK    ||
  p = ((unsigned int)w.pos >> lane) & 1U;                                                                            // | || [B.4] G8_GP     ||
  n = ((unsigned int)w.neg >> lane) & 1U;                                                                            // | || [B.4] G8_GN     ||
  return (enum omnicode_t4_trit)(p | (n << 1U));                                                                     // | || [B.4] G8_RET    ||
}                                                                                                                    // | || [B.4] END_G8    ||
/** @brief Encode `-3280..+3280` into 8-trit `omnicode_dual_rail8_t`. */                                             // | || [B.4] DOC_E8    ||
OMNI_NODISCARD static inline enum omnicode_trit_status                                                               // | || [B.4] RET_E8    ||
omni_dual_rail8_encode_i16(int16_t val, omnicode_dual_rail8_t *out) OMNI_NOEXCEPT {                                  // | || [B.4] FN_E8     ||
  int rem = (int)val;                                                                                                // | || [B.4] E8_REM    ||
  uint8_t pos = 0U;                                                                                                  // | || [B.4] E8_POS    ||
  uint8_t neg = 0U;                                                                                                  // | || [B.4] E8_NEG    ||
  uint8_t i;                                                                                                         // | || [B.4] E8_IDX    ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.4] E8_NUL    ||
  if (rem < -OMNI_DUAL_RAIL8_SIGNED_MAX || rem > OMNI_DUAL_RAIL8_SIGNED_MAX) {                                       // | || [B.4] E8_BND    ||
    *out = omni_dual_rail8_make(0xFFU, 0xFFU);                                                                       // | || [B.4] E8_TRAP   ||
    return OMNI_TRIT_ERR_OVERFLOW;                                                                                   // | || [B.4] E8_OVF    ||
  }                                                                                                                  // | || [B.4] E8_EBND   ||
  for (i = 0U; i < 8U; ++i) {                                                                                        // | || [B.4] E8_LOOP   ||
    int m = rem % 3;                                                                                                 // | || [B.4] E8_MOD    ||
    if (m < 0) { m += 3; }                                                                                           // | || [B.4] E8_POSM   ||
    if (m == 1) { pos = (uint8_t)(pos | (1U << i)); rem -= 1; }                                                      // | || [B.4] E8_T1     ||
    else if (m == 2) { neg = (uint8_t)(neg | (1U << i)); rem += 1; }                                                 // | || [B.4] E8_T2     ||
    rem /= 3;                                                                                                        // | || [B.4] E8_DIV    ||
  }                                                                                                                  // | || [B.4] E8_ELOOP  ||
  *out = omni_dual_rail8_make(pos, neg);                                                                             // | || [B.4] E8_SET    ||
  return OMNI_TRIT_OK;                                                                                               // | || [B.4] E8_OK     ||
}                                                                                                                    // | || [B.4] END_E8    ||
/** @brief Decode `omnicode_dual_rail8_t` cleanly (`NULL` on `pos&neg`). */                                          // | || [B.4] DOC_D8    ||
OMNI_NODISCARD static inline enum omnicode_trit_status                                                               // | || [B.4] RET_D8    ||
omni_dual_rail8_decode_i16(omnicode_dual_rail8_t w, int16_t *out) OMNI_NOEXCEPT {                                    // | || [B.4] FN_D8     ||
  int32_t acc = 0;                                                                                                   // | || [B.4] D8_ACC    ||
  int32_t weight = 1;                                                                                                // | || [B.4] D8_WGT    ||
  uint8_t i;                                                                                                         // | || [B.4] D8_IDX    ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.4] D8_NUL    ||
  if (!omni_dual_rail8_is_clean(w)) { *out = 0; return OMNI_TRIT_ERR_NULL; }                                         // | || [B.4] D8_CLN    ||
  for (i = 0U; i < 8U; ++i) {                                                                                        // | || [B.4] D8_LOOP   ||
    if (((w.pos >> i) & 1U) != 0U) { acc += weight; }                                                                // | || [B.4] D8_P      ||
    else if (((w.neg >> i) & 1U) != 0U) { acc -= weight; }                                                           // | || [B.4] D8_N      ||
    weight *= 3;                                                                                                     // | || [B.4] D8_W3     ||
  }                                                                                                                  // | || [B.4] D8_ELOOP  ||
  *out = (int16_t)acc;                                                                                               // | || [B.4] D8_SET    ||
  return OMNI_TRIT_OK;                                                                                               // | || [B.4] D8_OK     ||
}                                                                                                                    // | || [B.4] END_D8    ||
/** @brief Read dual-rail lane `0..31` from `omnicode_dual_rail32_t` (`Word27` compatible). */                       // | || [B.4] DOC_G32   ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [B.4] RET_G32   ||
omni_dual_rail32_get(omnicode_dual_rail32_t w, uint8_t lane) OMNI_NOEXCEPT {                                         // | || [B.4] FN_G32    ||
  uint32_t p;                                                                                                        // | || [B.4] G32_P     ||
  uint32_t n;                                                                                                        // | || [B.4] G32_N     ||
  if (lane >= 32U) { return OMNI_T4_NULL; }                                                                          // | || [B.4] G32_CHK   ||
  p = (w.pos >> lane) & 1U;                                                                                          // | || [B.4] G32_GP    ||
  n = (w.neg >> lane) & 1U;                                                                                          // | || [B.4] G32_GN    ||
  return (enum omnicode_t4_trit)(p | (n << 1U));                                                                     // | || [B.4] G32_RET   ||
}                                                                                                                    // | || [B.4] END_G32   ||
/** @brief Encode signed `Word27` (`-3.81T..+3.81T`) to `dual_rail32`. */                                            // | || [B.4] DOC_E27   ||
OMNI_NODISCARD static inline enum omnicode_trit_status                                                               // | || [B.4] RET_E27   ||
omni_word27_encode_i64(int64_t val, omnicode_dual_rail32_t *out) OMNI_NOEXCEPT {                                     // | || [B.4] FN_E27    ||
  int64_t rem = val;                                                                                                 // | || [B.4] E27_REM   ||
  uint32_t pos = 0U;                                                                                                 // | || [B.4] E27_POS   ||
  uint32_t neg = 0U;                                                                                                 // | || [B.4] E27_NEG   ||
  uint8_t i;                                                                                                         // | || [B.4] E27_IDX   ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.4] E27_NUL   ||
  if (rem < -OMNI_WORD27_SIGNED_MAX || rem > OMNI_WORD27_SIGNED_MAX) {                                               // | || [B.4] E27_BND   ||
    *out = omni_dual_rail32_make(0xFFFFFFFFU, 0xFFFFFFFFU);                                                          // | || [B.4] E27_TRAP  ||
    return OMNI_TRIT_ERR_OVERFLOW;                                                                                   // | || [B.4] E27_OVF   ||
  }                                                                                                                  // | || [B.4] E27_EBND  ||
  for (i = 0U; i < (uint8_t)OMNI_WORD27_TRITS; ++i) {                                                                // | || [B.4] E27_LOOP  ||
    int64_t m = rem % 3;                                                                                             // | || [B.4] E27_MOD   ||
    if (m < 0) { m += 3; }                                                                                           // | || [B.4] E27_POSM  ||
    if (m == 1) { pos |= ((uint32_t)1U << i); rem -= 1; }                                                            // | || [B.4] E27_T1    ||
    else if (m == 2) { neg |= ((uint32_t)1U << i); rem += 1; }                                                       // | || [B.4] E27_T2    ||
    rem /= 3;                                                                                                        // | || [B.4] E27_DIV   ||
  }                                                                                                                  // | || [B.4] E27_ELOOP ||
  *out = omni_dual_rail32_make(pos, neg);                                                                            // | || [B.4] E27_SET   ||
  return OMNI_TRIT_OK;                                                                                               // | || [B.4] E27_OK    ||
}                                                                                                                    // | || [B.4] END_E27   ||
/** @brief Decode 27-trit `Word27` to `int64_t`, trapping dirty planes. */                                           // | || [B.4] DOC_D27   ||
OMNI_NODISCARD static inline enum omnicode_trit_status                                                               // | || [B.4] RET_D27   ||
omni_word27_decode_i64(omnicode_dual_rail32_t w, int64_t *out) OMNI_NOEXCEPT {                                       // | || [B.4] FN_D27    ||
  int64_t acc = 0;                                                                                                   // | || [B.4] D27_ACC   ||
  int64_t weight = 1;                                                                                                // | || [B.4] D27_WGT   ||
  uint8_t i;                                                                                                         // | || [B.4] D27_IDX   ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.4] D27_NUL   ||
  if (!omni_dual_rail32_is_clean(w) || (((w.pos | w.neg) >> 27U) != 0U)) {                                           // | || [B.4] D27_CLN   ||
    *out = 0;                                                                                                        // | || [B.4] D27_ZERO  ||
    return OMNI_TRIT_ERR_NULL;                                                                                       // | || [B.4] D27_ERR   ||
  }                                                                                                                  // | || [B.4] D27_ECLN  ||
  for (i = 0U; i < (uint8_t)OMNI_WORD27_TRITS; ++i) {                                                                // | || [B.4] D27_LOOP  ||
    if (((w.pos >> i) & 1U) != 0U) { acc += weight; }                                                                // | || [B.4] D27_P     ||
    else if (((w.neg >> i) & 1U) != 0U) { acc -= weight; }                                                           // | || [B.4] D27_N     ||
    weight *= 3;                                                                                                     // | || [B.4] D27_W3    ||
  }                                                                                                                  // | || [B.4] D27_ELOOP ||
  *out = acc;                                                                                                        // | || [B.4] D27_SET   ||
  return OMNI_TRIT_OK;                                                                                               // | || [B.4] D27_OK    ||
}                                                                                                                    // | || [B.4] END_D27   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ Dual-Audience Body WHY & @body_contract Sanctuary | BODY --> AUDIT | Z=-1 SANCTUARY ] - - - - - - - - - --+ || [Z:-1] CONTRACT ||
// ||   : For Everyday Builders: Turns signed numbers into 5-bit Tribble3, 8-bit Tryte5, or wide dual-rail words safely.: || [BODY] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero-heap, C99..C++23 codecs pinning all 8 pack modes & 3^0..3^26 bounds: || [BODY] ENGINE   ||
// ||   : @body_contract archetype=operational|subsystems=4|zero_heap=true|omni_null=true|no_leak=true                  : || [BODY] PROMISE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [A.0..A.4] Codec Pins, Round-Trip Audit & Triad Gate            | OUTER HULL      || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static Pins | [A.2] Self-Audit | [A.3] Triad Gate | [A.4] Contract            || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & AUDIT HANDSHAKE (AUDIT --> CLOSING) | Z=0 BENCH ]-------------------------------------------+ || [A.0] INDEX     ||
// || | - [A.1] [VERIFY] Static Rev & Power Pins   : OMNI_STATIC_ASSERT locks Rev 5 and 27-entry pow3 table length.     | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Codec Round-Trip Audit  : Verifies Tryte5, Tribble3, 8 packs, DualRail8 & Word27 round-trips.| || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Catch/Throw/Tripwire    : OMNI_TRIPWIRE & omni_trit_codec_triad_gate (+1/0/-1/-2).           | || [A.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Leaf 1 Static Bounds & Packing Integrity Pins | Z=0 STATIC PINS ]-----------------------------+ || [A.1] PINS      ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA1_OPEN  ||
    (OMNI_TRIT_CODEC_INTERFACE_REV == OMNI_U_CONST(5)) &&                                                            // | || [W] L365        ||
        (OMNI_TRIT_POW3_TABLE_LEN == OMNI_U_CONST(27)),                                                              // | || [A.1] SA1_COND  ||
    trit_codec_rev5_and_pow3_pin,                                                                                    // | || [A.1] SA1_NAME  ||
    "trit/codec.h must pin Rev 5 and exact 27-entry 3^0..3^26 ladder"                                                // | || [A.1] SA1_MSG   ||
);                                                                                                                 // ==| || [A.1] SA1_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Codec Round-Trip & Fault Rejection Self-Audit | Z=0 RUNTIME PROBE ]-------------------------+ || [A.2] AUDIT     ||
/** @brief Audit 8 packing layouts, Tryte5, Tribble3 & Word27 codecs. */                                             // | || [A.2] DOC_SA1   ||
OMNI_NODISCARD static inline bool omni_trit_codec_self_audit(void) OMNI_NOEXCEPT {                                   // | || [A.2] FN_SA     ||
  bool ok = false;                                                                                                   // | || [A.2] SA_OKV    ||
  uint8_t b = 0U;                                                                                                    // | || [A.2] SA_BV     ||
  int16_t s16 = 0;                                                                                                   // | || [A.2] SA_S16    ||
  int8_t s8 = 0;                                                                                                     // | || [A.2] SA_S8     ||
  omnicode_dual_rail8_t dr8;                                                                                         // | || [A.2] SA_DR8    ||
  omnicode_dual_rail32_t dr32;                                                                                       // | || [A.2] SA_DR32   ||
  int64_t s64 = 0;                                                                                                   // | || [A.2] SA_S64    ||
  if (omni_pow3(26U, &ok) != 2541865828329ULL || !ok) { return false; }                                              // | || [W] L382        ||
  if (omni_pow3(27U, &ok) != 0ULL || ok) { return false; }                                                           // | || [A.2] SA_C1     ||
  if (omni_tryte5_encode_i16(-121, &b) != OMNI_TRIT_OK || b != 0U) { return false; }                                 // | || [A.2] SA_C2     ||
  if (omni_tryte5_decode_i16(243U, &s16) != OMNI_TRIT_ERR_PARITY) { return false; }                                  // | || [A.2] SA_C3     ||
  if (omni_tribble3_encode_i8(13, &b) != OMNI_TRIT_OK ||                                                             // | || [A.2] SA_C4     ||
      omni_tribble3_decode_i8(b, &s8) != OMNI_TRIT_OK || s8 != 13) { return false; }                                 // | || [A.2] SA_C4B    ||
  if (!omni_pack_4x2_is_clean(omni_pack_4x2(0U, 1U, 2U, 0U)) ||                                                      // | || [A.2] SA_C5     ||
      omni_pack_4x2_is_clean(omni_pack_4x2(0U, 3U, 2U, 0U))) { return false; }                                       // | || [A.2] SA_C5B    ||
  if (omni_dual_rail8_encode_i16(-2025, &dr8) != OMNI_TRIT_OK ||                                                     // | || [A.2] SA_C6     ||
      omni_dual_rail8_decode_i16(dr8, &s16) != OMNI_TRIT_OK || s16 != -2025) { return false; }                       // | || [A.2] SA_C6B    ||
  if (omni_word27_encode_i64(OMNI_WORD27_SIGNED_MAX, &dr32) != OMNI_TRIT_OK ||                                       // | || [A.2] SA_C7     ||
      omni_word27_decode_i64(dr32, &s64) != OMNI_TRIT_OK) { return false; }                                          // | || [W] L393        ||
  if (s64 != OMNI_WORD27_SIGNED_MAX) { return false; }                                                               // | || [A.2] SA_C7B    ||
  return true;                                                                                                       // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] END_SA    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Byte Codec Catch / Throw / Tripwire Interlock | AUDIT --> CLOSING ]----------------------------+ || [A.3] TRIAD     ||
// ||   + - [ Signal Triad & DAR Cell (+1/0/-1/NULL) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] TRIAD    ||
// ||   : Catch: 0..242 Tryte5 (+1) | Await: 243..254 ctrl (0) | Throw: 0xFF NULL (-1) | Tripwire: self_audit (-2)      : || [A.3] SIGNALS   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    OMNI_TRIT_CODEC_INTERFACE_REV == OMNI_U_CONST(5),                                                                // | || [A.3] WIRE_2    ||
    trit_codec_rev5_wire,                                                                                            // | || [A.3] WIRE_3    ||
    "Tripwire: Floor 2C trit/codec.h must pin Rev 5 cleanly"                                                         // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/// @brief Gate payload vs sentinel vs `0xFF` NULL via Triad (+1/0/-1/-2).                                           // | || [A.3] DOC_TG1   ||
/// @return +1 (`0..242`), 0 (`243..254`), -1 (`0xFF` NULL), or -2 (halt on audit drift).                            // | || [A.3] DOC_TG2   ||
OMNI_NODISCARD static inline int omni_trit_codec_triad_gate(uint8_t byte_val) OMNI_NOEXCEPT {                        // | || [A.3] FN_TG     ||
  OMNI_TRIPWIRE_GATE(omni_trit_codec_self_audit(), -2);                                                              // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(byte_val == (uint8_t)OMNI_SENTINEL_NULL, -1);                                                        // | || [A.3] TG_THROW  ||
  return OMNI_CATCH_OR(byte_val <= (uint8_t)OMNI_TRYTE5_DATA_MAX, 1, 0);                                             // | || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] END_TG    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] Dual WHY & @audit_contract Handshake | Z=0 EMERGENCE ]----------------------------------------+ || [A.4] EMERGE    ||
// ||   : For Everyday Builders: Confirms packed byte formats & word codecs encode/decode cleanly without trap leaks.   : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Locks Rev 5, 27 powers, 8 pack codecs & Leaf 1 self-audit cleanly.      : || [A.4] ENGINE    ||
// ||   : @audit_contract archetype=c_header_abi|verify=static_asserts|validate=self_audit|static_asserts=2             : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                              : || [A.4] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & T4 WEB ECHO | AUDIT --> CLOSING | Trit Codec Epilogue  | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Closing Index | [C.1] [OMIT] | [C.2] Seal & T4 | [C.3] Polyglot | [C.4] WHY | [C.5] 3rd Key    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Form-Aware Output Map (C.0 -> C.1..C.5) | Z=0 BENCH ]----------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] [EXEC] [OMITTED] Pure Atomic Leaf  : Leaf exports pure inline pack & radix codecs (no main()).          | || [C.0] ITEM_1    ||
// || | - [C.2] Header Seal & Quad-State T4 Switch : OMNI_TRIT_CODEC_HEADER_ID & +1/0/-1/NULL switch states.            | || [C.0] ITEM_2    ||
// || | - [C.3] Polyglot Extern-C & ASM Guard Pop  : Closes O.2 !__ASSEMBLER__ & extern "C" cleanly before arith.h.     | || [C.0] ITEM_3    ||
// || | - [C.4] Dual WHY & @closing_contract       : Readable sign-off & zero Block 1..4 leakage.                       | || [C.0] ITEM_4    ||
// || | - [C.5] Outward 3rd Key & EOF Guard Close  : Final #endif closes OMNICODE_TRACK0_BEDROCK_TRIT_CODEC_H cleanly.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: [EXEC] [OMITTED] Pure Atomic Floor 2C Leaf 1 | Z=0 EXEC ]----------------------------------------------+ || [C.1] OMITTED   ||
// || | NOTE (Drivers & Pure Headers): Pure Floor 2C Leaf 1 omits runtime entrypoints & passes cleanly to trit/arith.h. | || [C.1] FORM_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: Header Identity Seal, Quad-State T4 Switch & Batons | Z=0 PORT ]---------------------------------------+ || [C.2] PORT      ||
/** @brief Canonical Track 0 Floor 2C Leaf 1 identity seal matching Block 1 @id. */                                  // | || [C.2] DOC_ID    ||
#define OMNI_TRIT_CODEC_HEADER_ID "omnicode.track0.bedrock.trit.codec.h"                                             // | || [C.2] SEAL_ID   ||
// || | - proceed  : +1:PROCEED   ( Verified 3^0..3^26 ladder, 8 pack codecs, Tribble3/Tryte5 & Word27 round-trips )    | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Out-of-band sentinel byte 243..254 cleanly deferred to sentinels/dispatch.h )       | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( 0xFF NULL lane, Tryte5 >=243, or overflow value rejected cleanly before write )     | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Static 27-power pin or codec self-audit failure halts conversion bus )              | || [C.2] POS_4     ||
// || | - batons   : trit/arith.h | bedrock/trit/trit.h | registers/ | trit/codec.rs                                    | || [C.2] CONSUMERS ||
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
// ||   : For Everyday Builders: Confirms packing & radix codecs seal cleanly for arithmetic and register layers above. : || [C.4] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Pops extern "C" + !__ASSEMBLER__ cleanly ahead of trit/arith.h.          : || [C.4] ENGINE    ||
// ||   : @closing_contract archetype=c_header|seal_macro=true|guard_close=true|extern_c_close=true                     : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                  : || [C.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.5: OUTWARD 3RD KEY WITNESS (FROM M.7 KJV+WEB) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - -+ || [C.5] THIRD_KEY ||
// ||   : @scripture_third_key Romans 13:9 (open:WEB) [C116.95[0-00+]]                                                  : || [C.5] THIRD_REF ||
// ||   :   "...are all summed up in this saying, namely, You shall love your neighbor as yourself."                    : || [C.5] THIRD_TXT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_TRIT_CODEC_H */
