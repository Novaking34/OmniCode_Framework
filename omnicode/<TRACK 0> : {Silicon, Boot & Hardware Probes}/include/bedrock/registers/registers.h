// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 3 Re-Entrant 3-Leaf Registers Orchestrator (C/C++)        | OUTER HULL      || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | Track 0 Floor 3 Registers Orchestrator (types/bank/table 0x00..0x07) ]======================+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/registers/registers.h              | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.track0.bedrock.registers.h                                                              | ||                 ||
// || | @group         track0.bedrock.headers                                                                           | ||                 ||
// || | @layer         Track 0 Layer 1 - Floor 3 Re-Entrant Signed Tribble Registers Sub-Orchestrator (0x00..0x07)      | ||                 ||
// || | @archetype     bedrock_header | facade_sub_orchestrator                                                         | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.3 VER   ||
// || | @version       0.1.3-dev                                                                                        | ||                 ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | ||                 ||
// || | @interface_rev Rev 5                                                                                            | ||                 ||
// || | @created       2026-11-21                                                                                       | ||                 ||
// || | @updated       2026-11-28                                                                                       | ||                 ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | ||                 ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon ABI (`omnicode_regbank_t` -13..0..+13)                                  | ||                 ||
// || | @role          Re-Entrant 3-Leaf Floor 3 Registers Orchestrator (types/bank/table; default AUTO_ALL 0x07)       | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 3 Sub-Orchestrator)                     | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | ASM + C99..C23 + C++20..23 + Rust bedrock/registers/mod.rs                           | ||                 ||
// || | @scale         O(1) re-entrant 3-bit Floor 3 DAG stage routing (4 coherent states out of 8)                     | ||                 ||
// || | @seams         in: prelude.h, codes.h, trit.h, registers/{types,bank,table}.h | out: bedrock.h, readers/        | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | ||                 ||
// || |                2. Zero libc headers & zero scan/ dependency across Floor 3 leaves (types/bank/table).           | ||                 ||
// || |                3. Bare #include mounts all 3 leaves (0x07); OMNI_REG_NEED_* supports staged 0x00..0x07 loading. | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Leviticus 19:36                                                                                : || [KJV 0] ANCHOR  ||
// ||   :   "Just balances, just weights, a just ephah, and a just hin, shall ye have: I am the LORD your God..."       : ||                 ||
// ||   : @scripture_web Exodus 16:18                                                                                   : || [WEB +1] LIGHT  ||
// ||   :   "When they measured it with an omer, he who gathered much had nothing over..."                              : ||                 ||
// ||   : @principle     Exact balanced register weights fit silicon cleanly with nothing over and no lack              : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:50d129ed727a9d3058ca0001:55b4c3d0ee790c762a4a258589e7651faf4dc8991f1b41c0      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: One clean Floor 3 doorway loading 27 pocket rules, 208B bank storage, and table      : || [M.8] HUMAN     ||
// ||   :     verification automatically together, or leaf by leaf during isolated stage probes.                        : ||                 ||
// ||   :   For Systems Programmers & Architects: Re-entrant 3-leaf split-guard hub (0x00..0x07) aligning Floor 3       : || [M.8] ENGINE    ||
// ||   :     types, bank & table leaves atop prelude + sentinels/codes + trit/trit.h cleanly with zero scan coupling.  : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Re-Entrant Registers Core       | [Z:+1] OPN       || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Guard | O.2 Firewall | O.3 Pins | O.4 Bits | O.5 Coherence | O.6 OMIT | O.7 Model | O.8 Gate  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Core Once-Guard & Floor 3 Intake | Z=0 THRESHOLD ]-----------------------------------------------------+ || [O.1] GUARD     ||
#ifndef OMNICODE_TRACK0_BEDROCK_REGISTERS_CORE_H                                                                     // | || [O.1] CORE_GRD  ||
#define OMNICODE_TRACK0_BEDROCK_REGISTERS_CORE_H                                                                     // | || [PIN] CORE_DEF  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Floor 0 Prelude, Floor 2A Codes & Floor 2C Trit Foundation | Z=0 FIREWALL ]----------------------------+ || [O.2] FIREWALL  ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
#include "bedrock/trit/trit.h"                                                                                       // | || [O.2] TRIT      ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: Floor 3 Stage Revision Pin (Locked Once) | Z=0 PINS ]--------------------------------------------------+ || [O.3] PINS      ||
/** @brief Track 0 Floor 3 registers orchestrator interface revision pinned to Rev 5. */                             // | || [O.3] DOC_REV   ||
#ifndef OMNI_REG_INTERFACE_REV                                                                                       // | || [O.3] CHK_REV   ||
#define OMNI_REG_INTERFACE_REV OMNI_U_CONST(5)                                                                       // | || [O.3] SET_REV   ||
#endif /* OMNI_REG_INTERFACE_REV */                                                                                  // | || [O.3] END_REV   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: Orthogonal 3-Bit Stage Bits & Coherent Chain Masks (0x00..0x07) | Z=0 STAGE BITS ]---------------------+ || [O.4] BITS      ||
/** @brief Stage bit 0 (0x01): Bounds, polarity enums & slot helpers (`registers/types.h`). */                       // | || [O.4] DOC_BT    ||
#define OMNI_REG_BIT_TYPES OMNI_U_CONST(0x01)                                                                        // | || [O.4] BIT_TYP   ||
/** @brief Stage bit 1 (0x02): 208B RegBank POD & checked Z0 R/W ops (`registers/bank.h`). */                        // | || [O.4] DOC_BB    ||
#define OMNI_REG_BIT_BANK OMNI_U_CONST(0x02)                                                                         // | || [O.4] BIT_BNK   ||
/** @brief Stage bit 2 (0x04): 27-slot RegisterTable & parity (`registers/table.h`). */                              // | || [O.4] DOC_BL    ||
#define OMNI_REG_BIT_TABLE OMNI_U_CONST(0x04)                                                                        // | || [O.4] BIT_TBL   ||
/** @brief Empty Floor 3 registers mask (0x00). */                                                                   // | || [O.4] DOC_M0    ||
#define OMNI_REG_MASK_NONE OMNI_U_CONST(0x00)                                                                        // | || [O.4] MSK_NONE  ||
/** @brief Leaf 0 stage mask (`types.h` active = 0x01). */                                                           // | || [O.4] DOC_M1    ||
#define OMNI_REG_MASK_TYPES OMNI_U_CONST(0x01)                                                                       // | || [O.4] MSK_TYP   ||
/** @brief Leaf 0..1 stage mask (`types + bank` = 0x03). */                                                          // | || [O.4] DOC_M3    ||
#define OMNI_REG_MASK_BANK OMNI_U_CONST(0x03)                                                                        // | || [O.4] MSK_BNK   ||
/** @brief Full 3-leaf Floor 3 registers stage mask (`types|bank|table` = 0x07). */                                  // | || [O.4] DOC_ALL   ||
#define OMNI_REG_MASK_ALL OMNI_U_CONST(0x07)                                                                         // | || [O.4] MSK_ALL   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.5: Linear 3-Bit Stage Coherence Theorem (4 of 8 Valid States) | Z=0 COHERENCE ]---------------------------+ || [O.5] COHERENCE ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_OP ||
extern "C" {                                                                                                         // | || [C++] BATON_OPN ||
#endif                                                                                                               // | || [C++] END_OPN   ||
/// @brief Returns true iff 3-bit Floor 3 mask respects `types -> bank -> table` topology.                           // | || [O.5] DOC_COH1  ||
/// @param[in] mask Candidate 3-bit Floor 3 stage bitmask (`0x00..0x07`).                                            // | || [O.5] DOC_COH2  ||
/// @return True iff mask belongs to the 4 monotonic chain states (`0x00, 0x01, 0x03, 0x07`).                        // | || [O.5] DOC_COH3  ||
OMNI_NODISCARD static inline bool omni_registers_mask_is_coherent(unsigned int mask) OMNI_NOEXCEPT {                 // | || [O.5] COH_FN    ||
  const unsigned int bad = mask & ~(unsigned int)OMNI_REG_MASK_ALL;                                                  // | || [O.5] BAD_BITS  ||
  const unsigned int req_b = (unsigned int)OMNI_REG_BIT_TYPES;                                                       // | || [O.5] REQ_B     ||
  const unsigned int req_t = (unsigned int)OMNI_REG_MASK_BANK;                                                       // | || [O.5] REQ_T     ||
  if (bad != 0U) { return false; }                                                                                   // | || [O.5] CHK_RNG   ||
  if (((mask & (unsigned int)OMNI_REG_BIT_BANK) != 0U) &&                                                            // | || [O.5] CHK_BNKA  ||
      ((mask & req_b) != req_b)) { return false; }                                                                   // | || [O.5] CHK_BNK   ||
  if (((mask & (unsigned int)OMNI_REG_BIT_TABLE) != 0U) &&                                                           // | || [O.5] CHK_TBLA  ||
      ((mask & req_t) != req_t)) { return false; }                                                                   // | || [O.5] CHK_TBL   ||
  return true;                                                                                                       // | || [O.5] COH_OK    ||
}                                                                                                                    // | || [O.5] COH_END   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_CLS ||
}                                                                                                                    // | || [C++] EXTERN_CL ||
#endif                                                                                                               // | || [C++] END_CLS   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
#endif /* OMNICODE_TRACK0_BEDROCK_REGISTERS_CORE_H */                                                                // | || [O.5] CORE_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.6: [OMITTED] RegBank & RegisterTable PODs | Z=0 DEFERRED TO LEAVES ]--------------------------------------+ || [O.6] OMITTED   ||
// ||   : Enums live in types.h (0x01); 208B RegBank lives in bank.h (0x02); RegisterTable & eq live in table.h (0x04). : ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.7: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.7 MODEL||
// ||   : For Everyday Builders: Keeps bare #include loading all three register sheets together automatically.          : || [O.7] HUMAN     ||
// ||   : For Systems Programmers & Architects: Once-guarded Core closes before Block 3 so re-including registers.h     : || [O.7] ENGINE    ||
// ||   :   with incremental OMNI_REG_NEED_* macros mounts leaves cleanly without scan/ dependencies.                   : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.8: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.8 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.8] POSTURE1  ||
// ||   : @intake_posture+ polyglot=true|extern_c=true|asm_safe=true|chambers=O.1..O.8|omit=O.6                         : || [O.8] POSTURE2  ||
// ||   : Once-guarded Core DAG settled; yielding to re-entrant Block 3 Leaf Router (0x00..0x07; default AUTO_ALL).     : || [O.8] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Re-Entrant 3-Leaf Floor 3 Router        | [Z:+1] BODY      || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order | [B.1] Stage Selector | [B.2] Bottom-Up Includes | [B.3] 3-Bit Mask | WHY & Contract     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.3) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Stage Selector     : Resolves OMNI_REG_NEED_* overrides or defaults to AUTO_ALL.             | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Leaf Inclusion     : Includes types.h, bank.h, and table.h bottom-up cleanly.                | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Live Bitmask Calc  : Computes 0x00..0x07 OMNI_REG_ACTIVE_MASK across staged re-inclusions.   | || [B.0] ITEM_3    ||
// || |  For Everyday Builders: Routes optional piece-by-piece or all-at-once register header loads without cycles.     | || [B.0] HUMAN     ||
// || |  For Systems Programmers: Pure facade_umbrella macro router over 3 silicon Floor 3 leaves (ASM + C + C++).      | || [B.0] SYSTEMS   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.1: [Square] Stage Selector Resolution (Default ALL on Bare #include) | Z=0 SELECTOR ]---------------------+ || [B.1] SELECTOR  ||
#ifdef OMNI_REG_STAGE_EXPLICIT                                                                                       // | || [B.1] CLR_EXP_C ||
#undef OMNI_REG_STAGE_EXPLICIT                                                                                       // | || [B.1] CLR_EXP   ||
#endif                                                                                                               // | || [B.1] E_CLR_E   ||
#ifdef OMNI_REG_AUTO_ALL                                                                                             // | || [B.1] CLR_AUT_C ||
#undef OMNI_REG_AUTO_ALL                                                                                             // | || [B.1] CLR_AUTO  ||
#endif                                                                                                               // | || [B.1] E_CLR_A   ||
#ifdef OMNI_REG_NEED_NONE                                                                                            // | || [B.1] CHK_NONE  ||
#define OMNI_REG_STAGE_EXPLICIT 1                                                                                    // | || [B.1] HIT_NONE  ||
#endif                                                                                                               // | || [B.1] END_NONE  ||
#ifdef OMNI_REG_NEED_ALL                                                                                             // | || [B.1] CHK_ALL   ||
#define OMNI_REG_STAGE_EXPLICIT 1                                                                                    // | || [B.1] HIT_ALL   ||
#endif                                                                                                               // | || [B.1] END_ALL   ||
#ifdef OMNI_REG_NEED_TYPES                                                                                           // | || [B.1] CHK_TYP   ||
#define OMNI_REG_STAGE_EXPLICIT 1                                                                                    // | || [B.1] HIT_TYP   ||
#endif                                                                                                               // | || [B.1] END_TYP   ||
#ifdef OMNI_REG_NEED_BANK                                                                                            // | || [B.1] CHK_BNK   ||
#define OMNI_REG_STAGE_EXPLICIT 1                                                                                    // | || [B.1] HIT_BNK   ||
#endif                                                                                                               // | || [B.1] END_BNK   ||
#ifdef OMNI_REG_NEED_TABLE                                                                                           // | || [B.1] CHK_TBL   ||
#define OMNI_REG_STAGE_EXPLICIT 1                                                                                    // | || [B.1] HIT_TBL   ||
#endif                                                                                                               // | || [B.1] END_TBL   ||
#ifndef OMNI_REG_STAGE_EXPLICIT                                                                                      // | || [B.1] CHK_EXP   ||
#define OMNI_REG_AUTO_ALL 1                                                                                          // | || [B.1] SET_AUTO  ||
#endif                                                                                                               // | || [B.1] END_AUTO  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: <Triangle> Topological Leaf Inclusion (types -> bank -> table) | Z=0 ROUTER ]--------------------------+ || [B.2] INCLUDE   ||
#if defined(OMNI_REG_AUTO_ALL) || defined(OMNI_REG_NEED_ALL)                                                         // | || [B.2] ALL_LEAF  ||
#include "bedrock/registers/types.h"                                                                                 // | || [B.2] INC_TYP   ||
#include "bedrock/registers/bank.h"                                                                                  // | || [B.2] INC_BNK   ||
#include "bedrock/registers/table.h"                                                                                 // | || [B.2] INC_TBL   ||
#else                                                                                                                // | || [B.2] PARTIAL   ||
#if defined(OMNI_REG_NEED_TYPES)                                                                                     // | || [B.2] SW_TYP    ||
#include "bedrock/registers/types.h"                                                                                 // | || [B.2] P_TYP     ||
#endif                                                                                                               // | || [B.2] E_TYP     ||
#if defined(OMNI_REG_NEED_BANK)                                                                                      // | || [B.2] SW_BNK    ||
#include "bedrock/registers/types.h"                                                                                 // | || [B.2] B_TYP     ||
#include "bedrock/registers/bank.h"                                                                                  // | || [B.2] P_BNK     ||
#endif                                                                                                               // | || [B.2] E_BNK     ||
#if defined(OMNI_REG_NEED_TABLE)                                                                                     // | || [B.2] SW_TBL    ||
#include "bedrock/registers/types.h"                                                                                 // | || [B.2] T_TYP     ||
#include "bedrock/registers/bank.h"                                                                                  // | || [B.2] T_BNK     ||
#include "bedrock/registers/table.h"                                                                                 // | || [B.2] P_TBL     ||
#endif                                                                                                               // | || [B.2] E_TBL     ||
#endif                                                                                                               // | || [B.2] END_INC   ||
#ifdef OMNI_REG_STAGE_EXPLICIT                                                                                       // | || [B.2] CLN_EXP_C ||
#undef OMNI_REG_STAGE_EXPLICIT                                                                                       // | || [B.2] CLN_EXP   ||
#endif                                                                                                               // | || [B.2] E_CLN_E   ||
#ifdef OMNI_REG_AUTO_ALL                                                                                             // | || [B.2] CLN_AUT_C ||
#undef OMNI_REG_AUTO_ALL                                                                                             // | || [B.2] CLN_AUTO  ||
#endif                                                                                                               // | || [B.2] E_CLN_A   ||
#ifdef OMNI_REG_NEED_NONE                                                                                            // | || [B.2] CLN_NON_C ||
#undef OMNI_REG_NEED_NONE                                                                                            // | || [B.2] CLN_NONE  ||
#endif                                                                                                               // | || [B.2] E_CLN_N   ||
#ifdef OMNI_REG_NEED_ALL                                                                                             // | || [B.2] CLN_ALL_C ||
#undef OMNI_REG_NEED_ALL                                                                                             // | || [B.2] CLN_ALL   ||
#endif                                                                                                               // | || [B.2] E_CLN_L   ||
#ifdef OMNI_REG_NEED_TYPES                                                                                           // | || [B.2] CLN_TYP_C ||
#undef OMNI_REG_NEED_TYPES                                                                                           // | || [B.2] CLN_TYP   ||
#endif                                                                                                               // | || [B.2] E_CLN_T   ||
#ifdef OMNI_REG_NEED_BANK                                                                                            // | || [B.2] CLN_BNK_C ||
#undef OMNI_REG_NEED_BANK                                                                                            // | || [B.2] CLN_BNK   ||
#endif                                                                                                               // | || [B.2] E_CLN_B   ||
#ifdef OMNI_REG_NEED_TABLE                                                                                           // | || [B.2] CLN_TBL_C ||
#undef OMNI_REG_NEED_TABLE                                                                                           // | || [B.2] CLN_TBL   ||
#endif                                                                                                               // | || [B.2] E_CLN_R   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.3: {Circle} Recomputed Live Leaf Presence Flags & 0x00..0x07 Active Mask | Z=0 STATE ]--------------------+ || [B.3] BITMASK   ||
#ifdef OMNI_REG_HAS_TYPES                                                                                            // | || [B.3] CHK_HT    ||
#undef OMNI_REG_HAS_TYPES                                                                                            // | || [B.3] CLR_HT    ||
#endif                                                                                                               // | || [B.3] END_UHT   ||
#ifdef OMNICODE_TRACK0_BEDROCK_REGISTERS_TYPES_H                                                                     // | || [B.3] IF_TYP    ||
#define OMNI_REG_HAS_TYPES OMNI_REG_BIT_TYPES                                                                        // | || [B.3] ON_HT     ||
#else                                                                                                                // | || [B.3] EL_TYP    ||
#define OMNI_REG_HAS_TYPES OMNI_U_CONST(0)                                                                           // | || [B.3] OFF_HT    ||
#endif                                                                                                               // | || [B.3] END_HT    ||
#ifdef OMNI_REG_HAS_BANK                                                                                             // | || [B.3] CHK_HB    ||
#undef OMNI_REG_HAS_BANK                                                                                             // | || [B.3] CLR_HB    ||
#endif                                                                                                               // | || [B.3] END_UHB   ||
#ifdef OMNICODE_TRACK0_BEDROCK_REGISTERS_BANK_H                                                                      // | || [B.3] IF_BNK    ||
#define OMNI_REG_HAS_BANK OMNI_REG_BIT_BANK                                                                          // | || [B.3] ON_HB     ||
#else                                                                                                                // | || [B.3] EL_BNK    ||
#define OMNI_REG_HAS_BANK OMNI_U_CONST(0)                                                                            // | || [B.3] OFF_HB    ||
#endif                                                                                                               // | || [B.3] END_HB    ||
#ifdef OMNI_REG_HAS_TABLE                                                                                            // | || [B.3] CHK_HL    ||
#undef OMNI_REG_HAS_TABLE                                                                                            // | || [B.3] CLR_HL    ||
#endif                                                                                                               // | || [B.3] END_UHL   ||
#ifdef OMNICODE_TRACK0_BEDROCK_REGISTERS_TABLE_H                                                                     // | || [B.3] IF_TBL    ||
#define OMNI_REG_HAS_TABLE OMNI_REG_BIT_TABLE                                                                        // | || [B.3] ON_HL     ||
#else                                                                                                                // | || [B.3] EL_TBL    ||
#define OMNI_REG_HAS_TABLE OMNI_U_CONST(0)                                                                           // | || [B.3] OFF_HL    ||
#endif                                                                                                               // | || [B.3] END_HL    ||
#ifdef OMNI_REG_ACTIVE_MASK                                                                                          // | || [B.3] CHK_AM    ||
#undef OMNI_REG_ACTIVE_MASK                                                                                          // | || [B.3] CLR_AM    ||
#endif                                                                                                               // | || [B.3] END_UAM   ||
/** @brief Bitwise union of mounted Floor 3 register leaves (`0x00, 0x01, 0x03, 0x07`). */                           // | || [B.3] DOC_AM    ||
#define OMNI_REG_ACTIVE_MASK (OMNI_REG_HAS_TYPES | OMNI_REG_HAS_BANK | OMNI_REG_HAS_TABLE)                           // | || [B.3] SET_AM    ||
#ifdef OMNI_REG_MASK_OK                                                                                              // | || [B.3] CHK_MOK   ||
#undef OMNI_REG_MASK_OK                                                                                              // | || [B.3] CLR_MOK   ||
#endif                                                                                                               // | || [B.3] END_UMOK  ||
/** @brief Evaluates true when `OMNI_REG_ACTIVE_MASK` satisfies cumulative Floor 3 order. */                         // | || [B.3] DOC_MOK   ||
#define OMNI_REG_MASK_OK() omni_registers_mask_is_coherent((unsigned int)OMNI_REG_ACTIVE_MASK)                       // | || [B.3] SET_MOK   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.4: {Circle} Dual-Audience Body WHY & @body_contract Handshake | Z=-1 SANCTUARY ]--------------------------+ || [B.4] WHY_BODY  ||
// ||   : For Everyday Builders: Routes staged or full Floor 3 register leaves cleanly with zero circular traps.        : || [B.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Re-entrant 3-leaf C99..C++23/ASM orchestrator maintaining 4-of-8 DAG.   : || [B.4] ENGINE    ||
// ||   : @body_contract archetype=facade_umbrella|subsystems=4|zero_heap=true|omni_null=true|no_leak=true              : || [B.4] CONTRACT  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [A.0..A.4] Register Hub Pins, Leaf Audit & Triad Gate          | OUTER HULL       || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static Pins | [A.2] Re-Entrant Audit | [A.3] Triad Gate | [A.4] Contract      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & AUDIT HANDSHAKE (AUDIT --> CLOSING) | Z=0 BENCH ]-------------------------------------------+ || [A.0] INDEX     ||
// || | - [A.1] [VERIFY] Static Mask & Rev Pins    : OMNI_STATIC_ASSERT locks Rev 5 and 0x01|0x02|0x04 == 0x07.         | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Non-Destructive Audit   : Per-leaf macros + composite omni_registers_self_audit once 0x07.   | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Catch/Throw/Tripwire    : OMNI_TRIPWIRE & omni_reg_orch_triad_gate.                          | || [A.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
extern "C" {                                                                                                         // | || [C++] LINKAGE   ||
#endif                                                                                                               // | || [C++] END_IF    ||
// || +---[ A.1: [VERIFY] Once-Guarded ABI & 3-Leaf Mask Compile-Time Pins | Z=0 STATIC PINS ]--------------------------+ || [A.1] PINS      ||
#ifndef OMNICODE_TRACK0_BEDROCK_REGISTERS_STATIC_PINS_DONE                                                           // | || [A.1] GRD_PIN   ||
#define OMNICODE_TRACK0_BEDROCK_REGISTERS_STATIC_PINS_DONE 1                                                         // | || [A.1] SET_PIN   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_REV_A ||
    OMNI_REG_INTERFACE_REV == OMNI_U_CONST(5),                                                                       // | || [A.1] PIN_REV_B ||
    reg_orch_rev5_pin,                                                                                               // | || [A.1] PIN_REV_U ||
    "registers.h ABI revision must remain pinned to Rev 5");                                                         // | || [A.1] PIN_REV_C ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_MSK_A ||
    (OMNI_REG_BIT_TYPES | OMNI_REG_BIT_BANK | OMNI_REG_BIT_TABLE) == OMNI_REG_MASK_ALL &&                            // | || [A.1] PIN_MSK_B ||
        OMNI_REG_MASK_ALL == OMNI_U_CONST(0x07),                                                                     // | || [A.1] PIN_MSK_C ||
    reg_orch_mask_pin,                                                                                               // | || [A.1] PIN_MSK_U ||
    "Floor 3 registers leaf bits must span 0x07 cleanly");                                                           // | || [A.1] PIN_MSK_D ||
