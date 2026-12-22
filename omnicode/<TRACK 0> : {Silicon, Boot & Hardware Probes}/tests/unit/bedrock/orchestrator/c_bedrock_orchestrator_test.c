// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 6 Split-Guard & 65536-DAG | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, Stages 0..4, BDK5, 0x05E4 & 65536-DAG.   | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Floor 6 capstone probe. | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/tests/unit/bedrock/orchestrator/                   | || [M.1] FILE      ||
// || |                  c_bedrock_orchestrator_test.c                                                                  | || [M.1] FILE+     ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.tests.unit.bedrock.c_orchestrator                                                | || [M.2] ID        ||
// || | @group         track0.tests.unit                                                                                | || [M.2] GROUP     ||
// || | @layer         Track 0 Floor 6 Verification - Polyglot C99..C23 / C++20..23 Split-Guard & 65536-DAG Probe       | || [M.2] LAYER     ||
// || | @archetype     standalone_c_driver | c_probe | floor6_bedrock_orchestrator_test                                 | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <hosted_probe> [ c_probe ] | Option A 143+1 LF = 144 B | Floor 6 Capstone Probe         | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-22                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Floor 6 Master Orchestrator (`bedrock.h`)                                       | || [M.4] SYSTEM    ||
// || | @role          Prove Re-Entrant 0x0000..0xFFFF Stages, BDK5 POD, DualRail16 0x05E4, 512B ZP & 65536-DAG Oracle  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (+1:STANDARD = 143+1 LF = 144 B; Zero Heap Stack-Only; OMNI_NULL Strict)         | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | C99/C11/C17/C23 + C++20/C++23 Stack-Only Binary (-Werror -Wpedantic)                 | || [M.5] PROFILE   ||
// || | @scale         O(5) re-entrant stages + O(65536) 16-limb DAG oracle + BDK5/cfg/FC + 12 OMNI_STATIC_ASSERT pins  | || [M.5] SCALE     ||
// || | @wx_safe       false                                                                                            | || [M.5] WX_SAFE   ||
// || | @format        c_probe | reentrant_16limb_dag_probe | 4x4_dar_audit                                             | || [EXT] FORMAT    ||
// || | @width_ladder  S0(0x0000)->S1(0x0001)->S2(0x0003)->S3(0x408F)->S4(0xFFFF) | 65536-Mask Monotonic DAG Oracle     | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT=0xF3/FF | RBK=0xF4/F9 | AWAIT=0xF5 | 0x05E1..0x05E6 | 128B BDK5 | 512B Zero-Page       | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests subsystem:c_orchestrator subsystems:3 class:c_probe floor:6 mask:0xFFFF             | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: include/bedrock/bedrock.h (5 progressive re-entrant stages) | out: CTest floor6_orchestrator | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body; pure 7-bit ASCII).   | || [M.6] INVAR 1   ||
// || |                2. Proves bare bedrock.h stays 0x0000, NEED_REG_READER closes at 0x408F, NEED_ALL at 0xFFFF.     | || [M.6] INVAR 2   ||
// || |                3. Sweeps all 65536 16-bit DAG masks, verifies BDK5, DualRail16 0x05E4 & 512B Zero-Page budget.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Psalms 17:3                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "Thou hast proved mine heart; thou hast visited me in the night; thou hast tried me, and shalt find         : || [Z:-1] ANCHOR   ||
// ||   :    nothing; I am purposed that my mouth shall not transgress."                                                : || [Z:-1] ANCHOR2  ||
// ||   : @scripture_web Proverbs 4:27                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "Don't turn to the right hand nor to the left. Remove your foot from evil."                                 : || [Z:-1] LIGHT    ||
// ||   : @principle     Polyglot C/C++ orchestrator proves demand-driven split-guards and zero header bloat            : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:2e21d6ec2a1a9bf84a01bdbf:9b718e0c4f13cc6942428de3f42452fe2a04965bb46cd7d6      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Flips bedrock.h switches one step at a time from bare 0x0000 up to full 0xFFFF.      : || [M.8] HUMAN     ||
// ||   :   For Systems Programmers & Architects: Pins Stages 0..4 (0x0000..0xFFFF), BDK5 128B POD, DualRail16 0x05E4,  : || [M.8] ENGINE    ||
// ||   :     512B Zero-Page sector invariant, silicon resonance, and exhaustive 65,536-mask 16-bit DAG oracle.         : || [M.8] ENGINE2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_probe | modules=10 | tags=24 | seal=V2 | wx_safe=false | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, Floor 6 capstone probe posture & ALGO-02 V2 witness locked cleanly; yielding Static Hemisphere X.   : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Staged 0x0000..0xFFFF Re-Entrant Includes          || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] 5 Stages | [O.2] Stdio | [O.3] Pins | [O.4] DAG Oracle | [O.5..O.6] Gate      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 6 Orchestrator Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----+ || [REQ] O.0 INDEX ||
// || | - [class]  c_probe : Polyglot C99..C++23 Floor 6 re-entrant orchestrator probe (5 stages + <stdio.h>).          | || [O.0] HOST_CLS  ||
// || | - [O.1]    5 Re-Entrant Stages     : Steps bedrock.h 0x0000 -> 0x0001 -> 0x0003 -> 0x408F -> 0xFFFF / 0x1FFFF.  | || [O.0] ITEM_1    ||
// || | - [O.2]    Hosted Test Firewall    : Mounts <stdio.h> strictly after freestanding Floor 6 stages latch.         | || [O.0] ITEM_2    ||
// || | - [O.3]    Hoisted Test Constants  : Locks 65536 mask space, silicon test vectors & T4 verdict ontology.        | || [O.0] ITEM_3    ||
// || | - [O.4]    Independent DAG Oracle  : Declares independent 16-limb REQ[0..15] array for exhaustive verification. | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate: Everyday/Systems lens & @intake_posture contract yielding to Block 3.      | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Progressive Re-Entrant Stages 0..4 (0x0000 -> 0x0001 -> 0x0003 -> 0x408F -> 0xFFFF) | Z=0 STAGES ]-----+ || [O.1] STAGES    ||
// || | DOC: WHAT - Re-includes bedrock.h across 5 stages and captures OMNI_MASK_STAGE0..STAGE4 + READERS_MASK_STAGE4.  | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Proves bare 0x0000 zero-bloat, legacy NEED_REG_READER 0x408F closure & full 0xFFFF / 0x1FFFF mount. | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Defines one NEED flag per stage and immediately latches OMNI_BEDROCK_ACTIVE_MASK into an enum.      | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Five Progressive Re-Entrant Floor 6 Inclusion Passes ]--------------------------------------------- | || [O.1.1] PASSES  ||
#include "bedrock/bedrock.h"                                                                                         // | || [O.1] INC_S0    ||
enum { OMNI_MASK_STAGE0 = (unsigned)OMNI_BEDROCK_ACTIVE_MASK };                                                      // | || [O.1] MSK_S0    ||
#define OMNI_BEDROCK_NEED_SENTINELS 1                                                                                // | || [O.1] NEED_S1   ||
#include "bedrock/bedrock.h"                                                                                         // | || [O.1] INC_S1    ||
enum { OMNI_MASK_STAGE1 = (unsigned)OMNI_BEDROCK_ACTIVE_MASK };                                                      // | || [O.1] MSK_S1    ||
#define OMNI_BEDROCK_NEED_SCAN 1                                                                                     // | || [O.1] NEED_S2   ||
#include "bedrock/bedrock.h"                                                                                         // | || [O.1] INC_S2    ||
enum { OMNI_MASK_STAGE2 = (unsigned)OMNI_BEDROCK_ACTIVE_MASK };                                                      // | || [O.1] MSK_S2    ||
#define OMNI_BEDROCK_NEED_REG_READER 1                                                                               // | || [O.1] NEED_S3   ||
#include "bedrock/bedrock.h"                                                                                         // | || [O.1] INC_S3    ||
enum { OMNI_MASK_STAGE3 = (unsigned)OMNI_BEDROCK_ACTIVE_MASK };                                                      // | || [O.1] MSK_S3    ||
#define OMNI_BEDROCK_NEED_ALL 1                                                                                      // | || [O.1] NEED_S4   ||
#include "bedrock/bedrock.h"                                                                                         // | || [O.1] INC_S4    ||
enum { OMNI_MASK_STAGE4 = (unsigned)OMNI_BEDROCK_ACTIVE_MASK };                                                      // | || [O.1] MSK_S4    ||
enum { OMNI_READERS_MASK_STAGE4 = (unsigned)OMNI_READERS_ACTIVE_MASK };                                              // | || [O.1] RMSK_S4   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Hosted Standard I/O Include | Z=0 FIREWALL ]-----------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Mounts <stdio.h> strictly after all 5 freestanding Floor 6 bedrock.h passes finish cleanly.         | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees zero libc headers leak into bedrock.h during any progressive re-entrant pass.            | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes <stdio.h> solely for stderr diagnostics and the Block 5 PASS stdout banner.                | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Hosted Standard Output Header ]-------------------------------------------------------------------- | || [O.2.1] STDIO   ||
#include <stdio.h>                                                                                                   // | || [O.2] INC_STDIO ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Hoisted Test Vectors, 65536 Mask Space & T4 Verdict Ontology | Z=0 BOUNDS ]----------------------------+ || [O.3] BOUNDS    ||
// || | DOC: WHAT - Hoists all test vectors, silicon resonance inputs, 65536 DAG bound & omnicode_c_orch_verdict enum.  | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Block 3 completely free of bare magic literals while locking exact expected ABI vectors.      | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Declares immutable unsigned constants and quad-state verdict enum in O.3.1.                         | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Hoisted Silicon/Radix/DAG Constants & T4 Verdict Enum ]-------------------------------------------- | || [O.3.1] VECTORS ||
#define OMNI_CORCH_MASK_SPACE OMNI_U_CONST(65536)                                                                    // | || [O.3] M_65536   ||
#define OMNI_CORCH_PTR_BITS_64 OMNI_U_CONST(64)                                                                      // | || [O.3] M_PB64    ||
#define OMNI_CORCH_PTR_BITS_32 OMNI_U_CONST(32)                                                                      // | || [O.3] M_PB32    ||
#define OMNI_CORCH_VW_79 OMNI_U_CONST(79)                                                                            // | || [O.3] M_V79     ||
#define OMNI_CORCH_VW_120 OMNI_U_CONST(120)                                                                          // | || [O.3] M_V120    ||
#define OMNI_CORCH_VW_142 OMNI_U_CONST(142)                                                                          // | || [O.3] M_V142    ||
#define OMNI_CORCH_VW_220 OMNI_U_CONST(220)                                                                          // | || [O.3] M_V220    ||
#define OMNI_CORCH_CL_32 OMNI_U_CONST(32)                                                                            // | || [O.3] M_CL32    ||
#define OMNI_CORCH_CL_48 OMNI_U_CONST(48)                                                                            // | || [O.3] M_CL48    ||
#define OMNI_CORCH_CL_64 OMNI_U_CONST(64)                                                                            // | || [O.3] M_CL64    ||
#define OMNI_CORCH_CL_96 OMNI_U_CONST(96)                                                                            // | || [O.3] M_CL96    ||
#define OMNI_CORCH_CL_128 OMNI_U_CONST(128)                                                                          // | || [O.3] M_CL128   ||
#define OMNI_CORCH_CL_256 OMNI_U_CONST(256)                                                                          // | || [O.3] M_CL256   ||
#define OMNI_CORCH_SIMD_8 OMNI_U_CONST(8)                                                                            // | || [O.3] M_SM8     ||
#define OMNI_CORCH_SIMD_16 OMNI_U_CONST(16)                                                                          // | || [O.3] M_SM16    ||
#define OMNI_CORCH_SIMD_24 OMNI_U_CONST(24)                                                                          // | || [O.3] M_SM24    ||
#define OMNI_CORCH_SLAB_288 OMNI_U_CONST(288)                                                                        // | || [O.3] M_SB288   ||
#define OMNI_CORCH_SLAB_576 OMNI_U_CONST(576)                                                                        // | || [O.3] M_SB576   ||
#define OMNI_CORCH_SLAB_1152 OMNI_U_CONST(1152)                                                                      // | || [O.3] M_SB1152  ||
#define OMNI_CORCH_STRIDE_224 OMNI_U_CONST(224)                                                                      // | || [O.3] M_ST224   ||
#define OMNI_CORCH_STRIDE_256 OMNI_U_CONST(256)                                                                      // | || [O.3] M_ST256   ||
#define OMNI_CORCH_DEC64_VAL 17179869184ULL                                                                          // | || [O.3] M_D64     ||
#define OMNI_CORCH_HEX64_VAL 0x0000800000001000ULL                                                                   // | || [O.3] M_H64     ||
#define OMNI_CORCH_REG_Z0_W 99ULL                                                                                    // | || [O.3] M_RZ0     ||
#define OMNI_CORCH_REG_SELF_W 42ULL                                                                                  // | || [O.3] M_RSLF    ||
#define OMNI_CORCH_REG_N13_W 0x1234ULL                                                                               // | || [O.3] M_RN13    ||
#define OMNI_CORCH_REG_N13 (-13)                                                                                     // | || [O.3] M_IN13    ||
#define OMNI_CORCH_REG_OOB_N (-14)                                                                                   // | || [O.3] M_ION     ||
#define OMNI_CORCH_REG_OOB_P 14                                                                                      // | || [O.3] M_IOP     ||
#define OMNI_CORCH_DR_POS OMNI_U_CONST(0x0003)                                                                       // | || [O.3] M_DRP     ||
#define OMNI_CORCH_DR_NEG OMNI_U_CONST(0x0002)                                                                       // | || [O.3] M_DRN     ||
#define OMNI_CORCH_BAD_DAG OMNI_U_CONST(0x0002)                                                                      // | || [O.3] M_BDG     ||
#define OMNI_CORCH_SRAM_TOTAL OMNI_U_CONST(9984)                                                                     // | || [O.3] M_9984    ||
#define OMNI_CORCH_C_MIN_TIER OMNI_U_CONST(9)                                                                        // | || [O.3] M_C9      ||
#define OMNI_CORCH_CXX_MIN_TIER OMNI_U_CONST(20)                                                                     // | || [O.3] M_CXX20   ||
#define OMNI_CORCH_POISON_MAGIC OMNI_U_CONST(0xDEADBEEF)                                                             // | || [O.3] M_POIS    ||
enum omnicode_c_orch_verdict {                                                                                       // | || [O.3] EN_VRD    ||
  OMNI_CORCH_PROCEED = 1,                                                                                            // | || [O.3] VR_P1     ||
  OMNI_CORCH_AWAIT = 0,                                                                                              // | || [O.3] VR_0      ||
  OMNI_CORCH_ROLLBACK = -1,                                                                                          // | || [O.3] VR_N1     ||
  OMNI_CORCH_HALT = -2                                                                                               // | || [O.3] VR_N2     ||
};                                                                                                                   // | || [O.3] EN_VRDE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Independent 16-Limb Monotonic Prerequisite Oracle | Z=0 SURFACE ]--------------------------------------+ || [O.4] SURFACE   ||
// || | DOC: WHAT - Declares independent REQ[0..15] prerequisite table to cross-check bedrock.h across 65,536 masks.    | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures DAG coherence is verified by an external oracle rather than a tautological self-check.      | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Returns exact downward limb prerequisite bitmask for limb index 0..15 cleanly without heap use.     | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Independent 16-Limb Downward Prerequisite Oracle Helper ]------------------------------------------ | || [O.4.1] ORACLE  ||
/** @brief Independent oracle returning expected downward prerequisite mask for limb bit 0..15. */                   // | || [O.4] DOC_ORQ   ||
OMNI_NODISCARD static inline uint16_t c_orch_expected_req_bit(unsigned bit_idx) OMNI_NOEXCEPT {                      // | || [O.4] FN_ORQ    ||
  static const uint16_t k_exp[OMNI_BEDROCK_LIMB_COUNT] = {                                                           // | || [O.4] ORQ_TBL   ||
      (uint16_t)0x0000U, (uint16_t)0x0001U, (uint16_t)0x0001U, (uint16_t)0x0001U,                                    // | || [O.4] ORQ_0_3   ||
      (uint16_t)0x0001U, (uint16_t)0x0001U, (uint16_t)0x000FU, (uint16_t)0x000DU,                                    // | || [O.4] ORQ_4_7   ||
      (uint16_t)0x008DU, (uint16_t)0x008DU, (uint16_t)0x03CFU, (uint16_t)0x07DFU,                                    // | || [O.4] ORQ_8_11  ||
      (uint16_t)0x009DU, (uint16_t)0x0FDFU, (uint16_t)0x0003U, (uint16_t)0x0FDFU                                     // | || [O.4] ORQ_12_15 ||
  };                                                                                                                 // | || [O.4] ORQ_END   ||
  if (bit_idx >= (unsigned)OMNI_BEDROCK_LIMB_COUNT) { return (uint16_t)OMNI_BEDROCK_MASK_ALL; }                      // | || [O.4] ORQ_OOB   ||
  return k_exp[bit_idx];                                                                                             // | || [O.4] ORQ_RET   ||
}                                                                                                                    // | || [O.4] FN_ORQE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Flips each breaker switch one step at a time and checks that unasked parts stay off.   : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Captures OMNI_MASK_STAGE0..STAGE4 (0x0000..0xFFFF) + 0x1FFFF readers    : || [Z:-1] ENGINE   ||
// ||   :   across 5 re-entrant bedrock.h includes with zero libc leakage and an independent 16-limb DAG oracle.        : || [Z:-1] ENGINE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_probe | hosted_io=true | zero_heap=true | omni_null=true | stages=5                   : || [O.6] PROMISE   ||
// ||   : Stage 0..4 bitmasks latched without malloc or header collisions; yielding cleanly to Block 3 probes.          : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Chassis, BDK5/DualRail16, 512B ZP & 65536-DAG Oracle       || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Chassis/Radix/RegBank | [B.2] BDK5/DualRail16/512B | [B.3] 65536-DAG | [B.4] WHY    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart & Floor 6 Orchestrator Cogs (B.1..B.3 -> B.4) | Z=0 NAVIGATION MAP ]----------------+ || [B.0] Z=0 BOX   ||
// || | B.0 Internal Flow (Y-Space): [O.6] -> [B.1] Chassis/RegBank -> [B.2] BDK5/DualRail16 -> [B.3] 65536-DAG -> B.4  | || [B.0] FLOW      ||
// || | - [B.1] [Square]   Chassis & RegBank : 64B alignment, ChassisProbe, silicon resonance, 64-bit radix & RegBank.  | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> BDK5 & DualRail16 : 128B BDK5, 8B cfg, 20B FC, execute, 0x05E3/0x05E4/0x05E6 & 512B ZP.      | || [B.0] COG_2     ||
// || | - [B.3] {Circle}   65536-DAG Oracle  : Exhaustive 65,536-mask 16-limb coherence + close_mask idempotence proof. | || [B.0] COG_3     ||
// || | - [B.4]            Dual WHY/Contract : Locks zero-heap 3-subsystem c_probe body contract ahead of Block 4.      | || [B.0] COG_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Host Chassis, Silicon Cells, 64-Bit Radix & RegBank Probes | Z=0 COGS ]-----------------------+ || [B.1] Z=0 BOX   ||
// || | DOC: WHAT - Checks 64B alignment, host chassis viewports, silicon resonance, 64-bit radix & 27-slot RegBank.    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Floor 1..3 foundational silicon surfaces stay intact when mounted through Floor 6 capstone.| || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Exercises stack-aligned slab/bank, compile-time chassis probe, radix parsers & Z0/OOB traps.        | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Aligned Slab, ChassisProbe, Silicon Classifiers, Radix Parsers & RegBank Probe ]------------------- | || [B.1.1] CHASSIS ||
/** @brief Verifies 64B alignment, chassis resonance, 64-bit radix & 27-slot RegBank. */                             // | || [B.1] DOC_CPDM  ||
static int check_profile_decoders_and_macros(void) {                                                                 // | || [B.1] FN_CPDM   ||
  static const char s_u64[] = "17179869184";                                                                         // | || [B.1] S_U64     ||
  static const char s_hx64[] = "0x0000800000001000";                                                                 // | || [B.1] S_HX64    ||
  static const char s_bad_dec[] = "12x";                                                                             // | || [B.1] S_BAD1    ||
  static const char s_bad_hex[] = "0xZZ";                                                                            // | || [B.1] S_BAD2    ||
  omni_slice_t sl_u64;                                                                                               // | || [B.1] VAR_SL1   ||
  omni_slice_t sl_hx64;                                                                                              // | || [B.1] VAR_SL2   ||
  omni_slice_t sl_bad;                                                                                               // | || [B.1] VAR_BAD   ||
  uint64_t val64 = 0ULL;                                                                                             // | || [B.1] VAR_V64   ||
  OMNI_CACHELINE_ALIGNED omnicode_regbank_t bank;                                                                    // | || [B.1] VAR_BNK   ||
  OMNI_CACHELINE_ALIGNED uint8_t aligned_slab[OMNI_VAULT_SLAB_BYTES_IDEAL];                                          // | || [B.1] VAR_SLB   ||
  uint64_t reg_out = 0ULL;                                                                                           // | || [B.1] VAR_ROUT  ||
  omnicode_chassis_probe_t chassis;                                                                                  // | || [B.1] VAR_CHP   ||
  uintptr_t slab_addr = 0U;                                                                                          // | || [B.1] VAR_SADR  ||
  uintptr_t bank_addr = 0U;                                                                                          // | || [B.1] VAR_BADR  ||
  aligned_slab[0] = (uint8_t)'A';                                                                                    // | || [B.1] SLB_0     ||
  aligned_slab[OMNI_VAULT_SLAB_BYTES_IDEAL - 1U] = (uint8_t)'Z';                                                     // | || [B.1] SLB_END   ||
  slab_addr = (uintptr_t)(const void *)aligned_slab;                                                                 // | || [B.1] SLB_PTR   ||
  bank_addr = (uintptr_t)(const void *)&bank;                                                                        // | || [B.1] BNK_PTR   ||
  if ((slab_addr % OMNI_CACHELINE_BYTES) != 0U || (bank_addr % OMNI_CACHELINE_BYTES) != 0U) {                        // | || [B.1] CHK_ALN   ||
    (void)fprintf(stderr, "[ERR ] OMNI_CACHELINE_ALIGNED slab or RegBank misaligned\n");                             // | || [B.1] ERR_ALN   ||
    return 1;                                                                                                        // | || [B.1] RET_ALN   ||
  }                                                                                                                  // | || [B.1] END_ALN   ||
  chassis = omni_chassis_probe_compile_time();                                                                       // | || [B.1] GET_CHP   ||
  if (chassis.ptr_bits != OMNI_CORCH_PTR_BITS_64 && chassis.ptr_bits != OMNI_CORCH_PTR_BITS_32) {                    // | || [B.1] CHK_PTR   ||
    (void)fprintf(stderr, "[ERR ] Invalid chassis ptr_bits=%u\n", (unsigned)chassis.ptr_bits);                       // | || [B.1] ERR_PTR   ||
    return 1;                                                                                                        // | || [B.1] RET_PTR   ||
  }                                                                                                                  // | || [B.1] END_PTR   ||
  if (chassis.view_cols_min != OMNI_VIEW_COLS_RESCUE                                                                 // | || [B.1] CHK_VW1   ||
      || chassis.view_cols_max != OMNI_VIEW_COLS_SOVEREIGN                                                           // | || [B.1] CHK_VW2A  ||
      || chassis.default_tier != OMNI_TIER_MIN) {                                                                    // | || [B.1] CHK_VW2B  ||
    (void)fprintf(stderr, "[ERR ] Invalid chassis view bounds or default tier\n");                                   // | || [B.1] ERR_VW    ||
    return 1;                                                                                                        // | || [B.1] RET_VW    ||
  }                                                                                                                  // | || [B.1] END_VW    ||
  if (omni_chassis_select_view_cols(0U) != OMNI_VIEW_COLS_RESCUE                                                     // | || [B.1] SV_1A     ||
      || omni_chassis_select_view_cols(OMNI_CORCH_VW_79) != OMNI_VIEW_COLS_RESCUE                                    // | || [B.1] SV_1B     ||
      || omni_chassis_select_view_cols(OMNI_VIEW_COLS_COMPACT) != OMNI_VIEW_COLS_COMPACT                             // | || [B.1] SV_2A     ||
      || omni_chassis_select_view_cols(OMNI_CORCH_VW_120) != OMNI_VIEW_COLS_COMPACT                                  // | || [B.1] SV_2B     ||
      || omni_chassis_select_view_cols(OMNI_VIEW_COLS_CONTENT) != OMNI_VIEW_COLS_CONTENT                             // | || [B.1] SV_3A     ||
      || omni_chassis_select_view_cols(OMNI_CORCH_VW_142) != OMNI_VIEW_COLS_CONTENT                                  // | || [B.1] SV_3B     ||
      || omni_chassis_select_view_cols(OMNI_VIEW_COLS_SOVEREIGN) != OMNI_VIEW_COLS_SOVEREIGN                         // | || [B.1] SV_4A     ||
      || omni_chassis_select_view_cols(OMNI_CORCH_VW_220) != OMNI_VIEW_COLS_SOVEREIGN) {                             // | || [B.1] SV_4B     ||
    (void)fprintf(stderr, "[ERR ] Chassis view width selector mismatch\n");                                          // | || [B.1] ERR_SV    ||
    return 1;                                                                                                        // | || [B.1] RET_SV    ||
  }                                                                                                                  // | || [B.1] END_SV    ||
  if (omni_silicon_classify_cacheline(OMNI_CORCH_CL_32) != OMNI_TIER_MIN                                             // | || [B.1] CL_1      ||
      || omni_silicon_classify_cacheline(OMNI_CORCH_CL_64) != OMNI_TIER_IDEAL                                        // | || [B.1] CL_2      ||
      || omni_silicon_classify_cacheline(OMNI_CORCH_CL_128) != OMNI_TIER_MAX                                         // | || [B.1] CL_3      ||
      || omni_silicon_classify_cacheline(0U) != OMNI_TIER_NULL                                                       // | || [B.1] CL_4      ||
      || omni_silicon_classify_cacheline(OMNI_CORCH_CL_48) != OMNI_TIER_NULL                                         // | || [B.1] CL_5      ||
      || omni_silicon_classify_cacheline(OMNI_CORCH_CL_96) != OMNI_TIER_NULL                                         // | || [B.1] CL_6      ||
      || omni_silicon_classify_cacheline(OMNI_CORCH_CL_256) != OMNI_TIER_NULL) {                                     // | || [B.1] CL_7      ||
    (void)fprintf(stderr, "[ERR ] Cacheline classification resonance mismatch\n");                                   // | || [B.1] ERR_CL    ||
    return 1;                                                                                                        // | || [B.1] RET_CL    ||
  }                                                                                                                  // | || [B.1] END_CL    ||
  if (omni_silicon_classify_simd(OMNI_CORCH_SIMD_8) != OMNI_TIER_MIN                                                 // | || [B.1] SM_1      ||
      || omni_silicon_classify_simd(OMNI_CORCH_SIMD_16) != OMNI_TIER_MIN                                             // | || [B.1] SM_2      ||
      || omni_silicon_classify_simd(OMNI_CORCH_CL_32) != OMNI_TIER_IDEAL                                             // | || [B.1] SM_3      ||
      || omni_silicon_classify_simd(OMNI_CORCH_CL_64) != OMNI_TIER_MAX                                               // | || [B.1] SM_4      ||
      || omni_silicon_classify_simd(0U) != OMNI_TIER_NULL                                                            // | || [B.1] SM_5      ||
      || omni_silicon_classify_simd(OMNI_CORCH_SIMD_24) != OMNI_TIER_NULL) {                                         // | || [B.1] SM_6      ||
    (void)fprintf(stderr, "[ERR ] SIMD classification resonance mismatch\n");                                        // | || [B.1] ERR_SM    ||
    return 1;                                                                                                        // | || [B.1] RET_SM    ||
  }                                                                                                                  // | || [B.1] END_SM    ||
  if (omni_silicon_slab_bytes(OMNI_CORCH_CL_32) != OMNI_CORCH_SLAB_288                                               // | || [B.1] SB_1      ||
      || omni_silicon_slab_bytes(OMNI_CORCH_CL_64) != OMNI_CORCH_SLAB_576                                            // | || [B.1] SB_2A     ||
      || omni_silicon_slab_bytes(OMNI_CORCH_CL_128) != OMNI_CORCH_SLAB_1152                                          // | || [B.1] SB_2B     ||
      || omni_silicon_slab_bytes(OMNI_CORCH_CL_48) != 0U                                                             // | || [B.1] SB_2C     ||
      || omni_silicon_regbank_stride(OMNI_CORCH_CL_32) != OMNI_CORCH_STRIDE_224                                      // | || [B.1] SB_3A     ||
      || omni_silicon_regbank_stride(OMNI_CORCH_CL_64) != OMNI_CORCH_STRIDE_256                                      // | || [B.1] SB_3B     ||
      || omni_silicon_regbank_stride(OMNI_CORCH_CL_128) != OMNI_CORCH_STRIDE_256                                     // | || [B.1] SB_4A     ||
      || omni_silicon_regbank_stride(OMNI_CORCH_CL_96) != 0U) {                                                      // | || [B.1] SB_4B     ||
    (void)fprintf(stderr, "[ERR ] Slab or RegBank stride resonance mismatch\n");                                     // | || [B.1] ERR_SB    ||
    return 1;                                                                                                        // | || [B.1] RET_SB    ||
  }                                                                                                                  // | || [B.1] END_SB    ||
  sl_u64.ptr = s_u64;                                                                                                // | || [B.1] SL64_P    ||
  sl_u64.len = sizeof(s_u64) - 1U;                                                                                   // | || [B.1] SL64_L    ||
  sl_hx64.ptr = s_hx64;                                                                                              // | || [B.1] SLH_P     ||
  sl_hx64.len = sizeof(s_hx64) - 1U;                                                                                 // | || [B.1] SLH_L     ||
  if (OMNI_UNLIKELY(!OMNI_BEDROCK_MASK_OK() || !OMNI_BEDROCK_PREFLIGHT_OK())) {                                      // | || [B.1] PF_CHK    ||
    (void)fprintf(stderr, "[ERR ] OMNI_BEDROCK_PREFLIGHT_OK() returned false\n");                                    // | || [B.1] ERR_PF    ||
    return 1;                                                                                                        // | || [B.1] RET_PF    ||
  }                                                                                                                  // | || [B.1] END_PF    ||
  if (OMNI_UNLIKELY(!omni_parse_u64_slice(sl_u64, &val64) || val64 != OMNI_CORCH_DEC64_VAL)) {                       // | || [B.1] D64_CHK   ||
    (void)fprintf(stderr, "[ERR ] 64-bit decimal profile parse failed\n");                                           // | || [B.1] ERR_D64   ||
    return 1;                                                                                                        // | || [B.1] RET_D64   ||
  }                                                                                                                  // | || [B.1] END_D64   ||
  if (OMNI_UNLIKELY(!omni_parse_hex_u64_slice(sl_hx64, &val64) || val64 != OMNI_CORCH_HEX64_VAL)) {                  // | || [B.1] H64_CHK1  ||
    (void)fprintf(stderr, "[ERR ] 64-bit hex profile parse failed\n");                                               // | || [B.1] ERR_H64   ||
    return 1;                                                                                                        // | || [B.1] RET_H64   ||
  }                                                                                                                  // | || [B.1] END_H64   ||
  sl_bad.ptr = s_bad_dec;                                                                                            // | || [B.1] BD1_P     ||
  sl_bad.len = sizeof(s_bad_dec) - 1U;                                                                               // | || [B.1] BD1_L     ||
  if (omni_parse_u64_slice(sl_bad, &val64)) {                                                                        // | || [B.1] BD1_CHK   ||
    (void)fprintf(stderr, "[ERR ] Malformed decimal unexpectedly succeeded\n");                                      // | || [B.1] BD1_ERR   ||
    return 1;                                                                                                        // | || [B.1] BD1_RET   ||
  }                                                                                                                  // | || [B.1] BD1_END   ||
  sl_bad.ptr = s_bad_hex;                                                                                            // | || [B.1] BD2_P     ||
  sl_bad.len = sizeof(s_bad_hex) - 1U;                                                                               // | || [B.1] BD2_L     ||
  if (omni_parse_hex_u64_slice(sl_bad, &val64)) {                                                                    // | || [B.1] BD2_CHK   ||
    (void)fprintf(stderr, "[ERR ] Malformed hex unexpectedly succeeded\n");                                          // | || [B.1] BD2_ERR   ||
    return 1;                                                                                                        // | || [B.1] BD2_RET   ||
  }                                                                                                                  // | || [B.1] BD2_END   ||
  omni_regbank_init(&bank);                                                                                          // | || [B.1] RB_INIT   ||
  if (!omni_regbank_write(&bank, 0, OMNI_CORCH_REG_Z0_W)                                                             // | || [B.1] RB_Z0A    ||
      || !omni_regbank_read(&bank, 0, &reg_out) || reg_out != 0ULL) {                                                // | || [B.1] RB_Z0B    ||
    (void)fprintf(stderr, "[ERR ] Z0 zero-sink failed to drop write\n");                                             // | || [B.1] ERR_Z0    ||
    return 1;                                                                                                        // | || [B.1] RET_Z0    ||
  }                                                                                                                  // | || [B.1] END_Z0    ||
  if (!omni_regbank_write(&bank, OMNI_REG_SELF, OMNI_CORCH_REG_SELF_W)                                               // | || [B.1] RB_RW1    ||
      || !omni_regbank_read(&bank, OMNI_REG_SELF, &reg_out) || reg_out != OMNI_CORCH_REG_SELF_W) {                   // | || [B.1] RB_RW2    ||
    (void)fprintf(stderr, "[ERR ] Transitive RegBank positive R/W failed\n");                                        // | || [B.1] ERR_RW    ||
    return 1;                                                                                                        // | || [B.1] RET_RW    ||
  }                                                                                                                  // | || [B.1] END_RW    ||
  if (!omni_regbank_write(&bank, OMNI_CORCH_REG_N13, OMNI_CORCH_REG_N13_W)                                           // | || [B.1] RB_NG1    ||
      || !omni_regbank_read(&bank, OMNI_CORCH_REG_N13, &reg_out)                                                     // | || [B.1] RB_NG2A   ||
      || reg_out != OMNI_CORCH_REG_N13_W) {                                                                          // | || [B.1] RB_NG2B   ||
    (void)fprintf(stderr, "[ERR ] Transitive RegBank negative -13 R/W failed\n");                                    // | || [B.1] ERR_NG    ||
    return 1;                                                                                                        // | || [B.1] RET_NG    ||
  }                                                                                                                  // | || [B.1] END_NG    ||
  if (omni_regbank_read(&bank, OMNI_CORCH_REG_OOB_N, &reg_out)                                                       // | || [B.1] RB_OOB1   ||
      || omni_regbank_write(&bank, OMNI_CORCH_REG_OOB_P, 1ULL)) {                                                    // | || [B.1] RB_OOB2   ||
    (void)fprintf(stderr, "[ERR ] Out-of-bounds RegBank access escaped\n");                                          // | || [B.1] ERR_OOB   ||
    return 1;                                                                                                        // | || [B.1] RET_OOB   ||
  }                                                                                                                  // | || [B.1] END_OOB   ||
  return 0;                                                                                                          // | || [B.1] RET_OK    ||
}                                                                                                                    // | || [B.1] FN_CPDME  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Floor 6 BDK5 POD, DualRail16 0x05E4 Trap, Execute & 512B Zero-Page | Z=0 COGS ]-------------+ || [B.2] Z=0 BOX   ||
// || | DOC: WHAT - Verifies 128B BDK5 POD, 8B cfg, 20B Flight Card, execute, 0x05E3..0x05E6 traps & 512B Zero-Page.    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Floor 6 capstone PODs reject poison magic/DualRail16 conflicts and honor 512B sector lock. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Exercises fallback/validate/execute/dual_rail16_validate on stack PODs with zero heap allocation.   | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: BDK5 POD, Cfg, Flight Card, DualRail16 Conflict (0x05E4) & 512B Zero-Page Verifier ]--------------- | || [B.2.1] BDK5    ||
/** @brief Verifies 128B BDK5, 8B cfg, 20B Flight Card, DualRail16 0x05E4 & 512B Zero-Page. */                       // | || [B.2] DOC_BDK   ||
static int check_bdk5_dual_rail16_and_zero_page(void) {                                                              // | || [B.2] FN_BDK    ||
  omnicode_bedrock_spec_table_t tbl;                                                                                 // | || [B.2] BK_TBL    ||
  omnicode_bedrock_cfg_t cfg;                                                                                        // | || [B.2] BK_CFG    ||
  omnicode_bedrock_cfg_t out_cfg;                                                                                    // | || [B.2] BK_OCFG   ||
  omnicode_bedrock_flight_card_t fc;                                                                                 // | || [B.2] BK_FC     ||
  uint16_t err = 0U;                                                                                                 // | || [B.2] BK_ERR    ||
  omnicode_bedrock_hub_status_t st = OMNI_BEDROCK_HUB_AWAIT;                                                         // | || [B.2] BK_ST     ||
  if (omni_bedrock_table_fallback(&tbl) != OMNI_BEDROCK_HUB_PROCEED                                                  // | || [B.2] BK_T1     ||
      || omni_bedrock_table_validate(&tbl) != OMNI_BEDROCK_HUB_PROCEED                                               // | || [B.2] BK_T2     ||
      || tbl.spec_magic != (uint32_t)OMNI_BEDROCK_SPEC_MAGIC) {                                                      // | || [B.2] BK_T3     ||
    (void)fprintf(stderr, "[ERR ] BDK5 spec table fallback/validate failed\n");                                      // | || [B.2] BK_TE     ||
    return 1;                                                                                                        // | || [B.2] BK_TR     ||
  }                                                                                                                  // | || [B.2] BK_TC     ||
  tbl.spec_magic = (uint32_t)OMNI_CORCH_POISON_MAGIC;                                                                // | || [B.2] BK_POIS   ||
  if (omni_bedrock_table_validate(&tbl) != OMNI_BEDROCK_HUB_HALT) {                                                  // | || [B.2] BK_PCHK   ||
    (void)fprintf(stderr, "[ERR ] BDK5 poison magic did not trigger HALT\n");                                        // | || [B.2] BK_PE     ||
    return 1;                                                                                                        // | || [B.2] BK_PR     ||
  }                                                                                                                  // | || [B.2] BK_PC     ||
  if (omni_bedrock_cfg_fallback(&cfg) != OMNI_BEDROCK_HUB_PROCEED                                                    // | || [B.2] BK_C1     ||
      || omni_bedrock_cfg_validate(&cfg) != OMNI_BEDROCK_HUB_PROCEED) {                                              // | || [B.2] BK_C2     ||
    (void)fprintf(stderr, "[ERR ] Bedrock 8B cfg fallback/validate failed\n");                                       // | || [B.2] BK_CE     ||
    return 1;                                                                                                        // | || [B.2] BK_CR     ||
  }                                                                                                                  // | || [B.2] BK_CC     ||
  st = omni_bedrock_dual_rail16_validate(                                                                            // | || [B.2] BK_DR1    ||
      (uint16_t)OMNI_CORCH_DR_POS, (uint16_t)OMNI_CORCH_DR_NEG, &err);                                               // | || [B.2] BK_DR2    ||
  if (st != OMNI_BEDROCK_HUB_ROLLBACK || err != (uint16_t)OMNI_BEDROCK_ERR_DUAL_RAIL16) {                            // | || [B.2] BK_DR3    ||
    (void)fprintf(stderr, "[ERR ] DualRail16 overlap trap (0x05E4) failed\n");                                       // | || [B.2] BK_DRE    ||
    return 1;                                                                                                        // | || [B.2] BK_DRR    ||
  }                                                                                                                  // | || [B.2] BK_DRC    ||
  st = omni_bedrock_dual_rail16_validate((uint16_t)OMNI_CORCH_BAD_DAG, 0U, &err);                                    // | || [B.2] BK_DG1    ||
  if (st != OMNI_BEDROCK_HUB_ROLLBACK || err != (uint16_t)OMNI_BEDROCK_ERR_INCOHERENT_DAG) {                         // | || [B.2] BK_DG2    ||
    (void)fprintf(stderr, "[ERR ] Incoherent DAG trap (0x05E3) failed\n");                                           // | || [B.2] BK_DGE    ||
    return 1;                                                                                                        // | || [B.2] BK_DGR    ||
  }                                                                                                                  // | || [B.2] BK_DGC    ||
  st = omni_bedrock_dual_rail16_validate((uint16_t)OMNI_CORCH_DR_POS, 0U, &err);                                     // | || [B.2] BK_AW1    ||
  if (st != OMNI_BEDROCK_HUB_AWAIT || err != (uint16_t)OMNI_BEDROCK_ERR_PARTIAL_AWAIT) {                             // | || [B.2] BK_AW2    ||
    (void)fprintf(stderr, "[ERR ] Partial coherent stage hold (0x05E6) failed\n");                                   // | || [B.2] BK_AWE    ||
    return 1;                                                                                                        // | || [B.2] BK_AWR    ||
  }                                                                                                                  // | || [B.2] BK_AWC    ||
  st = omni_bedrock_execute(&cfg, (uint16_t)OMNI_BEDROCK_MASK_ALL, 0U, &out_cfg, &fc);                               // | || [B.2] BK_EX1    ||
  if (st != OMNI_BEDROCK_HUB_PROCEED || fc.commit_ok != 1U                                                           // | || [B.2] BK_EX2    ||
      || fc.baton_mask != (uint16_t)OMNI_BEDROCK_MASK_ALL) {                                                         // | || [B.2] BK_EX3    ||
    (void)fprintf(stderr, "[ERR ] omni_bedrock_execute(0xFFFF) failed\n");                                           // | || [B.2] BK_EXE    ||
    return 1;                                                                                                        // | || [B.2] BK_EXR    ||
  }                                                                                                                  // | || [B.2] BK_EXC    ||
  if (OMNI_LMK_ZERO_PAGE_BUDGET_BYTES != OMNI_FS_SECTOR_BYTES_ABS) {                                                 // | || [B.2] BK_ZP1    ||
    (void)fprintf(stderr, "[ERR ] 512B Zero-Page / FS sector invariant drifted\n");                                  // | || [B.2] BK_ZPE    ||
    return 1;                                                                                                        // | || [B.2] BK_ZPR    ||
  }                                                                                                                  // | || [B.2] BK_ZPC    ||
  return 0;                                                                                                          // | || [B.2] BK_OK     ||
}                                                                                                                    // | || [B.2] FN_BDKE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Exhaustive 65,536-Mask 16-Limb DAG Coherence & Closure Oracle | Z=0 COGS ]--------------------+ || [B.3] Z=0 BOX   ||
// || | DOC: WHAT - Sweeps all 65,536 16-bit masks verifying omni_bedrock_mask_is_coherent() & close_mask() oracle.     | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees every subset of the 16 monotonic limbs satisfies downward closure with zero cycles.      | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks every mask 0x0000..0xFFFF against c_orch_expected_req_bit() and verifies closure idempotence.| || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Exhaustive 65,536-State 16-Limb DAG Coherence & Closure Idempotence Sweep ]------------------------ | || [B.3.1] DAG65K  ||
/** @brief Independent 16-limb monotonic DAG coherence predicate over mask 0x0000..0xFFFF. */                        // | || [B.3] DOC_EDAG  ||
static bool expected_c_dag_coherent(unsigned mask) {                                                                 // | || [B.3] FN_EDAG   ||
  unsigned bit = 0U;                                                                                                 // | || [B.3] ED_BIT    ||
  if (mask > (unsigned)OMNI_BEDROCK_MASK_ALL) { return false; }                                                      // | || [B.3] ED_HI     ||
  for (bit = 0U; bit < (unsigned)OMNI_BEDROCK_LIMB_COUNT; ++bit) {                                                   // | || [B.3] ED_LP     ||
    if ((mask & (1U << bit)) != 0U) {                                                                                // | || [B.3] ED_SET    ||
      const unsigned need = (unsigned)c_orch_expected_req_bit(bit);                                                  // | || [B.3] ED_NEED   ||
      if ((mask & need) != need) { return false; }                                                                   // | || [B.3] ED_FAIL   ||
    }                                                                                                                // | || [B.3] ED_END    ||
  }                                                                                                                  // | || [B.3] ED_LPE    ||
  return true;                                                                                                       // | || [B.3] ED_OK     ||
}                                                                                                                    // | || [B.3] FN_EDAGE  ||
/** @brief Sweeps all 65,536 masks verifying DAG coherence and close_mask() superset/idempotence. */                 // | || [B.3] DOC_CDAG  ||
static int check_c_dag_truth_table(unsigned *out_coherent) {                                                         // | || [B.3] FN_CDAG   ||
  unsigned mask = 0U;                                                                                                // | || [B.3] CD_MSK    ||
  unsigned coherent = 0U;                                                                                            // | || [B.3] CD_COH    ||
  for (mask = 0U; mask < (unsigned)OMNI_CORCH_MASK_SPACE; ++mask) {                                                  // | || [B.3] CD_LP     ||
    bool got = omni_bedrock_mask_is_coherent(mask);                                                                  // | || [B.3] CD_GOT    ||
    bool exp = expected_c_dag_coherent(mask);                                                                        // | || [B.3] CD_EXP    ||
    uint16_t closed = omni_bedrock_close_mask((uint16_t)mask);                                                       // | || [B.3] CD_CLS    ||
    if (got != exp) {                                                                                                // | || [B.3] CD_EQ     ||
      (void)fprintf(stderr, "[ERR ] 16-bit DAG coherence mismatch at 0x%04X\n", mask);                               // | || [B.3] CD_ERR    ||
      return 1;                                                                                                      // | || [B.3] CD_RET    ||
    }                                                                                                                // | || [B.3] CD_EQE    ||
    if (((unsigned)closed & mask) != mask || !omni_bedrock_mask_is_coherent((unsigned)closed)                        // | || [B.3] CD_CL1    ||
        || omni_bedrock_close_mask(closed) != closed) {                                                              // | || [B.3] CD_CL2    ||
      (void)fprintf(stderr, "[ERR ] 16-bit DAG close_mask failed at 0x%04X -> 0x%04X\n",                             // | || [B.3] CD_CLE1   ||
                    mask, (unsigned)closed);                                                                         // | || [B.3] CD_CLE2   ||
      return 1;                                                                                                      // | || [B.3] CD_CLR    ||
    }                                                                                                                // | || [B.3] CD_CLC    ||
    if (got) { coherent += 1U; }                                                                                     // | || [B.3] CD_INC    ||
  }                                                                                                                  // | || [B.3] CD_LPE    ||
  if (coherent == 0U || coherent >= (unsigned)OMNI_CORCH_MASK_SPACE) {                                               // | || [B.3] CD_CHK    ||
    (void)fprintf(stderr, "[ERR ] Degenerate 16-bit DAG coherent count: %u\n", coherent);                            // | || [B.3] CD_ERR2   ||
    return 1;                                                                                                        // | || [B.3] CD_RET2   ||
  }                                                                                                                  // | || [B.3] CD_CHKE   ||
  if (out_coherent != OMNI_NULL) { *out_coherent = coherent; }                                                       // | || [B.3] CD_OUT    ||
  return 0;                                                                                                          // | || [B.3] CD_OK     ||
}                                                                                                                    // | || [B.3] FN_CDAGE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: Dual-Audience Operational Rationale & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Confirms 64B alignment, BDK5/DualRail16, 512B budget & all 65,536 switch combos.       : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero heap allocation across C99..C23/C++20..23 runtime & 16-bit DAG.    : || [Z:-1] ENGINE   ||
// ||   : @body_contract class=c_probe | domain=tests | archetype=operational | subsystems=3 | zero_heap=true           : || [B.4] CONTRACT  ||
// ||   : @body_contract+ omni_null=true | no_leak=true                                                                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] 12 Static Pins, 1 Tripwire, Self-Audit & DAR Bench         | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static Pins | [A.2] Self-Audit | [A.3] Quad Gate | [A.4] DAR | [A.5] Proof    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]------------------------------------+ || [A.0] INDEX     ||
// || | - [A.1] [VERIFY]   : 12 static pins locking Stages 0..4 (0x0000..0xFFFF), BDK5/cfg/FC, 512B ZP & 6T SRAM.       | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] : Pure in-memory c_orchestrator_self_audit() verifying bedrock/readers/DAG & core audits.    | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   : OMNI_TRIPWIRE + 4-Signal Quad triad gate routing +1/0/-1/-2 into Block 5 main().           | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   : 4-Signal Quad + DAR_MAP 1..4 binding Floor 6 orchestrator faults to 0x05E1..0x05E6.        | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    : VALID+SOUND Proof Sheet lock before Block 5 main() executes.                               | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      : Dual WHY & honest @audit_contract yielding across AUDIT --> CLOSING cleanly.               | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (12 Split-Guard, BDK5, Zero-Page & 6T SRAM Pins) | Z=0 PINS ]---------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Pins Stages 0..4 (0x0000..0xFFFF), 0x1FFFF readers, PASS1=0x3F, BDK5/cfg/FC, 512B ZP & 9984T SRAM.  | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compile immediately if any split-guard leaks headers or breaks Track 0 silicon ABI widths.    | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Emits 12 OMNI_STATIC_ASSERT calipers across all 6 C99..C23 & C++20..23 compiler dialects.           | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (12/12 pins pass) | 0=AWAIT (N/A) | -1=ROLLBACK/NULL=HALT (compile-time ABI break)      | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Twelve Compile-Time Split-Guard, BDK5 POD, Zero-Page & 6T SRAM Calipers ]-------------------------- | || [A.1.1] PINS    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_S0A   ||
    OMNI_MASK_STAGE0 == OMNI_BEDROCK_MASK_NONE, orch_stage0_zero_bloat,                                              // | || [A.1] PIN_S0B   ||
    "Bare bedrock.h must keep active mask 0x0000");                                                                  // | || [A.1] PIN_S0C   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_S1A   ||
    OMNI_MASK_STAGE1 == OMNI_BEDROCK_BIT_SENTINELS, orch_stage1_sentinels_only,                                      // | || [A.1] PIN_S1B   ||
    "NEED_SENTINELS must activate only SENTINELS bit (0x0001)");                                                     // | || [A.1] PIN_S1C   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_S2A   ||
    OMNI_MASK_STAGE2 == (OMNI_BEDROCK_BIT_SENTINELS | OMNI_BEDROCK_BIT_SCAN),                                        // | || [A.1] PIN_S2B   ||
    orch_stage2_scan_pair, "NEED_SCAN must activate SENTINELS | SCAN (0x0003)");                                     // | || [A.1] PIN_S2C   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_S3A   ||
    OMNI_MASK_STAGE3 == OMNI_BEDROCK_MASK_PASS1_CLOSURE,                                                             // | || [A.1] PIN_S3B   ||
    orch_stage3_selective_reg_reader, "NEED_REG_READER must close cleanly at 0x408F");                               // | || [A.1] PIN_S3C   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_S4A   ||
    (OMNI_MASK_STAGE4 == OMNI_BEDROCK_MASK_ALL)                                                                      // | || [A.1] PIN_S4B   ||
        && (OMNI_READERS_MASK_STAGE4 == OMNI_READERS_MASK_ALL),                                                      // | || [A.1] PIN_S4C   ||
    orch_stage4_full_closure, "NEED_ALL must complete 0xFFFF bedrock & 0x1FFFF readers closure");                    // | || [A.1] PIN_S4D   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_P1A   ||
    OMNI_BEDROCK_MASK_PASS1 == OMNI_U_CONST(0x003F), orch_pass1_compat_3f,                                           // | || [A.1] PIN_P1B   ||
    "Legacy OMNI_BEDROCK_MASK_PASS1 constant must remain 0x003F");                                                   // | || [A.1] PIN_P1C   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_RB208A||
    sizeof(omnicode_regbank_t) == OMNI_REGBANK_SIZE_BYTES, orch_regbank_abi_size, "RegBank 208B");                   // | || [A.1] PIN_RB208B||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_CP12A ||
    sizeof(omnicode_chassis_probe_t) == OMNI_CHASSIS_PROBE_BYTES, orch_chassis_probe_abi_size,                       // | || [A.1] PIN_CP12B ||
    "ChassisProbe must stay exact 12 bytes");                                                                        // | || [A.1] PIN_CP12C ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_BDK1  ||
    (sizeof(omnicode_bedrock_spec_table_t) == OMNI_BEDROCK_SPEC_TABLE_BYTES)                                         // | || [A.1] PIN_BDK2  ||
        && (sizeof(omnicode_bedrock_cfg_t) == OMNI_BEDROCK_POD_CFG_BYTES)                                            // | || [A.1] PIN_BDK3  ||
        && (sizeof(omnicode_bedrock_flight_card_t) == OMNI_BEDROCK_POD_FC_BYTES),                                    // | || [A.1] PIN_BDK4  ||
    orch_bdk5_pod_widths, "Floor 6 BDK5 (128B), cfg (8B) & Flight Card (20B) must match ABI");                       // | || [A.1] PIN_BDK5  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_VWA   ||
    (OMNI_VIEW_COLS_RESCUE == OMNI_U_CONST(80)) && (OMNI_VIEW_COLS_COMPACT == OMNI_U_CONST(100))                     // | || [A.1] PIN_VWB   ||
        && (OMNI_VIEW_COLS_CONTENT == OMNI_U_CONST(121))                                                             // | || [A.1] PIN_VWC1  ||
        && (OMNI_VIEW_COLS_SOVEREIGN == OMNI_U_CONST(143)),                                                          // | || [A.1] PIN_VWC2  ||
    orch_view_cols_ladder, "Operator viewport ladder must pin 80 / 100 / 121 / 143 column floors");                  // | || [A.1] PIN_VWD   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_STDA  ||
    (OMNI_C_STD_TIER >= OMNI_CORCH_C_MIN_TIER) || (OMNI_CXX_STD_TIER >= OMNI_CORCH_CXX_MIN_TIER),                    // | || [A.1] PIN_STDB  ||
    orch_polyglot_std_ladder, "Bedrock orchestrator must detect C99..C23 or C++20..23 tier");                        // | || [A.1] PIN_STDC  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_SRMA  ||
    (OMNI_SENTINEL_NULL == OMNI_U_CONST(0xFF))                                                                       // | || [A.1] PIN_SRMB1 ||
        && ((OMNI_SRAM_6T_TRANSISTORS_PER_BIT * OMNI_ORDER_BYTE_BITS * OMNI_REGBANK_SIZE_BYTES)                      // | || [A.1] PIN_SRMB2 ||
            == OMNI_CORCH_SRAM_TOTAL)                                                                                // | || [A.1] PIN_SRMB3 ||
        && ((sizeof(omnicode_aligned_regbank_t) + sizeof(omnicode_hal_bus_descriptor_t)                              // | || [A.1] PIN_ZP1   ||
             + sizeof(omnicode_handoff_baton_t) + sizeof(omnicode_body_capabilities_t))                              // | || [A.1] PIN_ZP2   ||
            == (size_t)OMNI_LMK_ZERO_PAGE_BUDGET_BYTES),                                                             // | || [A.1] PIN_ZP3   ||
    orch_null_sram_and_zp512, "0xFF null, 9984T 6T SRAM & 512B Zero-Page invariant must hold");                      // | || [A.1] PIN_SRMC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Pure In-Memory Orchestrator Self-Audit) | Z=0 AUDIT ]---------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Runs Floor 6 bedrock, readers, preflight & 16-bit DAG self-audits cleanly in memory.                | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees all 16 limbs and 17 reader leaves pass self-audit before runtime checks run.             | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Calls omni_bedrock_self_audit(), omni_bedrock_is_ready() & stage coherence checks cleanly.          | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (returns true) | 0=AWAIT (idle) | -1=ROLLBACK/NULL=HALT (returns false)                 | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Pure In-Memory Floor 0..6 Orchestrator Self-Audit Probe ]------------------------------------------ | || [A.2.1] SELF_AD ||
