// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Polyglot Split-Guard Orchestrator & Chassis Probe             | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/bedrock.h                          | || [M.1] FILE      ||
// || | @id            omnicode.track0.bedrock.orchestrator.h                                                           | || [M.2] IDENTITY  ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Modular Split-Guard C/C++/ASM Bedrock Orchestrator                             | || [M.2] LAYER     ||
// || | @archetype     orchestrator_header | split_guard_reentrant_dispatcher                                           | || [M.2] KIND      ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-06                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [Z:0] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation                                                   | || [M.4] SYSTEM    ||
// || | @role          Demand-Driven Polyglot Routing, Chassis Self-Config & C/C++/Rust/Go/ASM ABI                      | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Silicon-Cell Split-Guard ABI)                                 | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | C99..C23 + C++20..23 + Rust #[repr(C)] + Go CGO + GAS/NASM Freestanding              | || [M.5] CHASSIS   ||
// || | @scale         O(1) compile-time limb bitmask dispatch + exact 12-byte host chassis probe                       | || [M.5] SCALE     ||
// || | @seams         peers: bedrock/omni/bedrock/bedrock.{omni,tape}, lib.rs | out: {sentinels,scan,trit,registers}   | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | || [M.6] INVAR 1   ||
// || |                2. Zero <stdio.h>, <stdlib.h>, or <string.h>; ALLOC_ZERO_HEAP; 7-bit printable ASCII.            | || [M.6] INVAR 2   ||
// || |                3. Split-Guard Law: core types & chassis probe once-guarded; OMNI_BEDROCK_NEED_* re-entrant.     | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Ephesians 4:16                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "From whom the whole body fitly joined together and compacted by that which every joint supplieth..."       : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Exodus 25:40                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "See that you make them after their pattern, which has been shown to you on the mountain."                  : || [Z:-1] LIGHT    ||
// ||   : @principle     Modular body limbs join strictly on demand after the host pattern                              : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:416f53d272d3e53f032d261e:e378a297cae27c8d7fc6d870bad337f5fc07219690b8cdbf      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Imagine a smart workshop breaker box that detects what power tools and screen        : || [M.8] HUMAN     ||
// ||   :     size you brought (80 rescue, 100 compact, 121 room, or 143-col Sovereign desktop) and powers on           : || [M.8] HUMAN     ||
// ||   :     only the modules you ask for without pulling in bulky clutter.                                            : || [M.8] HUMAN     ||
// ||   :   For Systems Programmers & Architects: Once-guarded ABI hub (C99..C23, C++20..23, Rust #[repr(C)],           : || [M.8] ENGINE    ||
// ||   :     Go CGO, GAS __ASSEMBLER__) paired with an unguarded Split-Guard OMNI_BEDROCK_NEED_* dispatcher.           : || [M.8] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Polyglot Split-Guard & Chassis                     || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Guard | O.2 Firewall | O.3 Ladder & Chassis | O.4 Probe & Coherence | O.5 Model | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Threshold Declarations, Once-Guard & Assembly Constant Bridge | Z=0 MACHINE SURFACE ]------------------+ || [O.1] Z=0 BOX   ||
// || | Core types and chassis macros guard once; Block 3 re-enters on every #include for demand routing.               | || [O.1] INTENT    ||
#ifndef OMNICODE_TRACK0_BEDROCK_H                                                                                    // | || [O.1] GUARD     ||
#define OMNICODE_TRACK0_BEDROCK_H                                                                                    // | || [O.1] DEFINE    ||
/** @brief Track 0 Bedrock header contract revision pinned to Rev 5. */                                              // | || [O.1] DOC_REV   ||
#define OMNI_BEDROCK_INTERFACE_REV OMNI_U_CONST(5)                                                                   // | || [O.1] REV5_PIN  ||
/** @brief Track 0 ABI semantic major version shared with Rust, Go, and Assembly. */                                 // | || [O.1] DOC_MAJ   ||
#define OMNI_BEDROCK_ABI_MAJOR OMNI_U_CONST(0)                                                                       // | || [O.1] ABI_MAJ   ||
/** @brief Track 0 ABI semantic minor version shared with Rust, Go, and Assembly. */                                 // | || [O.1] DOC_MIN   ||
#define OMNI_BEDROCK_ABI_MINOR OMNI_U_CONST(1)                                                                       // | || [O.1] ABI_MIN   ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.1] C_ONLY    ||
/** @brief Canonical movement-resilient Track 0 orchestrator header identifier. */                                   // | || [O.1] DOC_ID    ||
#define OMNI_BEDROCK_HEADER_ID "omnicode.track0.bedrock.orchestrator.h"                                              // | || [O.1] HDR_ID    ||
#endif                                                                                                               // | || [O.1] END_C     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Intake Dependencies, Zero-Libc Firewall & Pass-2 Probes | Z=0 FIREWALL ]-------------------------------+ || [O.2] Z=0 BOX   ||
// || | Tier 1: Strictly Floor 0 prelude.h + Floor 1 chassis.h (zero libc/heap); Tier 2: NONE.                          | || [O.2] FIREWALL  ||
// || | Includes sit cleanly outside !__ASSEMBLER__ so .S ASM ingests ISA/OS/chassis pins cleanly.                      | || [O.2] ASM_SAFE  ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] INC_PRE   ||
#include "bedrock/chassis/chassis.h"                                                                                 // | || [O.2] INC_CHS   ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.2] C_GUARD   ||
#if defined(__has_include)                                                                                           // | || [O.2] PROBE_IF  ||
#define OMNI_HAS_INCLUDE_SUPPORTED 1                                                                                 // | || [O.2] HAS_INC_1 ||
#if __has_include("bedrock/capabilities/capabilities.h")                                                             // | || [O.2] CAP_CHECK ||
/** @brief Non-zero when Pass-2 capabilities.h path exists on disk (may be 0-byte 0:AWAIT). */                       // | || [O.2] DOC_CAPD  ||
#define OMNI_BEDROCK_ON_DISK_CAPABILITIES 1                                                                          // | || [O.2] CAP_DISK1 ||
#define OMNI_CAPABILITIES_NEED_NONE 1                                                                                // | || [O.2] CAP_PRB1  ||
#include "bedrock/capabilities/capabilities.h"                                                                       // | || [O.2] CAP_PRB2  ||
#ifdef OMNI_CAPABILITIES_NEED_NONE                                                                                   // | || [O.2] CAP_PRB3  ||
#undef OMNI_CAPABILITIES_NEED_NONE                                                                                   // | || [O.2] CAP_PRB4  ||
#endif                                                                                                               // | || [O.2] CAP_PRB5  ||
#else                                                                                                                // | || [O.2] CAP_ELSE  ||
#define OMNI_BEDROCK_ON_DISK_CAPABILITIES 0                                                                          // | || [O.2] CAP_DISK0 ||
#endif                                                                                                               // | || [O.2] CAP_END   ||
#if defined(OMNICODE_TRACK0_BEDROCK_CAPABILITIES_CORE_H)                                                             // | || [O.2] CAP_AV_C  ||
/** @brief Non-zero only when Pass-2 capabilities.h is populated beyond 0-byte 0:AWAIT. */                           // | || [O.2] DOC_CAP   ||
#define OMNI_BEDROCK_AVAIL_CAPABILITIES 1                                                                            // | || [O.2] CAP_AVAIL ||
#elif defined(OMNICODE_TRACK0_BEDROCK_CAPABILITIES_H)                                                                // | || [O.2] CAP_AV_H  ||
#define OMNI_BEDROCK_AVAIL_CAPABILITIES 1                                                                            // | || [O.2] CAP_AV2   ||
#else                                                                                                                // | || [O.2] CAP_AV_EL ||
#define OMNI_BEDROCK_AVAIL_CAPABILITIES 0                                                                            // | || [O.2] CAP_NONE  ||
#endif                                                                                                               // | || [O.2] CAP_AV_EN ||
#if __has_include("bedrock/landmarks/landmarks.h")                                                                   // | || [O.2] LMK_CHECK ||
/** @brief Non-zero when Pass-2 landmarks.h path exists on disk (may be 0-byte 0:AWAIT). */                          // | || [O.2] DOC_LMKD  ||
#define OMNI_BEDROCK_ON_DISK_LANDMARKS 1                                                                             // | || [O.2] LMK_DISK1 ||
#define OMNI_LANDMARKS_NEED_NONE 1                                                                                   // | || [O.2] LMK_PRB1  ||
#include "bedrock/landmarks/landmarks.h"                                                                             // | || [O.2] LMK_PRB2  ||
#ifdef OMNI_LANDMARKS_NEED_NONE                                                                                      // | || [O.2] LMK_PRB3  ||
#undef OMNI_LANDMARKS_NEED_NONE                                                                                      // | || [O.2] LMK_PRB4  ||
#endif                                                                                                               // | || [O.2] LMK_PRB5  ||
#else                                                                                                                // | || [O.2] LMK_ELSE  ||
#define OMNI_BEDROCK_ON_DISK_LANDMARKS 0                                                                             // | || [O.2] LMK_DISK0 ||
#endif                                                                                                               // | || [O.2] LMK_END   ||
#if defined(OMNICODE_TRACK0_BEDROCK_LANDMARKS_CORE_H)                                                                // | || [O.2] LMK_AV_C  ||
/** @brief Non-zero only when Pass-2 landmarks.h is populated beyond 0-byte 0:AWAIT. */                              // | || [O.2] DOC_LMK   ||
#define OMNI_BEDROCK_AVAIL_LANDMARKS 1                                                                               // | || [O.2] LMK_AVAIL ||
#elif defined(OMNICODE_TRACK0_BEDROCK_LANDMARKS_H)                                                                   // | || [O.2] LMK_AV_H  ||
#define OMNI_BEDROCK_AVAIL_LANDMARKS 1                                                                               // | || [O.2] LMK_AV2   ||
#else                                                                                                                // | || [O.2] LMK_AV_EL ||
#define OMNI_BEDROCK_AVAIL_LANDMARKS 0                                                                               // | || [O.2] LMK_NONE  ||
#endif                                                                                                               // | || [O.2] LMK_AV_EN ||
#else                                                                                                                // | || [O.2] PROBE_ELS ||
#define OMNI_HAS_INCLUDE_SUPPORTED 0                                                                                 // | || [O.2] HAS_INC_0 ||
#define OMNI_BEDROCK_ON_DISK_CAPABILITIES 0                                                                          // | || [O.2] CAP_DSK02 ||
#define OMNI_BEDROCK_ON_DISK_LANDMARKS 0                                                                             // | || [O.2] LMK_DSK02 ||
#define OMNI_BEDROCK_AVAIL_CAPABILITIES 0                                                                            // | || [O.2] CAP_NONE2 ||
#define OMNI_BEDROCK_AVAIL_LANDMARKS 0                                                                               // | || [O.2] LMK_NONE2 ||
#endif                                                                                                               // | || [O.2] PROBE_END ||
#ifdef __cplusplus                                                                                                   // | || [O.2] CPP_OPEN  ||
extern "C" {                                                                                                         // | || [O.2] EXTERN_C  ||
#endif                                                                                                               // | || [O.2] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] END_C     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Polyglot Ladder, Host Chassis Detection & Limb Bitmasks | Z=0 BOUNDS ]---------------------------------+ || [O.3] Z=0 BOX   ||
// || | Integer ISA, platform, view-width & limb bitmask pins work verbatim in C, C++, Rust, Go CGO, and .S ASM.        | || [O.3] POLYGLOT  ||
/** @brief Limb bit 0: Tryte5 control & trap sentinels (0xF3..0xFF). */                                              // | || [O.3] DOC_B0    ||
#define OMNI_BEDROCK_BIT_SENTINELS       (OMNI_U_CONST(1) << 0)                                                      // | || [O.3] BIT_0     ||
/** @brief Limb bit 1: Zero-heap ASCII slice, radix decoders & vault collider. */                                    // | || [O.3] DOC_B1    ||
#define OMNI_BEDROCK_BIT_SCAN            (OMNI_U_CONST(1) << 1)                                                      // | || [O.3] BIT_1     ||
/** @brief Limb bit 2: Balanced ternary silicon cells, pack codecs & arithmetic. */                                  // | || [O.3] DOC_B2T   ||
#define OMNI_BEDROCK_BIT_TRIT            (OMNI_U_CONST(1) << 2)                                                      // | || [O.3] BIT_2     ||
/** @brief Limb bit 3: 27 signed tribble registers & 208-byte RegBank ABI. */                                        // | || [O.3] DOC_B3R   ||
#define OMNI_BEDROCK_BIT_REGISTERS       (OMNI_U_CONST(1) << 3)                                                      // | || [O.3] BIT_3     ||
/** @brief Limb bit 4: Dual TOML + Sovereign Tablet sentinel table reader. */                                        // | || [O.3] DOC_B4S   ||
#define OMNI_BEDROCK_BIT_SENTINEL_READER (OMNI_U_CONST(1) << 4)                                                      // | || [O.3] BIT_4     ||
/** @brief Limb bit 5: Dual TOML + Sovereign Tablet register table reader. */                                        // | || [O.3] DOC_B5R   ||
#define OMNI_BEDROCK_BIT_REG_READER      (OMNI_U_CONST(1) << 5)                                                      // | || [O.3] BIT_5     ||
/** @brief Limb bit 6: Optional Leg 0 Pass 2 hardware body capability probes. */                                     // | || [O.3] DOC_B6    ||
#define OMNI_BEDROCK_BIT_CAPABILITIES    (OMNI_U_CONST(1) << 6)                                                      // | || [O.3] BIT_6     ||
/** @brief Limb bit 7: Optional Leg 0 Pass 2 landmark registry probes. */                                            // | || [O.3] DOC_B7    ||
#define OMNI_BEDROCK_BIT_LANDMARKS       (OMNI_U_CONST(1) << 7)                                                      // | || [O.3] BIT_7     ||
/** @brief Option B bundle mask covering both Pass-1 dual-format readers (0x30). */                                  // | || [O.3] DOC_MRD   ||
#define OMNI_BEDROCK_MASK_READERS        OMNI_U_CONST(0x30)                                                          // | || [O.3] MSK_READ  ||
/** @brief Complete Pass-1 6-limb closure bitmask (0x3F). */                                                         // | || [O.3] DOC_MP1   ||
#define OMNI_BEDROCK_MASK_PASS1          OMNI_U_CONST(0x3F)                                                          // | || [O.3] MSK_PASS1 ||
/** @brief Full 8-bit Track 0 limb bitmask envelope (0xFF). */                                                       // | || [O.3] DOC_MALL  ||
#define OMNI_BEDROCK_MASK_ALL            OMNI_U_CONST(0xFF)                                                          // | || [O.3] MSK_ALL   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: Polyglot ABI Types, Self-Configuring Chassis Probe & Coherence | Z=0 SURFACE ]-------------------------+ || [O.4] Z=0 BOX   ||
// || | ChassisProbe (chassis.h) & transitive limb coherence helper shared across C99..23, C++20..23 & Rust.            | || [O.4] ABI_POD   ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4] C_COHER   ||
/* Split-Guard note: stays once-guarded here so Block 3 re-entry never redefines inline symbols. */                  // | || [O.4] SPLIT_NT  ||
/// @brief Verifies transitive Bedrock DAG invariants for any computed limb bitmask.                                 // | || [O.4] DOC_FN3A  ||
/// @note Everyday: Prevents high-level readers from starting without lower scanners.                                // | || [O.4] DOC_FN3B  ||
/// @note Systems: Checks downward prerequisites against OMNI_BEDROCK_BIT_* mask.                                    // | || [O.4] DOC_FN3C  ||
/// @param[in] mask Bitmask assembled by OMNI_BEDROCK_ACTIVE_MASK across #include stages.                            // | || [O.4] DOC_FN3P  ||
/// @return true when all active bits pass downward DAG bounds, false on error.                                      // | || [O.4] DOC_FN3R  ||
OMNI_NODISCARD static inline bool omni_bedrock_mask_is_coherent(unsigned mask) OMNI_NOEXCEPT {                       // | || [O.4] FN_COHER  ||
  if ((mask & OMNI_BEDROCK_BIT_SCAN) != 0U && (mask & OMNI_BEDROCK_BIT_SENTINELS) == 0U) {                           // | || [O.4] CHK_SCAN  ||
    return false;                                                                                                    // | || [O.4] FAIL_1    ||
  }                                                                                                                  // | || [O.4] END_SCAN  ||
  if ((mask & OMNI_BEDROCK_BIT_TRIT) != 0U && (mask & OMNI_BEDROCK_BIT_SENTINELS) == 0U) {                           // | || [O.4] CHK_TRIT  ||
    return false;                                                                                                    // | || [O.4] FAIL_1T   ||
  }                                                                                                                  // | || [O.4] END_TRIT  ||
  if ((mask & OMNI_BEDROCK_BIT_REGISTERS) != 0U) {                                                                   // | || [O.4] IF_REG    ||
    const unsigned need = OMNI_BEDROCK_BIT_SENTINELS | OMNI_BEDROCK_BIT_TRIT;                                        // | || [O.4] NEED_RG   ||
    if ((mask & need) != need) {                                                                                     // | || [O.4] CHK_REG   ||
      return false;                                                                                                  // | || [O.4] FAIL_2    ||
    }                                                                                                                // | || [O.4] END_CK2   ||
  }                                                                                                                  // | || [O.4] END_REG   ||
  if ((mask & OMNI_BEDROCK_BIT_SENTINEL_READER) != 0U) {                                                             // | || [O.4] IF_SRDR   ||
    const unsigned need = OMNI_BEDROCK_BIT_SENTINELS | OMNI_BEDROCK_BIT_SCAN;                                        // | || [O.4] NEED_S    ||
    if ((mask & need) != need) {                                                                                     // | || [O.4] CHK_SRDR  ||
      return false;                                                                                                  // | || [O.4] FAIL_3    ||
    }                                                                                                                // | || [O.4] END_CHK3  ||
  }                                                                                                                  // | || [O.4] END_SRDR  ||
  if ((mask & OMNI_BEDROCK_BIT_REG_READER) != 0U) {                                                                  // | || [O.4] IF_RRDR   ||
    const unsigned need = OMNI_BEDROCK_BIT_SENTINELS | OMNI_BEDROCK_BIT_SCAN |                                       // | || [O.4] NEED_R1   ||
        OMNI_BEDROCK_BIT_TRIT | OMNI_BEDROCK_BIT_REGISTERS;                                                          // | || [O.4] NEED_R2   ||
    if ((mask & need) != need) {                                                                                     // | || [O.4] CHK_RRDR  ||
      return false;                                                                                                  // | || [O.4] FAIL_4    ||
    }                                                                                                                // | || [O.4] END_CHK4  ||
  }                                                                                                                  // | || [O.4] END_RRDR  ||
  return true;                                                                                                       // | || [O.4] RET_OK    ||
}                                                                                                                    // | || [O.4] END_FN3   ||
#ifdef __cplusplus                                                                                                   // | || [O.4] CLOSE_CXX ||
}                                                                                                                    // | || [O.4] CLOSE_EXT ||
#endif                                                                                                               // | || [O.4] END_CXX   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4] END_C     ||
#endif /* OMNICODE_TRACK0_BEDROCK_H */                                                                               // | || [O.4] END_GUARD ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Pulling all headers blindly once caused an old collision in `kernel.h/trit.h`.         : || [O.5] HUMAN     ||
// ||   :   This Split-Guard doorway also sizes views (80 rescue, 100 compact, 121 room, 143 Sovereign desktop).        : || [O.5] HUMAN     ||
// ||   : For Systems Programmers & Architects: Guarding core definitions once while leaving Block 3 unguarded          : || [O.5] ENGINE    ||
// ||   :   allows selective NEED_* accumulation while exposing C99..C23/C++20..23/Rust/Go/ASM-safe chassis ABI.        : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.6] PROMISE1  ||
// ||   : @intake_posture polyglot=true|extern_c=true|asm_safe=true                                                     : || [O.6] PROMISE2  ||
// ||   : Once-guarded core ABI, silicon bounds & 12B chassis probe settled cleanly; yielding to re-entrant Block 3.    : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Re-Entrant Dispatcher                                      || [Z:+1] BODY     ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart | Z=0 HEAD ]------------------------------------------------------------------------+ || [B.0] Z=0 BOX   ||
// || | Route [B.1] Aggregate Need -> [B.2] Downward DAG Closure -> [B.3] Bottom-Up Leaf Routing                        | || [B.0] FLOW      ||
// || | Re-entrant dispatcher runs OUTSIDE include guard & extern C; leaves hold their own guards.                      | || [B.0] REENTRY   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] Aggregate Limb Demand Expansion | Z=0 COGS ]--------------------------------------------------+ || [B.1] Z=0 BOX   ||
// || | Expand OMNI_BEDROCK_NEED_ALL and OMNI_BEDROCK_NEED_READERS before downward transitive DAG closure.              | || [B.1] ROLE      ||
#if defined(OMNI_BEDROCK_NEED_ALL) && (OMNI_BEDROCK_NEED_ALL)                                                        // | || [B.1] ALL_IF    ||
#ifndef OMNI_BEDROCK_NEED_READERS                                                                                    // | || [B.1] NEED_RDRS ||
#define OMNI_BEDROCK_NEED_READERS 1                                                                                  // | || [B.1] SET_RDRS  ||
#endif                                                                                                               // | || [B.1] END_RDRS  ||
#ifndef OMNI_BEDROCK_NEED_TRIT                                                                                       // | || [B.1] NEED_TRT  ||
#define OMNI_BEDROCK_NEED_TRIT 1                                                                                     // | || [B.1] SET_TRT   ||
#endif                                                                                                               // | || [B.1] END_TRT   ||
#ifndef OMNI_BEDROCK_NEED_CAPABILITIES                                                                               // | || [B.1] NEED_CAP  ||
#define OMNI_BEDROCK_NEED_CAPABILITIES 1                                                                             // | || [B.1] SET_CAP   ||
#endif                                                                                                               // | || [B.1] END_CAP   ||
#ifndef OMNI_BEDROCK_NEED_LANDMARKS                                                                                  // | || [B.1] NEED_LND  ||
#define OMNI_BEDROCK_NEED_LANDMARKS 1                                                                                // | || [B.1] SET_LND   ||
#endif                                                                                                               // | || [B.1] END_LND   ||
#endif                                                                                                               // | || [B.1] ALL_END   ||
#if defined(OMNI_BEDROCK_NEED_READERS) && (OMNI_BEDROCK_NEED_READERS)                                                // | || [B.1] RDRS_IF   ||
#ifndef OMNI_BEDROCK_NEED_SENTINEL_READER                                                                            // | || [B.1] NEED_SR   ||
#define OMNI_BEDROCK_NEED_SENTINEL_READER 1                                                                          // | || [B.1] SET_SR    ||
#endif                                                                                                               // | || [B.1] END_SR    ||
#ifndef OMNI_BEDROCK_NEED_REG_READER                                                                                 // | || [B.1] NEED_RR   ||
#define OMNI_BEDROCK_NEED_REG_READER 1                                                                               // | || [B.1] SET_RR    ||
#endif                                                                                                               // | || [B.1] END_RR    ||
#ifndef OMNI_BEDROCK_NEED_TABLET_READER                                                                              // | || [B.1] NEED_TR   ||
#define OMNI_BEDROCK_NEED_TABLET_READER 1                                                                            // | || [B.1] SET_TR    ||
#endif                                                                                                               // | || [B.1] END_TR    ||
#endif                                                                                                               // | || [B.1] RDRS_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: <Triangle> Transitive Downward DAG Closure | Z=0 COGS ]------------------------------------------------+ || [B.2] Z=0 BOX   ||
// || | Propagate downward requirements across Bedrock DAG layers (readers -> registers/scan -> trit -> sentinels).     | || [B.2] DAG_RULE  ||
#if defined(OMNI_BEDROCK_NEED_SENTINEL_READER) && (OMNI_BEDROCK_NEED_SENTINEL_READER)                                // | || [B.2] SR_IF     ||
#ifndef OMNI_BEDROCK_NEED_SENTINELS                                                                                  // | || [B.2] SR_SENT   ||
#define OMNI_BEDROCK_NEED_SENTINELS 1                                                                                // | || [B.2] SET_S1    ||
#endif                                                                                                               // | || [B.2] END_S1    ||
#ifndef OMNI_BEDROCK_NEED_SCAN                                                                                       // | || [B.2] SR_SCAN   ||
#define OMNI_BEDROCK_NEED_SCAN 1                                                                                     // | || [B.2] SET_SC1   ||
#endif                                                                                                               // | || [B.2] END_SC1   ||
#endif                                                                                                               // | || [B.2] SR_END    ||
#if defined(OMNI_BEDROCK_NEED_REG_READER) && (OMNI_BEDROCK_NEED_REG_READER)                                          // | || [B.2] RR_IF     ||
#ifndef OMNI_BEDROCK_NEED_REGISTERS                                                                                  // | || [B.2] RR_REG    ||
#define OMNI_BEDROCK_NEED_REGISTERS 1                                                                                // | || [B.2] SET_REG   ||
#endif                                                                                                               // | || [B.2] END_REG   ||
#ifndef OMNI_BEDROCK_NEED_SCAN                                                                                       // | || [B.2] RR_SCAN   ||
#define OMNI_BEDROCK_NEED_SCAN 1                                                                                     // | || [B.2] SET_SC2   ||
#endif                                                                                                               // | || [B.2] END_SC2   ||
#endif                                                                                                               // | || [B.2] RR_END    ||
#if defined(OMNI_BEDROCK_NEED_TABLET_READER) && (OMNI_BEDROCK_NEED_TABLET_READER)                                    // | || [B.2] TR_IF     ||
#ifndef OMNI_BEDROCK_NEED_SCAN                                                                                       // | || [B.2] TR_SCAN   ||
#define OMNI_BEDROCK_NEED_SCAN 1                                                                                     // | || [B.2] SET_SC3   ||
#endif                                                                                                               // | || [B.2] END_SC3   ||
#endif                                                                                                               // | || [B.2] TR_END    ||
#if defined(OMNI_BEDROCK_NEED_REGISTERS) && (OMNI_BEDROCK_NEED_REGISTERS)                                            // | || [B.2] REG_IF    ||
#ifndef OMNI_BEDROCK_NEED_TRIT                                                                                       // | || [B.2] REG_TRIT  ||
#define OMNI_BEDROCK_NEED_TRIT 1                                                                                     // | || [B.2] SET_T1    ||
#endif                                                                                                               // | || [B.2] END_T1    ||
#ifndef OMNI_BEDROCK_NEED_SENTINELS                                                                                  // | || [B.2] REG_SENT  ||
#define OMNI_BEDROCK_NEED_SENTINELS 1                                                                                // | || [B.2] SET_S2    ||
#endif                                                                                                               // | || [B.2] END_S2    ||
#endif                                                                                                               // | || [B.2] REG_END   ||
#if defined(OMNI_BEDROCK_NEED_TRIT) && (OMNI_BEDROCK_NEED_TRIT)                                                      // | || [B.2] TRIT_IF   ||
#ifndef OMNI_BEDROCK_NEED_SENTINELS                                                                                  // | || [B.2] TRT_SENT  ||
#define OMNI_BEDROCK_NEED_SENTINELS 1                                                                                // | || [B.2] SET_ST    ||
#endif                                                                                                               // | || [B.2] END_ST    ||
#endif                                                                                                               // | || [B.2] TRIT_END  ||
#if defined(OMNI_BEDROCK_NEED_SCAN) && (OMNI_BEDROCK_NEED_SCAN)                                                      // | || [B.2] SCAN_IF   ||
#ifndef OMNI_BEDROCK_NEED_SENTINELS                                                                                  // | || [B.2] SC_SENT   ||
#define OMNI_BEDROCK_NEED_SENTINELS 1                                                                                // | || [B.2] SET_S3    ||
#endif                                                                                                               // | || [B.2] END_S3    ||
#endif                                                                                                               // | || [B.2] SCAN_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||                                                                                                                     || [B.3] OPEN      ||
// || +---[ B.3: {Circle} Bottom-Up Leaf Header Routing | Z=0 COGS ]----------------------------------------------------+ || [B.3] Z=0 BOX   ||
// || | Include leaves bottom-up; sentinels.h, scan.h, trit.h & registers.h feed .S ASM while readers stay guarded.     | || [B.3] ROUTE_ASM ||
#if defined(OMNI_BEDROCK_NEED_SENTINELS) && (OMNI_BEDROCK_NEED_SENTINELS)                                            // | || [B.3] NEED_S    ||
#include "bedrock/sentinels/sentinels.h"                                                                             // | || [B.3] INC_SENT  ||
#endif                                                                                                               // | || [B.3] END_S     ||
#if defined(OMNI_BEDROCK_NEED_SCAN) && (OMNI_BEDROCK_NEED_SCAN)                                                      // | || [B.3] NEED_SC   ||
#include "bedrock/scan/scan.h"                                                                                       // | || [B.3] INC_SCAN  ||
#endif                                                                                                               // | || [B.3] END_SC    ||
#if defined(OMNI_BEDROCK_NEED_TRIT) && (OMNI_BEDROCK_NEED_TRIT)                                                      // | || [B.3] NEED_TR   ||
#ifndef OMNI_TRIT_NEED_ALL                                                                                           // | || [B.3] TRT_ALL_I ||
#define OMNI_TRIT_NEED_ALL 1                                                                                         // | || [B.3] TRT_ALL_D ||
#endif                                                                                                               // | || [B.3] TRT_ALL_E ||
#include "bedrock/trit/trit.h"                                                                                       // | || [B.3] INC_TRIT  ||
#endif                                                                                                               // | || [B.3] END_TR    ||
#if defined(OMNI_BEDROCK_NEED_REGISTERS) && (OMNI_BEDROCK_NEED_REGISTERS)                                            // | || [B.3] NEED_REG  ||
#include "bedrock/registers/registers.h"                                                                             // | || [B.3] INC_REG   ||
#endif                                                                                                               // | || [B.3] END_REG   ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.3] NOASM_2   ||
#if defined(OMNI_BEDROCK_NEED_SENTINEL_READER) && (OMNI_BEDROCK_NEED_SENTINEL_READER)                                // | || [B.3] NEED_SR   ||
#include "bedrock/readers/sentinels.h"                                                                               // | || [B.3] INC_SR    ||
#endif                                                                                                               // | || [B.3] END_SR    ||
#if defined(OMNI_BEDROCK_NEED_REG_READER) && (OMNI_BEDROCK_NEED_REG_READER)                                          // | || [B.3] NEED_RR   ||
#include "bedrock/readers/registers.h"                                                                               // | || [B.3] INC_RR    ||
#endif                                                                                                               // | || [B.3] END_RR    ||
#if defined(OMNI_BEDROCK_NEED_TABLET_READER) && (OMNI_BEDROCK_NEED_TABLET_READER)                                    // | || [B.3] NEED_TR   ||
#include "bedrock/readers/tablet.h"                                                                                  // | || [B.3] INC_TR    ||
#endif                                                                                                               // | || [B.3] END_TR    ||
#if defined(OMNI_BEDROCK_NEED_CAPABILITIES) && (OMNI_BEDROCK_NEED_CAPABILITIES)                                      // | || [B.3] NEED_CAP  ||
#if OMNI_BEDROCK_AVAIL_CAPABILITIES                                                                                  // | || [B.3] AVAIL_CP  ||
#include "bedrock/capabilities/capabilities.h"                                                                       // | || [B.3] INC_CAP   ||
#endif                                                                                                               // | || [B.3] END_ACP   ||
#endif                                                                                                               // | || [B.3] END_CAP   ||
#if defined(OMNI_BEDROCK_NEED_LANDMARKS) && (OMNI_BEDROCK_NEED_LANDMARKS)                                            // | || [B.3] NEED_LND  ||
#if OMNI_BEDROCK_AVAIL_LANDMARKS                                                                                     // | || [B.3] AVAIL_LN  ||
#include "bedrock/landmarks/landmarks.h"                                                                             // | || [B.3] INC_LND   ||
#endif                                                                                                               // | || [B.3] END_ALN   ||
#endif                                                                                                               // | || [B.3] END_LND   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] NOASM_E2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||                                                                                                                     || [Z:-1] OPEN     ||
// ||   + - [ WHY: Dual-Audience Dispatcher Rationale | Z=-1 SANCTUARY ] -----------------------------------------------+ || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Request only the parts you need instead of pulling every header at once.               : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Keeping Block 3 unguarded outside extern C supports additive            : || [Z:-1] ENGINE   ||
// ||   :   demand accumulation across C/C++/Rust/Go FFI while letting .S ASM assemble clean scan constants.            : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [Z:-1] GATE     ||
// ||   + - [ Contract & Block 4 Handoff | Z=-1 SANCTUARY ] ------------------------------------------------------------+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=3|no_leak=true|zero_heap=true                                 : || [Z:-1] PROMISE  ||
// ||   : BODY --> AUDIT routes leaf limbs cleanly without hosted libc or Block 4/5 leaks.                              : || [Z:-1] READY    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | Static ABI Pins, Re-Entrant Mask & Signal Triad               | [Z:+1] OUTER HULL || [Z:+1] QA BENCH ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX, SIGNAL TRIAD & AUDIT --> CLOSING GATE | T4 INTERLOCK ]---------------------------------------+ || [A.0] Z=0 INDEX ||
// || | WHY Everyday: Built-in circuit checks confirm the parts match before anything downstream runs.                  | || [A.0] EVERYDAY  ||
// || | WHY Systems: Separates Verification (static ABI), Validation (re-entrant mask & preflight), and T4 Triad.       | || [A.0] SYSTEMS   ||
// || | [A.1] Static ABI Pins | [A.2] Re-Entrant Active Mask & Preflight | [A.3] Catch/Throw/Tripwire & T4 Interlock    | || [A.0] MAP       ||
// || | @audit_contract archetype=c_header_orchestrator|verify=static_asserts|validate=preflight_mask                   | || [A.0] CONTRACT  ||
// || | @audit_contract+ static_asserts=7|self_audit=true|signal_triad=true|t4_tripwires=true                           | || [A.0] CONTRACT+ ||
// || | @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true                                               | || [A.0] CONTRACT2 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: Verification - Compile-Time Bitmask, Silicon Cell & Probe ABI Pins | Z=0 VERIFY ]----------------------+ || [A.1] Z=0 VER   ||
// || | Once-guarded compile-time proofs lock 0xFF bits, Rev 5, 12B probe, 143+1 Vault, 9-line slabs & 64B SRAM.        | || [A.1] NOTE      ||
#ifndef OMNICODE_TRACK0_BEDROCK_AUDIT_ONCE                                                                           // | || [A.1] ONCE_IFN  ||
#define OMNICODE_TRACK0_BEDROCK_AUDIT_ONCE OMNI_U_CONST(1)                                                           // | || [A.1] ONCE_DEF  ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.1] C_GUARD   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] ASSERT_1A ||
    ((OMNI_BEDROCK_BIT_SENTINELS | OMNI_BEDROCK_BIT_SCAN | OMNI_BEDROCK_BIT_TRIT |                                   // | || [A.1] ASSERT_1B ||
      OMNI_BEDROCK_BIT_REGISTERS | OMNI_BEDROCK_BIT_SENTINEL_READER |                                                // | || [A.1] ASSERT_1C ||
      OMNI_BEDROCK_BIT_REG_READER | OMNI_BEDROCK_BIT_CAPABILITIES |                                                  // | || [A.1] ASSERT_1D ||
      OMNI_BEDROCK_BIT_LANDMARKS) == 0xFFU) &&                                                                       // | || [A.1] ASSERT_1E ||
        (OMNI_BEDROCK_MASK_READERS ==                                                                                // | || [A.1] ASSERT_1EA||
         (OMNI_BEDROCK_BIT_SENTINEL_READER | OMNI_BEDROCK_BIT_REG_READER)),                                          // | || [A.1] ASSERT_1EB||
    bedrock_bitmask_contiguous_8_bits,                                                                               // | || [A.1] ASSERT_1F ||
    "Bedrock active limb bitmask must form 8 distinct orthogonal bits (0xFF)"                                        // | || [A.1] ASSERT_1G ||
);                                                                                                                   // | || [A.1] ASSERT_1H ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] ASSERT_2A ||
    OMNI_BEDROCK_INTERFACE_REV == 5U,                                                                                // | || [A.1] ASSERT_2B ||
    bedrock_rev5_pinned,                                                                                             // | || [A.1] ASSERT_2C ||
    "Track 0 Bedrock orchestrator must declare Rev 5 alignment"                                                      // | || [A.1] ASSERT_2D ||
);                                                                                                                   // | || [A.1] ASSERT_2E ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] ASSERT_3A ||
    sizeof(omnicode_chassis_probe_t) == 12U,                                                                         // | || [A.1] ASSERT_3B ||
    bedrock_chassis_probe_12b,                                                                                       // | || [A.1] ASSERT_3C ||
    "omnicode_chassis_probe_t must stay exact 12 bytes across C/C++/Rust/Go/ASM"                                     // | || [A.1] ASSERT_3D ||
);                                                                                                                   // | || [A.1] ASSERT_3E ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] ASSERT_4A ||
    (OMNI_VIEW_COLS_CONTENT == 121U) && (OMNI_VIEW_COLS_SOVEREIGN == 143U) &&                                        // | || [A.1] ASSERT_4B ||
    (OMNI_VAULT_RECORD_BYTES == 144U),                                                                               // | || [A.1] ASSERT_4C ||
    bedrock_option_a_143_144b_geometry,                                                                              // | || [A.1] ASSERT_4D ||
    "Option A must lock 121-col content room, 143-col Vault, and 144-byte record width"                              // | || [A.1] ASSERT_4E ||
);                                                                                                                   // | || [A.1] ASSERT_4F ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] ASSERT_5A ||
    ((OMNI_VAULT_SLAB_CACHELINES * OMNI_CACHELINE_BYTES_MIN) == OMNI_VAULT_SLAB_BYTES_MIN) &&                        // | || [A.1] ASSERT_5B ||
    ((OMNI_VAULT_SLAB_CACHELINES * OMNI_CACHELINE_BYTES) == OMNI_VAULT_SLAB_BYTES_IDEAL) &&                          // | || [A.1] ASSERT_5C ||
    ((OMNI_VAULT_SLAB_CACHELINES * OMNI_CACHELINE_BYTES_MAX) == OMNI_VAULT_SLAB_BYTES_MAX),                          // | || [A.1] ASSERT_5D ||
    bedrock_nine_cacheline_slab_resonance,                                                                           // | || [A.1] ASSERT_5E ||
    "9 cache lines (32/64/128B) must resonate with exact 288/576/1152B Vault slabs"                                  // | || [A.1] ASSERT_5F ||
);                                                                                                                   // | || [A.1] ASSERT_5G ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] ASSERT_6A ||
    (OMNI_VAULT_SLAB_BYTES_IDEAL == (4U * OMNI_VAULT_RECORD_BYTES)) &&                                               // | || [A.1] ASSERT_6B ||
    ((OMNI_REGBANK_CACHELINES_IDEAL * OMNI_CACHELINE_BYTES) == OMNI_REGBANK_STRIDE_BYTES),                           // | || [A.1] ASSERT_6C ||
    bedrock_ideal_slab_and_regbank_stride,                                                                           // | || [A.1] ASSERT_6D ||
    "576B ideal slab must equal 4x144B records and RegBank stride must lock at 256B"                                 // | || [A.1] ASSERT_6E ||
);                                                                                                                   // | || [A.1] ASSERT_6F ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] ASSERT_7A ||
    ((OMNI_PAGE_SIZE_BYTES % OMNI_CACHELINE_BYTES) == 0U) &&                                                         // | || [A.1] ASSERT_7B ||
    ((OMNI_SRAM_6T_TRANSISTORS_PER_BIT * 8U * OMNI_CACHELINE_BYTES) == 3072U),                                       // | || [A.1] ASSERT_7C ||
    bedrock_page_and_6t_sram_cell_law,                                                                               // | || [A.1] ASSERT_7D ||
    "4 KiB page must divide 64B cache line and 6T SRAM cell must equal 3072 T/line"                                  // | || [A.1] ASSERT_7E ||
);                                                                                                                   // | || [A.1] ASSERT_7F ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.1] END_C     ||
#endif /* OMNICODE_TRACK0_BEDROCK_AUDIT_ONCE */                                                                      // | || [A.1] END_ONCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: Validation - Re-Entrant Active Limb Bitmask & Preflight Gate | Z=0 VALIDATE ]--------------------------+ || [A.2] Z=0 VAL   ||
// || | Recomputed on every re-entrant include without trailing backslashes so C99..C23, C++23, Rust & GAS parse.       | || [A.2] NOTE      ||
#ifdef OMNI_BEDROCK_HAS_SENTINELS                                                                                    // | || [A.2] UN_SENT   ||
#undef OMNI_BEDROCK_HAS_SENTINELS                                                                                    // | || [A.2] UD_SENT   ||
#endif                                                                                                               // | || [A.2] EI_SENT   ||
#ifdef OMNI_BEDROCK_ACT_SENTINELS                                                                                    // | || [A.2] UNA_SENT  ||
#undef OMNI_BEDROCK_ACT_SENTINELS                                                                                    // | || [A.2] UDA_SENT  ||
#endif                                                                                                               // | || [A.2] EIA_SENT  ||
#ifdef OMNICODE_TRACK0_BEDROCK_SENTINELS_H                                                                           // | || [A.2] IF_SENT   ||
#define OMNI_BEDROCK_HAS_SENTINELS OMNI_U_CONST(1)                                                                   // | || [A.2] HAS_SENT1 ||
#define OMNI_BEDROCK_ACT_SENTINELS OMNI_BEDROCK_BIT_SENTINELS                                                        // | || [A.2] ACT_SENT1 ||
#else                                                                                                                // | || [A.2] EL_SENT   ||
#define OMNI_BEDROCK_HAS_SENTINELS OMNI_U_CONST(0)                                                                   // | || [A.2] HAS_SENT0 ||
#define OMNI_BEDROCK_ACT_SENTINELS OMNI_U_CONST(0)                                                                   // | || [A.2] ACT_SENT0 ||
#endif                                                                                                               // | || [A.2] EN_SENT   ||
#ifdef OMNI_BEDROCK_HAS_SCAN                                                                                         // | || [A.2] UN_SCAN   ||
#undef OMNI_BEDROCK_HAS_SCAN                                                                                         // | || [A.2] UD_SCAN   ||
#endif                                                                                                               // | || [A.2] EI_SCAN   ||
#ifdef OMNI_BEDROCK_ACT_SCAN                                                                                         // | || [A.2] UNA_SCAN  ||
#undef OMNI_BEDROCK_ACT_SCAN                                                                                         // | || [A.2] UDA_SCAN  ||
#endif                                                                                                               // | || [A.2] EIA_SCAN  ||
#ifdef OMNICODE_TRACK0_BEDROCK_SCAN_H                                                                                // | || [A.2] IF_SCAN   ||
#define OMNI_BEDROCK_HAS_SCAN OMNI_U_CONST(1)                                                                        // | || [A.2] HAS_SCAN1 ||
#define OMNI_BEDROCK_ACT_SCAN OMNI_BEDROCK_BIT_SCAN                                                                  // | || [A.2] ACT_SCAN1 ||
#else                                                                                                                // | || [A.2] EL_SCAN   ||
#define OMNI_BEDROCK_HAS_SCAN OMNI_U_CONST(0)                                                                        // | || [A.2] HAS_SCAN0 ||
#define OMNI_BEDROCK_ACT_SCAN OMNI_U_CONST(0)                                                                        // | || [A.2] ACT_SCAN0 ||
#endif                                                                                                               // | || [A.2] EN_SCAN   ||
#ifdef OMNI_BEDROCK_HAS_TRIT                                                                                         // | || [A.2] UN_TRIT   ||
#undef OMNI_BEDROCK_HAS_TRIT                                                                                         // | || [A.2] UD_TRIT   ||
#endif                                                                                                               // | || [A.2] EI_TRIT   ||
#ifdef OMNI_BEDROCK_ACT_TRIT                                                                                         // | || [A.2] UNA_TRIT  ||
#undef OMNI_BEDROCK_ACT_TRIT                                                                                         // | || [A.2] UDA_TRIT  ||
#endif                                                                                                               // | || [A.2] EIA_TRIT  ||
#ifdef OMNICODE_TRACK0_BEDROCK_TRIT_H                                                                                // | || [A.2] IF_TRIT   ||
#define OMNI_BEDROCK_HAS_TRIT OMNI_U_CONST(1)                                                                        // | || [A.2] HAS_TRIT1 ||
#define OMNI_BEDROCK_ACT_TRIT OMNI_BEDROCK_BIT_TRIT                                                                  // | || [A.2] ACT_TRIT1 ||
#else                                                                                                                // | || [A.2] EL_TRIT   ||
#define OMNI_BEDROCK_HAS_TRIT OMNI_U_CONST(0)                                                                        // | || [A.2] HAS_TRIT0 ||
#define OMNI_BEDROCK_ACT_TRIT OMNI_U_CONST(0)                                                                        // | || [A.2] ACT_TRIT0 ||
#endif                                                                                                               // | || [A.2] EN_TRIT   ||
#ifdef OMNI_BEDROCK_HAS_REGISTERS                                                                                    // | || [A.2] UN_REG    ||
#undef OMNI_BEDROCK_HAS_REGISTERS                                                                                    // | || [A.2] UD_REG    ||
#endif                                                                                                               // | || [A.2] EI_REG    ||
#ifdef OMNI_BEDROCK_ACT_REGISTERS                                                                                    // | || [A.2] UNA_REG   ||
#undef OMNI_BEDROCK_ACT_REGISTERS                                                                                    // | || [A.2] UDA_REG   ||
#endif                                                                                                               // | || [A.2] EIA_REG   ||
#ifdef OMNICODE_TRACK0_BEDROCK_REGISTERS_H                                                                           // | || [A.2] IF_REG    ||
#define OMNI_BEDROCK_HAS_REGISTERS OMNI_U_CONST(1)                                                                   // | || [A.2] HAS_REG1  ||
#define OMNI_BEDROCK_ACT_REGISTERS OMNI_BEDROCK_BIT_REGISTERS                                                        // | || [A.2] ACT_REG1  ||
#else                                                                                                                // | || [A.2] EL_REG    ||
#define OMNI_BEDROCK_HAS_REGISTERS OMNI_U_CONST(0)                                                                   // | || [A.2] HAS_REG0  ||
#define OMNI_BEDROCK_ACT_REGISTERS OMNI_U_CONST(0)                                                                   // | || [A.2] ACT_REG0  ||
#endif                                                                                                               // | || [A.2] EN_REG    ||
#ifdef OMNI_BEDROCK_HAS_SENTINEL_READER                                                                              // | || [A.2] UN_SRDR   ||
#undef OMNI_BEDROCK_HAS_SENTINEL_READER                                                                              // | || [A.2] UD_SRDR   ||
#endif                                                                                                               // | || [A.2] EI_SRDR   ||
#ifdef OMNI_BEDROCK_ACT_SENTINEL_READER                                                                              // | || [A.2] UNA_SRDR  ||
#undef OMNI_BEDROCK_ACT_SENTINEL_READER                                                                              // | || [A.2] UDA_SRDR  ||
#endif                                                                                                               // | || [A.2] EIA_SRDR  ||
#ifdef OMNICODE_TRACK0_BEDROCK_READERS_SENTINELS_H                                                                   // | || [A.2] IF_SRDR   ||
#define OMNI_BEDROCK_HAS_SENTINEL_READER OMNI_U_CONST(1)                                                             // | || [A.2] HAS_SRDR1 ||
#define OMNI_BEDROCK_ACT_SENTINEL_READER OMNI_BEDROCK_BIT_SENTINEL_READER                                            // | || [A.2] ACT_SRDR1 ||
#else                                                                                                                // | || [A.2] EL_SRDR   ||
#define OMNI_BEDROCK_HAS_SENTINEL_READER OMNI_U_CONST(0)                                                             // | || [A.2] HAS_SRDR0 ||
#define OMNI_BEDROCK_ACT_SENTINEL_READER OMNI_U_CONST(0)                                                             // | || [A.2] ACT_SRDR0 ||
#endif                                                                                                               // | || [A.2] EN_SRDR   ||
#ifdef OMNI_BEDROCK_HAS_REG_READER                                                                                   // | || [A.2] UN_RRDR   ||
#undef OMNI_BEDROCK_HAS_REG_READER                                                                                   // | || [A.2] UD_RRDR   ||
#endif                                                                                                               // | || [A.2] EI_RRDR   ||
#ifdef OMNI_BEDROCK_ACT_REG_READER                                                                                   // | || [A.2] UNA_RRDR  ||
#undef OMNI_BEDROCK_ACT_REG_READER                                                                                   // | || [A.2] UDA_RRDR  ||
#endif                                                                                                               // | || [A.2] EIA_RRDR  ||
#ifdef OMNICODE_TRACK0_BEDROCK_READERS_REGISTERS_H                                                                   // | || [A.2] IF_RRDR   ||
#define OMNI_BEDROCK_HAS_REG_READER OMNI_U_CONST(1)                                                                  // | || [A.2] HAS_RRDR1 ||
#define OMNI_BEDROCK_ACT_REG_READER OMNI_BEDROCK_BIT_REG_READER                                                      // | || [A.2] ACT_RRDR1 ||
#else                                                                                                                // | || [A.2] EL_RRDR   ||
#define OMNI_BEDROCK_HAS_REG_READER OMNI_U_CONST(0)                                                                  // | || [A.2] HAS_RRDR0 ||
#define OMNI_BEDROCK_ACT_REG_READER OMNI_U_CONST(0)                                                                  // | || [A.2] ACT_RRDR0 ||
#endif                                                                                                               // | || [A.2] EN_RRDR   ||
#ifdef OMNI_BEDROCK_HAS_CAPABILITIES                                                                                 // | || [A.2] UN_CAP    ||
#undef OMNI_BEDROCK_HAS_CAPABILITIES                                                                                 // | || [A.2] UD_CAP    ||
#endif                                                                                                               // | || [A.2] EI_CAP    ||
#ifdef OMNI_BEDROCK_ACT_CAPABILITIES                                                                                 // | || [A.2] UNA_CAP   ||
#undef OMNI_BEDROCK_ACT_CAPABILITIES                                                                                 // | || [A.2] UDA_CAP   ||
#endif                                                                                                               // | || [A.2] EIA_CAP   ||
#ifdef OMNICODE_TRACK0_BEDROCK_CAPABILITIES_H                                                                        // | || [A.2] IF_CAP    ||
#define OMNI_BEDROCK_HAS_CAPABILITIES OMNI_U_CONST(1)                                                                // | || [A.2] HAS_CAP1  ||
#define OMNI_BEDROCK_ACT_CAPABILITIES OMNI_BEDROCK_BIT_CAPABILITIES                                                  // | || [A.2] ACT_CAP1  ||
#else                                                                                                                // | || [A.2] EL_CAP    ||
#define OMNI_BEDROCK_HAS_CAPABILITIES OMNI_U_CONST(0)                                                                // | || [A.2] HAS_CAP0  ||
#define OMNI_BEDROCK_ACT_CAPABILITIES OMNI_U_CONST(0)                                                                // | || [A.2] ACT_CAP0  ||
#endif                                                                                                               // | || [A.2] EN_CAP    ||
#ifdef OMNI_BEDROCK_HAS_LANDMARKS                                                                                    // | || [A.2] UN_LND    ||
#undef OMNI_BEDROCK_HAS_LANDMARKS                                                                                    // | || [A.2] UD_LND    ||
#endif                                                                                                               // | || [A.2] EI_LND    ||
#ifdef OMNI_BEDROCK_ACT_LANDMARKS                                                                                    // | || [A.2] UNA_LND   ||
#undef OMNI_BEDROCK_ACT_LANDMARKS                                                                                    // | || [A.2] UDA_LND   ||
#endif                                                                                                               // | || [A.2] EIA_LND   ||
#ifdef OMNICODE_TRACK0_BEDROCK_LANDMARKS_H                                                                           // | || [A.2] IF_LND    ||
#define OMNI_BEDROCK_HAS_LANDMARKS OMNI_U_CONST(1)                                                                   // | || [A.2] HAS_LND1  ||
#define OMNI_BEDROCK_ACT_LANDMARKS OMNI_BEDROCK_BIT_LANDMARKS                                                        // | || [A.2] ACT_LND1  ||
#else                                                                                                                // | || [A.2] EL_LND    ||
#define OMNI_BEDROCK_HAS_LANDMARKS OMNI_U_CONST(0)                                                                   // | || [A.2] HAS_LND0  ||
#define OMNI_BEDROCK_ACT_LANDMARKS OMNI_U_CONST(0)                                                                   // | || [A.2] ACT_LND0  ||
#endif                                                                                                               // | || [A.2] EN_LND    ||
#ifdef OMNI_BEDROCK_MASK_L0                                                                                          // | || [A.2] UN_ML0    ||
#undef OMNI_BEDROCK_MASK_L0                                                                                          // | || [A.2] UD_ML0    ||
#endif                                                                                                               // | || [A.2] EI_ML0    ||
#ifdef OMNI_BEDROCK_MASK_L1                                                                                          // | || [A.2] UN_ML1    ||
#undef OMNI_BEDROCK_MASK_L1                                                                                          // | || [A.2] UD_ML1    ||
#endif                                                                                                               // | || [A.2] EI_ML1    ||
#ifdef OMNI_BEDROCK_MASK_L2                                                                                          // | || [A.2] UN_ML2    ||
#undef OMNI_BEDROCK_MASK_L2                                                                                          // | || [A.2] UD_ML2    ||
#endif                                                                                                               // | || [A.2] EI_ML2    ||
#ifdef OMNI_BEDROCK_MASK_L3                                                                                          // | || [A.2] UN_ML3    ||
#undef OMNI_BEDROCK_MASK_L3                                                                                          // | || [A.2] UD_ML3    ||
#endif                                                                                                               // | || [A.2] EI_ML3    ||
#ifdef OMNI_BEDROCK_MASK_LO                                                                                          // | || [A.2] UN_MLO    ||
#undef OMNI_BEDROCK_MASK_LO                                                                                          // | || [A.2] UD_MLO    ||
#endif                                                                                                               // | || [A.2] EI_MLO    ||
#ifdef OMNI_BEDROCK_MASK_HI                                                                                          // | || [A.2] UN_MHI    ||
#undef OMNI_BEDROCK_MASK_HI                                                                                          // | || [A.2] UD_MHI    ||
#endif                                                                                                               // | || [A.2] EI_MHI    ||
#ifdef OMNI_BEDROCK_ACTIVE_MASK                                                                                      // | || [A.2] UN_AMSK   ||
#undef OMNI_BEDROCK_ACTIVE_MASK                                                                                      // | || [A.2] UD_AMSK   ||
#endif                                                                                                               // | || [A.2] EI_AMSK   ||
/** @brief Active limb submask 0 combining SENTINELS and SCAN bits without continuations. */                         // | || [A.2] DOC_ML0   ||
#define OMNI_BEDROCK_MASK_L0 (OMNI_BEDROCK_ACT_SENTINELS | OMNI_BEDROCK_ACT_SCAN)                                    // | || [A.2] DEF_ML0   ||
/** @brief Active limb submask 1 combining TRIT and REGISTERS bits cleanly. */                                       // | || [A.2] DOC_ML1   ||
#define OMNI_BEDROCK_MASK_L1 (OMNI_BEDROCK_ACT_TRIT | OMNI_BEDROCK_ACT_REGISTERS)                                    // | || [A.2] DEF_ML1   ||
/** @brief Active limb submask 2 combining SENTINEL_READER and REG_READER bits cleanly. */                           // | || [A.2] DOC_ML2   ||
#define OMNI_BEDROCK_MASK_L2 (OMNI_BEDROCK_ACT_SENTINEL_READER | OMNI_BEDROCK_ACT_REG_READER)                        // | || [A.2] DEF_ML2   ||
/** @brief Active limb submask 3 combining CAPABILITIES and LANDMARKS bits cleanly. */                               // | || [A.2] DOC_ML3   ||
#define OMNI_BEDROCK_MASK_L3 (OMNI_BEDROCK_ACT_CAPABILITIES | OMNI_BEDROCK_ACT_LANDMARKS)                            // | || [A.2] DEF_ML3   ||
/** @brief Lower 4-bit Floor 2..3 limb submask (SENTINELS | SCAN | TRIT | REGISTERS). */                             // | || [A.2] DOC_MLO   ||
#define OMNI_BEDROCK_MASK_LO (OMNI_BEDROCK_MASK_L0 | OMNI_BEDROCK_MASK_L1)                                           // | || [A.2] DEF_MLO   ||
/** @brief Upper 4-bit Floor 4..5 limb submask (READERS | CAPABILITIES | LANDMARKS). */                              // | || [A.2] DOC_MHI   ||
#define OMNI_BEDROCK_MASK_HI (OMNI_BEDROCK_MASK_L2 | OMNI_BEDROCK_MASK_L3)                                           // | || [A.2] DEF_MHI   ||
/** @brief Re-entrant bitmask of active Track 0 bedrock limbs (GAS/C/C++/Rust/Go safe). */                           // | || [A.2] DOC_AMSK  ||
#define OMNI_BEDROCK_ACTIVE_MASK (OMNI_BEDROCK_MASK_LO | OMNI_BEDROCK_MASK_HI)                                       // | || [A.2] DEF_AMSK  ||
#ifdef OMNI_BEDROCK_MASK_OK                                                                                          // | || [A.2] UN_MOK    ||
#undef OMNI_BEDROCK_MASK_OK                                                                                          // | || [A.2] UD_MOK    ||
#endif                                                                                                               // | || [A.2] EI_MOK    ||
/** @brief Validates re-entrant limb mask coherency without trailing backslashes. */                                 // | || [A.2] DOC_MOK   ||
#define OMNI_BEDROCK_MASK_OK() omni_bedrock_mask_is_coherent(OMNI_BEDROCK_ACTIVE_MASK)                               // | || [A.2] DEF_MOK   ||
#ifdef OMNI_BEDROCK_AUDIT_SCAN                                                                                       // | || [A.2] UN_ASCN   ||
#undef OMNI_BEDROCK_AUDIT_SCAN                                                                                       // | || [A.2] UD_ASCN   ||
#endif                                                                                                               // | || [A.2] EI_ASCN   ||
#ifdef OMNICODE_TRACK0_BEDROCK_SCAN_H                                                                                // | || [A.2] IF_SCAN_P ||
/** @brief Runs scanner leaf self-audit when bedrock/scan/scan.h is loaded. */                                       // | || [A.2] DOC_ASCN1 ||
#define OMNI_BEDROCK_AUDIT_SCAN() omni_scan_self_audit()                                                             // | || [A.2] DEF_ASCN1 ||
#else                                                                                                                // | || [A.2] EL_SCAN_P ||
/** @brief Passes scanner sub-audit cleanly when bedrock/scan/scan.h is not loaded. */                               // | || [A.2] DOC_ASCN0 ||
#define OMNI_BEDROCK_AUDIT_SCAN() (1 != 0)                                                                           // | || [A.2] DEF_ASCN0 ||
#endif                                                                                                               // | || [A.2] EN_SCAN_P ||
#ifdef OMNI_BEDROCK_AUDIT_TRIT                                                                                       // | || [A.2] UN_ATRT   ||
#undef OMNI_BEDROCK_AUDIT_TRIT                                                                                       // | || [A.2] UD_ATRT   ||
#endif                                                                                                               // | || [A.2] EI_ATRT   ||
#ifdef OMNICODE_TRACK0_BEDROCK_TRIT_H                                                                                // | || [A.2] IF_TRIT_P ||
/** @brief Runs Floor 2C trit self-audit when bedrock/trit/trit.h is loaded. */                                      // | || [A.2] DOC_ATRT1 ||
#define OMNI_BEDROCK_AUDIT_TRIT() omni_trit_self_audit()                                                             // | || [A.2] DEF_ATRT1 ||
#else                                                                                                                // | || [A.2] EL_TRIT_P ||
/** @brief Passes trit sub-audit cleanly when bedrock/trit/trit.h is not loaded. */                                  // | || [A.2] DOC_ATRT0 ||
#define OMNI_BEDROCK_AUDIT_TRIT() (1 != 0)                                                                           // | || [A.2] DEF_ATRT0 ||
#endif                                                                                                               // | || [A.2] EN_TRIT_P ||
#ifdef OMNI_BEDROCK_AUDIT_REG                                                                                        // | || [A.2] UN_AREG   ||
#undef OMNI_BEDROCK_AUDIT_REG                                                                                        // | || [A.2] UD_AREG   ||
#endif                                                                                                               // | || [A.2] EI_AREG   ||
#ifdef OMNICODE_TRACK0_BEDROCK_REGISTERS_H                                                                           // | || [A.2] IF_REG_P  ||
/** @brief Runs register ABI self-audit when bedrock/registers/registers.h is loaded. */                             // | || [A.2] DOC_AREG1 ||
#define OMNI_BEDROCK_AUDIT_REG() omni_registers_self_audit()                                                         // | || [A.2] DEF_AREG1 ||
#else                                                                                                                // | || [A.2] EL_REG_P  ||
/** @brief Passes register sub-audit cleanly when bedrock/registers/registers.h is not loaded. */                    // | || [A.2] DOC_AREG0 ||
#define OMNI_BEDROCK_AUDIT_REG() (1 != 0)                                                                            // | || [A.2] DEF_AREG0 ||
#endif                                                                                                               // | || [A.2] EN_REG_P  ||
#ifdef OMNI_BEDROCK_AUDIT_RRDR                                                                                       // | || [A.2] UN_ARRDR  ||
#undef OMNI_BEDROCK_AUDIT_RRDR                                                                                       // | || [A.2] UD_ARRDR  ||
#endif                                                                                                               // | || [A.2] EI_ARRDR  ||
#ifdef OMNICODE_TRACK0_BEDROCK_READERS_REGISTERS_H                                                                   // | || [A.2] IF_RRDR_P ||
/** @brief Runs register dual-reader self-audit when bedrock/readers/registers.h is loaded. */                       // | || [A.2] DOC_ARR1  ||
#define OMNI_BEDROCK_AUDIT_RRDR() omni_registers_reader_self_audit()                                                 // | || [A.2] DEF_ARR1  ||
#else                                                                                                                // | || [A.2] EL_RRDR_P ||
/** @brief Passes register dual-reader sub-audit when bedrock/readers/registers.h is idle. */                        // | || [A.2] DOC_ARR0  ||
#define OMNI_BEDROCK_AUDIT_RRDR() (1 != 0)                                                                           // | || [A.2] DEF_ARR0  ||
#endif                                                                                                               // | || [A.2] EN_RRDR_P ||
#ifdef OMNI_BEDROCK_AUDIT_SENT                                                                                       // | || [A.2] UN_ASNT   ||
#undef OMNI_BEDROCK_AUDIT_SENT                                                                                       // | || [A.2] UD_ASNT   ||
#endif                                                                                                               // | || [A.2] EI_ASNT   ||
#ifdef OMNICODE_TRACK0_BEDROCK_SENTINELS_H                                                                           // | || [A.2] IF_SNT_P  ||
/** @brief Runs sentinels ABI self-audit when bedrock/sentinels/sentinels.h is loaded. */                            // | || [A.2] DOC_ASNT1 ||
#define OMNI_BEDROCK_AUDIT_SENT() omni_sentinels_self_audit()                                                        // | || [A.2] DEF_ASNT1 ||
#else                                                                                                                // | || [A.2] EL_SNT_P  ||
/** @brief Passes sentinels ABI sub-audit cleanly when sentinels.h is not loaded. */                                 // | || [A.2] DOC_ASNT0 ||
#define OMNI_BEDROCK_AUDIT_SENT() (1 != 0)                                                                           // | || [A.2] DEF_ASNT0 ||
#endif                                                                                                               // | || [A.2] EN_SNT_P  ||
#ifdef OMNI_BEDROCK_AUDIT_SRDR                                                                                       // | || [A.2] UN_ASRDR  ||
#undef OMNI_BEDROCK_AUDIT_SRDR                                                                                       // | || [A.2] UD_ASRDR  ||
#endif                                                                                                               // | || [A.2] EI_ASRDR  ||
#ifdef OMNICODE_TRACK0_BEDROCK_READERS_SENTINELS_H                                                                   // | || [A.2] IF_SRDR_P ||
/** @brief Runs sentinels dual-reader self-audit when bedrock/readers/sentinels.h is loaded. */                      // | || [A.2] DOC_ASR1  ||
#define OMNI_BEDROCK_AUDIT_SRDR() omni_sentinels_reader_self_audit()                                                 // | || [A.2] DEF_ASR1  ||
#else                                                                                                                // | || [A.2] EL_SRDR_P ||
/** @brief Passes sentinels dual-reader sub-audit when bedrock/readers/sentinels.h is idle. */                       // | || [A.2] DOC_ASR0  ||
#define OMNI_BEDROCK_AUDIT_SRDR() (1 != 0)                                                                           // | || [A.2] DEF_ASR0  ||
#endif                                                                                                               // | || [A.2] EN_SRDR_P ||
#ifdef OMNI_BEDROCK_AUDIT_TABLET                                                                                     // | || [A.2] UN_ATAB   ||
#undef OMNI_BEDROCK_AUDIT_TABLET                                                                                     // | || [A.2] UD_ATAB   ||
#endif                                                                                                               // | || [A.2] EI_ATAB   ||
#ifdef OMNICODE_TRACK0_BEDROCK_READERS_TABLET_H                                                                      // | || [A.2] IF_TAB_P  ||
/** @brief Runs fallback reader self-audit when bedrock/readers/tablet.h is loaded. */                               // | || [A.2] DOC_ATAB1 ||
#define OMNI_BEDROCK_AUDIT_TABLET() omni_tablet_reader_self_audit()                                                  // | || [A.2] DEF_ATAB1 ||
#else                                                                                                                // | || [A.2] EL_TAB_P  ||
/** @brief Passes fallback sub-audit cleanly when bedrock/readers/tablet.h is idle. */                               // | || [A.2] DOC_ATAB0 ||
#define OMNI_BEDROCK_AUDIT_TABLET() (1 != 0)                                                                         // | || [A.2] DEF_ATAB0 ||
#endif                                                                                                               // | || [A.2] EN_TAB_P  ||
#ifdef OMNI_BEDROCK_AUDIT_CHASSIS                                                                                    // | || [A.2] UN_ACHAS  ||
#undef OMNI_BEDROCK_AUDIT_CHASSIS                                                                                    // | || [A.2] UD_ACHAS  ||
#endif                                                                                                               // | || [A.2] EI_ACHAS  ||
/** @brief Runs Floor 0 prelude and Floor 1 chassis self-audits cleanly. */                                          // | || [A.2] DOC_ACHAS ||
#define OMNI_BEDROCK_AUDIT_CHASSIS() (omni_prelude_self_audit() && omni_chassis_self_audit())                        // | || [A.2] DEF_ACHAS ||
#ifdef OMNI_BEDROCK_AUDIT_BASE                                                                                       // | || [A.2] UN_ABASE  ||
#undef OMNI_BEDROCK_AUDIT_BASE                                                                                       // | || [A.2] UD_ABASE  ||
#endif                                                                                                               // | || [A.2] EI_ABASE  ||
/** @brief Checks limb mask coherence plus Floor 0/1 base self-audits. */                                            // | || [A.2] DOC_ABASE ||
#define OMNI_BEDROCK_AUDIT_BASE() (OMNI_BEDROCK_MASK_OK() && OMNI_BEDROCK_AUDIT_CHASSIS())                           // | || [A.2] DEF_ABASE ||
#ifdef OMNI_BEDROCK_AUDIT_F2                                                                                         // | || [A.2] UN_AF2    ||
#undef OMNI_BEDROCK_AUDIT_F2                                                                                         // | || [A.2] UD_AF2    ||
#endif                                                                                                               // | || [A.2] EI_AF2    ||
/** @brief Checks loaded scanner and Floor 2C trit self-audits cleanly. */                                           // | || [A.2] DOC_AF2   ||
#define OMNI_BEDROCK_AUDIT_F2() (OMNI_BEDROCK_AUDIT_SCAN() && OMNI_BEDROCK_AUDIT_TRIT())                             // | || [A.2] DEF_AF2   ||
#ifdef OMNI_BEDROCK_AUDIT_CORE                                                                                       // | || [A.2] UN_ACORE  ||
#undef OMNI_BEDROCK_AUDIT_CORE                                                                                       // | || [A.2] UD_ACORE  ||
#endif                                                                                                               // | || [A.2] EI_ACORE  ||
/** @brief Checks Floor 0/1 base coherence plus scan and trit leaf self-audits cleanly. */                           // | || [A.2] DOC_ACORE ||
#define OMNI_BEDROCK_AUDIT_CORE() (OMNI_BEDROCK_AUDIT_BASE() && OMNI_BEDROCK_AUDIT_F2())                             // | || [A.2] DEF_ACORE ||
#ifdef OMNI_BEDROCK_AUDIT_SENTS                                                                                      // | || [A.2] UN_ASNTS  ||
#undef OMNI_BEDROCK_AUDIT_SENTS                                                                                      // | || [A.2] UD_ASNTS  ||
#endif                                                                                                               // | || [A.2] EI_ASNTS  ||
/** @brief Checks loaded sentinel table and dual-reader self-audits cleanly. */                                      // | || [A.2] DOC_ASNTS ||
#define OMNI_BEDROCK_AUDIT_SENTS() (OMNI_BEDROCK_AUDIT_SENT() && OMNI_BEDROCK_AUDIT_SRDR())                          // | || [A.2] DEF_ASNTS ||
#ifdef OMNI_BEDROCK_AUDIT_REGS                                                                                       // | || [A.2] UN_AREGS  ||
#undef OMNI_BEDROCK_AUDIT_REGS                                                                                       // | || [A.2] UD_AREGS  ||
#endif                                                                                                               // | || [A.2] EI_AREGS  ||
/** @brief Checks loaded register table and dual-reader self-audits cleanly. */                                      // | || [A.2] DOC_AREGS ||
#define OMNI_BEDROCK_AUDIT_REGS() (OMNI_BEDROCK_AUDIT_REG() && OMNI_BEDROCK_AUDIT_RRDR())                            // | || [A.2] DEF_AREGS ||
#ifdef OMNI_BEDROCK_AUDIT_RDRS                                                                                       // | || [A.2] UN_ARDRS  ||
#undef OMNI_BEDROCK_AUDIT_RDRS                                                                                       // | || [A.2] UD_ARDRS  ||
#endif                                                                                                               // | || [A.2] EI_ARDRS  ||
/** @brief Checks loaded sentinels & registers subsystems ahead of fallback tablet audit. */                         // | || [A.2] DOC_ARDRS ||
#define OMNI_BEDROCK_AUDIT_RDRS() (OMNI_BEDROCK_AUDIT_SENTS() && OMNI_BEDROCK_AUDIT_REGS())                          // | || [A.2] DEF_ARDRS ||
#ifdef OMNI_BEDROCK_AUDIT_LEAVES                                                                                     // | || [A.2] UN_ALVS   ||
#undef OMNI_BEDROCK_AUDIT_LEAVES                                                                                     // | || [A.2] UD_ALVS   ||
#endif                                                                                                               // | || [A.2] EI_ALVS   ||
/** @brief Checks loaded sentinels, registers & fallback tablet reader self-audits cleanly. */                       // | || [A.2] DOC_ALVS  ||
#define OMNI_BEDROCK_AUDIT_LEAVES() (OMNI_BEDROCK_AUDIT_RDRS() && OMNI_BEDROCK_AUDIT_TABLET())                       // | || [A.2] DEF_ALVS  ||
#ifdef OMNI_BEDROCK_PREFLIGHT_OK                                                                                     // | || [A.2] UN_PREF   ||
#undef OMNI_BEDROCK_PREFLIGHT_OK                                                                                     // | || [A.2] UD_PREF   ||
#endif                                                                                                               // | || [A.2] EI_PREF   ||
/** @brief Executes full preflight audit (mask coherency + all 6 loaded leaf self-audits). */                        // | || [A.2] DOC_PR1   ||
#define OMNI_BEDROCK_PREFLIGHT_OK() (OMNI_BEDROCK_AUDIT_CORE() && OMNI_BEDROCK_AUDIT_LEAVES())                       // | || [A.2] DEF_PR1   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: Catch / Throw / Tripwire Signal Triad & T4 Interlock | AUDIT --> CLOSING ]-----------------------------+ || [A.3] Z=0 BOX   ||
// ||   + - [ Signal Triad & T4 Gate Thresholds | Z=-1 SANCTUARY ] -----------------------------------------------------+ || [Z:-1] TRIAD    ||
// ||   : CATCH   (+1 adaptive MUX)   -> OMNI_BEDROCK_AVAIL_* / HAS_* adapt safely to partial limbs & .S ASM.           : || [Z:-1] CATCH    ||
// ||   : THROW   (0 / -1 inspect)    -> Coherency failure (reader without base ABI) flags state for investigation.     : || [Z:-1] THROW    ||
// ||   : TRIPWIRE (-1 -> 0 / NULL)   -> OMNI_STATIC_ASSERT / failed PREFLIGHT_OK locks last stable state cleanly.      : || [Z:-1] TRIPWIRE ||
// ||   : T4 GATE  (+1 / 0 / -1 / NULL) -> AUDIT --> CLOSING clears output seal strictly after 7 pins + coherency.      : || [Z:-1] T4 GATE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Re-Entrant Seal, Quad-State T4 Switch & Baton Handoff                  | [Z:+1] OUTER HULL || [Z:+1] OUTPUT   ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & AUDIT --> CLOSING OUTPUT PORT | T4 SWITCHBOARD ]---------------------------------------+ || [C.0] Z=0 INDEX ||
// || | WHY Everyday: Flipping this closing switch shows whether the hardware foundation is safe to build upon.         | || [C.0] EVERYDAY  ||
// || | WHY Systems: Exposes re-entrant seal macro, all 4 T4 switch states, baton consumers, and Exodus WEB echo.       | || [C.0] SYSTEMS   ||
// || | [C.1] Re-Entrant Seal Macro | [C.2] 4 T4 Switch Positions | [C.3] Baton Consumers | [C.4] WEB Scripture Echo    | || [C.0] MAP       ||
// || | @closing_contract archetype=c_header_orchestrator|seal_macro=true|guard_close=true|t4_positions=4               | || [C.0] CONTRACT  ||
// || | @closing_contract+ third_key=true|zero_heap=true|no_leak=true                                                   | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Re-Entrant Output Seal & Stateless Polyglot Bus | Z=0 OUTPUT PORT ]------------------------------------+ || [C.1] Z=0 SEAL  ||
// || | Re-entrant orchestrator intentionally carries no outer once-guard close; O.4 closed the core guard cleanly.     | || [C.1] STATELESS ||
#ifndef OMNICODE_TRACK0_BEDROCK_SEALED                                                                               // | || [C.1] SEAL_IFN  ||
/** @brief Canonical re-entrant Track 0 orchestrator seal flag (1U). */                                              // | || [C.1] DOC_SEAL  ||
#define OMNICODE_TRACK0_BEDROCK_SEALED OMNI_U_CONST(1)                                                               // | || [C.1] SEAL_DEF  ||
#endif /* OMNICODE_TRACK0_BEDROCK_SEALED */                                                                          // | || [C.1] SEAL_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Output Switch Positions | Catch / Throw / Tripwire Handoff ]-----------------------------+ || [C.2] Z=0 T4    ||
// ||   + - [ T4 Switchboard | Z=-1 SANCTUARY ] ------------------------------------------------------------------------+ || [Z:-1] SWITCH   ||
// ||   : +1:PROCEED  -> All 7 static ABI/silicon pins pass & PREFLIGHT_OK() holds; limbs active downstream.            : || [Z:-1] T4 +1    ||
// ||   :  0:AWAIT    -> Partial demand mask loaded cleanly (Catch); caller awaits further OMNI_BEDROCK_NEED_* pass.    : || [Z:-1] T4 0     ||
// ||   : -1:ROLLBACK -> Incoherent active mask or failed scan_self_audit (Throw/Tripwire); revert limb request.        : || [Z:-1] T4 -1    ||
// ||   : NULL:HALT   -> Broken 0xFF bitmask, Rev drift, 12B/144B/576B/64B skew or NULL cell; hard build lock.          : || [Z:-1] T4 NULL  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Downstream Baton Consumers (Delegates to Body Map) ]---------------------------------------------------+ || [C.3] Z=0 BATON ||
// || | Consumed by: readers/*, scan/*, sentinels/*, registers/*, 6-std CMake tests, Rust #[repr(C)],                   | || [C.3] CONS_1    ||
// || | Go CGO bindings, .S ASM probes, Tracks 1..6, FaithNet FNP/1, and Cornerstone Track 6 chassis brings-up.         | || [C.3] CONS_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// ||   + - [ C.4: Scripture Anchor Echo (ALGO-02 WEB=+1 Light) | Z=-1 SANCTUARY ] -------------------------------------+ || [Z:-1] WEB ECHO ||
// ||   : @scripture_third_key James 4:16 (open:WEB) [C124.232[++0+0]]                                                  : || [Z:-1] 3RD KEY  ||
// ||   :   "But now you glory in your boasting. All such boasting is evil."                                            : || [Z:-1] VERSE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+