#endif /* OMNICODE_TRACK0_BEDROCK_REGISTERS_STATIC_PINS_DONE */                                                      // | || [A.1] END_PIN   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Re-Entrant Per-Leaf Self-Audit Helpers & Composite Gate | Z=0 RUNTIME PROBE ]---------------+ || [A.2] AUDIT     ||
#ifdef OMNI_REG_AUDIT_TYPES                                                                                          // | || [A.2] CLR_AT    ||
#undef OMNI_REG_AUDIT_TYPES                                                                                          // | || [A.2] UN_AT     ||
#endif                                                                                                               // | || [A.2] END_UAT   ||
#ifdef OMNICODE_TRACK0_BEDROCK_REGISTERS_TYPES_H                                                                     // | || [A.2] IF_AT     ||
#define OMNI_REG_AUDIT_TYPES() omni_reg_types_self_audit()                                                           // | || [A.2] AT_ON     ||
#else                                                                                                                // | || [A.2] EL_AT     ||
#define OMNI_REG_AUDIT_TYPES() true                                                                                  // | || [A.2] AT_OFF    ||
#endif                                                                                                               // | || [A.2] END_AT    ||
#ifdef OMNI_REG_AUDIT_BANK                                                                                           // | || [A.2] CLR_AB    ||
#undef OMNI_REG_AUDIT_BANK                                                                                           // | || [A.2] UN_AB     ||
#endif                                                                                                               // | || [A.2] END_UAB   ||
#ifdef OMNICODE_TRACK0_BEDROCK_REGISTERS_BANK_H                                                                      // | || [A.2] IF_AB     ||
#define OMNI_REG_AUDIT_BANK() omni_reg_bank_self_audit()                                                             // | || [A.2] AB_ON     ||
#else                                                                                                                // | || [A.2] EL_AB     ||
#define OMNI_REG_AUDIT_BANK() true                                                                                   // | || [A.2] AB_OFF    ||
#endif                                                                                                               // | || [A.2] END_AB    ||
#ifdef OMNI_REG_AUDIT_TABLE                                                                                          // | || [A.2] CLR_AL    ||
#undef OMNI_REG_AUDIT_TABLE                                                                                          // | || [A.2] UN_AL     ||
#endif                                                                                                               // | || [A.2] END_UAL   ||
#ifdef OMNICODE_TRACK0_BEDROCK_REGISTERS_TABLE_H                                                                     // | || [A.2] IF_AL     ||
#define OMNI_REG_AUDIT_TABLE() omni_reg_table_self_audit()                                                           // | || [A.2] AL_ON     ||
#else                                                                                                                // | || [A.2] EL_AL     ||
#define OMNI_REG_AUDIT_TABLE() true                                                                                  // | || [A.2] AL_OFF    ||
#endif                                                                                                               // | || [A.2] END_AL    ||
#ifdef OMNI_REG_AUDIT_LO                                                                                             // | || [A.2] CLR_LO    ||
#undef OMNI_REG_AUDIT_LO                                                                                             // | || [A.2] UN_LO     ||
#endif                                                                                                               // | || [A.2] END_ULO   ||
#define OMNI_REG_AUDIT_LO() (OMNI_REG_AUDIT_TYPES() && OMNI_REG_AUDIT_BANK())                                        // | || [A.2] SET_LO    ||
#ifdef OMNI_REG_AUDIT_LEAVES                                                                                         // | || [A.2] CLR_ALV   ||
#undef OMNI_REG_AUDIT_LEAVES                                                                                         // | || [A.2] UN_ALV    ||
#endif                                                                                                               // | || [A.2] END_UALV  ||
/** @brief Evaluates active Floor 3 register leaf self-audits (`types && bank && table`). */                         // | || [A.2] DOC_ALV   ||
#define OMNI_REG_AUDIT_LEAVES() (OMNI_REG_AUDIT_LO() && OMNI_REG_AUDIT_TABLE())                                      // | || [A.2] ALV_OK    ||
#ifdef OMNI_REG_AUDIT_ACTIVE                                                                                         // | || [A.2] CLR_ACV   ||
#undef OMNI_REG_AUDIT_ACTIVE                                                                                         // | || [A.2] UN_ACV    ||
#endif                                                                                                               // | || [A.2] END_UACV  ||
/** @brief Composite live coherence + active leaf self-audit probe for `registers.h`. */                             // | || [A.2] DOC_ACV   ||
#define OMNI_REG_AUDIT_ACTIVE() (OMNI_REG_MASK_OK() && OMNI_REG_AUDIT_LEAVES())                                      // | || [A.2] ACT_OK    ||
#ifdef OMNICODE_TRACK0_BEDROCK_REGISTERS_TABLE_H                                                                     // | || [A.2] IF_FULL   ||
#ifndef OMNICODE_TRACK0_BEDROCK_REGISTERS_SELF_AUDIT_DONE                                                            // | || [A.2] GRD_SA    ||
#define OMNICODE_TRACK0_BEDROCK_REGISTERS_SELF_AUDIT_DONE 1                                                          // | || [A.2] SET_SA    ||
/// @brief Verify `0x07` leaf mount and run all 3 Floor 3 leaf self-audits (`bedrock.h` hook).                       // | || [A.2] DOC_SA1   ||
/// @return True when `0x07` mounts and types/bank/table audits pass cleanly.                                        // | || [A.2] DOC_SA2   ||
OMNI_NODISCARD static inline bool omni_registers_self_audit(void) OMNI_NOEXCEPT {                                    // | || [A.2] FN_SA     ||
  return OMNI_REG_MASK_OK() &&                                                                                       // | || [A.2] SA_RET1   ||
         ((unsigned int)OMNI_REG_ACTIVE_MASK == (unsigned int)OMNI_REG_MASK_ALL) &&                                  // | || [A.2] SA_RET2   ||
         omni_reg_types_self_audit() && omni_reg_bank_self_audit() &&                                                // | || [A.2] SA_RET3   ||
         omni_reg_table_self_audit();                                                                                // | || [A.2] SA_RET4   ||
}                                                                                                                    // | || [A.2] END_SA    ||
#endif /* OMNICODE_TRACK0_BEDROCK_REGISTERS_SELF_AUDIT_DONE */                                                       // | || [A.2] END_GSA   ||
#endif /* OMNICODE_TRACK0_BEDROCK_REGISTERS_TABLE_H */                                                               // | || [A.2] END_FULL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Floor 3 Catch / Throw / Tripwire Interlocks | AUDIT --> CLOSING ]------------------------------+ || [A.3] TRIAD     ||
// ||   + - [ Signal Triad & DAR Cell (+1/0/-1/NULL) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] TRIAD    ||
// ||   : Catch: mask==0x07 (+1) | Await: partial {0,1,3} (0) | Throw: incoherent mask (-1) | Tripwire: Rev/Halt (-2)   : || [A.3] SIGNALS   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
#ifndef OMNICODE_TRACK0_BEDROCK_REGISTERS_ORCH_TRIAD_DONE                                                            // | || [A.3] TRD_GRD   ||
#define OMNICODE_TRACK0_BEDROCK_REGISTERS_ORCH_TRIAD_DONE 1                                                          // | || [A.3] TRD_SET   ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_REG_INTERFACE_REV == OMNI_U_CONST(5)) && (OMNI_REG_MASK_ALL == OMNI_U_CONST(0x07)),                        // | || [A.3] WIRE_2    ||
    reg_orchestrator_rev5_wire,                                                                                      // | || [A.3] WIRE_3    ||
    "Tripwire: Floor 3 registers.h hub must preserve Rev 5 and full 0x07 3-leaf mask"                                // | || [A.3] WIRE_4    ||
);                                                                                                                   // | || [A.3] WIRE_5    ||
/// @brief Gate staged Floor 3 bitmask cleanly via Catch / Throw / Tripwire.                                         // | || [A.3] DOC_TG1   ||
/// @return +1 (0x07 sealed), 0 (partial stage), -1 (out-of-order), or -2 (rev pin trap).                            // | || [A.3] DOC_TG2   ||
OMNI_NODISCARD static inline int omni_reg_orch_triad_gate(unsigned int mask) OMNI_NOEXCEPT {                         // | || [A.3] FN_TG     ||
  OMNI_TRIPWIRE_GATE(OMNI_REG_INTERFACE_REV == OMNI_U_CONST(5), -2);                                                 // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(!omni_registers_mask_is_coherent(mask), -1);                                                         // | || [A.3] TG_THROW  ||
  return OMNI_CATCH_OR(mask == (unsigned int)OMNI_REG_MASK_ALL, 1, 0);                                               // | || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] END_TG    ||
#endif /* OMNICODE_TRACK0_BEDROCK_REGISTERS_ORCH_TRIAD_DONE */                                                       // | || [A.3] END_TRD   ||
#ifdef OMNI_REG_ALL_MOUNTED                                                                                          // | || [A.3] CLR_ALL   ||
#undef OMNI_REG_ALL_MOUNTED                                                                                          // | || [A.3] UN_ALL    ||
#endif                                                                                                               // | || [A.3] END_UALL  ||
/** @brief True when all 3 Floor 3 leaves (`0x07`) are active cleanly. */                                            // | || [A.3] DOC_MNT   ||
#define OMNI_REG_ALL_MOUNTED() (OMNI_REG_ACTIVE_MASK == OMNI_REG_MASK_ALL)                                           // | || [A.3] DEF_MNT   ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_CL ||
}                                                                                                                    // | || [C++] END_LNK   ||
#endif                                                                                                               // | || [C++] END_CL    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] END_ASM     ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] Dual WHY & @audit_contract Handshake | Z=0 EMERGENCE ]----------------------------------------+ || [A.4] EMERGE    ||
// ||   : For Everyday Builders: Confirms each re-include keeps register rules valid until all three pieces seal 0x07.  : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Locks Rev 5, mask coherence, leaf self-audits & composite hub gate.     : || [A.4] ENGINE    ||
// ||   : @audit_contract archetype=facade_orchestrator|verify=static_asserts|validate=self_audit|static_asserts=3      : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                              : || [A.4] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & 3RD KEY | AUDIT --> CLOSING | Registers Hub Close      | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Closing Index | [C.1] Seal & T4 Switch | [C.2] [OMIT] Guard Pop | [C.3] WHY | [C.4] 3rd Key    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Form-Aware Output Map (C.0 -> C.1..C.4) | Z=0 BENCH ]----------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] Hub Identity Seal & Quad T4 Switch : OMNI_REGISTERS_HEADER_ID & dynamic OMNICODE_TRACK0_BEDROCK_REG...  | || [C.0] ITEM_1    ||
// || | - [C.2] [OMIT] Deliberately Re-Entrant EOF : No outer guard pop so stage re-includes compose cleanly.           | || [C.0] ITEM_2    ||
// || | - [C.3] Dual WHY & @closing_contract       : Readable sign-off & zero Block 1..4 leakage.                       | || [C.0] ITEM_3    ||
// || | - [C.4] Outward 3rd Key                    : Seals re-entrant Floor 3 signed tribble register hub cleanly.      | || [C.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: Header Identity Seal, Quad-State T4 Switch & Completion Flag | Z=0 PORT ]------------------------------+ || [C.1] PORT      ||
#ifndef OMNI_REGISTERS_HEADER_ID                                                                                     // | || [C.1] CHK_HID   ||
/** @brief Canonical Track 0 Floor 3 registers hub identity seal matching Block 1 @id. */                            // | || [C.1] DOC_HID   ||
#define OMNI_REGISTERS_HEADER_ID "omnicode.track0.bedrock.registers.h"                                               // | || [C.1] SEAL_ID   ||
#endif /* OMNI_REGISTERS_HEADER_ID */                                                                                // | || [C.1] END_HID   ||
#ifdef OMNI_REG_SEALED                                                                                               // | || [C.1] CHK_SL    ||
#undef OMNI_REG_SEALED                                                                                               // | || [C.1] CLR_SL    ||
#endif                                                                                                               // | || [C.1] END_USL   ||
#ifdef OMNICODE_TRACK0_BEDROCK_REGISTERS_TABLE_H                                                                     // | || [C.1] IF_TBL    ||
#ifndef OMNICODE_TRACK0_BEDROCK_REGISTERS_H                                                                          // | || [C.1] IF_GRD    ||
/** @brief Defined automatically once Leaf 2 (`registers/table.h`) completes the 0x07 stack. */                      // | || [C.1] DOC_GRD   ||
#define OMNICODE_TRACK0_BEDROCK_REGISTERS_H 1                                                                        // | || [C.1] SET_GRD   ||
#endif /* OMNICODE_TRACK0_BEDROCK_REGISTERS_H */                                                                     // | || [C.1] E_GRD     ||
/** @brief Set to `1` once `registers/table.h` completes Floor 3 (`0x07`), otherwise `0`. */                         // | || [C.1] DOC_SL1   ||
#define OMNI_REG_SEALED OMNI_U_CONST(1)                                                                              // | || [C.1] SL_ON     ||
#else                                                                                                                // | || [C.1] EL_TBL    ||
/** @brief Remains `0` during partial inclusions (`0x00, 0x01, 0x03`) ahead of `table.h`. */                         // | || [C.1] DOC_SL0   ||
#define OMNI_REG_SEALED OMNI_U_CONST(0)                                                                              // | || [C.1] SL_OFF    ||
#endif                                                                                                               // | || [C.1] END_TBL   ||
// || | - proceed  : +1:PROCEED   ( Mask 0x07 sealed: types+bank+table loaded, coherent & omni_registers_self_audit ok) | || [C.1] POS_1     ||
// || | - await    : 0:AWAIT      ( Coherent staged sub-mask {0x00, 0x01, 0x03} active ahead of next OMNI_REG_NEED_* )  | || [C.1] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Skip-order bitmask, null pointer, or OOB index trapped cleanly )                    | || [C.1] POS_3     ||
// || | - halt     : NULL:HALT    ( Static rev/208B drift or self-audit fault locks register pipeline )                 | || [C.1] POS_4     ||
// || | - batons   : bedrock/bedrock.h | readers/readers.h | readers/ | registers/{types,bank,table}.h | registers/     | || [C.1] CONSUMERS ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: [OMIT] Re-Entrant Sub-Orchestrator Keeps EOF Unwrapped | Z=0 CLOSURE ]---------------------------------+ || [C.2] REENTRANT ||
// || | Intentionally omits outer guard closure so callers may stage 0x00 -> 0x01 -> 0x03 -> 0x07 across re-inclusions. | || [C.2] NOTE      ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.3: Dual-Audience Closing WHY & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - --+ || [C.3] WHY_SEAL  ||
// ||   : For Everyday Builders: Keeps Floor 3 easy to load whole while supporting isolated per-leaf probes.            : || [C.3] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Re-entrant 3-leaf hub exposes OMNI_REG_ACTIVE_MASK & OMNI_REG_SEALED.    : || [C.3] ENGINE    ||
// ||   : @closing_contract archetype=c_header|seal_macro=true|guard_close=false|extern_c_close=false                   : || [C.3] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                  : || [C.3] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.4: OUTWARD 3RD KEY WITNESS (FROM M.7 LEVITICUS 19:36 + EXODUS 16:18) | Z=-1 SANCTUARY ] - - - - - - - --+ || [C.4] THIRD_KEY ||
// ||   : @scripture_third_key Acts 15:30 (open:WEB) [C113.21[--+0-]]                                                   : || [C.5] THIRD_REF ||
// ||   :   "So, when they were sent off, they came to Antioch. Having gathered the multitude together, they delivered  : || [C.5] THIRD_TXT ||
// ||   :    the letter."                                                                                               : || [C.5] THIRD_TX2 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// +======================================================================================================================+===================+
