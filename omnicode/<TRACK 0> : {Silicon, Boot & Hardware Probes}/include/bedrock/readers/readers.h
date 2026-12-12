// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 5 Re-Entrant Readers Orchestrator (C/C++)                  | OUTER HULL     || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | Track 0 Floor 5 Readers Orchestrator (tablet/sentinels/registers 0x00..0x07) ]==============+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/readers/readers.h                  | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.track0.bedrock.readers.h                                                                | ||                 ||
// || | @group         track0.bedrock.headers                                                                           | ||                 ||
// || | @layer         Track 0 Layer 1 - Floor 5 Re-Entrant Readers Hub (Pass-1 0x07 + 5 Pass-2 0:AWAIT stubs)          | ||                 ||
// || | @archetype     bedrock_header | facade_sub_orchestrator                                                         | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.3 VER   ||
// || | @version       0.1.3-dev                                                                                        | ||                 ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | ||                 ||
// || | @interface_rev Rev 5                                                                                            | ||                 ||
// || | @created       2026-11-28                                                                                       | ||                 ||
// || | @updated       2026-12-11                                                                                       | ||                 ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | ||                 ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon ABI Schema & Pre-Seed Surface Readers (.toml + 143-col .tablet Vaults)  | ||                 ||
// || | @role          Re-Entrant Floor 5 Readers Hub (Leaf 0 tablet -> sentinels -> registers; 5 Pass-2 0:AWAIT)       | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 5 Sub-Orchestrator)                     | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | ASM + C99..C23 + C++20..23 + Rust bedrock/readers/mod.rs                             | ||                 ||
// || | @scale         O(1) re-entrant 3-bit Pass-1 limb routing (0x00..0x07) + 5 Pass-2 ON_DISK/AVAIL probes           | ||                 ||
// || | @seams         in: prelude, chassis, sentinels, scan, trit, registers, readers/{tablet,..}.h | out: bedrock.h   | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | ||                 ||
// || |                2. Zero libc headers; Leaf 0 tablet (0x04), sentinels (0x01) & registers (0x02) independent.     | ||                 ||
// || |                3. Bare #include mounts Pass-1 limbs (0x07); Pass-2 0x08..0x80 stubs stay fenced at 0:AWAIT.     | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Isaiah 34:15                                                                                   : || [KJV 0] ANCHOR  ||
// ||   :   "There shall the great owl make her nest, and lay, and hatch, and gather under her shadow..."               : ||                 ||
// ||   : @scripture_web Luke 4:36                                                                                      : || [WEB +1] LIGHT  ||
// ||   :   "Amazement came on all, and they spoke together, one with another, saying, \"What is this word?...\""       : ||                 ||
// ||   : @principle     Route sentinel, register, and fallback tablet readers across Floor 4 limbs cleanly             : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:0f890353fe9c340cefcf40b5:0626bfcd5ddae8327dfa6fb271aa274d5d53dd0260626829      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: One clean Floor 5 doorway mounting all Pass-1 readers together by default, or one    : || [M.8] HUMAN     ||
// ||   :     limb at a time during minimal ASM/C substrate probes without pulling unused parsers along.                : ||                 ||
// ||   :   For Systems Programmers & Architects: Re-entrant Floor 5 split-guard hub (Pass-1 0x07 + 5 Pass-2 probes)    : || [M.8] ENGINE    ||
// ||   :     routing tablet -> sentinels -> registers over Floors 0..3 (prelude, chassis, sentinels, scan, trit, reg). : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Re-Entrant Readers Core         | [Z:+1] OPN       || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Guard | O.2 Firewall | O.3 Pins | O.4 Bits | O.5 Coherence | O.6 OMIT | O.7 Model | O.8 Gate  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Core Once-Guard & Floor 5 Intake | Z=0 THRESHOLD ]-----------------------------------------------------+ || [O.1] GUARD     ||
#ifndef OMNICODE_TRACK0_BEDROCK_READERS_CORE_H                                                                       // | || [O.1] CORE_GRD  ||
#define OMNICODE_TRACK0_BEDROCK_READERS_CORE_H                                                                       // | || [PIN] CORE_DEF  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Bottom-Up Floors 0..3 Foundations & Pass-2 Reader Probes | Z=0 FIREWALL ]------------------------------+ || [O.2] FIREWALL  ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/chassis/chassis.h"                                                                                 // | || [O.2] CHASSIS   ||
#include "bedrock/sentinels/sentinels.h"                                                                             // | || [O.2] SENTINELS ||
#include "bedrock/scan/scan.h"                                                                                       // | || [O.2] SCAN      ||
#include "bedrock/trit/trit.h"                                                                                       // | || [O.2] TRIT      ||
#include "bedrock/registers/registers.h"                                                                             // | || [O.2] REGISTERS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.2] C_PROBES  ||
#if defined(__has_include)                                                                                           // | || [O.2] HAS_INC   ||
#if __has_include("bedrock/readers/trit.h")                                                                          // | || [O.2] TRT_CHK   ||
#define OMNI_READERS_ON_DISK_TRIT 1                                                                                  // | || [O.2] TRT_DSK1  ||
#define OMNI_READERS_TRIT_NEED_NONE 1                                                                                // | || [O.2] TRT_PRB1  ||
#include "bedrock/readers/trit.h"                                                                                    // | || [O.2] TRT_PRB2  ||
#ifdef OMNI_READERS_TRIT_NEED_NONE                                                                                   // | || [O.2] TRT_PRB3  ||
#undef OMNI_READERS_TRIT_NEED_NONE                                                                                   // | || [O.2] TRT_PRB4  ||
#endif                                                                                                               // | || [O.2] TRT_PRB5  ||
#else                                                                                                                // | || [O.2] TRT_EL    ||
#define OMNI_READERS_ON_DISK_TRIT 0                                                                                  // | || [O.2] TRT_DSK0  ||
#endif                                                                                                               // | || [O.2] TRT_EN    ||
#if defined(OMNICODE_TRACK0_BEDROCK_READERS_TRIT_H)                                                                  // | || [O.2] TRT_AV_I  ||
#define OMNI_READERS_AVAIL_TRIT 1                                                                                    // | || [O.2] TRT_AV1   ||
#else                                                                                                                // | || [O.2] TRT_AV_E  ||
#define OMNI_READERS_AVAIL_TRIT 0                                                                                    // | || [O.2] TRT_AV0   ||
#endif                                                                                                               // | || [O.2] TRT_AV_N  ||
#if __has_include("bedrock/readers/capabilities.h")                                                                  // | || [O.2] CAP_CHK   ||
#define OMNI_READERS_ON_DISK_CAPABILITIES 1                                                                          // | || [O.2] CAP_DSK1  ||
#define OMNI_READERS_CAPABILITIES_NEED_NONE 1                                                                        // | || [O.2] CAP_PRB1  ||
#include "bedrock/readers/capabilities.h"                                                                            // | || [O.2] CAP_PRB2  ||
#ifdef OMNI_READERS_CAPABILITIES_NEED_NONE                                                                           // | || [O.2] CAP_PRB3  ||
#undef OMNI_READERS_CAPABILITIES_NEED_NONE                                                                           // | || [O.2] CAP_PRB4  ||
#endif                                                                                                               // | || [O.2] CAP_PRB5  ||
#else                                                                                                                // | || [O.2] CAP_EL    ||
#define OMNI_READERS_ON_DISK_CAPABILITIES 0                                                                          // | || [O.2] CAP_DSK0  ||
#endif                                                                                                               // | || [O.2] CAP_EN    ||
#if defined(OMNICODE_TRACK0_BEDROCK_READERS_CAPABILITIES_H)                                                          // | || [O.2] CAP_AV_I  ||
#define OMNI_READERS_AVAIL_CAPABILITIES 1                                                                            // | || [O.2] CAP_AV1   ||
#else                                                                                                                // | || [O.2] CAP_AV_E  ||
#define OMNI_READERS_AVAIL_CAPABILITIES 0                                                                            // | || [O.2] CAP_AV0   ||
#endif                                                                                                               // | || [O.2] CAP_AV_N  ||
#if __has_include("bedrock/readers/landmarks.h")                                                                     // | || [O.2] LMK_CHK   ||
#define OMNI_READERS_ON_DISK_LANDMARKS 1                                                                             // | || [O.2] LMK_DSK1  ||
#define OMNI_READERS_LANDMARKS_NEED_NONE 1                                                                           // | || [O.2] LMK_PRB1  ||
#include "bedrock/readers/landmarks.h"                                                                               // | || [O.2] LMK_PRB2  ||
#ifdef OMNI_READERS_LANDMARKS_NEED_NONE                                                                              // | || [O.2] LMK_PRB3  ||
#undef OMNI_READERS_LANDMARKS_NEED_NONE                                                                              // | || [O.2] LMK_PRB4  ||
#endif                                                                                                               // | || [O.2] LMK_PRB5  ||
#else                                                                                                                // | || [O.2] LMK_EL    ||
#define OMNI_READERS_ON_DISK_LANDMARKS 0                                                                             // | || [O.2] LMK_DSK0  ||
#endif                                                                                                               // | || [O.2] LMK_EN    ||
#if defined(OMNICODE_TRACK0_BEDROCK_READERS_LANDMARKS_H)                                                             // | || [O.2] LMK_AV_I  ||
#define OMNI_READERS_AVAIL_LANDMARKS 1                                                                               // | || [O.2] LMK_AV1   ||
#else                                                                                                                // | || [O.2] LMK_AV_E  ||
#define OMNI_READERS_AVAIL_LANDMARKS 0                                                                               // | || [O.2] LMK_AV0   ||
#endif                                                                                                               // | || [O.2] LMK_AV_N  ||
#if __has_include("bedrock/readers/config.h")                                                                        // | || [O.2] CFG_CHK   ||
#define OMNI_READERS_ON_DISK_CONFIG 1                                                                                // | || [O.2] CFG_DSK1  ||
#define OMNI_READERS_CONFIG_NEED_NONE 1                                                                              // | || [O.2] CFG_PRB1  ||
#include "bedrock/readers/config.h"                                                                                  // | || [O.2] CFG_PRB2  ||
#ifdef OMNI_READERS_CONFIG_NEED_NONE                                                                                 // | || [O.2] CFG_PRB3  ||
#undef OMNI_READERS_CONFIG_NEED_NONE                                                                                 // | || [O.2] CFG_PRB4  ||
#endif                                                                                                               // | || [O.2] CFG_PRB5  ||
#else                                                                                                                // | || [O.2] CFG_EL    ||
#define OMNI_READERS_ON_DISK_CONFIG 0                                                                                // | || [O.2] CFG_DSK0  ||
#endif                                                                                                               // | || [O.2] CFG_EN    ||
#if defined(OMNICODE_TRACK0_BEDROCK_READERS_CONFIG_H)                                                                // | || [O.2] CFG_AV_I  ||
#define OMNI_READERS_AVAIL_CONFIG 1                                                                                  // | || [O.2] CFG_AV1   ||
#else                                                                                                                // | || [O.2] CFG_AV_E  ||
#define OMNI_READERS_AVAIL_CONFIG 0                                                                                  // | || [O.2] CFG_AV0   ||
#endif                                                                                                               // | || [O.2] CFG_AV_N  ||
#if __has_include("bedrock/readers/profiles.h")                                                                      // | || [O.2] PRF_CHK   ||
#define OMNI_READERS_ON_DISK_PROFILES 1                                                                              // | || [O.2] PRF_DSK1  ||
#define OMNI_READERS_PROFILES_NEED_NONE 1                                                                            // | || [O.2] PRF_PRB1  ||
#include "bedrock/readers/profiles.h"                                                                                // | || [O.2] PRF_PRB2  ||
#ifdef OMNI_READERS_PROFILES_NEED_NONE                                                                               // | || [O.2] PRF_PRB3  ||
#undef OMNI_READERS_PROFILES_NEED_NONE                                                                               // | || [O.2] PRF_PRB4  ||
#endif                                                                                                               // | || [O.2] PRF_PRB5  ||
#else                                                                                                                // | || [O.2] PRF_EL    ||
#define OMNI_READERS_ON_DISK_PROFILES 0                                                                              // | || [O.2] PRF_DSK0  ||
#endif                                                                                                               // | || [O.2] PRF_EN    ||
#if defined(OMNICODE_TRACK0_BEDROCK_READERS_PROFILES_H)                                                              // | || [O.2] PRF_AV_I  ||
#define OMNI_READERS_AVAIL_PROFILES 1                                                                                // | || [O.2] PRF_AV1   ||
#else                                                                                                                // | || [O.2] PRF_AV_E  ||
#define OMNI_READERS_AVAIL_PROFILES 0                                                                                // | || [O.2] PRF_AV0   ||
#endif                                                                                                               // | || [O.2] PRF_AV_N  ||
#else                                                                                                                // | || [O.2] NO_HINC   ||
#define OMNI_READERS_ON_DISK_TRIT 0                                                                                  // | || [O.2] TRT_D0B   ||
#define OMNI_READERS_ON_DISK_CAPABILITIES 0                                                                          // | || [O.2] CAP_D0B   ||
#define OMNI_READERS_ON_DISK_LANDMARKS 0                                                                             // | || [O.2] LMK_D0B   ||
#define OMNI_READERS_ON_DISK_CONFIG 0                                                                                // | || [O.2] CFG_D0B   ||
#define OMNI_READERS_ON_DISK_PROFILES 0                                                                              // | || [O.2] PRF_D0B   ||
#define OMNI_READERS_AVAIL_TRIT 0                                                                                    // | || [O.2] TRT_A0B   ||
#define OMNI_READERS_AVAIL_CAPABILITIES 0                                                                            // | || [O.2] CAP_A0B   ||
#define OMNI_READERS_AVAIL_LANDMARKS 0                                                                               // | || [O.2] LMK_A0B   ||
#define OMNI_READERS_AVAIL_CONFIG 0                                                                                  // | || [O.2] CFG_A0B   ||
#define OMNI_READERS_AVAIL_PROFILES 0                                                                                // | || [O.2] PRF_A0B   ||
#endif                                                                                                               // | || [O.2] END_HINC  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] END_PRB   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: Floor 5 Stage Revision & Submodule Count Pins (Locked Once) | Z=0 PINS ]-------------------------------+ || [O.3] PINS      ||
/** @brief Track 0 Floor 5 readers orchestrator interface revision pinned to Rev 5. */                               // | || [O.3] DOC_REV   ||
#ifndef OMNI_READERS_INTERFACE_REV                                                                                   // | || [O.3] CHK_REV   ||
#define OMNI_READERS_INTERFACE_REV OMNI_U_CONST(5)                                                                   // | || [O.3] SET_REV   ||
#endif /* OMNI_READERS_INTERFACE_REV */                                                                              // | || [O.3] END_REV   ||
/** @brief Active Pass-1 Floor 5 reader limbs routed by `readers.h` (`3`; Pass-2 reserves 5). */                     // | || [O.3] DOC_CNT   ||
#ifndef OMNI_READERS_SUBMODULE_COUNT                                                                                 // | || [O.3] CHK_CNT   ||
#define OMNI_READERS_SUBMODULE_COUNT OMNI_U_CONST(3)                                                                 // | || [O.3] SET_CNT   ||
#endif /* OMNI_READERS_SUBMODULE_COUNT */                                                                            // | || [O.3] END_CNT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: Orthogonal 3-Bit Pass-1 Bits (0x00..0x07; Pass-2 Reserves 0x08..0x80) | Z=0 STAGE BITS ]---------------+ || [O.4] BITS      ||
/** @brief Stage bit 0 (0x01): Dual sentinels reader (`readers/sentinels.h`). */                                     // | || [O.4] DOC_BS    ||
#define OMNI_READERS_BIT_SENTINELS OMNI_U_CONST(0x01)                                                                // | || [O.4] BIT_SENT  ||
/** @brief Stage bit 1 (0x02): Dual registers reader (`readers/registers.h`). */                                     // | || [O.4] DOC_BR    ||
#define OMNI_READERS_BIT_REGISTERS OMNI_U_CONST(0x02)                                                                // | || [O.4] BIT_REG   ||
/** @brief Stage bit 2 (0x04): Leaf 0 Stage-0 TOML/.tablet pre-seed reader (`readers/tablet.h`). */                  // | || [O.4] DOC_BT    ||
#define OMNI_READERS_BIT_TABLET OMNI_U_CONST(0x04)                                                                   // | || [O.4] BIT_TAB   ||
/** @brief Empty Floor 5 readers mask (0x00). */                                                                     // | || [O.4] DOC_M0    ||
#define OMNI_READERS_MASK_NONE OMNI_U_CONST(0x00)                                                                    // | || [O.4] MSK_NONE  ||
/** @brief Sentinels-only Floor 5 limb mask (0x01). */                                                               // | || [O.4] DOC_M1    ||
#define OMNI_READERS_MASK_SENTINELS OMNI_U_CONST(0x01)                                                               // | || [O.4] MSK_SENT  ||
/** @brief Registers-only Floor 5 limb mask (0x02). */                                                               // | || [O.4] DOC_M2    ||
#define OMNI_READERS_MASK_REGISTERS OMNI_U_CONST(0x02)                                                               // | || [O.4] MSK_REG   ||
/** @brief Leaf 0 tablet-only Floor 5 limb mask (0x04). */                                                           // | || [O.4] DOC_M4    ||
#define OMNI_READERS_MASK_TABLET OMNI_U_CONST(0x04)                                                                  // | || [O.4] MSK_TAB   ||
/** @brief Full Pass-1 Floor 5 readers mask (`tablet|sentinels|registers` = 0x07). */                                // | || [O.4] DOC_ALL   ||
#define OMNI_READERS_MASK_ALL OMNI_U_CONST(0x07)                                                                     // | || [O.4] MSK_ALL   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.5: Independent 3-Bit Limb Coherence Predicate (0x00..0x07) | Z=0 COHERENCE ]------------------------------+ || [O.5] COHERENCE ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_OP ||
extern "C" {                                                                                                         // | || [C++] BATON_OPN ||
#endif                                                                                                               // | || [C++] END_OPN   ||
/// @brief Returns true iff Floor 5 Pass-1 readers mask uses only valid 3-limb bits (`0x00..0x07`).                  // | || [O.5] DOC_COH1  ||
/// @param[in] mask Candidate Floor 5 readers bitmask (`0x00..0x07`).                                                // | || [O.5] DOC_COH2  ||
/// @return True iff mask belongs to `{0x00..0x07}` (8 of 8 independent limbs).                                      // | || [O.5] DOC_COH3  ||
OMNI_NODISCARD static inline bool omni_readers_mask_is_coherent(unsigned int mask) OMNI_NOEXCEPT {                   // | || [O.5] COH_FN    ||
  return (mask & ~(unsigned int)OMNI_READERS_MASK_ALL) == 0U;                                                        // | || [O.5] COH_CHK   ||
}                                                                                                                    // | || [O.5] COH_END   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_CLS ||
}                                                                                                                    // | || [C++] EXTERN_CL ||
#endif                                                                                                               // | || [C++] END_CLS   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
#endif /* OMNICODE_TRACK0_BEDROCK_READERS_CORE_H */                                                                  // | || [O.5] CORE_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.6: [OMITTED] Reader PODs & Trace Structs | Z=0 DEFERRED TO LIMBS ]----------------------------------------+ || [O.6] OMITTED   ||
// ||   : Leaf 0 tablet (0x04), sentinels (0x01), registers (0x02); Pass-2 reserves 0x08..0x80 (5 stubs).               : ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.7: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.7 MODEL||
// ||   : For Everyday Builders: Bare #include loads Pass-1 readers together; NEED flags selectively mount subsets.     : || [O.7] HUMAN     ||
// ||   : For Systems Programmers & Architects: Once-guarded Core closes before Block 3 so re-including readers.h with  : || [O.7] ENGINE    ||
// ||   :   OMNI_READERS_NEED_* mounts Leaf 0 tablet, sentinels, and registers cleanly on Floor 5.                      : || [O.7] ENGINE2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.8: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.8 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.8] POSTURE1  ||
// ||   : @intake_posture+ polyglot=true|extern_c=true|asm_safe=true|chambers=O.1..O.8|omit=O.6                         : || [O.8] POSTURE2  ||
// ||   : Once-guarded Core settled; yielding to re-entrant Block 3 Limb Router (0x00..0x07; default AUTO_ALL).         : || [O.8] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Re-Entrant Floor 5 Readers Router       | [Z:+1] BODY      || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order | [B.1] Stage Selector | [B.2] Limb Includes | [B.3] 3-Bit Mask | [B.4] WHY & Contract    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Stage Selector     : Resolves OMNI_READERS_NEED_* overrides or defaults to AUTO_ALL.         | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Limb Inclusion     : Includes readers/{tablet,sentinels,registers}.h independently.          | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Live Bitmask Calc  : Computes 0x00..0x07 OMNI_READERS_ACTIVE_MASK across re-inclusions.      | || [B.0] ITEM_3    ||
// || |  For Everyday Builders: Routes optional single-reader or full-house Floor 5 loads cleanly without cycles.       | || [B.0] HUMAN     ||
// || |  For Systems Programmers: Pure facade_umbrella macro router over Floor 5 limbs (ASM + C99..23 + C++20..23).     | || [B.0] SYSTEMS   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.1: [Square] Stage Selector Resolution (Default ALL on Bare #include) | Z=0 SELECTOR ]---------------------+ || [B.1] SELECTOR  ||
#ifdef OMNI_READERS_STAGE_EXPLICIT                                                                                   // | || [B.1] CLR_EXP_C ||
#undef OMNI_READERS_STAGE_EXPLICIT                                                                                   // | || [B.1] CLR_EXP   ||
#endif                                                                                                               // | || [B.1] E_CLR_E   ||
#ifdef OMNI_READERS_AUTO_ALL                                                                                         // | || [B.1] CLR_AUT_C ||
#undef OMNI_READERS_AUTO_ALL                                                                                         // | || [B.1] CLR_AUTO  ||
#endif                                                                                                               // | || [B.1] E_CLR_A   ||
#ifdef OMNI_READERS_NEED_NONE                                                                                        // | || [B.1] CHK_NONE  ||
#define OMNI_READERS_STAGE_EXPLICIT 1                                                                                // | || [B.1] HIT_NONE  ||
#endif                                                                                                               // | || [B.1] END_NONE  ||
#ifdef OMNI_READERS_NEED_ALL                                                                                         // | || [B.1] CHK_ALL   ||
#define OMNI_READERS_STAGE_EXPLICIT 1                                                                                // | || [B.1] HIT_ALL   ||
#endif                                                                                                               // | || [B.1] END_ALL   ||
#ifdef OMNI_READERS_NEED_SENTINELS                                                                                   // | || [B.1] CHK_SNT   ||
#define OMNI_READERS_STAGE_EXPLICIT 1                                                                                // | || [B.1] HIT_SNT   ||
#endif                                                                                                               // | || [B.1] END_SNT   ||
#ifdef OMNI_READERS_NEED_REGISTERS                                                                                   // | || [B.1] CHK_REG   ||
#define OMNI_READERS_STAGE_EXPLICIT 1                                                                                // | || [B.1] HIT_REG   ||
#endif                                                                                                               // | || [B.1] END_REG   ||
#ifdef OMNI_READERS_NEED_TABLET                                                                                      // | || [B.1] CHK_TAB   ||
#define OMNI_READERS_STAGE_EXPLICIT 1                                                                                // | || [B.1] HIT_TAB   ||
#endif                                                                                                               // | || [B.1] END_TAB   ||
#ifndef OMNI_READERS_STAGE_EXPLICIT                                                                                  // | || [B.1] CHK_EXP   ||
#define OMNI_READERS_AUTO_ALL 1                                                                                      // | || [B.1] SET_AUTO  ||
#endif                                                                                                               // | || [B.1] END_AUTO  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: <Triangle> Independent Floor 5 Limb Inclusion (tablet / sentinels / registers) | Z=0 ROUTER ]----------+ || [B.2] INCLUDE   ||
#if defined(OMNI_READERS_AUTO_ALL) || defined(OMNI_READERS_NEED_ALL)                                                 // | || [B.2] ALL_LIMB  ||
#include "bedrock/readers/tablet.h"                                                                                  // | || [B.2] INC_TAB   ||
#include "bedrock/readers/sentinels.h"                                                                               // | || [B.2] INC_SNT   ||
#include "bedrock/readers/registers.h"                                                                               // | || [B.2] INC_REG   ||
#else                                                                                                                // | || [B.2] PARTIAL   ||
#if defined(OMNI_READERS_NEED_TABLET)                                                                                // | || [B.2] SW_TAB    ||
#include "bedrock/readers/tablet.h"                                                                                  // | || [B.2] P_TAB     ||
#endif                                                                                                               // | || [B.2] E_TAB     ||
#if defined(OMNI_READERS_NEED_SENTINELS)                                                                             // | || [B.2] SW_SNT    ||
#include "bedrock/readers/sentinels.h"                                                                               // | || [B.2] P_SNT     ||
#endif                                                                                                               // | || [B.2] E_SNT     ||
#if defined(OMNI_READERS_NEED_REGISTERS)                                                                             // | || [B.2] SW_REG    ||
#include "bedrock/readers/registers.h"                                                                               // | || [B.2] P_REG     ||
#endif                                                                                                               // | || [B.2] E_REG     ||
#endif                                                                                                               // | || [B.2] END_INC   ||
#ifdef OMNI_READERS_STAGE_EXPLICIT                                                                                   // | || [B.2] CLN_EXP_C ||
#undef OMNI_READERS_STAGE_EXPLICIT                                                                                   // | || [B.2] CLN_EXP   ||
#endif                                                                                                               // | || [B.2] E_CLN_E   ||
#ifdef OMNI_READERS_AUTO_ALL                                                                                         // | || [B.2] CLN_AUT_C ||
#undef OMNI_READERS_AUTO_ALL                                                                                         // | || [B.2] CLN_AUTO  ||
#endif                                                                                                               // | || [B.2] E_CLN_A   ||
#ifdef OMNI_READERS_NEED_NONE                                                                                        // | || [B.2] CLN_NON_C ||
#undef OMNI_READERS_NEED_NONE                                                                                        // | || [B.2] CLN_NONE  ||
#endif                                                                                                               // | || [B.2] E_CLN_N   ||
#ifdef OMNI_READERS_NEED_ALL                                                                                         // | || [B.2] CLN_ALL_C ||
#undef OMNI_READERS_NEED_ALL                                                                                         // | || [B.2] CLN_ALL   ||
#endif                                                                                                               // | || [B.2] E_CLN_L   ||
#ifdef OMNI_READERS_NEED_SENTINELS                                                                                   // | || [B.2] CLN_SNT_C ||
#undef OMNI_READERS_NEED_SENTINELS                                                                                   // | || [B.2] CLN_SNT   ||
#endif                                                                                                               // | || [B.2] E_CLN_S   ||
#ifdef OMNI_READERS_NEED_REGISTERS                                                                                   // | || [B.2] CLN_REG_C ||
#undef OMNI_READERS_NEED_REGISTERS                                                                                   // | || [B.2] CLN_REG   ||
#endif                                                                                                               // | || [B.2] E_CLN_R   ||
#ifdef OMNI_READERS_NEED_TABLET                                                                                      // | || [B.2] CLN_TAB_C ||
#undef OMNI_READERS_NEED_TABLET                                                                                      // | || [B.2] CLN_TAB   ||
#endif                                                                                                               // | || [B.2] E_CLN_T   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.3: {Circle} Recomputed Live Limb Presence Flags & 0x00..0x07 Active Mask | Z=0 STATE ]--------------------+ || [B.3] BITMASK   ||
#ifdef OMNI_READERS_HAS_SENTINELS                                                                                    // | || [B.3] CHK_HS    ||
#undef OMNI_READERS_HAS_SENTINELS                                                                                    // | || [B.3] CLR_HS    ||
#endif                                                                                                               // | || [B.3] END_UHS   ||
#ifdef OMNICODE_TRACK0_BEDROCK_READERS_SENTINELS_H                                                                   // | || [B.3] IF_SNT    ||
#define OMNI_READERS_HAS_SENTINELS OMNI_READERS_BIT_SENTINELS                                                        // | || [B.3] ON_HS     ||
#else                                                                                                                // | || [B.3] EL_SNT    ||
#define OMNI_READERS_HAS_SENTINELS OMNI_U_CONST(0)                                                                   // | || [B.3] OFF_HS    ||
#endif                                                                                                               // | || [B.3] END_HS    ||
#ifdef OMNI_READERS_HAS_REGISTERS                                                                                    // | || [B.3] CHK_HR    ||
#undef OMNI_READERS_HAS_REGISTERS                                                                                    // | || [B.3] CLR_HR    ||
#endif                                                                                                               // | || [B.3] END_UHR   ||
#ifdef OMNICODE_TRACK0_BEDROCK_READERS_REGISTERS_H                                                                   // | || [B.3] IF_REG    ||
#define OMNI_READERS_HAS_REGISTERS OMNI_READERS_BIT_REGISTERS                                                        // | || [B.3] ON_HR     ||
#else                                                                                                                // | || [B.3] EL_REG    ||
#define OMNI_READERS_HAS_REGISTERS OMNI_U_CONST(0)                                                                   // | || [B.3] OFF_HR    ||
#endif                                                                                                               // | || [B.3] END_HR    ||
#ifdef OMNI_READERS_HAS_TABLET                                                                                       // | || [B.3] CHK_HT    ||
#undef OMNI_READERS_HAS_TABLET                                                                                       // | || [B.3] CLR_HT    ||
#endif                                                                                                               // | || [B.3] END_UHT   ||
#ifdef OMNICODE_TRACK0_BEDROCK_READERS_TABLET_H                                                                      // | || [B.3] IF_TAB    ||
#define OMNI_READERS_HAS_TABLET OMNI_READERS_BIT_TABLET                                                              // | || [B.3] ON_HT     ||
#else                                                                                                                // | || [B.3] EL_TAB    ||
#define OMNI_READERS_HAS_TABLET OMNI_U_CONST(0)                                                                      // | || [B.3] OFF_HT    ||
#endif                                                                                                               // | || [B.3] END_HT    ||
#ifdef OMNI_READERS_ACTIVE_LO                                                                                        // | || [B.3] CHK_LO    ||
#undef OMNI_READERS_ACTIVE_LO                                                                                        // | || [B.3] CLR_LO    ||
#endif                                                                                                               // | || [B.3] END_ULO   ||
#ifdef OMNI_READERS_ACTIVE_MASK                                                                                      // | || [B.3] CHK_AM    ||
#undef OMNI_READERS_ACTIVE_MASK                                                                                      // | || [B.3] CLR_AM    ||
#endif                                                                                                               // | || [B.3] END_UAM   ||
/** @brief Partial union of Floor 5 sentinel & register limbs ahead of Leaf 0 bit. */                                // | || [B.3] DOC_LO    ||
#define OMNI_READERS_ACTIVE_LO (OMNI_READERS_HAS_SENTINELS | OMNI_READERS_HAS_REGISTERS)                             // | || [B.3] SET_LO    ||
/** @brief Bitwise union of mounted Floor 5 reader limbs (`0x00..0x07`). */                                          // | || [B.3] DOC_AM    ||
#define OMNI_READERS_ACTIVE_MASK (OMNI_READERS_ACTIVE_LO | OMNI_READERS_HAS_TABLET)                                  // | || [B.3] SET_AM    ||
#ifdef OMNI_READERS_MASK_OK                                                                                          // | || [B.3] CHK_MOK   ||
#undef OMNI_READERS_MASK_OK                                                                                          // | || [B.3] CLR_MOK   ||
#endif                                                                                                               // | || [B.3] END_UMOK  ||
/** @brief Evaluates true when `OMNI_READERS_ACTIVE_MASK` spans valid Floor 5 limbs. */                              // | || [B.3] DOC_MOK   ||
#define OMNI_READERS_MASK_OK() omni_readers_mask_is_coherent((unsigned int)OMNI_READERS_ACTIVE_MASK)                 // | || [B.3] SET_MOK   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.4: {Circle} Dual-Audience Body WHY & @body_contract Handshake | Z=-1 SANCTUARY ]--------------------------+ || [B.4] WHY_BODY  ||
// ||   : For Everyday Builders: Routes single-reader, pre-seed tablet, or full Floor 5 headers without cycles.         : || [B.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Re-entrant 3-limb C99..C++23/ASM hub exposing independent 0x01..0x04.   : || [B.4] ENGINE    ||
// ||   : @body_contract archetype=facade_umbrella|subsystems=4|zero_heap=true|omni_null=true|no_leak=true              : || [B.4] CONTRACT  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [A.0..A.4] Readers Hub Pins, Limb Audit & Triad Gate           | OUTER HULL       || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static Pins | [A.2] Re-Entrant Audit | [A.3] Triad Gate | [A.4] Contract      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & AUDIT HANDSHAKE (AUDIT --> CLOSING) | Z=0 BENCH ]-------------------------------------------+ || [A.0] INDEX     ||
// || | - [A.1] [VERIFY] Static Mask & Rev Pins    : OMNI_STATIC_ASSERT locks Rev 5 and 0x01|0x02|0x04 == 0x07.         | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Non-Destructive Audit   : Per-limb macros + composite omni_readers_self_audit once 0x07.     | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Catch/Throw/Tripwire    : OMNI_TRIPWIRE & omni_readers_orch_triad_gate.                      | || [A.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
extern "C" {                                                                                                         // | || [C++] LINKAGE   ||
#endif                                                                                                               // | || [C++] END_IF    ||
// || +---[ A.1: [VERIFY] Once-Guarded ABI & 3-Limb Mask Compile-Time Pins | Z=0 STATIC PINS ]--------------------------+ || [A.1] PINS      ||
#ifndef OMNICODE_TRACK0_BEDROCK_READERS_STATIC_PINS_DONE                                                             // | || [A.1] GRD_PIN   ||
#define OMNICODE_TRACK0_BEDROCK_READERS_STATIC_PINS_DONE 1                                                           // | || [A.1] SET_PIN   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_REV_A ||
    OMNI_READERS_INTERFACE_REV == OMNI_U_CONST(5),                                                                   // | || [A.1] PIN_REV_B ||
    readers_orch_rev5_pin,                                                                                           // | || [A.1] PIN_REV_U ||
    "readers.h ABI revision must remain pinned to Rev 5");                                                           // | || [A.1] PIN_REV_C ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_MSK_A ||
    (OMNI_READERS_BIT_SENTINELS | OMNI_READERS_BIT_REGISTERS | OMNI_READERS_BIT_TABLET) ==                           // | || [A.1] PIN_MSK_B1||
        OMNI_READERS_MASK_ALL && OMNI_READERS_MASK_ALL == OMNI_U_CONST(0x07),                                        // | || [A.1] PIN_MSK_B2||
    readers_orch_mask_pin,                                                                                           // | || [A.1] PIN_MSK_U ||
    "Floor 5 Pass-1 readers limb bits must span 0x07 cleanly");                                                      // | || [A.1] PIN_MSK_D ||
