// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 2B Re-Entrant 4-Leaf Scanner Orchestrator (C/C++/ASM)       | OUTER HULL    || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | Track 0 Floor 2B Re-Entrant 4-Leaf Scanner Orchestrator & Stage Router (scan.h) ]===========+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/scan/scan.h                        | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.track0.bedrock.scan.h                                                                   | ||                 ||
// || | @group         track0.bedrock.headers                                                                           | ||                 ||
// || | @layer         Track 0 Layer 1 - Floor 2B Hub (Re-Entrant 4-Leaf Scanner Facade & OMNI_SCAN_NEED_* Router)      | ||                 ||
// || | @archetype     bedrock_orchestrator | reentrant_facade                                                          | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.3 VER   ||
// || | @version       0.1.3-dev                                                                                        | ||                 ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | ||                 ||
// || | @interface_rev Rev 5                                                                                            | ||                 ||
// || | @created       2026-11-26                                                                                       | ||                 ||
// || | @updated       2026-12-06                                                                                       | ||                 ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | ||                 ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation                                                   | ||                 ||
// || | @role          Orchestrate scan/{types,parse,vault,identity}.h via Re-Entrant 0x00..0x0F OMNI_SCAN_NEED_* DAG   | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; 4-Leaf Re-Entrant Sub-Orchestrator Floor 2B)                  | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | ASM + C99..C23 + C++20..23 + Rust + Go CGO Re-Entrant Hub                            | ||                 ||
// || | @scale         O(1) re-entrant leaf router (0x00->0x01->0x03->0x07->0x0F) & composite leaf self-audit           | ||                 ||
// || | @format        c_header_orchestrator | reentrant_sub_hub                                                        | || [EXT] FORMAT    ||
// || | @width_ladder  Strict 143-col Option A default via vault.h config valves (legacy override gated off)            | || [EXT] LADDER    ||
// || | @envelope      0x00 NONE | 0x01 TYPES | 0x03 +PARSE | 0x07 +VAULT | 0x0F +IDENTITY (OMNI_SCAN_SEALED)           | || [EXT] ENVELOPE  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.6 SEAMS ||
// || | @seams         in: scan/{types,parse,vault,identity}.h | out: bedrock.h, readers/{sent,reg,tab,readers}.h       | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | ||                 ||
// || |                2. Zero outer header guard or extern "C" wrapper so re-inclusion advances 0x00..0x0F cleanly.    | ||                 ||
// || |                3. Bare #include mounts all 4 leaves (0x0F) & defines OMNICODE_TRACK0_BEDROCK_SCAN_H cleanly.    | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Isaiah 28:17                                                                                   : || [KJV 0] ANCHOR  ||
// ||   :   "Judgment also will I lay to the line, and righteousness to the plummet: and the hail shall sweep away the" : ||                 ||
// ||   :   "refuge of lies, and the waters shall overflow the hiding place."                                           : ||                 ||
// ||   : @scripture_web Leviticus 19:35                                                                                : || [WEB +1] LIGHT  ||
// ||   :   "\"You shall do no unrighteousness in judgment, in measures of length, of weight, or of quantity.\""        : ||                 ||
// ||   :   Coordinates: [C74.199[+00-0]] (Isaiah 28:17) | [C13.157[0++00]] (Leviticus 19:35) dual-witness anchor       : ||                 ||
// ||   : @principle     Measure every wall, byte span, and radix bound before interpretation                           : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:3b1ae8f8e86323497d704318:58fa6f3a248c27547d6a32a8ed282c52b6807b0b57108ef9      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: One clean doorway that either loads all 4 scanner helpers at once or brings in       : || [M.8] HUMAN     ||
// ||   :     bounds, number decoders, vault wall checks, and schema identity readers one piece at a time.              : ||                 ||
// ||   :   For Systems Programmers & Architects: Re-entrant 4-leaf Floor 2B sub-orchestrator mirroring sentinels.h,    : || [M.8] ENGINE    ||
// ||   :     routing OMNI_SCAN_NEED_* stages monotonically (0x00->0x01->0x03->0x07->0x0F) over ASM/C/C++ cleanly.      : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Re-Entrant Scan Core              | [Z:+1] OPN     || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Guard | O.2 Firewall | O.3 Pins | O.4 Bitmasks | O.5 Coherence | O.6 OMIT | O.7 Model | O.8   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Deliberate Re-Entrant Entry (NO Outer Once-Guard) | Z=0 THRESHOLD ]------------------------------------+ || [O.1] REENTRANT ||
// || | Intentionally omits an outer once-guard so callers may re-include scan.h with OMNI_SCAN_NEED_* per leaf stage.  | || [O.1] NOTE      ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Prelude Intake (No Outer extern "C") | Z=0 FIREWALL ]--------------------------------------------------+ || [O.2] FIREWALL  ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: ASM-Safe Immutable Interface Revision Pin | Z=0 PINS ]-------------------------------------------------+ || [REQ] O.3 PINS  ||
#ifndef OMNI_SCAN_INTERFACE_REV                                                                                      // | || [O.3] CHK_REV   ||
/** @brief Track 0 Floor 2B scanner orchestrator ABI revision pinned to Rev 5. */                                    // | || [O.3] DOC_REV   ||
#define OMNI_SCAN_INTERFACE_REV OMNI_U_CONST(5)                                                                    // ==| || [O.3] SET_REV   ||
#endif /* OMNI_SCAN_INTERFACE_REV */                                                                                 // | || [O.3] END_REV   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: ASM-Safe 4-Leaf Scanner Bitmask Constants (0x00..0x0F) | Z=0 BITMASKS ]--------------------------------+ || [O.4] BITMASKS  ||
/** @brief Leaf bit 0: `bedrock/scan/types.h` (vault bounds, traps, slice, origin & ID PODs). */                     // | || [O.4] DOC_BT    ||
#define OMNI_SCAN_BIT_TYPES OMNI_U_CONST(0x01)                                                                       // | || [O.4] BIT_TYP   ||
/** @brief Leaf bit 1: `bedrock/scan/parse.h` (slice, ASCII, line & radix/bool/copy decoders). */                    // | || [O.4] DOC_BP    ||
#define OMNI_SCAN_BIT_PARSE OMNI_U_CONST(0x02)                                                                       // | || [O.4] BIT_PRS   ||
/** @brief Leaf bit 2: `bedrock/scan/vault.h` (strict 143-col collider, TOML/room & cursor). */                      // | || [O.4] DOC_BV    ||
#define OMNI_SCAN_BIT_VAULT OMNI_U_CONST(0x04)                                                                       // | || [O.4] BIT_VLT   ||
/** @brief Leaf bit 3: `bedrock/scan/identity.h` (TOML & Option A .tablet DataIdentity parser). */                   // | || [O.4] DOC_BI    ||
#define OMNI_SCAN_BIT_IDENTITY OMNI_U_CONST(0x08)                                                                    // | || [O.4] BIT_IDN   ||
/** @brief Staged zero-leaf scanner mask (`0x00`: orchestrator metadata only). */                                    // | || [O.4] DOC_MN    ||
#define OMNI_SCAN_MASK_NONE OMNI_U_CONST(0x00)                                                                       // | || [O.4] MSK_NONE  ||
/** @brief Staged Floor 2B types-only mask (`0x01`). */                                                              // | || [O.4] DOC_MT    ||
#define OMNI_SCAN_MASK_TYPES OMNI_U_CONST(0x01)                                                                      // | || [O.4] MSK_TYP   ||
/** @brief Staged Floor 2B types + parse mask (`0x03`). */                                                           // | || [O.4] DOC_MP    ||
#define OMNI_SCAN_MASK_PARSE OMNI_U_CONST(0x03)                                                                      // | || [O.4] MSK_PRS   ||
/** @brief Staged Floor 2B types + parse + vault mask (`0x07`). */                                                   // | || [O.4] DOC_MV    ||
#define OMNI_SCAN_MASK_VAULT OMNI_U_CONST(0x07)                                                                      // | || [O.4] MSK_VLT   ||
/** @brief Complete sealed Floor 2B 4-leaf scanner mask (`0x0F`). */                                                 // | || [O.4] DOC_MA    ||
#define OMNI_SCAN_MASK_ALL OMNI_U_CONST(0x0F)                                                                        // | || [O.4] MSK_ALL   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.5: Cumulative Floor-Order Mask Coherence Gate | Z=0 COHERENCE ]-------------------------------------------+ || [O.5] COHERENCE ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
extern "C" {                                                                                                       // ==| || [C++] LINKAGE   ||
#endif                                                                                                               // | || [C++] END_IF    ||
#ifndef OMNICODE_TRACK0_BEDROCK_SCAN_MASK_COHERENT_DONE                                                              // | || [O.5] GRD_COH   ||
#define OMNICODE_TRACK0_BEDROCK_SCAN_MASK_COHERENT_DONE 1                                                            // | || [O.5] SET_COH   ||
/// @brief Return true when a 4-bit Floor 2B leaf mask obeys cumulative order (`0,1,3,7,15`).                        // | || [O.5] DOC_COH1  ||
/// @note Everyday: Rejects skipping lower leaves (`0x02`, `0x04`, `0x05`, `0x08`, `0x0B`).                          // | || [O.5] DOC_COH2  ||
/// @note Systems: Checks `0..15` bits and prereqs `parse->types`, `vault->parse`, `id->vault`.                      // | || [O.5] DOC_COH3  ||
/// @param[in] mask Bitwise OR of OMNI_SCAN_BIT_* flags to test.                                                     // | || [O.5] DOC_COH4  ||
/// @return True for coherent staged subsets `{0x00, 0x01, 0x03, 0x07, 0x0F}`.                                       // | || [O.5] DOC_COH5  ||
OMNI_NODISCARD static inline bool omni_scan_mask_is_coherent(unsigned int mask) OMNI_NOEXCEPT {                      // | || [O.5] FN_COH    ||
  const unsigned int bad = mask & ~(unsigned int)OMNI_SCAN_MASK_ALL;                                                 // | || [O.5] BAD_BITS  ||
  const unsigned int req_p = (unsigned int)OMNI_SCAN_BIT_TYPES;                                                      // | || [O.5] REQ_P     ||
  const unsigned int req_v = (unsigned int)OMNI_SCAN_MASK_PARSE;                                                     // | || [O.5] REQ_V     ||
  const unsigned int req_i = (unsigned int)OMNI_SCAN_MASK_VAULT;                                                     // | || [O.5] REQ_I     ||
  if (bad != 0U) {                                                                                                   // | || [O.5] CHK_BAD   ||
    return false;                                                                                                    // | || [O.5] RET_BAD   ||
  }                                                                                                                  // | || [O.5] END_BAD   ||
  if (((mask & (unsigned int)OMNI_SCAN_BIT_PARSE) != 0U) && ((mask & req_p) != req_p)) {                             // | || [O.5] CHK_PRS   ||
    return false;                                                                                                    // | || [O.5] RET_PRS   ||
  }                                                                                                                  // | || [O.5] END_PRS   ||
  if (((mask & (unsigned int)OMNI_SCAN_BIT_VAULT) != 0U) && ((mask & req_v) != req_v)) {                             // | || [O.5] CHK_VLT   ||
    return false;                                                                                                    // | || [O.5] RET_VLT   ||
  }                                                                                                                  // | || [O.5] END_VLT   ||
  if (((mask & (unsigned int)OMNI_SCAN_BIT_IDENTITY) != 0U) && ((mask & req_i) != req_i)) {                          // | || [O.5] CHK_IDN   ||
    return false;                                                                                                    // | || [O.5] RET_IDN   ||
  }                                                                                                                  // | || [O.5] END_IDN   ||
  return true;                                                                                                       // | || [O.5] RET_OK    ||
}                                                                                                                    // | || [O.5] END_COH   ||
#endif /* OMNICODE_TRACK0_BEDROCK_SCAN_MASK_COHERENT_DONE */                                                         // | || [O.5] END_GRD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_CL ||
}                                                                                                                  // ==| || [C++] END_LNK   ||
#endif                                                                                                               // | || [C++] END_CL    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] END_ASM     ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.6: [OMITTED] Leaf PODs Owned Below by scan/types.h | Z=0 OMITTED ]----------------------------------------+ || [O.6] OMITTED   ||
// || | NOTE: Bounds, traps, slice, origin & DataIdentity live cleanly in scan/types.h once OMNI_SCAN_NEED_TYPES mounts.| || [O.6] NOTE      ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.7: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.7 MODEL||
// ||   : For Everyday Builders: Confirms each re-include unlocks the next scanner piece without breaking order.        : || [O.7] HUMAN     ||
// ||   : For Systems Programmers & Architects: Pure Floor 2B sub-orchestrator computing 0x00..0x0F across inclusions.  : || [O.7] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.8: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.8 GATE ||
// ||   : Staged OMNI_SCAN_NEED_* macros advance cumulative scanner leaves; bare #include mounts 0x0F automatically.    : ||                 ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.8] POSTURE1  ||
// ||   : @intake_posture+ polyglot=true|extern_c=true|asm_safe=true|chambers=O.1..O.8|omit=O.6                         : || [O.8] POSTURE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Re-Entrant 4-Leaf Floor 2B Router          | [Z:+1] BODY   || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order | [B.1] Stage Selector | [B.2] Floor-Order Leaves | [B.3] Bitmask Calc | [B.4] Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Stage Selector     : Resolves OMNI_SCAN_NEED_* overrides or defaults to AUTO_ALL.            | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Floor-Order Leaves : Accumulates scan/{types,parse,vault,identity}.h in monotonic order.     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Live Bitmask Calc  : Computes 0x00..0x0F OMNI_SCAN_ACTIVE_MASK cleanly across re-inclusions. | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Body WHY & Contract: Seals @body_contract cleanly ahead of Audit Block 4.                    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.1: [Square] Stage Selector (Explicit Requests vs AUTO_ALL Default) | Z=0 ROUTER ]-------------------------+ || [B.1] SELECTOR  ||
#ifdef OMNI_SCAN_STAGE_EXPLICIT                                                                                      // | || [B.1] CLR_EXP_C ||
#undef OMNI_SCAN_STAGE_EXPLICIT                                                                                      // | || [B.1] CLR_EXP   ||
#endif                                                                                                               // | || [B.1] END_EXP   ||
#ifdef OMNI_SCAN_AUTO_ALL                                                                                            // | || [B.1] CLR_AUT_C ||
#undef OMNI_SCAN_AUTO_ALL                                                                                            // | || [B.1] CLR_AUTO  ||
#endif                                                                                                               // | || [B.1] END_AUTO  ||
#ifdef OMNI_SCAN_NEED_NONE                                                                                           // | || [B.1] CHK_NONE  ||
#define OMNI_SCAN_STAGE_EXPLICIT 1                                                                                   // | || [B.1] HIT_NONE  ||
#endif                                                                                                               // | || [B.1] END_NONE  ||
#ifdef OMNI_SCAN_NEED_ALL                                                                                            // | || [B.1] CHK_ALL   ||
#define OMNI_SCAN_STAGE_EXPLICIT 1                                                                                   // | || [B.1] HIT_ALL   ||
#endif                                                                                                               // | || [B.1] END_ALL   ||
#ifdef OMNI_SCAN_NEED_TYPES                                                                                          // | || [B.1] CHK_TYP   ||
#define OMNI_SCAN_STAGE_EXPLICIT 1                                                                                   // | || [B.1] HIT_TYP   ||
#endif                                                                                                               // | || [B.1] END_TYP   ||
#ifdef OMNI_SCAN_NEED_PARSE                                                                                          // | || [B.1] CHK_PRS   ||
#define OMNI_SCAN_STAGE_EXPLICIT 1                                                                                   // | || [B.1] HIT_PRS   ||
#endif                                                                                                               // | || [B.1] END_PRS   ||
#ifdef OMNI_SCAN_NEED_VAULT                                                                                          // | || [B.1] CHK_VLT   ||
#define OMNI_SCAN_STAGE_EXPLICIT 1                                                                                   // | || [B.1] HIT_VLT   ||
#endif                                                                                                               // | || [B.1] END_VLT   ||
#ifdef OMNI_SCAN_NEED_IDENTITY                                                                                       // | || [B.1] CHK_IDN   ||
#define OMNI_SCAN_STAGE_EXPLICIT 1                                                                                   // | || [B.1] HIT_IDN   ||
#endif                                                                                                               // | || [B.1] END_IDN   ||
#ifndef OMNI_SCAN_STAGE_EXPLICIT                                                                                     // | || [B.1] CHK_EXP   ||
#define OMNI_SCAN_AUTO_ALL 1                                                                                         // | || [B.1] SET_AUTO  ||
#endif                                                                                                               // | || [B.1] END_SET   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: <Triangle> Cumulative Floor-Order Leaf Inclusion + One-Shot Macro Hygiene | Z=0 CASCADE ]--------------+ || [B.2] LEAVES    ||
#if defined(OMNI_SCAN_AUTO_ALL) || defined(OMNI_SCAN_NEED_ALL)                                                       // | || [B.2] ALL_LEAF  ||
#include "bedrock/scan/types.h"                                                                                      // | || [B.2] ALL_TYP   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_PRS1    ||
#include "bedrock/scan/parse.h"                                                                                      // | || [B.2] ALL_PRS   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_PRS1E   ||
#include "bedrock/scan/vault.h"                                                                                      // | || [B.2] ALL_VLT   ||
#include "bedrock/scan/identity.h"                                                                                   // | || [B.2] ALL_IDN   ||
#else                                                                                                                // | || [B.2] ELSE_STG  ||
#if defined(OMNI_SCAN_NEED_TYPES)                                                                                    // | || [B.2] SW_TYP    ||
#include "bedrock/scan/types.h"                                                                                      // | || [B.2] INC_TYP   ||
#endif                                                                                                               // | || [B.2] END_ITYP  ||
#if defined(OMNI_SCAN_NEED_PARSE)                                                                                    // | || [B.2] SW_PRS    ||
#include "bedrock/scan/types.h"                                                                                      // | || [B.2] INC_PTYP  ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_PRS2    ||
#include "bedrock/scan/parse.h"                                                                                      // | || [B.2] INC_PRS   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_PRS2E   ||
#endif                                                                                                               // | || [B.2] END_IPRS  ||
#if defined(OMNI_SCAN_NEED_VAULT)                                                                                    // | || [B.2] SW_VLT    ||
#include "bedrock/scan/types.h"                                                                                      // | || [B.2] INC_VTYP  ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_PRS3    ||
#include "bedrock/scan/parse.h"                                                                                      // | || [B.2] INC_VPRS  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_PRS3E   ||
#include "bedrock/scan/vault.h"                                                                                      // | || [B.2] INC_VLT   ||
#endif                                                                                                               // | || [B.2] END_IVLT  ||
#if defined(OMNI_SCAN_NEED_IDENTITY)                                                                                 // | || [B.2] SW_IDN    ||
#include "bedrock/scan/types.h"                                                                                      // | || [B.2] INC_ITYP  ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_PRS4    ||
#include "bedrock/scan/parse.h"                                                                                      // | || [B.2] INC_IPRS  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_PRS4E   ||
#include "bedrock/scan/vault.h"                                                                                      // | || [B.2] INC_IVLT  ||
#include "bedrock/scan/identity.h"                                                                                   // | || [B.2] INC_IDN   ||
#endif                                                                                                               // | || [B.2] END_IIDN  ||
#endif /* ALL vs explicit scan stages */                                                                             // | || [B.2] END_ALL   ||
#ifdef OMNI_SCAN_STAGE_EXPLICIT                                                                                      // | || [B.2] CLN_EXP_C ||
#undef OMNI_SCAN_STAGE_EXPLICIT                                                                                      // | || [B.2] CLN_EXP   ||
#endif                                                                                                               // | || [B.2] END_CEXP  ||
#ifdef OMNI_SCAN_AUTO_ALL                                                                                            // | || [B.2] CLN_AUT_C ||
#undef OMNI_SCAN_AUTO_ALL                                                                                            // | || [B.2] CLN_AUTO  ||
#endif                                                                                                               // | || [B.2] END_CAUT  ||
#ifdef OMNI_SCAN_NEED_NONE                                                                                           // | || [B.2] CLN_NON_C ||
#undef OMNI_SCAN_NEED_NONE                                                                                           // | || [B.2] CLN_NONE  ||
#endif                                                                                                               // | || [B.2] END_CNON  ||
#ifdef OMNI_SCAN_NEED_ALL                                                                                            // | || [B.2] CLN_ALL_C ||
#undef OMNI_SCAN_NEED_ALL                                                                                            // | || [B.2] CLN_ALL   ||
#endif                                                                                                               // | || [B.2] END_CALL  ||
#ifdef OMNI_SCAN_NEED_TYPES                                                                                          // | || [B.2] CLN_TYP_C ||
#undef OMNI_SCAN_NEED_TYPES                                                                                          // | || [B.2] CLN_TYP   ||
#endif                                                                                                               // | || [B.2] END_CTYP  ||
#ifdef OMNI_SCAN_NEED_PARSE                                                                                          // | || [B.2] CLN_PRS_C ||
#undef OMNI_SCAN_NEED_PARSE                                                                                          // | || [B.2] CLN_PRS   ||
#endif                                                                                                               // | || [B.2] END_CPRS  ||
#ifdef OMNI_SCAN_NEED_VAULT                                                                                          // | || [B.2] CLN_VLT_C ||
#undef OMNI_SCAN_NEED_VAULT                                                                                          // | || [B.2] CLN_VLT   ||
#endif                                                                                                               // | || [B.2] END_CVLT  ||
#ifdef OMNI_SCAN_NEED_IDENTITY                                                                                       // | || [B.2] CLN_IDN_C ||
#undef OMNI_SCAN_NEED_IDENTITY                                                                                       // | || [B.2] CLN_IDN   ||
#endif                                                                                                               // | || [B.2] END_CIDN  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.3: {Circle} Recomputed Live Leaf Presence Flags & 0x00..0x0F Active Mask | Z=0 STATE ]--------------------+ || [B.3] BITMASK   ||
#ifdef OMNI_SCAN_HAS_TYPES                                                                                           // | || [B.3] CHK_HT    ||
#undef OMNI_SCAN_HAS_TYPES                                                                                           // | || [B.3] CLR_HT    ||
#endif                                                                                                               // | || [B.3] END_UHT   ||
#ifdef OMNICODE_TRACK0_BEDROCK_SCAN_TYPES_H                                                                          // | || [B.3] IF_TYP    ||
#define OMNI_SCAN_HAS_TYPES OMNI_SCAN_BIT_TYPES                                                                      // | || [B.3] ON_HT     ||
#else                                                                                                                // | || [B.3] EL_TYP    ||
#define OMNI_SCAN_HAS_TYPES OMNI_U_CONST(0)                                                                          // | || [B.3] OFF_HT    ||
#endif                                                                                                               // | || [B.3] END_HT    ||
#ifdef OMNI_SCAN_HAS_PARSE                                                                                           // | || [B.3] CHK_HP    ||
#undef OMNI_SCAN_HAS_PARSE                                                                                           // | || [B.3] CLR_HP    ||
#endif                                                                                                               // | || [B.3] END_UHP   ||
#ifdef OMNICODE_TRACK0_BEDROCK_SCAN_PARSE_H                                                                          // | || [B.3] IF_PRS    ||
#define OMNI_SCAN_HAS_PARSE OMNI_SCAN_BIT_PARSE                                                                      // | || [B.3] ON_HP     ||
#else                                                                                                                // | || [B.3] EL_PRS    ||
#define OMNI_SCAN_HAS_PARSE OMNI_U_CONST(0)                                                                          // | || [B.3] OFF_HP    ||
#endif                                                                                                               // | || [B.3] END_HP    ||
#ifdef OMNI_SCAN_HAS_VAULT                                                                                           // | || [B.3] CHK_HV    ||
#undef OMNI_SCAN_HAS_VAULT                                                                                           // | || [B.3] CLR_HV    ||
#endif                                                                                                               // | || [B.3] END_UHV   ||
#ifdef OMNICODE_TRACK0_BEDROCK_SCAN_VAULT_H                                                                          // | || [B.3] IF_VLT    ||
#define OMNI_SCAN_HAS_VAULT OMNI_SCAN_BIT_VAULT                                                                      // | || [B.3] ON_HV     ||
#else                                                                                                                // | || [B.3] EL_VLT    ||
#define OMNI_SCAN_HAS_VAULT OMNI_U_CONST(0)                                                                          // | || [B.3] OFF_HV    ||
#endif                                                                                                               // | || [B.3] END_HV    ||
#ifdef OMNI_SCAN_HAS_IDENTITY                                                                                        // | || [B.3] CHK_HI    ||
#undef OMNI_SCAN_HAS_IDENTITY                                                                                        // | || [B.3] CLR_HI    ||
#endif                                                                                                               // | || [B.3] END_UHI   ||
#ifdef OMNICODE_TRACK0_BEDROCK_SCAN_IDENTITY_H                                                                       // | || [B.3] IF_IDN    ||
#define OMNI_SCAN_HAS_IDENTITY OMNI_SCAN_BIT_IDENTITY                                                                // | || [B.3] ON_HI     ||
#else                                                                                                                // | || [B.3] EL_IDN    ||
#define OMNI_SCAN_HAS_IDENTITY OMNI_U_CONST(0)                                                                       // | || [B.3] OFF_HI    ||
#endif                                                                                                               // | || [B.3] END_HI    ||
#ifdef OMNI_SCAN_MASK_LO                                                                                             // | || [B.3] CHK_MLO   ||
#undef OMNI_SCAN_MASK_LO                                                                                             // | || [B.3] CLR_MLO   ||
#endif                                                                                                               // | || [B.3] END_UMLO  ||
#define OMNI_SCAN_MASK_LO (OMNI_SCAN_HAS_TYPES | OMNI_SCAN_HAS_PARSE)                                                // | || [B.3] SET_MLO   ||
#ifdef OMNI_SCAN_MASK_HI                                                                                             // | || [B.3] CHK_MHI   ||
#undef OMNI_SCAN_MASK_HI                                                                                             // | || [B.3] CLR_MHI   ||
#endif                                                                                                               // | || [B.3] END_UMHI  ||
#define OMNI_SCAN_MASK_HI (OMNI_SCAN_HAS_VAULT | OMNI_SCAN_HAS_IDENTITY)                                             // | || [B.3] SET_MHI   ||
#ifdef OMNI_SCAN_ACTIVE_MASK                                                                                         // | || [B.3] CHK_AM    ||
#undef OMNI_SCAN_ACTIVE_MASK                                                                                         // | || [B.3] CLR_AM    ||
#endif                                                                                                               // | || [B.3] END_UAM   ||
/** @brief Bitwise union of mounted Floor 2B scanner leaves (`0x00, 0x01, 0x03, 0x07, 0x0F`). */                     // | || [B.3] DOC_AM    ||
#define OMNI_SCAN_ACTIVE_MASK (OMNI_SCAN_MASK_LO | OMNI_SCAN_MASK_HI)                                                // | || [B.3] SET_AM    ||
#ifdef OMNI_SCAN_MASK_OK                                                                                             // | || [B.3] CHK_MOK   ||
#undef OMNI_SCAN_MASK_OK                                                                                             // | || [B.3] CLR_MOK   ||
#endif                                                                                                               // | || [B.3] END_UMOK  ||
/** @brief Evaluates true when `OMNI_SCAN_ACTIVE_MASK` satisfies cumulative Floor 2B order. */                       // | || [B.3] DOC_MOK   ||
#define OMNI_SCAN_MASK_OK() omni_scan_mask_is_coherent((unsigned int)OMNI_SCAN_ACTIVE_MASK)                          // | || [B.3] SET_MOK   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.4: {Circle} Dual-Audience Body WHY & @body_contract Handshake | Z=-1 SANCTUARY ]--------------------------+ || [B.4] WHY_BODY  ||
// ||   : For Everyday Builders: Routes optional piece-by-piece or all-at-once scanner header loads without cycle drift.: || [B.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Loads 4 cumulative Floor 2B leaves cleanly across ASM, C99..23 & C++20+.: || [B.4] ENGINE    ||
// ||   : @body_contract archetype=facade_umbrella|subsystems=4|zero_heap=true|omni_null=true|no_leak=true              : || [B.4] CONTRACT  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [A.0..A.4] Scanner Hub Pins, Leaf Audit & Triad Gate             | OUTER HULL     || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static Pins | [A.2] Re-Entrant Audit | [A.3] Triad Gate | [A.4] Contract      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & AUDIT HANDSHAKE (AUDIT --> CLOSING) | Z=0 BENCH ]-------------------------------------------+ || [A.0] INDEX     ||
// || | - [A.1] [VERIFY] Static Mask & Rev Pins    : OMNI_STATIC_ASSERT locks Rev 5 and 0x01..0x08 == 0x0F.             | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Non-Destructive Audit   : Per-leaf macros + composite omni_scan_self_audit once 0x0F mounts. | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Catch/Throw/Tripwire    : OMNI_TRIPWIRE & omni_scan_orch_triad_gate / omni_scan_triad_gate.  | || [A.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
extern "C" {                                                                                                       // ==| || [C++] LINKAGE   ||
#endif                                                                                                               // | || [C++] END_IF    ||
// || +---[ A.1: [VERIFY] Once-Guarded ABI & 4-Leaf Mask Compile-Time Pins | Z=0 STATIC PINS ]--------------------------+ || [A.1] PINS      ||
#ifndef OMNICODE_TRACK0_BEDROCK_SCAN_STATIC_PINS_DONE                                                                // | || [A.1] GRD_PIN   ||
#define OMNICODE_TRACK0_BEDROCK_SCAN_STATIC_PINS_DONE 1                                                              // | || [A.1] SET_PIN   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_REV_A ||
    OMNI_SCAN_INTERFACE_REV == OMNI_U_CONST(5),                                                                      // | || [A.1] PIN_REV_B ||
    scan_orch_rev5_pin,                                                                                              // | || [A.1] PIN_REV_U ||
    "scan.h ABI revision must remain pinned to Rev 5");                                                              // | || [A.1] PIN_REV_C ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_MSK_A ||
    (OMNI_SCAN_BIT_TYPES | OMNI_SCAN_BIT_PARSE | OMNI_SCAN_BIT_VAULT | OMNI_SCAN_BIT_IDENTITY) ==                    // | || [A.1] PIN_MSK_B ||
        OMNI_SCAN_MASK_ALL && OMNI_SCAN_MASK_ALL == OMNI_U_CONST(0x0F),                                              // | || [A.1] PIN_MSK_C ||
    scan_orch_mask_pin,                                                                                              // | || [A.1] PIN_MSK_U ||
    "Floor 2B scanner leaf bits must span 0x0F cleanly");                                                            // | || [A.1] PIN_MSK_D ||