/** @brief Pure in-memory self-audit proving Floor 6 bedrock, readers & 16-limb coherence. */                        // | || [A.2] DOC_SA    ||
OMNI_NODISCARD static inline bool c_orchestrator_self_audit(void) OMNI_NOEXCEPT {                                    // | || [A.2] FN_SA     ||
  if (!OMNI_BEDROCK_MASK_OK() || !OMNI_BEDROCK_PREFLIGHT_OK()) { return false; }                                     // | || [A.2] SA_PF     ||
  if (!omni_bedrock_self_audit() || !omni_bedrock_is_ready() || !OMNI_BEDROCK_IS_READY()) {                          // | || [A.2] SA_BDRK1  ||
    return false;                                                                                                    // | || [A.2] SA_BDRK2  ||
  }                                                                                                                  // | || [A.2] SA_BDRK3  ||
  if (!omni_readers_self_audit() || !omni_readers_is_ready() || !OMNI_READERS_IS_READY()) {                          // | || [A.2] SA_RDRS1  ||
    return false;                                                                                                    // | || [A.2] SA_RDRS2  ||
  }                                                                                                                  // | || [A.2] SA_RDRS3  ||
  if (!omni_bedrock_mask_is_coherent((unsigned)OMNI_MASK_STAGE3)                                                     // | || [A.2] SA_DAG1   ||
      || !omni_bedrock_mask_is_coherent((unsigned)OMNI_MASK_STAGE4)) {                                               // | || [A.2] SA_DAG2   ||
    return false;                                                                                                    // | || [A.2] SA_DAGR   ||
  }                                                                                                                  // | || [A.2] SA_DAGE   ||
  return true;                                                                                                       // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live 4-Signal Quad Catch/Throw/Tripwire Gate | AUDIT --> CLOSING ]----------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks compile-time OMNI_TRIPWIRE and live 4-Signal Quad gate for Block 5 main() verdict.            | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Routes preflight & runtime 65,536-DAG / DualRail16 verdicts cleanly onto +1/0/-1/-2.                | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Chains OMNI_TRIPWIRE_GATE, OMNI_THROW_IF, OMNI_CLEAR_IF & OMNI_CATCH_OR over self-audit.            | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (0xFFFF clear) | 0=AWAIT (partial hold) | -1=ROLLBACK (DAG err) | NULL=HALT (audit)     | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Compile-Time Capstone Tripwire & Live 4-Signal Quad Gate ]----------------------------------------- | || [A.3.1] QUAD_GT ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_BEDROCK_ALL_SEALED == OMNI_U_CONST(1)) && (OMNI_BEDROCK_LIMB_COUNT == OMNI_U_CONST(16)),                   // | || [A.3] WIRE_2    ||
    c_orchestrator_sealed_wire,                                                                                      // | || [A.3] WIRE_3    ||
    "Tripwire: Floor 6 orchestrator driver requires BEDROCK_ALL_SEALED=1 and 16 active limbs");                      // | || [A.3] WIRE_4    ||