#endif /* OMNICODE_TRACK0_BEDROCK_READERS_STATIC_PINS_DONE */                                                        // | || [A.1] END_PIN   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Re-Entrant Per-Limb Self-Audit Helpers & Composite Gate | Z=0 RUNTIME PROBE ]---------------+ || [A.2] AUDIT     ||
#ifdef OMNI_READERS_AUDIT_SENTINELS                                                                                  // | || [A.2] CLR_AS    ||
#undef OMNI_READERS_AUDIT_SENTINELS                                                                                  // | || [A.2] UN_AS     ||
#endif                                                                                                               // | || [A.2] END_UAS   ||
#ifdef OMNICODE_TRACK0_BEDROCK_READERS_SENTINELS_H                                                                   // | || [A.2] IF_AS     ||
#define OMNI_READERS_AUDIT_SENTINELS() omni_sentinels_reader_self_audit()                                            // | || [A.2] AS_ON     ||
#else                                                                                                                // | || [A.2] EL_AS     ||
#define OMNI_READERS_AUDIT_SENTINELS() true                                                                          // | || [A.2] AS_OFF    ||
#endif                                                                                                               // | || [A.2] END_AS    ||
#ifdef OMNI_READERS_AUDIT_REGISTERS                                                                                  // | || [A.2] CLR_AR    ||
#undef OMNI_READERS_AUDIT_REGISTERS                                                                                  // | || [A.2] UN_AR     ||
#endif                                                                                                               // | || [A.2] END_UAR   ||
#ifdef OMNICODE_TRACK0_BEDROCK_READERS_REGISTERS_H                                                                   // | || [A.2] IF_AR     ||
#define OMNI_READERS_AUDIT_REGISTERS() omni_registers_reader_self_audit()                                            // | || [A.2] AR_ON     ||
#else                                                                                                                // | || [A.2] EL_AR     ||
#define OMNI_READERS_AUDIT_REGISTERS() true                                                                          // | || [A.2] AR_OFF    ||
#endif                                                                                                               // | || [A.2] END_AR    ||
#ifdef OMNI_READERS_AUDIT_TABLET                                                                                     // | || [A.2] CLR_AT    ||
#undef OMNI_READERS_AUDIT_TABLET                                                                                     // | || [A.2] UN_AT     ||
#endif                                                                                                               // | || [A.2] END_UAT   ||
#ifdef OMNICODE_TRACK0_BEDROCK_READERS_TABLET_H                                                                      // | || [A.2] IF_AT     ||
#define OMNI_READERS_AUDIT_TABLET() omni_tablet_reader_self_audit()                                                  // | || [A.2] AT_ON     ||
#else                                                                                                                // | || [A.2] EL_AT     ||
#define OMNI_READERS_AUDIT_TABLET() true                                                                             // | || [A.2] AT_OFF    ||
#endif                                                                                                               // | || [A.2] END_AT    ||
#ifdef OMNI_RDR_AUDIT_LO                                                                                             // | || [A.2] CLR_ALO   ||
#undef OMNI_RDR_AUDIT_LO                                                                                             // | || [A.2] UN_ALO    ||
#endif                                                                                                               // | || [A.2] END_UALO  ||
#ifdef OMNI_RDR_AUDIT_LIMBS                                                                                          // | || [A.2] CLR_ALMB  ||
#undef OMNI_RDR_AUDIT_LIMBS                                                                                          // | || [A.2] UN_ALMB   ||
#endif                                                                                                               // | || [A.2] END_UALM  ||
#ifdef OMNI_READERS_AUDIT_ACTIVE                                                                                     // | || [A.2] CLR_ACV   ||
#undef OMNI_READERS_AUDIT_ACTIVE                                                                                     // | || [A.2] UN_ACV    ||
#endif                                                                                                               // | || [A.2] END_UACV  ||
/** @brief Partial sentinel + register limb audit helper cleanly under 94 columns. */                                // | || [A.2] DOC_ALO   ||
#define OMNI_RDR_AUDIT_LO() (OMNI_READERS_AUDIT_SENTINELS() && OMNI_READERS_AUDIT_REGISTERS())                       // | || [A.2] ALO_OK    ||
/** @brief Evaluates active Floor 5 reader limb self-audits without mask check. */                                   // | || [A.2] DOC_ALMB  ||
#define OMNI_RDR_AUDIT_LIMBS() (OMNI_READERS_AUDIT_TABLET() && OMNI_RDR_AUDIT_LO())                                  // | || [A.2] ALMB_OK   ||
/** @brief Composite live coherence + active Floor 5 limb self-audit probe for `readers.h`. */                       // | || [A.2] DOC_ACV   ||
#define OMNI_READERS_AUDIT_ACTIVE() (OMNI_READERS_MASK_OK() && OMNI_RDR_AUDIT_LIMBS())                               // | || [A.2] ACT_OK    ||
#ifdef OMNICODE_TRACK0_BEDROCK_READERS_SENTINELS_H                                                                   // | || [A.2] IF_FSNT   ||
#ifdef OMNICODE_TRACK0_BEDROCK_READERS_REGISTERS_H                                                                   // | || [A.2] IF_FREG   ||
#ifdef OMNICODE_TRACK0_BEDROCK_READERS_TABLET_H                                                                      // | || [A.2] IF_FTAB   ||
#ifndef OMNICODE_TRACK0_BEDROCK_READERS_SELF_AUDIT_DONE                                                              // | || [A.2] GRD_SA    ||
#define OMNICODE_TRACK0_BEDROCK_READERS_SELF_AUDIT_DONE 1                                                            // | || [A.2] SET_SA    ||
/// @brief Verify `0x07` 3-limb mount and run all three Floor 5 reader self-audits cleanly.                          // | || [A.2] DOC_SA1   ||
/// @return True when tablet, sentinels & registers reader self-audits pass cleanly.                                 // | || [A.2] DOC_SA2   ||
OMNI_NODISCARD static inline bool omni_readers_self_audit(void) OMNI_NOEXCEPT {                                      // | || [A.2] FN_SA     ||
  return OMNI_READERS_MASK_OK() &&                                                                                   // | || [A.2] SA_RET1   ||
         ((unsigned int)OMNI_READERS_ACTIVE_MASK == (unsigned int)OMNI_READERS_MASK_ALL) &&                          // | || [A.2] SA_RET2   ||
         omni_tablet_reader_self_audit() && omni_sentinels_reader_self_audit() &&                                    // | || [A.2] SA_RET3A  ||
         omni_registers_reader_self_audit();                                                                         // | || [A.2] SA_RET3B  ||
}                                                                                                                    // | || [A.2] END_SA    ||
#endif /* OMNICODE_TRACK0_BEDROCK_READERS_SELF_AUDIT_DONE */                                                         // | || [A.2] END_GSA   ||
#endif /* OMNICODE_TRACK0_BEDROCK_READERS_TABLET_H */                                                                // | || [A.2] END_FTAB  ||
#endif /* OMNICODE_TRACK0_BEDROCK_READERS_REGISTERS_H */                                                             // | || [A.2] END_FREG  ||
#endif /* OMNICODE_TRACK0_BEDROCK_READERS_SENTINELS_H */                                                             // | || [A.2] END_FSNT  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Floor 5 Catch / Throw / Tripwire Interlocks | AUDIT --> CLOSING ]------------------------------+ || [A.3] TRIAD     ||
// ||   + - [ Signal Triad & DAR Cell (+1/0/-1/NULL) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] TRIAD    ||
// ||   : Catch: mask==0x07 (+1) | Await: partial {0..6} (0) | Throw: >0x07 bits (-1) | Tripwire: Rev/Halt (-2)         : || [A.3] SIGNALS   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
#ifndef OMNICODE_TRACK0_BEDROCK_READERS_ORCH_TRIAD_DONE                                                              // | || [A.3] TRD_GRD   ||
#define OMNICODE_TRACK0_BEDROCK_READERS_ORCH_TRIAD_DONE 1                                                            // | || [A.3] TRD_SET   ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_READERS_INTERFACE_REV == OMNI_U_CONST(5)) &&                                                               // | || [A.3] WIRE_2    ||
        (OMNI_READERS_MASK_ALL == OMNI_U_CONST(0x07)),                                                               // | || [A.3] WIRE_2B   ||
    readers_orchestrator_rev5_wire,                                                                                  // | || [A.3] WIRE_3    ||
    "Tripwire: Floor 5 readers.h hub must preserve Rev 5 and full 0x07 Pass-1 mask"                                  // | || [A.3] WIRE_4    ||
);                                                                                                                   // | || [A.3] WIRE_5    ||
/// @brief Gate staged Floor 5 bitmask cleanly via Catch / Throw / Tripwire.                                         // | || [A.3] DOC_TG1   ||
/// @return +1 (0x07 sealed), 0 (partial stage), -1 (unknown bits), or -2 (rev pin trap).                            // | || [A.3] DOC_TG2   ||
OMNI_NODISCARD static inline int omni_readers_orch_triad_gate(unsigned int mask) OMNI_NOEXCEPT {                     // | || [A.3] FN_TG     ||
  OMNI_TRIPWIRE_GATE(OMNI_READERS_INTERFACE_REV == OMNI_U_CONST(5), -2);                                             // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(!omni_readers_mask_is_coherent(mask), -1);                                                           // | || [A.3] TG_THROW  ||
  return OMNI_CATCH_OR(mask == (unsigned int)OMNI_READERS_MASK_ALL, 1, 0);                                           // | || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] END_TG    ||
#endif /* OMNICODE_TRACK0_BEDROCK_READERS_ORCH_TRIAD_DONE */                                                         // | || [A.3] END_TRD   ||
#ifdef OMNI_READERS_ALL_MOUNTED                                                                                      // | || [A.3] CLR_ALL   ||
#undef OMNI_READERS_ALL_MOUNTED                                                                                      // | || [A.3] UN_ALL    ||
#endif                                                                                                               // | || [A.3] END_UALL  ||
/** @brief True when all 3 Pass-1 Floor 5 reader limbs (`0x07`) are active cleanly. */                               // | || [A.3] DOC_MNT   ||
#define OMNI_READERS_ALL_MOUNTED() (OMNI_READERS_ACTIVE_MASK == OMNI_READERS_MASK_ALL)                               // | || [A.3] DEF_MNT   ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_CL ||
}                                                                                                                    // | || [C++] END_LNK   ||
#endif                                                                                                               // | || [C++] END_CL    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] END_ASM     ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] Dual WHY & @audit_contract Handshake | Z=0 EMERGENCE ]----------------------------------------+ || [A.4] EMERGE    ||
// ||   : For Everyday Builders: Confirms each staged re-include keeps loaded readers valid until 0x07 seals all 3.     : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Locks Rev 5, limb coherence, leaf self-audits & composite hub gate.     : || [A.4] ENGINE    ||
// ||   : @audit_contract archetype=facade_orchestrator|verify=static_asserts|validate=self_audit|static_asserts=3      : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                              : || [A.4] CONTRACT2 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & 3RD KEY | AUDIT --> CLOSING | Readers Hub Close        | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Closing Index | [C.1] Seal & T4 Switch | [C.2] [OMIT] Guard Pop | [C.3] WHY | [C.4] 3rd Key    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Form-Aware Output Map (C.0 -> C.1..C.4) | Z=0 BENCH ]----------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] Hub Identity Seal & Quad T4 Switch : OMNI_READERS_HEADER_ID & dynamic OMNICODE_TRACK0_BEDROCK_READERS_H.| || [C.0] ITEM_1    ||
// || | - [C.2] [OMIT] Deliberately Re-Entrant EOF : No outer guard pop so limb re-includes compose cleanly.            | || [C.0] ITEM_2    ||
// || | - [C.3] Dual WHY & @closing_contract       : Readable sign-off & zero Block 1..4 leakage.                       | || [C.0] ITEM_3    ||
// || | - [C.4] Outward 3rd Key                    : Seals re-entrant Floor 5 readers hub cleanly.                      | || [C.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: Header Identity Seal, Quad-State T4 Switch & Completion Flag | Z=0 PORT ]------------------------------+ || [C.1] PORT      ||
#ifndef OMNI_READERS_HEADER_ID                                                                                       // | || [C.1] CHK_HID   ||
/** @brief Canonical Track 0 Floor 5 readers hub identity seal matching Block 1 @id. */                              // | || [C.1] DOC_HID   ||
#define OMNI_READERS_HEADER_ID "omnicode.track0.bedrock.readers.h"                                                   // | || [C.1] SEAL_ID   ||
#endif /* OMNI_READERS_HEADER_ID */                                                                                  // | || [C.1] END_HID   ||
#ifdef OMNI_READERS_SEALED                                                                                           // | || [C.1] CHK_SL    ||
#undef OMNI_READERS_SEALED                                                                                           // | || [C.1] CLR_SL    ||
#endif                                                                                                               // | || [C.1] END_USL   ||
#ifdef OMNICODE_TRACK0_BEDROCK_READERS_SENTINELS_H                                                                   // | || [C.1] IF_SNT    ||
#ifdef OMNICODE_TRACK0_BEDROCK_READERS_REGISTERS_H                                                                   // | || [C.1] IF_REG    ||
#ifdef OMNICODE_TRACK0_BEDROCK_READERS_TABLET_H                                                                      // | || [C.1] IF_TAB    ||
#ifndef OMNICODE_TRACK0_BEDROCK_READERS_H                                                                            // | || [C.1] IF_GRD    ||
/** @brief Defined automatically once all 3 Pass-1 Floor 5 limbs complete 0x07 cleanly. */                           // | || [C.1] DOC_GRD   ||
#define OMNICODE_TRACK0_BEDROCK_READERS_H 1                                                                          // | || [C.1] SET_GRD   ||
#endif /* OMNICODE_TRACK0_BEDROCK_READERS_H */                                                                       // | || [C.1] E_GRD     ||
/** @brief Set to `1` once all 3 Pass-1 Floor 5 reader limbs are mounted (`0x07`), else `0`. */                      // | || [C.1] DOC_SL1   ||
#define OMNI_READERS_SEALED OMNI_U_CONST(1)                                                                          // | || [C.1] SL_ON     ||
#else                                                                                                                // | || [C.1] EL_TAB    ||
/** @brief Remains `0` during partial limb inclusions (`0x00..0x06`). */                                             // | || [C.1] DOC_SL0C  ||
#define OMNI_READERS_SEALED OMNI_U_CONST(0)                                                                          // | || [C.1] SL_OFFC   ||
#endif /* OMNICODE_TRACK0_BEDROCK_READERS_TABLET_H */                                                                // | || [C.1] END_TAB   ||
#else                                                                                                                // | || [C.1] EL_REG    ||
/** @brief Remains `0` during partial limb inclusions (`0x00..0x06`). */                                             // | || [C.1] DOC_SL0A  ||
#define OMNI_READERS_SEALED OMNI_U_CONST(0)                                                                          // | || [C.1] SL_OFFA   ||
#endif /* OMNICODE_TRACK0_BEDROCK_READERS_REGISTERS_H */                                                             // | || [C.1] END_REG   ||
#else                                                                                                                // | || [C.1] EL_SNT    ||
/** @brief Remains `0` during partial limb inclusions (`0x00..0x06`). */                                             // | || [C.1] DOC_SL0B  ||
#define OMNI_READERS_SEALED OMNI_U_CONST(0)                                                                          // | || [C.1] SL_OFFB   ||
#endif /* OMNICODE_TRACK0_BEDROCK_READERS_SENTINELS_H */                                                             // | || [C.1] END_SNT   ||
// || | - proceed  : +1:PROCEED   ( Mask 0x07 sealed: tablet+sentinels+registers loaded & readers_self_audit ok )       | || [C.1] POS_1     ||
// || | - await    : 0:AWAIT      ( Coherent partial mask {0x00..0x06} or 5 Pass-2 stubs staged ahead of next NEED )    | || [C.1] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Out-of-range mask bits, W^X shebang, or TOML/tablet parity mismatch trapped )       | || [C.1] POS_3     ||
// || | - halt     : NULL:HALT    ( Static rev drift or self-audit fault locks Floor 5 readers pipeline )               | || [C.1] POS_4     ||
// || | - batons   : bedrock/bedrock.h | readers/{tablet,sentinels,registers}.h | readers/mod.rs                        | || [C.1] CONSUMERS ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: [OMIT] Re-Entrant Sub-Orchestrator Keeps EOF Unwrapped | Z=0 CLOSURE ]---------------------------------+ || [C.2] REENTRANT ||
// || | Intentionally omits outer guard closure so callers may mount 0x00..0x07 selectively on re-include.              | || [C.2] NOTE      ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.3: Dual-Audience Closing WHY & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - --+ || [C.3] WHY_SEAL  ||
// ||   : For Everyday Builders: Keeps Floor 5 easy to load whole while allowing selective tablet/sentinel/reg probes.  : || [C.3] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Re-entrant 3-limb hub exposes OMNI_READERS_ACTIVE_MASK & SEALED.         : || [C.3] ENGINE    ||
// ||   : @closing_contract archetype=c_header|seal_macro=true|guard_close=false|extern_c_close=false                   : || [C.3] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                  : || [C.3] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.4: OUTWARD 3RD KEY WITNESS (FROM M.7 ISAIAH 34:15 + LUKE 4:36) | Z=-1 SANCTUARY ] - - - - - - - - - - --+ || [C.4] THIRD_KEY ||
// ||   : @scripture_third_key Isaiah 54:12 (open:WEB) [C77.28[-0--0]]                                                  : || [C.5] THIRD_REF ||
// ||   :   "I will make your pinnacles of rubies, and your gates of sparkling jewels, and all your walls of"           : || [C.5] THIRD_TX1 ||
// ||   :   "precious stones."                                                                                          : || [C.5] THIRD_TX2 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// +======================================================================================================================+===================+