#endif /* OMNICODE_TRACK0_BEDROCK_SCAN_STATIC_PINS_DONE */                                                           // | || [A.1] END_PIN   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Re-Entrant Per-Leaf Self-Audit Helpers & Composite Gate | Z=0 RUNTIME PROBE ]---------------+ || [A.2] AUDIT     ||
#ifdef OMNI_SCAN_AUDIT_TYPES                                                                                         // | || [A.2] CLR_AT    ||
#undef OMNI_SCAN_AUDIT_TYPES                                                                                         // | || [A.2] UN_AT     ||
#endif                                                                                                               // | || [A.2] END_UAT   ||
#ifdef OMNICODE_TRACK0_BEDROCK_SCAN_TYPES_H                                                                          // | || [A.2] IF_AT     ||
#define OMNI_SCAN_AUDIT_TYPES() omni_scan_types_self_audit()                                                         // | || [A.2] AT_ON     ||
#else                                                                                                                // | || [A.2] EL_AT     ||
#define OMNI_SCAN_AUDIT_TYPES() true                                                                                 // | || [A.2] AT_OFF    ||
#endif                                                                                                               // | || [A.2] END_AT    ||
#ifdef OMNI_SCAN_AUDIT_PARSE                                                                                         // | || [A.2] CLR_AP    ||
#undef OMNI_SCAN_AUDIT_PARSE                                                                                         // | || [A.2] UN_AP     ||
#endif                                                                                                               // | || [A.2] END_UAP   ||
#ifdef OMNICODE_TRACK0_BEDROCK_SCAN_PARSE_H                                                                          // | || [A.2] IF_AP     ||
#define OMNI_SCAN_AUDIT_PARSE() omni_scan_parse_self_audit()                                                         // | || [A.2] AP_ON     ||
#else                                                                                                                // | || [A.2] EL_AP     ||
#define OMNI_SCAN_AUDIT_PARSE() true                                                                                 // | || [A.2] AP_OFF    ||
#endif                                                                                                               // | || [A.2] END_AP    ||
#ifdef OMNI_SCAN_AUDIT_VAULT                                                                                         // | || [A.2] CLR_AV    ||
#undef OMNI_SCAN_AUDIT_VAULT                                                                                         // | || [A.2] UN_AV     ||
#endif                                                                                                               // | || [A.2] END_UAV   ||
#ifdef OMNICODE_TRACK0_BEDROCK_SCAN_VAULT_H                                                                          // | || [A.2] IF_AV     ||
#define OMNI_SCAN_AUDIT_VAULT() omni_scan_vault_self_audit()                                                         // | || [A.2] AV_ON     ||
#else                                                                                                                // | || [A.2] EL_AV     ||
#define OMNI_SCAN_AUDIT_VAULT() true                                                                                 // | || [A.2] AV_OFF    ||
#endif                                                                                                               // | || [A.2] END_AV    ||
#ifdef OMNI_SCAN_AUDIT_IDENTITY                                                                                      // | || [A.2] CLR_AI    ||
#undef OMNI_SCAN_AUDIT_IDENTITY                                                                                      // | || [A.2] UN_AI     ||
#endif                                                                                                               // | || [A.2] END_UAI   ||
#ifdef OMNICODE_TRACK0_BEDROCK_SCAN_IDENTITY_H                                                                       // | || [A.2] IF_AI     ||
#define OMNI_SCAN_AUDIT_IDENTITY() omni_scan_identity_self_audit()                                                   // | || [A.2] AI_ON     ||
#else                                                                                                                // | || [A.2] EL_AI     ||
#define OMNI_SCAN_AUDIT_IDENTITY() true                                                                              // | || [A.2] AI_OFF    ||
#endif                                                                                                               // | || [A.2] END_AI    ||
#ifdef OMNI_SCAN_AUDIT_LO                                                                                            // | || [A.2] CLR_ALO   ||
#undef OMNI_SCAN_AUDIT_LO                                                                                            // | || [A.2] UN_ALO    ||
#endif                                                                                                               // | || [A.2] END_UALO  ||
/** @brief Evaluates loaded Leaf 0 and Leaf 1 self-audits cleanly across staged passes. */                           // | || [A.2] DOC_ALO   ||
#define OMNI_SCAN_AUDIT_LO() (OMNI_SCAN_AUDIT_TYPES() && OMNI_SCAN_AUDIT_PARSE())                                    // | || [A.2] ALO       ||
#ifdef OMNI_SCAN_AUDIT_HI                                                                                            // | || [A.2] CLR_AHI   ||
#undef OMNI_SCAN_AUDIT_HI                                                                                            // | || [A.2] UN_AHI    ||
#endif                                                                                                               // | || [A.2] END_UAHI  ||
/** @brief Evaluates loaded Leaf 2 and Leaf 3 self-audits cleanly across staged passes. */                           // | || [A.2] DOC_AHI   ||
#define OMNI_SCAN_AUDIT_HI() (OMNI_SCAN_AUDIT_VAULT() && OMNI_SCAN_AUDIT_IDENTITY())                                 // | || [A.2] AHI       ||
#ifdef OMNI_SCAN_AUDIT_LEAVES                                                                                        // | || [A.2] CLR_ALV   ||
#undef OMNI_SCAN_AUDIT_LEAVES                                                                                        // | || [A.2] UN_ALV    ||
#endif                                                                                                               // | || [A.2] END_UALV  ||
/** @brief Evaluates active Floor 2B 4-leaf self-audits (`types && parse && vault && identity`). */                  // | || [A.2] DOC_ALV   ||
#define OMNI_SCAN_AUDIT_LEAVES() (OMNI_SCAN_AUDIT_LO() && OMNI_SCAN_AUDIT_HI())                                      // | || [A.2] ALV_OK    ||
#ifdef OMNI_SCAN_AUDIT_ACTIVE                                                                                        // | || [A.2] CLR_AA    ||
#undef OMNI_SCAN_AUDIT_ACTIVE                                                                                        // | || [A.2] UN_AA     ||
#endif                                                                                                               // | || [A.2] END_UAA   ||
/** @brief Composite live coherence + active leaf self-audit probe for `bedrock/scan/scan.h`. */                     // | || [A.2] DOC_AA    ||
#define OMNI_SCAN_AUDIT_ACTIVE() (OMNI_SCAN_MASK_OK() && OMNI_SCAN_AUDIT_LEAVES())                                   // | || [A.2] ACT_OK    ||
#ifdef OMNICODE_TRACK0_BEDROCK_SCAN_IDENTITY_H                                                                       // | || [A.2] IF_FULL   ||
#ifndef OMNICODE_TRACK0_BEDROCK_SCAN_SELF_AUDIT_DONE                                                                 // | || [A.2] GRD_SA    ||
#define OMNICODE_TRACK0_BEDROCK_SCAN_SELF_AUDIT_DONE 1                                                               // | || [A.2] SET_SA    ||
/// @brief Verify `0x0F` leaf mount and run all 4 leaf self-audits (`bedrock.h` hook).                               // | || [A.2] DOC_SA1   ||
/// @note Everyday: Confirms bounds, decoders, vault walls & schema identity pass cleanly.                           // | || [A.2] DOC_SA2   ||
/// @note Systems: Called by bedrock.h (OMNI_BEDROCK_AUDIT_SCAN()) once identity.h seals 0x0F.                       // | || [A.2] DOC_SA3   ||
/// @return True when mask equals `0x0F` and all 4 leaves pass their self-audit probes.                              // | || [A.2] DOC_SA4   ||
OMNI_NODISCARD static inline bool omni_scan_self_audit(void) OMNI_NOEXCEPT {                                         // | || [A.2] FN_SA     ||
  return OMNI_SCAN_MASK_OK() &&                                                                                      // | || [A.2] SA_RET1   ||
         ((unsigned int)OMNI_SCAN_ACTIVE_MASK == (unsigned int)OMNI_SCAN_MASK_ALL) &&                                // | || [A.2] SA_RET2   ||
         omni_scan_types_self_audit() && omni_scan_parse_self_audit() &&                                             // | || [A.2] SA_RET3   ||
         omni_scan_vault_self_audit() && omni_scan_identity_self_audit();                                            // | || [A.2] SA_RET4   ||
}                                                                                                                    // | || [A.2] END_SA    ||
#endif /* OMNICODE_TRACK0_BEDROCK_SCAN_SELF_AUDIT_DONE */                                                            // | || [A.2] END_GSA   ||
#endif /* OMNICODE_TRACK0_BEDROCK_SCAN_IDENTITY_H */                                                                 // | || [A.2] END_FULL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Floor 2B Catch / Throw / Tripwire Interlocks | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// ||   + - [ Signal Triad & DAR Cell (+1/0/-1/NULL) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] TRIAD    ||
// ||   : Catch: mask==0x0F (+1) | Await: partial {0,1,3,7} (0) | Throw: incoherent (-1) | Tripwire: Rev/Halt (-2)      : || [A.3] SIGNALS   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
#ifndef OMNICODE_TRACK0_BEDROCK_SCAN_ORCH_TRIAD_DONE                                                                 // | || [A.3] TRD_GRD   ||
#define OMNICODE_TRACK0_BEDROCK_SCAN_ORCH_TRIAD_DONE 1                                                               // | || [A.3] TRD_SET   ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_SCAN_INTERFACE_REV == OMNI_U_CONST(5)) && (OMNI_SCAN_MASK_ALL == OMNI_U_CONST(0x0F)),                      // | || [A.3] WIRE_2    ||
    scan_orchestrator_rev5_wire,                                                                                     // | || [A.3] WIRE_3    ||
    "Tripwire: Floor 2B scan.h hub must preserve Rev 5 and full 0x0F 4-leaf mask"                                    // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/// @brief Inspect staged scanner leaf bitmask through Catch / Throw / Tripwire (+1, 0, -1, -2).                     // | || [A.3] DOC_TG1   ||