/** @brief Evaluate Floor 6 C orchestrator verdict through 4-Signal Quad (+1, 0, -1, -2). */                         // | || [A.3] DOC_TG    ||
OMNI_NODISCARD static inline int c_orchestrator_triad_gate(                                                          // | || [A.3] FN_TG1    ||
    enum omnicode_c_orch_verdict v) OMNI_NOEXCEPT {                                                                  // | || [A.3] FN_TG2    ||
  OMNI_TRIPWIRE_GATE(c_orchestrator_self_audit(), (int)OMNI_CORCH_HALT);                                             // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(v == OMNI_CORCH_HALT, (int)OMNI_CORCH_HALT);                                                         // | || [A.3] TG_HALT   ||
  OMNI_THROW_IF(v == OMNI_CORCH_ROLLBACK, (int)OMNI_CORCH_ROLLBACK);                                                 // | || [A.3] TG_THROW  ||
  OMNI_CLEAR_IF(v == OMNI_CORCH_PROCEED, (int)OMNI_CORCH_PROCEED);                                                   // | || [A.3] TG_CLEAR  ||
  return OMNI_CATCH_OR(v == OMNI_CORCH_AWAIT, (int)OMNI_CORCH_AWAIT, (int)OMNI_CORCH_ROLLBACK);                      // | || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] END_TG    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR_MAP | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Binds Floor 6 orchestrator probe 1-layer-up to CTest & Rust system suite via DAR_MAP 1..4.          | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Localizes split-guard bloat, BDK5 poison, DualRail16 conflict or DAG skew to 0x05E1..0x05E6.        | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Publishes 4-Signal Quad mapping and 4 DAR_MAP coordinates covering T0.F6.BEDROCK.* cleanly.         | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (65536/65536) | 0=AWAIT (0x05E6) | -1=ROLLBACK (0x05E3..E5) | NULL=HALT (0x05E1..E2)    | || [A.4] T4_COND   ||
// || | ---[ A.4.1: 4-Signal Quad Mapping & DAR_MAP 1..4 Fault Localization Ledger ]----------------------------------- | || [A.4.1] DAR_MAP ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF4/F9 RBK) | NULL:TRIP (0xF3/FF)          | || [A.4] SIG_QUD   ||
// || | DAR_MAP 1: sec=A.1 | target=bedrock.h:O.3 | res=R20 | code=T0.F6.BEDROCK.ERR_VOID_OR_POISON_REV | 0xFF          | || [A.4] DAR_VFY   ||
// || | DAR_MAP 2: sec=A.2 | target=bedrock.h:A.2 | res=R20 | code=T0.F6.BEDROCK.ERR_SPEC_OR_SEAL_BREACH | 0xF3         | || [A.4] DAR_VAL   ||
// || | DAR_MAP 3: sec=A.3 | target=bedrock.h:O.4 | res=R15 | code=T0.F6.BEDROCK.ERR_DUAL_RAIL16_CONFLICT | 0xF9        | || [A.4] DAR_ASR   ||
// || | DAR_MAP 4: sec=A.4 | target=bedrock.h:B.3 | res=R5  | code=T0.F6.BEDROCK.ERR_INCOHERENT_LIMB_DAG | 0xF9         | || [A.4] DAR_EMR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Summary (Valid vs Sound Verdict) | Z=0 PROOF ]-------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes A.1..A.4 orchestrator checks into a single VALID + SOUND Proof Sheet for Block 5.       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Confirms 12 static pins, 1 tripwire, self-audit & 4-Signal Quad converge before main() runs.        | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Publishes PROOF_SHEET lock bound to C.3 PROOF_CARD and C.1 omni_c_orchestrator_test_is_ready().     | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid + Sound Convergence Proof Sheet ]------------------------------------------------------------ | || [A.5.1] SHEET   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & @audit_contract Handshake (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [A.6] WHY       ||
// ||   : For Everyday Builders: Locks Stages 0..4 masks, 512B Zero-Page & BDK5 sizes at compile time before main().    : || [A.6] HUMAN     ||
// ||   : For Systems Programmers & Architects: External SOUND Floor 6 DAR cell locking 12 static pins, 1 tripwire,     : || [A.6] ENGINE    ||
// ||   :   65,536-mask 16-limb DAG oracle, DualRail16 0x05E4 & 4-Signal Quad across 6 strict C99..C++23 dialects.      : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_probe | domain=tests | subsystems=3 | archetype=c_test_driver                         : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=13 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | signal_quad=true | t4_tripwires=true | t4_conditions=true                : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ four_sections=true | live_assertions=true | proof_sheet=true | dar_table=true                : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ bounds_checked=true | dar_cell=true | zero_heap=true | non_destructive=true                  : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ no_leak=true | omni_null=true                                                                : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY+EXEC | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS          || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=c_probe | role=test_driver | AUDIT --> CLOSING) | Z=0 T4 PORT ]-------------------+ || [C.0] INDEX     ||
// || | - [class]   c_probe      : Polyglot Floor 6 orchestrator closing (PLAY->PROJECT->RECORD->COMMIT->WITNESS).      | || [C.0] CLASS     ||
// || | - [C.1]     [PLAY] [EXEC]: omni_c_orchestrator_test_is_ready() & main() emitting TRACK0_C_ORCHESTRATOR_OK.      | || [C.0] ITEM_1    ||
// || | - [C.2]     [PROJECT]    : 4 Safe-Stop T4 exits (Macro CPI- : Micro -SI) & Double/Triple-Rail reverse walk.     | || [C.0] ITEM_2    ||
// || | - [C.3]     [RECORD]     : PROOF_CARD, OMNI_C_ORCHESTRATOR_HARNESS_ID & OMNI_C_ORCHESTRATOR_TEST_SEALED latch.  | || [C.0] ITEM_3    ||
// || | - [C.4]     [COMMIT]     : Commit Gate Law (exit 0 strictly on +1:PROCEED) & @closing_contract.                 | || [C.0] ITEM_4    ||
// || | - [C.5]     [WITNESS]    : Dual-Audience WHY, 4 twin-rail witnesses & preserved 3rd Key (Psalms 44:1).          | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Readiness Probe & Standalone Polyglot Entrypoint | Z=+1 EXECUTION ]----------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Exports omni_c_orchestrator_test_is_ready() & main() gating Stages 0..4, BDK5 & 65536-DAG sweep.    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives CTest floor6_orchestrator & Rust system tests one deterministic PASS/FAIL witness token.      | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Calls c_orchestrator_triad_gate(PROCEED), all 3 runtime suites, and prints TRACK0_C_ORCHESTRATOR_OK.| || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Readiness Probe & Standalone Polyglot Main Entrypoint ]-------------------------------------------- | || [C.1.1] MAIN    ||
/** @brief Live Block 5 probe confirming Floor 6 0xFFFF closure, SEALED=1 & bedrock readiness. */                    // | || [C.1] DOC_RDY   ||
OMNI_NODISCARD static inline bool omni_c_orchestrator_test_is_ready(void) OMNI_NOEXCEPT {                            // | || [C.1] FN_RDY    ||
  return (OMNI_MASK_STAGE4 == OMNI_BEDROCK_MASK_ALL)                                                                 // | || [C.1] RDY_1     ||
      && (OMNI_READERS_MASK_STAGE4 == OMNI_READERS_MASK_ALL)                                                         // | || [C.1] RDY_2     ||
      && (OMNI_BEDROCK_ALL_SEALED == OMNI_U_CONST(1)) && omni_bedrock_is_ready();                                    // | || [C.1] RDY_3     ||
}                                                                                                                    // | || [C.1] END_RDY   ||
/** @brief Runs Floor 6 staged split-guard, BDK5, DualRail16, 512B ZP & 65536-DAG verification. */                   // | || [C.1] DOC_MAIN  ||
int main(void) {                                                                                                     // | || [C.1] FN_MAIN   ||
  unsigned coherent = 0U;                                                                                            // | || [C.1] MN_COH    ||
  if ((c_orchestrator_triad_gate(OMNI_CORCH_PROCEED) != (int)OMNI_CORCH_PROCEED)                                     // | || [C.1] MN_SA1    ||
      || !omni_c_orchestrator_test_is_ready()                                                                        // | || [C.1] MN_SA2    ||
      || check_profile_decoders_and_macros() != 0                                                                    // | || [C.1] MN_CHK1   ||
      || check_bdk5_dual_rail16_and_zero_page() != 0                                                                 // | || [C.1] MN_CHK2   ||
      || check_c_dag_truth_table(&coherent) != 0) {                                                                  // | || [C.1] MN_CHK3   ||
    return 1;                                                                                                        // | || [C.1] MN_FAIL   ||
  }                                                                                                                  // | || [C.1] MN_CHKE   ||
  (void)printf(                                                                                                      // | || [C.1] MN_PR1    ||
      "TRACK0_C_ORCHESTRATOR_OK (+1:PROCEED | "                                                                      // | || [C.1] MN_PR2A   ||
      "s0=0x%04X s1=0x%04X s2=0x%04X s3=0x%04X s4=0x%04X | dag=%u/65536)\n",                                         // | || [C.1] MN_PR2B   ||
      (unsigned)OMNI_MASK_STAGE0, (unsigned)OMNI_MASK_STAGE1, (unsigned)OMNI_MASK_STAGE2,                            // | || [C.1] MN_PR3    ||
      (unsigned)OMNI_MASK_STAGE3, (unsigned)OMNI_MASK_STAGE4, coherent);                                             // | || [C.1] MN_PR4    ||
  return 0;                                                                                                          // | || [C.1] MN_OK     ||
}                                                                                                                    // | || [C.1] FN_MAINE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 outcomes and couples Macro CPI- clarity with Micro -SI driver control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures CTest distinguishes partial 0:AWAIT holds from -1:ROLLBACK failures or NULL:HALT aborts.    | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit alongside Double-Rail CPI-<->-SI & Triple-Rail reverse walk bounds.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Quad-State Safe-Stop Projection & Twin/Triple-Rail Coupling ]-------------------------------------- | || [C.2.1] PROJ    ||
// || | - proceed_pos1  : +1:PROCEED  ( 12 static pins, Stages 0..4 0x0000..0xFFFF, BDK5, 512B ZP & 65536-DAG exit 0 )  | || [C.2] POS_1     ||
// || | - await_0       : 0:AWAIT     ( Partial coherent stage < 0xFFFF returns 0x05E6 calm AWAIT without mutation )    | || [C.2] POS_2     ||
// || | - rollback_neg1 : -1:ROLLBACK ( DualRail16 overlap 0x05E4, DAG skew 0x05E3 or bad alignment returns exit 1 )    | || [C.2] POS_3     ||
// || | - halt_null     : NULL:HALT   ( Stage bloat, static pin break, BDK5 poison magic or audit breach locks build )  | || [C.2] POS_4     ||
// || | - double_rail   : Macro CPI- (+1:CLEAR..NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) across 16 limbs.       | || [C.2] DBL_RL    ||
// || | - triple_rail   : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler.         | || [C.2] TRP_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Driver Identity & Completion Latch | Z=0 RECORD ]---------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes PROOF_CARD, OMNI_C_ORCHESTRATOR_HARNESS_ID & OMNI_C_ORCHESTRATOR_TEST_SEALED latch.       | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Floor 6 capstone probe provenance to Block 1 @id and Block 4 A.5 VALID+SOUND proof.         | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Defines immutable identity string & completion latch verified by CTest and Rust system suites.      | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Proof Card, Canonical Driver Identity & Sealed Latch ]--------------------------------------------- | || [C.3.1] SEAL    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3] PC_REF    ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | BATONS=[ctest:floor6_orchestrator, tests/system/bedrock, playtest_abi.rs]     | || [C.3] PC_BAT    ||
/** @brief Canonical Track 0 Floor 6 orchestrator harness identifier matching Block 1 @id. */                        // | || [C.3] DOC_ID    ||
#define OMNI_C_ORCHESTRATOR_HARNESS_ID "omnicode.track0.tests.unit.bedrock.c_orchestrator"                           // | || [C.3] SEAL_ID   ||
/** @brief Compile-time Floor 6 orchestrator driver Block 5 completion latch (1 = sealed). */                        // | || [C.3] DOC_SL    ||
#define OMNI_C_ORCHESTRATOR_TEST_SEALED OMNI_U_CONST(1)                                                              // | || [C.3] SEAL_FLAG ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Exits 0 strictly on +1:PROCEED (0xFFFF sealed & 65536-DAG green); exits 1 on fault.               : || [C.4] LAW_1     ||
// ||   : @closing_contract class=c_probe | archetype=c_test_driver | role=test_driver | seal_macro=true                : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=false | extern_c_close=false           : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=main_exec | commit_mode=pass_on | witness_states=4            : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | no_leak=true                            : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Preserved 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Prints TRACK0_C_ORCHESTRATOR_OK (+1:PROCEED) once all 5 stages & 65536 masks pass.     : || [C.5] HUMAN     ||
// ||   : WHY Systems Programmers & Consumers: Returns exit 0 proving Stages 0..4, BDK5, 0x05E4 & 512B ZP across 6 CC.  : || [C.5] ENGINE    ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 6 dialects, Stages 0..4, BDK5, 512B ZP & 65536-DAG clear.    : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR/CATCH:AWAIT; partial coherent stage < 0xFFFF held cleanly at 0x05E6.  : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- THROW:ROLLBACK; alignment skew, DualRail16 overlap or DAG error exits 1.    : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; static pin break, bloat or poison BDK5 locks build/exec cleanly. : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Psalms 44:1 (open:WEB) [C59.239[+++0+]]                                                  : || [C.5] THIRD_REF ||
// ||   :   "<<For the Chief Musician. By the sons of Korah. A contemplative psalm.>> We have heard with our ears, God; : || [C.5] THIRD_TXT ||
// ||   :    our fathers have told us, what work you did in their days, in the days of old."                            : || [C.5] THIRD_TX2 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