/// @param[in] mask Candidate Floor 2B leaf bitmask (`0x00..0x0F`).                                                  // | || [A.3] DOC_TG2   ||
/// @return +1 (0x0F sealed), 0 (partial stage), -1 (out-of-order), or -2 (rev pin trap).                            // | || [A.3] DOC_TG3   ||
OMNI_NODISCARD static inline int omni_scan_orch_triad_gate(unsigned int mask) OMNI_NOEXCEPT {                        // | || [A.3] FN_TG     ||
  OMNI_TRIPWIRE_GATE(OMNI_SCAN_INTERFACE_REV == OMNI_U_CONST(5), -2);                                                // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(!omni_scan_mask_is_coherent(mask), -1);                                                              // | || [A.3] TG_THROW  ||
  return OMNI_CATCH_OR(mask == (unsigned int)OMNI_SCAN_MASK_ALL, 1, 0);                                              // | || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] END_TG    ||
#endif /* OMNICODE_TRACK0_BEDROCK_SCAN_ORCH_TRIAD_DONE */                                                            // | || [A.3] END_TRD   ||
#ifdef OMNICODE_TRACK0_BEDROCK_SCAN_IDENTITY_H                                                                       // | || [A.3] IF_STG    ||
#ifndef OMNICODE_TRACK0_BEDROCK_SCAN_STATUS_TRIAD_DONE                                                               // | || [A.3] GRD_STG   ||
#define OMNICODE_TRACK0_BEDROCK_SCAN_STATUS_TRIAD_DONE 1                                                             // | || [A.3] SET_STG   ||
/// @brief Composite Floor 2B status triad once `identity.h` completes `0x0F`.                                       // | || [A.3] DOC_STG   ||
/// @param[in] st Candidate `enum omnicode_scan_status` verdict to inspect.                                          // | || [A.3] DOC_STG2  ||
/// @return +1 (OK), -1 (BOUNDS/PARITY), or -2 (WX_HALT or composite self_audit failure).                            // | || [A.3] DOC_STG3  ||
OMNI_NODISCARD static inline int omni_scan_triad_gate(enum omnicode_scan_status st) OMNI_NOEXCEPT {                  // | || [A.3] FN_STG    ||
  OMNI_TRIPWIRE_GATE(omni_scan_self_audit(), -2);                                                                    // | || [A.3] STG_WIRE  ||
  return omni_scan_types_triad_gate(st);                                                                             // | || [A.3] STG_FWD   ||
}                                                                                                                    // | || [A.3] END_STG   ||
#endif /* OMNICODE_TRACK0_BEDROCK_SCAN_STATUS_TRIAD_DONE */                                                          // | || [A.3] END_GSTG  ||
#endif /* OMNICODE_TRACK0_BEDROCK_SCAN_IDENTITY_H */                                                                 // | || [A.3] END_STGF  ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_CL ||
}                                                                                                                  // ==| || [C++] END_LNK   ||
#endif                                                                                                               // | || [C++] END_CL    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] END_ASM     ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] Dual WHY & @audit_contract Handshake | Z=0 EMERGENCE ]----------------------------------------+ || [A.4] EMERGE    ||
// ||   : For Everyday Builders: Confirms each re-include keeps scanner rules valid until all four pieces seal `0x0F`.  : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Locks Rev 5, mask coherence, leaf self-audits & composite triad gate.   : || [A.4] ENGINE    ||
// ||   : @audit_contract archetype=facade_orchestrator|verify=static_asserts|validate=self_audit|static_asserts=3      : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                              : || [A.4] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & 3RD KEY | AUDIT --> CLOSING | Scanner Orchestrator Close | [Z:+1]     || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Closing Index | [C.1] Seal & T4 Switch | [C.2] [OMIT] Guard Pop | [C.3] WHY | [C.4] 3rd Key    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Form-Aware Output Map (C.0 -> C.1..C.4) | Z=0 BENCH ]----------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] Hub Identity Seal & Quad T4 Switch : OMNI_SCAN_HEADER_ID & dynamic OMNICODE_TRACK0_BEDROCK_SCAN_H seal. | || [C.0] ITEM_1    ||
// || | - [C.2] [OMIT] Deliberately Re-Entrant EOF : No outer guard or extern "C" pop so stage re-includes compose.     | || [C.0] ITEM_2    ||
// || | - [C.3] Dual WHY & @closing_contract       : Readable sign-off & zero Block 1..4 leakage.                       | || [C.0] ITEM_3    ||
// || | - [C.4] Outward 3rd Key (2 Kings 9:18)     : Closes re-entrant scanner hub with Leviticus 19:35 witness.        | || [C.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: Header Identity Seal, Quad-State T4 Switch & Completion Flag | Z=0 PORT ]------------------------------+ || [C.1] PORT      ||
#ifndef OMNI_SCAN_HEADER_ID                                                                                          // | || [C.1] CHK_HID   ||
/** @brief Canonical Track 0 Floor 2B scanner hub identity seal matching Block 1 @id. */                             // | || [C.1] DOC_HID   ||
#define OMNI_SCAN_HEADER_ID "omnicode.track0.bedrock.scan.h"                                                         // | || [C.1] SEAL_ID   ||
#endif /* OMNI_SCAN_HEADER_ID */                                                                                     // | || [C.1] END_HID   ||
#ifdef OMNI_SCAN_SEALED                                                                                              // | || [C.1] CHK_SL    ||
#undef OMNI_SCAN_SEALED                                                                                              // | || [C.1] CLR_SL    ||
#endif                                                                                                               // | || [C.1] END_USL   ||
#ifdef OMNICODE_TRACK0_BEDROCK_SCAN_IDENTITY_H                                                                       // | || [C.1] IF_IDN    ||
#ifndef OMNICODE_TRACK0_BEDROCK_SCAN_H                                                                               // | || [C.1] IF_GRD    ||
/** @brief Defined automatically once Leaf 3 (`scan/identity.h`) completes the 0x0F stack. */                        // | || [C.1] DOC_GRD   ||
#define OMNICODE_TRACK0_BEDROCK_SCAN_H 1                                                                             // | || [C.1] SET_GRD   ||
#endif /* OMNICODE_TRACK0_BEDROCK_SCAN_H */                                                                          // | || [C.1] E_GRD     ||
/** @brief Set to `1` once `scan/identity.h` completes Floor 2B (`0x0F`), otherwise `0`. */                          // | || [C.1] DOC_SL1   ||
#define OMNI_SCAN_SEALED OMNI_U_CONST(1)                                                                             // | || [C.1] SL_ON     ||
#else                                                                                                                // | || [C.1] EL_IDN    ||
/** @brief Remains `0` during partial inclusions (`0x00..0x07`) ahead of `identity.h`. */                            // | || [C.1] DOC_SL0   ||
#define OMNI_SCAN_SEALED OMNI_U_CONST(0)                                                                             // | || [C.1] SL_OFF    ||
#endif                                                                                                               // | || [C.1] END_IDN   ||
// || | - proceed  : +1:PROCEED   ( Mask 0x0F sealed: types+parse+vault+identity loaded & omni_scan_self_audit passes ) | || [C.1] POS_1     ||
// || | - await    : 0:AWAIT      ( Coherent staged sub-mask {0x00,0x01,0x03,0x07} active ahead of OMNI_SCAN_NEED_* )   | || [C.1] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Skip-order bitmask, null pointer, or vault/radix bounds trap rejected cleanly )     | || [C.1] POS_3     ||
// || | - halt     : NULL:HALT    ( W^X shebang #!, failed static pin, or self-audit drift locks scanner pipeline )     | || [C.1] POS_4     ||
// || | - batons   : bedrock/bedrock.h | readers/readers.h | readers/{sentinels,registers,tablet}.h | scan/             | || [C.1] CONSUMERS ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: [OMIT] Re-Entrant Sub-Orchestrator Keeps EOF Unwrapped | Z=0 CLOSURE ]---------------------------------+ || [C.2] REENTRANT ||
// || | Intentionally omits outer guard closure so callers may stage 0x00 -> 0x01 -> 0x03 -> 0x07 -> 0x0F cleanly.      | || [C.2] NOTE      ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.3: Dual-Audience Closing WHY & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - + || [C.3] WHY_SEAL  ||
// ||   : For Everyday Builders: Confirms scanner helpers are cleanly split and ready step by step or all at once.      : || [C.3] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Re-entrant 4-leaf hub exposes OMNI_SCAN_ACTIVE_MASK & OMNI_SCAN_SEALED.  : || [C.3] ENGINE    ||
// ||   : @closing_contract archetype=c_header|seal_macro=true|guard_close=false|extern_c_close=false                   : || [C.3] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                  : || [C.3] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.4: OUTWARD 3RD KEY WITNESS (FROM M.7 ISAIAH 28:17 + LEVITICUS 19:35) | Z=-1 SANCTUARY ] - - - - - - - - + || [C.4] THIRD_KEY ||
// ||   : @scripture_third_key 2 Kings 9:18 (open:WEB) [C40.55[-+--0]]                                                  : || [C.4] THIRD_REF ||
// ||   :   "So there went one on horseback to meet him, and said, Thus says the king, Is it peace? Jehu said, What"    : || [C.4] THIRD_TXT1||
// ||   :   "have you to do with peace? turn you behind me. The watchman told, saying, The messenger came to them,"     : || [C.4] THIRD_TXT2||
// ||   :   "but he isn't coming back."                                                                                 : || [C.4] THIRD_TXT3||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// +======================================================================================================================+===================+
