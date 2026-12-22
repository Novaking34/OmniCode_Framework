// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 3B Leaf 3 Trap Frame ABI  | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 256B trap frame, CSR @-9 tag & scrub.    | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 3 frame.h brief.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/isa/frame.h                        | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.isa.frame.h                                                              | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 3B Leaf 3 (256B Trap Frame, CSR @-9 Tag, 3-ISA W^X Align & Scrub)        | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_isa_leaf_3                                                               | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-19                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-19                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Floor 3B ISA & Trap Substrate (Limb 0x0100, Leaf 3 256B Saved Trap Frame ABI)   | || [M.4] SYSTEM    ||
// || | @role          Portable 256B Trap Frame Capture/Restore, CSR @-9 Symbolic Tag, 3-ISA W^X Align & Volatile Scrub | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 3B Leaf 3, Baton 0x08 -> 0x0F)                          | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | zero_float | zero_libc | c99..c23 + c++11..23 | asm | || [M.5] PROFILE   ||
// || | @scale         O(1) stack-only 256B TrapFrame (208B RegBank + 48B header) + 8B cfg + 20B Flight Card            | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_isa_frame | asm_safe                                                | || [EXT] FORMAT    ||
// || | @width_ladder  256B Frame (208B Regs + 48B Hdr) | x86 1B/16B | AArch64 4B/16B | RV64 2B/16B | CSR @-9           | || [EXT] LADDER    ||
// || | @envelope      WX_LOCK | FRM5 0x46524D35 | CSR @-9 Symbolic Tag | Volatile Scrub | BATON=0x0F | 0x0353..0x0358  | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:isa_frame subsystems:3 class:c_header floor:3 leaf:3                    | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude/bytes, registers/bank, isa/{opcodes,syndrome,dar} | out: isa/isa.h (0x0F), Track 1/5 | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. CSR @-9 (any/irq) carries ONLY a non-zero symbolic 64b frame_tag (zero raw pointer derefs).   | || [M.6] INVAR 2   ||
// || |                3. W+X dual-bit return flags ALWAYS trip NULL:HALT (0x0354); scrub zeros all 256B via memzero.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Psalms 103:14                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "For he knoweth our frame; he remembereth that we are dust."                                                : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Numbers 4:12                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "They shall take all the vessels of ministry, with which they minister in the sanctuary, and put them       : || [Z:-1] LIGHT    ||
// ||   :    in a blue cloth, and cover them with a covering of sealskin, and shall put them on the frame."             : || [Z:-1] LIGHT+   ||
// ||   : @principle     Capture, verify, restore, and scrub 256-byte saved trap frames safely with W^X checks          : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:b2a74e74d9e65db9ecc6ef8d:73cc03837ffb2770908e570a325b596a38d6e575f13d3e53      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Saves a clean 256-byte snapshot of every CPU register whenever a trap strikes,       : || [M.8] HUMAN     ||
// ||   :     verifies the return address is safe and aligned before resuming, and wipes the snapshot clean afterward.  : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 3B Leaf 3 (0x08->0x0F, Limb 0x0100) locking the 256B     : || [M.8] ENGINE    ||
// ||   :     omnicode_trap_frame_t (208B RegBank + 48B header), CSR @-9 tag, 3-ISA W^X alignment & 0x0353..0x0358.     : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Metadata complete; handing custody cleanly to Block 2 Opening for guard, seams, axioms, clamps & 256B POD.    : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Guard, Seams, Axioms & 256B POD   | [Z:+1] OPENING || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Guard | [O.2] Seams | [O.3] Axioms | [O.4] Clamps & PODs | [O.5] WHY & Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: OPENING INDEX & CHAMBER MAP (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------------------------+ || [REQ] O.0 INDEX ||
// || | - [O.1] Include Guard : OMNICODE_TRACK0_BEDROCK_ISA_FRAME_H (idempotent freestanding C/C++/ASM lock).           | || [O.0] ITEM_1    ||
// || | - [O.2] Seams & C++   : Imports prelude/bytes, registers/bank, isa/{opcodes,syndrome,dar} + extern "C".         | || [O.0] ITEM_2    ||
// || | - [O.3] Axioms & Codes: Locks 256B POD, CSR @-9, "FRM5" magic, 3-ISA PC/SP align masks & errors 0x0353..0x0358. | || [O.0] ITEM_3    ||
// || | - [O.4] Config & PODs : Clamps 3 frame valves & defines 256B trap_frame, 8B cfg & 20B Flight Card PODs.         | || [O.0] ITEM_4    ||
// || | - [O.5/O.6] WHY/Gate  : Everyday + Systems rationale & @intake_posture handoff -> Block 3 Body.                 | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: INCLUDE GUARD & FILE PROLOGUE | Z=0 GUARD ]------------------------------------------------------------+ || [O.1] GUARD     ||
// || | DOC: WHAT - Opens idempotent header guard OMNICODE_TRACK0_BEDROCK_ISA_FRAME_H for C/C++/ASM translation units.  | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents duplicate typedef/macro collisions across multi-TU kernel, emulator & CTest builds.        | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Matched 1:1 by closing #endif on the final line of Block 5 C.5.                                     | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Idempotent Include Guard Opening ]----------------------------------------------------------------- | || [O.1.1] OPEN    ||
/** @file @brief Track 0 Floor 3B Leaf 3 256B saved trap frame, CSR @-9 tag & W^X return guard. */                   // | || [O.1.1] DOXY    ||
#ifndef OMNICODE_TRACK0_BEDROCK_ISA_FRAME_H                                                                          // | || [O.1.1] GUARD   ||
#define OMNICODE_TRACK0_BEDROCK_ISA_FRAME_H                                                                        // ==| || [O.1.1] DEFINE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: UPSTREAM SEAMS & POLYGLOT C++ EXTERN-C BRIDGE | Z=0 SEAMS ]--------------------------------------------+ || [O.2] SEAMS     ||
// || | DOC: WHAT - Imports prelude/bytes, registers/bank & isa/{opcodes,syndrome,dar} plus extern "C" bridge.          | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves strict acyclic DAG (Floor 0 -> Floor 3A -> Leaf 0..2 -> Leaf 3) with zero cycles.         | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Imports 5 upstream headers unconditionally; guards extern "C" under !__ASSEMBLER__ && __cplusplus.  | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Acyclic Upstream Includes & C++ Extern-C Linkage Opening ]----------------------------------------- | || [O.2.1] IMPORTS ||
#include "bedrock/prelude/bytes.h"                                                                                   // | || [O.2] BYTES     ||
#include "bedrock/integrity/fnv.h"                                                                                   // | || [O.2] FNV       ||
#include "bedrock/registers/bank.h"                                                                                  // | || [O.2] REGBANK   ||
#include "bedrock/isa/opcodes.h"                                                                                     // | || [O.2] OPCODES   ||
#include "bedrock/isa/syndrome.h"                                                                                    // | || [O.2] SYNDROME  ||
#include "bedrock/isa/dar.h"                                                                                         // | || [O.2] DAR       ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.2] NO_ASM    ||
#ifdef __cplusplus                                                                                                   // | || [O.2] CPP_IF    ||
extern "C" {                                                                                                         // | || [O.2] CPP_OP    ||
#endif /* __cplusplus */                                                                                             // | || [O.2] CPP_EN    ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: IMMUTABLE TRAP FRAME AXIOMS, W^X FLAGS & ERROR CODES | Z=0 AXIOMS ]------------------------------------+ || [O.3] AXIOMS    ||
// || | DOC: WHAT - Pins 256B trap frame geometry, CSR @-9 slot, "FRM5" magic, W^X flags, alignment masks & 0353..58.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Every constant used in Block 3 is hoisted here so Block 3 stays pure logic with zero magic numbers. | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 declares ASM-safe macros; O.3.2 declares hoverable enum mirrors & Section 2 probe tokens.     | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Trap Frame Constants, Magic, W^X Flags, Masks & Error Codes ]----------------------------- | || [O.3.1] CONSTS  ||
/** @brief Floor 3B Leaf 3 immutable ABI revision & CSR @-9 (any/irq) slot coordinate. */                            // | || [O.3.1] DOC_REV ||
#define OMNI_ISA_FRAME_INTERFACE_REV OMNI_U_CONST(5)                                                               // ==| || [PIN] REV=5     ||
#define OMNI_ISA_FRAME_CSR_SLOT_ABS (-9)                                                                           // ==| || [PIN] CSR=-9    ||
#define OMNI_ISA_FRAME_MAGIC OMNI_U_CONST(0x46524D35)                                                              // ==| || [PIN] FRM5      ||
/** @brief Exact ABI POD byte sizes & header offset (208B RegBank + 48B header = 256B). */                           // | || [O.3.1] DOC_SZ  ||
#define OMNI_ISA_FRAME_REGS_BYTES OMNI_U_CONST(208)                                                                  // | || [PIN] REGS_208  ||
#define OMNI_ISA_FRAME_HDR_BYTES OMNI_U_CONST(48)                                                                    // | || [PIN] HDR_48    ||
#define OMNI_ISA_FRAME_POD_BYTES OMNI_U_CONST(256)                                                                 // ==| || [PIN] FRM_256B  ||
#define OMNI_ISA_FRAME_CFG_BYTES OMNI_U_CONST(8)                                                                     // | || [PIN] CFG_8B    ||
#define OMNI_ISA_FRAME_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                            // | || [PIN] FC_20B    ||
/** @brief Architecture PC & 16-byte SP alignment bitmasks hoisted for zero-literal Block 3. */                      // | || [O.3.1] DOC_AL  ||
#define OMNI_ISA_FRAME_SP_ALIGN_BYTES OMNI_U_CONST(16)                                                               // | || [PIN] SP_16B    ||
#define OMNI_ISA_FRAME_SP_ALIGN_MASK OMNI_U_CONST(15)                                                                // | || [PIN] SP_MSK15  ||
#define OMNI_ISA_FRAME_PC_A64_ALIGN OMNI_U_CONST(4)                                                                  // | || [PIN] PC_A64_4  ||
#define OMNI_ISA_FRAME_PC_A64_MASK OMNI_U_CONST(3)                                                                   // | || [PIN] PC_M3     ||
#define OMNI_ISA_FRAME_PC_RV64_ALIGN OMNI_U_CONST(2)                                                                 // | || [PIN] PC_RV_2   ||
#define OMNI_ISA_FRAME_PC_RV64_MASK OMNI_U_CONST(1)                                                                  // | || [PIN] PC_M1     ||
/** @brief Trap frame privilege & W^X return memory flags (WRITE|EXEC = 0x0C -> NULL:HALT). */                       // | || [O.3.1] DOC_FL  ||
#define OMNI_ISA_FRAME_FLAG_PRIV_SUP OMNI_U_CONST(0x01)                                                              // | || [PIN] F_SUP     ||
#define OMNI_ISA_FRAME_FLAG_MEM_READ OMNI_U_CONST(0x02)                                                              // | || [PIN] F_RD      ||
#define OMNI_ISA_FRAME_FLAG_MEM_WRITE OMNI_U_CONST(0x04)                                                             // | || [PIN] F_WR      ||
#define OMNI_ISA_FRAME_FLAG_MEM_EXEC OMNI_U_CONST(0x08)                                                              // | || [PIN] F_EX      ||
#define OMNI_ISA_FRAME_FLAG_WX_BOTH OMNI_U_CONST(0x0C)                                                             // ==| || [PIN] F_WX_0C   ||
#define OMNI_ISA_FRAME_FLAG_SCRUBBED OMNI_U_CONST(0x80)                                                              // | || [PIN] F_SCRUB   ||
#define OMNI_ISA_FRAME_FLAG_VALID_MASK OMNI_U_CONST(0x8F)                                                            // | || [PIN] F_VALID   ||
/** @brief Leaf 3 mode lane bits (0x01 CAPTURE | 0x02 ALIGN | 0x04 SCRUB | 0x08 WX_LOCK). */                         // | || [O.3.1] DOC_MD  ||
#define OMNI_ISA_FRAME_MODE_CAPTURE OMNI_U_CONST(0x01)                                                               // | || [PIN] M_CAP     ||
#define OMNI_ISA_FRAME_MODE_ALIGN OMNI_U_CONST(0x02)                                                                 // | || [PIN] M_ALIGN   ||
#define OMNI_ISA_FRAME_MODE_SCRUB OMNI_U_CONST(0x04)                                                                 // | || [PIN] M_SCRUB   ||
#define OMNI_ISA_FRAME_MODE_WX_LOCK OMNI_U_CONST(0x08)                                                             // ==| || [PIN] WX_LOCK   ||
#define OMNI_ISA_FRAME_MODE_ALL OMNI_U_CONST(0x0F)                                                                 // ==| || [PIN] MODE_0F   ||
/** @brief Floor 3B Leaf 3 DAG bit & cumulative baton mask (0x08 -> 0x0F = all 4 leaves). */                         // | || [O.3.1] DOC_BT  ||
#define OMNI_ISA_FRAME_LEAF_BIT OMNI_U_CONST(0x08)                                                                   // | || [PIN] LEAF_08   ||
#define OMNI_ISA_FRAME_BATON_BIT OMNI_ISA_FRAME_LEAF_BIT                                                           // ==| || [PIN] BATON_08  ||
#define OMNI_ISA_FRAME_UPSTREAM_MASK OMNI_U_CONST(0x07)                                                              // | || [PIN] UP_07     ||
#define OMNI_ISA_FRAME_CUMULATIVE_MASK OMNI_U_CONST(0x0F)                                                          // ==| || [PIN] CUMUL_0F  ||
#define OMNI_ISA_FRAME_BATON_MASK OMNI_ISA_FRAME_CUMULATIVE_MASK                                                     // | || [PIN] BMASK_0F  ||
/** @brief Exact Rank-0 error codes for bedrock/isa/frame.h (0x0353..0x0358). */                                     // | || [O.3.1] DOC_EC  ||
#define OMNI_ISA_FRAME_ERR_VOID_REV OMNI_U_CONST(0x0353)                                                             // | || [ERR] 0x0353    ||
#define OMNI_ISA_FRAME_ERR_WX_LOCK OMNI_U_CONST(0x0354)                                                              // | || [ERR] 0x0354    ||
#define OMNI_ISA_FRAME_ERR_RETURN_ALIGN OMNI_U_CONST(0x0355)                                                         // | || [ERR] 0x0355    ||
#define OMNI_ISA_FRAME_ERR_CORRUPT_FRAME OMNI_U_CONST(0x0356)                                                        // | || [ERR] 0x0356    ||
#define OMNI_ISA_FRAME_ERR_CFG_CORRIDOR OMNI_U_CONST(0x0357)                                                         // | || [ERR] 0x0357    ||
#define OMNI_ISA_FRAME_ERR_AWAIT_HOLD OMNI_U_CONST(0x0358)                                                           // | || [ERR] 0x0358    ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors & Section 2 Fault-Probe Tokens (!__ASSEMBLER__) ]-------------------------- | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirroring immutable Floor 3B Leaf 3 axioms for IDE tooling. */                             // | || [O.3.2] DOC_AX  ||
enum omnicode_isa_frame_axioms {                                                                                     // | || [O.3.2] EN_AX   ||
  OMNI_ISA_FRAME_AXIOM_REV = 5,         /**< Immutable Rev 5 Leaf 3 ABI version pin. */                              // | || [AX] REV=5      ||
  OMNI_ISA_FRAME_AXIOM_CSR = -9,        /**< Immutable CSR @-9 any/irq trap-frame tag slot. */                       // | || [AX] CSR=-9     ||
  OMNI_ISA_FRAME_AXIOM_POD_B = 256,     /**< Fixed 256B omnicode_trap_frame_t POD size. */                           // | || [AX] POD=256    ||
  OMNI_ISA_FRAME_AXIOM_REGS_B = 208,    /**< Fixed 208B embedded omnicode_regbank_t @ offset 0. */                   // | || [AX] REGS=208   ||
  OMNI_ISA_FRAME_AXIOM_HDR_B = 48,      /**< Fixed 48B saved frame header @ offset 208. */                           // | || [AX] HDR=48     ||
  OMNI_ISA_FRAME_AXIOM_CFG_B = 8,       /**< Fixed 8B Leaf 3 policy POD size. */                                     // | || [AX] CFG=8      ||
  OMNI_ISA_FRAME_AXIOM_FC_B = 20,       /**< Fixed 20B Leaf 3 Flight Card size. */                                   // | || [AX] FC=20      ||
  OMNI_ISA_FRAME_AXIOM_BATON = 0x0F     /**< Cumulative Floor 3B baton (0x0F = all 4 leaves). */                     // | || [AX] BATON=0X0F ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Fault-probe tokens for Section 2 never-fail tests (0x0353..0x0358). */                                    // | || [O.3.2] DOC_FP  ||
#define OMNI_ISA_FRAME_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                   // | || [PIN] VOID_16   ||
#define OMNI_ISA_FRAME_VOID_REV0 ((uint16_t)OMNI_U_CONST(0))                                                         // | || [PIN] VOID_0    ||
#define OMNI_ISA_FRAME_POISON_NO_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                  // | || [PIN] NO_LK     ||
#define OMNI_ISA_FRAME_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                   // | || [PIN] NRW_0B    ||
#define OMNI_ISA_FRAME_PROBE_PC_OK ((uint64_t)0x0000000000401004ULL)                                                 // | || [PIN] PC_OK     ||
#define OMNI_ISA_FRAME_PROBE_PC_BAD2 ((uint64_t)0x0000000000401002ULL)                                               // | || [PIN] PC_BAD2   ||
#define OMNI_ISA_FRAME_PROBE_SP_OK ((uint64_t)0x00007FFFFFFFE010ULL)                                                 // | || [PIN] SP_OK     ||
#define OMNI_ISA_FRAME_PROBE_SP_BAD ((uint64_t)0x00007FFFFFFFE008ULL)                                                // | || [PIN] SP_BAD    ||
#define OMNI_ISA_FRAME_PROBE_FAULT ((uint64_t)0x000000000000DEADULL)                                                 // | || [PIN] FLT_AD    ||
#define OMNI_ISA_FRAME_PROBE_TAG ((uint64_t)0x0000000046524D35ULL)                                                   // | || [PIN] TAG_OK    ||
#define OMNI_ISA_FRAME_PROBE_RX ((uint8_t)OMNI_U_CONST(0x0A))                                                        // | || [PIN] FLG_RX    ||
#define OMNI_ISA_FRAME_PROBE_WX ((uint8_t)OMNI_ISA_FRAME_FLAG_WX_BOTH)                                               // | || [PIN] FLG_WX    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Clamps & Fixed 256B/8B/20B Trap Frame PODs | Z=0 FALLBACK ]-------------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 3 Leaf 3 valves & defines 256B/8B/20B zero-pad PODs.            | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps mode_mask, CSR @-9 slot & scrub_on_clear bound to bedrock_config.toml with zero drift.        | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps valves; O.4.3 defines provenance, status & fixed-width PODs.      | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 3 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_ISA_FRAME_HAS_GEN_CONFIG 1                                                                              // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_ISA_FRAME_HAS_GEN_CONFIG                                                                                // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_ISA_FRAME_HAS_GEN_CONFIG 0                                                                              // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#if !defined(OMNI_ISA_FRAME_DEF_MODE_MASK) && defined(OMNI_ISA_FRAME_DEF_MODE_HEX)                                   // | || [O.4.1] BR_HEX  ||
#define OMNI_ISA_FRAME_DEF_MODE_MASK OMNI_ISA_FRAME_DEF_MODE_HEX                                                     // | || [O.4.1] SET_BHX ||
#endif                                                                                                               // | || [O.4.1] END_BHX ||
#if (OMNI_ISA_FRAME_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                         // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_ISA_FRAME_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_ISA_FRAME_DEF_MODE_MASK) || defined(OMNI_ISA_FRAME_CSR_SLOT)                                      // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or CSR_SLOT override was set. */                         // | || [O.4.1] DOC_IN2 ||
#define OMNI_ISA_FRAME_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_ISA_FRAME_SCRUB_ON_CLEAR) || (OMNI_ISA_DAR_CFG_INJECTED > 0)                                      // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D SCRUB_ON_CLEAR or Leaf 2 override was set. */                          // | || [O.4.1] DOC_IN3 ||
#define OMNI_ISA_FRAME_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 fallback defaults apply. */                            // | || [O.4.1] DOC_IN0 ||
#define OMNI_ISA_FRAME_CFG_INJECTED 0                                                                                // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Frame Policy Valves & Immutable O.3 Axiom Clamps ]------------------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_ISA_FRAME_DEF_MODE_MASK                                                                                 // | || [O.4.2] IF_MOD  ||
#define OMNI_ISA_FRAME_DEF_MODE_MASK OMNI_ISA_FRAME_MODE_ALL                                                         // | || [DFLT] MOD=0X0F ||
#endif                                                                                                               // | || [O.4.2] END_MOD ||
#ifndef OMNI_ISA_FRAME_CSR_SLOT                                                                                      // | || [O.4.2] IF_CSR  ||
#define OMNI_ISA_FRAME_CSR_SLOT OMNI_ISA_FRAME_CSR_SLOT_ABS                                                          // | || [DFLT] CSR=-9   ||
#endif                                                                                                               // | || [O.4.2] END_CSR ||
#ifndef OMNI_ISA_FRAME_SCRUB_ON_CLEAR                                                                                // | || [O.4.2] IF_SCR  ||
#define OMNI_ISA_FRAME_SCRUB_ON_CLEAR OMNI_U_CONST(1)                                                                // | || [DFLT] SCR=1    ||
#endif                                                                                                               // | || [O.4.2] END_SCR ||
#if (OMNI_ISA_FRAME_DEF_MODE_MASK > OMNI_ISA_FRAME_MODE_ALL)                                                         // | || [O.4.2] CLM_MHI ||
#error "O.4 OMNI_ISA_FRAME_DEF_MODE_MASK breached O.3 4-bit ceiling (0x0F)"                                          // | || [O.4.2] ERR_MHI ||
#endif                                                                                                               // | || [O.4.2] END_CMH ||
#if ((OMNI_ISA_FRAME_DEF_MODE_MASK & OMNI_ISA_FRAME_MODE_WX_LOCK) == 0U)                                             // | || [O.4.2] CLM_MLK ||
#error "O.4 OMNI_ISA_FRAME_DEF_MODE_MASK disarmed mandatory bit 3 WX_LOCK (0x08)"                                    // | || [O.4.2] ERR_MLK ||
#endif                                                                                                               // | || [O.4.2] END_CML ||
#if (OMNI_ISA_FRAME_CSR_SLOT != OMNI_ISA_FRAME_CSR_SLOT_ABS)                                                         // | || [O.4.2] CLM_CSR ||
#error "O.4 OMNI_ISA_FRAME_CSR_SLOT must remain pinned to CSR @-9 (any/irq)"                                         // | || [O.4.2] ERR_CSR ||
#endif                                                                                                               // | || [O.4.2] END_CCS ||
#if (OMNI_ISA_FRAME_SCRUB_ON_CLEAR != 1U)                                                                            // | || [O.4.2] CLM_SCR ||
#error "O.4 OMNI_ISA_FRAME_SCRUB_ON_CLEAR must remain armed (1)"                                                     // | || [O.4.2] ERR_SCR ||
#endif                                                                                                               // | || [O.4.2] END_CSC ||
// || | ---[ O.4.3: Twin-Rail Enums & Portable Zero-Pad 256B/8B/20B Trap Frame PODs ]---------------------------------- | || [O.4.3] PODS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Orthogonal 2-bit provenance bitmask (FALLBACK=0, CONFIG=1, DATA=2, CONFIG_DATA=3). */                     // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_isa_frame_source OMNI_ENUM_U32 {                                                               // | || [O.4.3] EN_SRC  ||
  OMNI_ISA_FRAME_SRC_FALLBACK = 0,    /**< Pure O.4.2 survival fallback (0:AWAIT). */                                // | || [O.4.3] SRC_FLB ||
  OMNI_ISA_FRAME_SRC_CONFIG = 1,      /**< Config bit: header/-D or config/ (0:AWAIT). */                            // | || [O.4.3] SRC_CFG ||
  OMNI_ISA_FRAME_SRC_DATA = 2,        /**< Data bit: caller or data/abi/ payload. */                                 // | || [O.4.3] SRC_DAT ||
  OMNI_ISA_FRAME_SRC_CONFIG_DATA = 3  /**< Combined CONFIG|DATA overlay (0:AWAIT). */                                // | || [O.4.3] SRC_CFD ||
} omnicode_isa_frame_source_t;                                                                                       // | || [O.4.3] END_SRC ||
/** @brief Quad-state -SI control status for Floor 3B Leaf 3 isa/frame (+1/0/-1/-2). */                              // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_isa_frame_status {                                                                             // | || [O.4.3] EN_ST   ||
  OMNI_ISA_FRAME_PROCEED = 1,   /**< +1:PROCEED: 256B trap frame, W^X & CSR @-9 verified. */                         // | || [+1] PROCEED    ||
  OMNI_ISA_FRAME_AWAIT = 0,     /**< 0:AWAIT: fallback/config hold or narrow mode (0358). */                         // | || [0] AWAIT       ||
  OMNI_ISA_FRAME_ROLLBACK = -1, /**< -1:ROLLBACK: return align, corrupt frame or cfg (0355..57). */                  // | || [-1] ROLLBACK   ||
  OMNI_ISA_FRAME_HALT = -2      /**< NULL:HALT (-2): W+X return violation or void rev (0353..54). */                 // | || [NULL] HALT     ||
} omnicode_isa_frame_status_t;                                                                                       // | || [O.4.3] END_ST  ||
/** @brief Quad-state CPI- perceptual clarity rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                   // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_isa_frame_cpi_signal {                                                                         // | || [O.4.3] EN_CPI  ||
  OMNI_ISA_FRAME_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed Leaf 3 trap-frame ground. */                            // | || [+1] CPI_CLEAR  ||
  OMNI_ISA_FRAME_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on config or narrow mode. */                           // | || [0] CPI_CATCH   ||
  OMNI_ISA_FRAME_CPI_THROW = -1, /**< -1:THROW: Kinetic throw on alignment or frame corruption. */                   // | || [-1] CPI_THROW  ||
  OMNI_ISA_FRAME_CPI_TRIP = -2   /**< NULL:TRIP (-2): Fail-closed breaker on W+X or void rev. */                     // | || [NULL] CPI_TRIP ||
} omnicode_isa_frame_cpi_signal_t;                                                                                   // | || [O.4.3] END_CPI ||
/** @brief Portable 256B saved trap frame POD (208B RegBank + 48B header, 8B align, 0 pad). */                       // | || [O.4.3] DOC_FRM ||
typedef struct omnicode_trap_frame {                                                                                 // | || [O.4.3] STR_FRM ||
  omnicode_regbank_t regs; /**< Saved Floor 3A 27-slot RegBank snapshot (bytes 0..207). */                           // | || [POD] FRM_REGS  ||
  uint64_t saved_pc;       /**< Architecture-aligned return instruction pointer (bytes 208..215). */                 // | || [POD] FRM_PC    ||
  uint64_t saved_sp;       /**< 16-byte-aligned return stack pointer (bytes 216..223). */                            // | || [POD] FRM_SP    ||
  uint64_t fault_addr;     /**< Faulting addr or zero if non-memory trap (bytes 224..231). */                        // | || [POD] FRM_FLT   ||
  uint64_t syndrome_word;  /**< Validated 64-bit CSR @-4 TrapSyndrome word (bytes 232..239). */                      // | || [POD] FRM_SYN   ||
  uint64_t frame_tag;      /**< Symbolic non-zero ID latched in CSR @-9 (zero raw ptr, 240..247). */                 // | || [POD] FRM_TAG   ||
  uint32_t frame_magic;    /**< ASCII magic "FRM5" = 0x46524D35 (bytes 248..251). */                                 // | || [POD] FRM_MAG   ||
  uint16_t hw_vector;      /**< Hardware trap/IRQ vector index mirrored from syndrome (252..253). */                 // | || [POD] FRM_VEC   ||
  uint8_t arch_id;         /**< Canonical architecture ID (x86_64/aarch64/riscv64, byte 254). */                     // | || [POD] FRM_ARC   ||
  uint8_t priv_flags;      /**< Privilege & W^X return page flags (W|X=0x0C -> HALT, byte 255). */                   // | || [POD] FRM_PRV   ||
} omnicode_trap_frame_t;                                                                                           // ==| || [POD] END_FRM   ||
/** @brief Stack-only 8B POD Leaf 3 isa/frame policy card (2B align, 0 pad, #[repr(C)] ready). */                    // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_isa_frame_cfg {                                                                              // | || [O.4.3] STR_CFG ||
  uint16_t interface_rev; /**< Interface revision pinned at Rev 5 (bytes 0..1). */                                   // | || [POD] CFG_REV   ||
  int8_t csr_slot;        /**< Symbolic CSR slot pinned at -9 any/irq (byte 2). */                                   // | || [POD] CFG_CSR   ||
  uint8_t mode_mask;      /**< Active 4-bit Leaf 3 lane mask; bit 3 WX_LOCK mandatory (byte 3). */                   // | || [POD] CFG_MOD   ||
  uint8_t scrub_on_clear; /**< Mandatory volatile 256B scrub on clear = 1 (byte 4). */                               // | || [POD] CFG_SCR   ||
  uint8_t enforce_wx;     /**< Mandatory W^X dual-bit rejection = 1 (byte 5). */                                     // | || [POD] CFG_WX    ||
  uint8_t reserved[2];    /**< Explicit zero-initialized ABI padding (bytes 6..7). */                                // | || [POD] CFG_PAD   ||
} omnicode_isa_frame_cfg_t;                                                                                        // ==| || [POD] END_CFG   ||
/** @brief Stack-only 20B POD Block 5 Leaf 3 Flight Card (4B align, 0 pad). */                                       // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_isa_frame_flight_card {                                                                      // | || [O.4.3] STR_FC  ||
  uint32_t interface_rev;  /**< Leaf 3 interface revision (5, bytes 0..3). */                                        // | || [POD] FC_REV    ||
  int8_t csr_slot;         /**< Resolved CSR slot (-9, byte 4). */                                                   // | || [POD] FC_CSR    ||
  uint8_t scrub_on_clear;  /**< Resolved volatile scrub switch (1, byte 5). */                                       // | || [POD] FC_SCR    ||
  uint16_t last_err;       /**< Exact Rank-0 error (0 on +1:PROCEED, else 0x0353..0x0358, 6..7). */                  // | || [POD] FC_ERR    ||
  uint8_t mode_mask;       /**< Resolved 4-bit mode mask (0x08..0x0F, byte 8). */                                    // | || [POD] FC_MOD    ||
  uint8_t upstream_mask;   /**< Upstream Floor 3B baton mask (0x07, byte 9). */                                      // | || [POD] FC_UPM    ||
  uint8_t source;          /**< Resolved provenance tag omnicode_isa_frame_source_t (byte 10). */                    // | || [POD] FC_SRC    ||
  uint8_t commit_ok;       /**< 1 on pass_on/rest; 0 on refused ROLLBACK/HALT (byte 11). */                          // | || [POD] FC_CMT    ||
  int8_t sec1_verify;      /**< Block 4 A.1 Always Pass verdict (+1/0/-1/-2, byte 12). */                            // | || [POD] FC_S1     ||
  int8_t sec2_validate;    /**< Block 4 A.2 Never Fail verdict (+1/0/-1/-2, byte 13). */                             // | || [POD] FC_S2     ||
  int8_t sec3_triad;       /**< Block 4 A.3 Live Triad verdict (+1/0/-1/-2, byte 14). */                             // | || [POD] FC_S3     ||
  int8_t sec4_emerge;      /**< Block 4 A.4 1-Layer-Up Emergence verdict (+1/0/-1/-2, byte 15). */                   // | || [POD] FC_S4     ||
  int8_t macro_cpi;        /**< Macro CPI- clarity rail (+1/0/-1/-2, byte 16). */                                    // | || [POD] FC_MAC    ||
  int8_t micro_si;         /**< Micro -SI control rail (+1/0/-1/-2, byte 17). */                                     // | || [POD] FC_MIC    ||
  int8_t final_t4;         /**< Meet(CPI-, -SI) final verdict (+1/0/-1/-2, byte 18). */                              // | || [POD] FC_FIN    ||
  uint8_t baton_mask;      /**< Committed cumulative baton (0x0F or 0x00, byte 19). */                               // | || [POD] FC_BTN    ||
} omnicode_isa_frame_flight_card_t;                                                                                // ==| || [POD] END_FC    ||
/** @brief Active Leaf 3 policy initializer reflecting O.4.1/O.4.2 config valves. */                                 // | || [O.4.3] DOC_DC  ||
#define OMNI_IF_R ((uint16_t)OMNI_ISA_FRAME_INTERFACE_REV)                                                           // | || [O.4.3] IF_R    ||
#define OMNI_IF_C ((int8_t)OMNI_ISA_FRAME_CSR_SLOT)                                                                  // | || [O.4.3] IF_C    ||
#define OMNI_IF_M ((uint8_t)OMNI_ISA_FRAME_DEF_MODE_MASK)                                                            // | || [O.4.3] IF_M    ||
#define OMNI_IF_S ((uint8_t)OMNI_ISA_FRAME_SCRUB_ON_CLEAR)                                                           // | || [O.4.3] IF_S    ||
#define OMNI_IF_FC ((int8_t)OMNI_ISA_FRAME_CSR_SLOT_ABS)                                                             // | || [O.4.3] IF_FC   ||
#define OMNI_IF_FM ((uint8_t)OMNI_ISA_FRAME_MODE_ALL)                                                                // | || [O.4.3] IF_FM   ||
#define OMNI_ISA_FRAME_DEFAULT_CFG {OMNI_IF_R, OMNI_IF_C, OMNI_IF_M, OMNI_IF_S, 1U, {0U, 0U}}                        // | || [O.4.3] DEF_CFG ||
/** @brief Pure un-overridden Leaf 3 survival fallback initializer (0x0F, CSR @-9, scrub=1). */                      // | || [O.4.3] DOC_FC  ||
#define OMNI_ISA_FRAME_FALLBACK_CFG {OMNI_IF_R, OMNI_IF_FC, OMNI_IF_FM, 1U, 1U, {0U, 0U}}                            // | || [O.4.3] FLB_CFG ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & O.6: Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - + || [O.5/O.6] Z=-1  ||
// ||   : For Everyday Builders: Sets fixed 256-byte frame rules, strict return-address checks, and automatic wiping    : || [O.5] HUMAN     ||
// ||   :   so no trap handler can return to writable code or leave old secrets sitting in memory.                      : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pins 208B+48B=256B omnicode_trap_frame_t, CSR @-9 symbolic tag, 3-ISA   : || [O.5] ENGINE    ||
// ||   :   PC/SP alignment & W+X lock (0x0354) ahead of Block 3 capture/validate/restore/scrub routines.               : || [O.5] ENGINE+   ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | 256B Trap Frame, W^X & Scrub Engine       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Init, Scrub & W^X Align | [B.2] Capture & Restore | [B.3] Policy | [B.4] WHY    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Subsystem Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4) | Z=0 NAVIGATION ]--------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Init/Scrub/Align : Zero-init, volatile 256B memzero scrub & 3-ISA PC/SP + W^X return gate.   | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> Capture/Restore  : Atomic RegBank snapshot + CSR @-4/@-9 latch, validator & clean restore.   | || [B.0] COG_2     ||
// || | - [B.3] {Circle}   Policy & TwinRail: Default/fallback cfg, Null-Sink-Dominant resolver & CPI-<->-SI bridges.   | || [B.0] COG_3     ||
// || | - [B.4] {Circle}   Dual WHY/Contract: Yields Floor 3B Leaf 3 engine cleanly to Block 4 4x4 proof bench.         | || [B.0] COG_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] Trap Frame Init, Volatile 256B Scrub & 3-ISA W^X Alignment Gate | Z=0 FRAME_GUARD ]-----------+ || [B.1] GUARD     ||
// || | DOC: WHAT - Initializes & volatile-scrubs 256B frames and validates 3-ISA PC/SP alignment + W^X return flags.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures zero residue survives frame release and W+X return targets trip NULL:HALT immediately.      | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 scrubs via omni_memzero_fixed; B.1.2 checks W+X (0x0354) and 3-ISA PC/SP alignment (0x0355).  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Volatile 256B Frame Scrub & Clean Magic Initialization ]------------------------------------------- | || [B.1.1] SCRUB   ||
/** @brief Volatile-zero all 256 bytes of a saved trap frame via Floor 0 omni_memzero_fixed. */                      // | || [B.1.1] DOC_SCR ||
static inline void omni_isa_frame_scrub(omnicode_trap_frame_t *frame) OMNI_NOEXCEPT {                                // | || [B.1.1] FN_SCR  ||
  if (frame == OMNI_NULL) { return; }                                                                                // | || [B.1.1] SCR_NL  ||
  omni_memzero_fixed((void *)frame, sizeof(*frame));                                                                 // | || [B.1.1] SCR_ZM  ||
}                                                                                                                    // | || [B.1.1] END_SCR ||
/** @brief Zero-initialize a 256B saved trap frame and stamp FRM5 magic + SCRUBBED flag. */                          // | || [B.1.1] DOC_INI ||
static inline void omni_isa_frame_init(omnicode_trap_frame_t *frame) OMNI_NOEXCEPT {                                 // | || [B.1.1] FN_INI  ||
  if (frame == OMNI_NULL) { return; }                                                                                // | || [B.1.1] INI_NL  ||
  omni_isa_frame_scrub(frame);                                                                                       // | || [B.1.1] INI_ZM  ||
  frame->frame_magic = (uint32_t)OMNI_ISA_FRAME_MAGIC;                                                               // | || [B.1.1] INI_MG  ||
  frame->priv_flags = (uint8_t)OMNI_ISA_FRAME_FLAG_SCRUBBED;                                                         // | || [B.1.1] INI_FL  ||
}                                                                                                                    // | || [B.1.1] END_INI ||
// || | ---[ B.1.2: 3-ISA Return PC/SP Alignment & W^X Dual-Bit Return Verifier ]-------------------------------------- | || [B.1.2] ALIGN   ||
/** @brief Verify W^X return flags (W|X -> HALT 0x0354) & 3-ISA PC/16B-SP alignment (0x0355). */                     // | || [B.1.2] DOC_AL  ||
OMNI_NODISCARD static inline enum omnicode_isa_frame_status omni_isa_frame_check_return_align(                       // | || [B.1.2] FN_AL1  ||
    uint8_t arch_id, uint64_t saved_pc, uint64_t saved_sp, uint8_t priv_flags,                                       // | || [B.1.2] FN_AL2  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.2] FN_AL3  ||
  const uint8_t wx_mask = (uint8_t)OMNI_ISA_FRAME_FLAG_WX_BOTH;                                                      // | || [B.1.2] AL_WX   ||
  const uint8_t inv_mask = (uint8_t)(~(uint32_t)OMNI_ISA_FRAME_FLAG_VALID_MASK);                                     // | || [B.1.2] AL_INV  ||
  if ((priv_flags & wx_mask) == wx_mask) {                                                                           // | || [B.1.2] AL_WXC  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_FRAME_ERR_WX_LOCK; }                                   // | || [B.1.2] AL_WXE  ||
    return OMNI_ISA_FRAME_HALT;                                                                                      // | || [B.1.2] AL_WXH  ||
  }                                                                                                                  // | || [B.1.2] AL_EWX  ||
  if (!omni_isa_arch_is_supported(arch_id) || ((priv_flags & inv_mask) != 0U)                                        // | || [B.1.2] AL_B1   ||
      || (saved_pc == 0ULL) || (saved_sp == 0ULL)                                                                    // | || [B.1.2] AL_B2   ||
      || !omni_is_aligned_u64(saved_sp, (uint64_t)OMNI_ISA_FRAME_SP_ALIGN_BYTES)) {                                  // | || [B.1.2] AL_B3   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_FRAME_ERR_RETURN_ALIGN; }                              // | || [B.1.2] AL_BE   ||
    return OMNI_ISA_FRAME_ROLLBACK;                                                                                  // | || [B.1.2] AL_BR   ||
  }                                                                                                                  // | || [B.1.2] AL_EB   ||
  if ((arch_id == (uint8_t)OMNI_ARCH_AARCH64)                                                                        // | || [B.1.2] AL_A64A ||
      && !omni_is_aligned_u64(saved_pc, (uint64_t)OMNI_ISA_FRAME_PC_A64_ALIGN)) {                                    // | || [B.1.2] AL_A64B ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_FRAME_ERR_RETURN_ALIGN; }                              // | || [B.1.2] AL_A64E ||
    return OMNI_ISA_FRAME_ROLLBACK;                                                                                  // | || [B.1.2] AL_A64R ||
  }                                                                                                                  // | || [B.1.2] AL_EA64 ||
  if ((arch_id == (uint8_t)OMNI_ARCH_RISCV64)                                                                        // | || [B.1.2] AL_RV1  ||
      && !omni_is_aligned_u64(saved_pc, (uint64_t)OMNI_ISA_FRAME_PC_RV64_ALIGN)) {                                   // | || [B.1.2] AL_RV2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_FRAME_ERR_RETURN_ALIGN; }                              // | || [B.1.2] AL_RVE  ||
    return OMNI_ISA_FRAME_ROLLBACK;                                                                                  // | || [B.1.2] AL_RVR  ||
  }                                                                                                                  // | || [B.1.2] AL_ERV  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.2] AL_E0   ||
  return OMNI_ISA_FRAME_PROCEED;                                                                                   // ==| || [B.1.2] AL_OK   ||
}                                                                                                                    // | || [B.1.2] END_AL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Saved Trap Frame Capture, CSR @-9 Latch, Validation & Restore | Z=0 CAPTURE ]---------------+ || [B.2] CAPTURE   ||
// || | DOC: WHAT - Captures RegBank into 256B POD, latches @-4/@-9 tags, validates integrity & restores RegBank.       | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Zero raw physical pointer derefs: CSR @-9 stores only a symbolic tag & guest priv is rejected.      | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 captures & latches; B.2.2 validates 256B frame & restores RegBank atomically on PROCEED.      | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Atomic 256B Trap Frame Capture & CSR @-4 / @-9 Supervisor Latch ]---------------------------------- | || [B.2.1] CAPTURE ||
/** @brief Capture 208B RegBank + syndrome into 256B POD & optionally latch live @-4/@-9 CSRs. */                    // | || [B.2.1] DOC_CP  ||
OMNI_NODISCARD static inline enum omnicode_isa_frame_status omni_isa_frame_capture(                                  // | || [B.2.1] FN_CP1  ||
    const omnicode_regbank_t *src_bank, omnicode_regbank_t *live_bank,                                               // | || [B.2.1] FN_CP2  ||
    const omnicode_trap_syndrome_t *syn, uint64_t saved_pc, uint64_t saved_sp,                                       // | || [B.2.1] FN_CP3  ||
    uint64_t fault_addr, uint64_t frame_tag, uint8_t arch_id, uint8_t priv_flags,                                    // | || [B.2.1] FN_CP4  ||
    uint8_t caller_priv, omnicode_trap_frame_t *OMNI_RESTRICT out_frame,                                             // | || [B.2.1] FN_CP5  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_CP6  ||
  omnicode_trap_frame_t tmp;                                                                                         // | || [B.2.1] CP_TMP  ||
  omnicode_trap_syndrome_t unp = {0ULL, 0U, 0U, 0U, 0U, 0U};                                                         // | || [B.2.1] CP_UNP  ||
  uint16_t aerr = 0U;                                                                                                // | || [B.2.1] CP_AER  ||
  uint16_t uerr = 0U;                                                                                                // | || [B.2.1] CP_UER  ||
  enum omnicode_isa_frame_status ast;                                                                                // | || [B.2.1] CP_AST  ||
  if ((src_bank == OMNI_NULL) || (syn == OMNI_NULL) || (out_frame == OMNI_NULL)) {                                   // | || [B.2.1] CP_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_FRAME_ERR_CFG_CORRIDOR; }                              // | || [B.2.1] CP_NE   ||
    return OMNI_ISA_FRAME_ROLLBACK;                                                                                  // | || [B.2.1] CP_NR   ||
  }                                                                                                                  // | || [B.2.1] CP_EN   ||
  ast = omni_isa_frame_check_return_align(arch_id, saved_pc, saved_sp, priv_flags, &aerr);                           // | || [B.2.1] CP_AL   ||
  if (ast != OMNI_ISA_FRAME_PROCEED) {                                                                               // | || [B.2.1] CP_ALB  ||
    if (out_err != OMNI_NULL) { *out_err = aerr; }                                                                   // | || [B.2.1] CP_ALE  ||
    return ast;                                                                                                      // | || [B.2.1] CP_ALR  ||
  }                                                                                                                  // | || [B.2.1] CP_EAL  ||
  if ((frame_tag == 0ULL)                                                                                            // | || [B.2.1] CP_UP1  ||
      || (omni_isa_syndrome_unpack(syn->raw_word, &unp, &uerr) != OMNI_ISA_SYNDROME_PROCEED)) {                      // | || [B.2.1] CP_UP2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_FRAME_ERR_CORRUPT_FRAME; }                             // | || [B.2.1] CP_UPE  ||
    return OMNI_ISA_FRAME_ROLLBACK;                                                                                  // | || [B.2.1] CP_UPR  ||
  }                                                                                                                  // | || [B.2.1] CP_EUP  ||
  if (live_bank != OMNI_NULL) {                                                                                      // | || [B.2.1] CP_LV   ||
    const omnicode_reg_bank_cfg_t bcfg = omni_reg_bank_fallback_cfg();                                               // | || [B.2.1] CP_BCF  ||
    if ((omni_isa_syndrome_latch_regbank(live_bank, &unp, caller_priv, &uerr)                                        // | || [B.2.1] CP_L4A  ||
         != OMNI_ISA_SYNDROME_PROCEED)                                                                               // | || [B.2.1] CP_L4B  ||
        || (omni_regbank_write_checked(live_bank, (int8_t)OMNI_ISA_FRAME_CSR_SLOT_ABS,                               // | || [B.2.1] CP_L9A  ||
                                       frame_tag, caller_priv, &bcfg) != OMNI_REG_BANK_PROCEED)) {                   // | || [B.2.1] CP_L9B  ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_FRAME_ERR_CORRUPT_FRAME; }                           // | || [B.2.1] CP_LE   ||
      return OMNI_ISA_FRAME_ROLLBACK;                                                                                // | || [B.2.1] CP_LR   ||
    }                                                                                                                // | || [B.2.1] CP_EL9  ||
  }                                                                                                                  // | || [B.2.1] CP_ELV  ||
  omni_isa_frame_scrub(&tmp);                                                                                        // | || [B.2.1] CP_ZM   ||
  tmp.regs = *src_bank;                                                                                              // | || [B.2.1] CP_WRG  ||
  tmp.saved_pc = saved_pc;                                                                                           // | || [B.2.1] CP_WPC  ||
  tmp.saved_sp = saved_sp;                                                                                           // | || [B.2.1] CP_WSP  ||
  tmp.fault_addr = fault_addr;                                                                                       // | || [B.2.1] CP_WFA  ||
  tmp.syndrome_word = unp.raw_word;                                                                                  // | || [B.2.1] CP_WSN  ||
  tmp.frame_tag = frame_tag;                                                                                         // | || [B.2.1] CP_WTG  ||
  tmp.frame_magic = (uint32_t)OMNI_ISA_FRAME_MAGIC;                                                                  // | || [B.2.1] CP_WMG  ||
  tmp.hw_vector = unp.hw_vector;                                                                                     // | || [B.2.1] CP_WHV  ||
  tmp.arch_id = arch_id;                                                                                             // | || [B.2.1] CP_WAR  ||
  tmp.priv_flags = priv_flags;                                                                                       // | || [B.2.1] CP_WPF  ||
  *out_frame = tmp;                                                                                                  // | || [B.2.1] CP_OUT  ||
  omni_isa_frame_scrub(&tmp);                                                                                        // | || [B.2.1] CP_CLN  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] CP_E0   ||
  return OMNI_ISA_FRAME_PROCEED;                                                                                   // ==| || [B.2.1] CP_OK   ||
}                                                                                                                    // | || [B.2.1] END_CP  ||
// || | ---[ B.2.2: 256B Saved Frame Integrity Validator & Safe RegBank Restore ]-------------------------------------- | || [B.2.2] RESTORE ||
/** @brief Validate 256B saved trap frame magic, syndrome, tag, W^X flags & 3-ISA alignment. */                      // | || [B.2.2] DOC_VF  ||
OMNI_NODISCARD static inline enum omnicode_isa_frame_status omni_isa_frame_validate(                                 // | || [B.2.2] FN_VF1  ||
    const omnicode_trap_frame_t *frame, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                             // | || [B.2.2] FN_VF2  ||
  omnicode_trap_syndrome_t unp = {0ULL, 0U, 0U, 0U, 0U, 0U};                                                         // | || [B.2.2] VF_UNP  ||
  uint16_t err = 0U;                                                                                                 // | || [B.2.2] VF_ER   ||
  enum omnicode_isa_frame_status ast;                                                                                // | || [B.2.2] VF_AST  ||
  if (frame == OMNI_NULL) {                                                                                          // | || [B.2.2] VF_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_FRAME_ERR_CFG_CORRIDOR; }                              // | || [B.2.2] VF_NE   ||
    return OMNI_ISA_FRAME_ROLLBACK;                                                                                  // | || [B.2.2] VF_NR   ||
  }                                                                                                                  // | || [B.2.2] VF_EN   ||
  ast = omni_isa_frame_check_return_align(                                                                           // | || [B.2.2] VF_AL1  ||
      frame->arch_id, frame->saved_pc, frame->saved_sp, frame->priv_flags, &err);                                    // | || [B.2.2] VF_AL2  ||
  if (ast == OMNI_ISA_FRAME_HALT) {                                                                                  // | || [B.2.2] VF_HL   ||
    if (out_err != OMNI_NULL) { *out_err = err; }                                                                    // | || [B.2.2] VF_HE   ||
    return OMNI_ISA_FRAME_HALT;                                                                                      // | || [B.2.2] VF_HR   ||
  }                                                                                                                  // | || [B.2.2] VF_EHL  ||
  if ((frame->frame_magic != (uint32_t)OMNI_ISA_FRAME_MAGIC) || (frame->frame_tag == 0ULL)                           // | || [B.2.2] VF_B1   ||
      || ((frame->priv_flags & (uint8_t)OMNI_ISA_FRAME_FLAG_SCRUBBED) != 0U)                                         // | || [B.2.2] VF_B2   ||
      || (omni_isa_syndrome_unpack(frame->syndrome_word, &unp, &err) != OMNI_ISA_SYNDROME_PROCEED)                   // | || [B.2.2] VF_B3   ||
      || (frame->hw_vector != unp.hw_vector)) {                                                                      // | || [B.2.2] VF_B4   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_FRAME_ERR_CORRUPT_FRAME; }                             // | || [B.2.2] VF_BE   ||
    return OMNI_ISA_FRAME_ROLLBACK;                                                                                  // | || [B.2.2] VF_BR   ||
  }                                                                                                                  // | || [B.2.2] VF_EB   ||
  if (ast != OMNI_ISA_FRAME_PROCEED) {                                                                               // | || [B.2.2] VF_AB   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_FRAME_ERR_RETURN_ALIGN; }                              // | || [B.2.2] VF_ABE  ||
    return OMNI_ISA_FRAME_ROLLBACK;                                                                                  // | || [B.2.2] VF_ABR  ||
  }                                                                                                                  // | || [B.2.2] VF_EAB  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.2] VF_E0   ||
  return OMNI_ISA_FRAME_PROCEED;                                                                                   // ==| || [B.2.2] VF_OK   ||
}                                                                                                                    // | || [B.2.2] END_VF  ||
/** @brief Restore saved 208B RegBank from a verified 256B trap frame (zero mutation on error). */                   // | || [B.2.2] DOC_RS  ||
OMNI_NODISCARD static inline enum omnicode_isa_frame_status omni_isa_frame_restore_regbank(                          // | || [B.2.2] FN_RS1  ||
    const omnicode_trap_frame_t *frame, omnicode_regbank_t *OMNI_RESTRICT out_bank,                                  // | || [B.2.2] FN_RS2  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.2] FN_RS3  ||
  enum omnicode_isa_frame_status vst;                                                                                // | || [B.2.2] RS_VST  ||
  if ((frame == OMNI_NULL) || (out_bank == OMNI_NULL)) {                                                             // | || [B.2.2] RS_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_FRAME_ERR_CFG_CORRIDOR; }                              // | || [B.2.2] RS_NE   ||
    return OMNI_ISA_FRAME_ROLLBACK;                                                                                  // | || [B.2.2] RS_NR   ||
  }                                                                                                                  // | || [B.2.2] RS_EN   ||
  vst = omni_isa_frame_validate(frame, out_err);                                                                     // | || [B.2.2] RS_VL   ||
  if (vst != OMNI_ISA_FRAME_PROCEED) { return vst; }                                                                 // | || [B.2.2] RS_VR   ||
  *out_bank = frame->regs;                                                                                           // | || [B.2.2] RS_WR   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.2] RS_E0   ||
  return OMNI_ISA_FRAME_PROCEED;                                                                                   // ==| || [B.2.2] RS_OK   ||
}                                                                                                                    // | || [B.2.2] END_RS  ||
/** @brief Constant-time 256B trap frame equality check via Floor 0 omni_ct_bytes_eq. */                             // | || [B.2.2] DOC_EQ  ||
OMNI_NODISCARD static inline bool omni_isa_frame_ct_equal(                                                           // | || [B.2.2] FN_EQ   ||
    const omnicode_trap_frame_t *a, const omnicode_trap_frame_t *b) OMNI_NOEXCEPT {                                  // | || [B.2.2] ARG_EQ  ||
  if ((a == OMNI_NULL) || (b == OMNI_NULL)) { return false; }                                                        // | || [B.2.2] EQ_NL   ||
  return omni_ct_bytes_eq(                                                                                           // | || [B.2.2] EQ_CT1  ||
      (const uint8_t *)(const void *)a, (const uint8_t *)(const void *)b, sizeof(*a));                             // ==| || [B.2.2] EQ_CT2  ||
}                                                                                                                    // | || [B.2.2] END_EQ  ||
/** @brief Compute canonical FNV-1a64 digest over 208B RegBank + 48B header fields (0 if NULL). */                   // | || [B.2.2] DOC_FNV ||
OMNI_NODISCARD static inline uint64_t omni_isa_frame_fnv1a64(                                                        // | || [B.2.2] FN_FNV  ||
    const omnicode_trap_frame_t *frame) OMNI_NOEXCEPT {                                                              // | || [B.2.2] ARG_FNV ||
  uint64_t h = 0ULL;                                                                                                 // | || [B.2.2] FNV_H   ||
  uint32_t tail = 0U;                                                                                                // | || [B.2.2] FNV_TL  ||
  if (frame == OMNI_NULL) { return 0ULL; }                                                                           // | || [B.2.2] FNV_NL  ||
  h = omni_regbank_fnv1a64(&frame->regs);                                                                            // | || [B.2.2] FNV_RG  ||
  h = omni_fnv1a64_u64_le(h, frame->saved_pc);                                                                       // | || [B.2.2] FNV_PC  ||
  h = omni_fnv1a64_u64_le(h, frame->saved_sp);                                                                       // | || [B.2.2] FNV_SP  ||
  h = omni_fnv1a64_u64_le(h, frame->fault_addr);                                                                     // | || [B.2.2] FNV_FA  ||
  h = omni_fnv1a64_u64_le(h, frame->syndrome_word);                                                                  // | || [B.2.2] FNV_SY  ||
  h = omni_fnv1a64_u64_le(h, frame->frame_tag);                                                                      // | || [B.2.2] FNV_TG  ||
  h = omni_fnv1a64_u32_le(h, frame->frame_magic);                                                                    // | || [B.2.2] FNV_MG  ||
  tail = (uint32_t)frame->hw_vector                                                                                  // | || [B.2.2] FNV_T1  ||
      | ((uint32_t)frame->arch_id << OMNI_ISA_SH16)                                                                  // | || [B.2.2] FNV_T2  ||
      | ((uint32_t)frame->priv_flags << OMNI_ISA_SH24);                                                              // | || [B.2.2] FNV_T3  ||
  return omni_fnv1a64_u32_le(h, tail);                                                                             // ==| || [B.2.2] FNV_RET ||
}                                                                                                                    // | || [B.2.2] END_FNV ||
/** @brief Capture cache-isolated 256B AlignedRegBank into 256B trap frame POD cleanly. */                           // | || [B.2.2] DOC_CA  ||
OMNI_NODISCARD static inline enum omnicode_isa_frame_status omni_isa_frame_capture_aligned(                          // | || [B.2.2] FN_CA1  ||
    const omnicode_aligned_regbank_t *src_abank, omnicode_aligned_regbank_t *live_abank,                             // | || [B.2.2] FN_CA2  ||
    const omnicode_trap_syndrome_t *syn, uint64_t saved_pc, uint64_t saved_sp,                                       // | || [B.2.2] FN_CA3  ||
    uint64_t fault_addr, uint64_t frame_tag, uint8_t arch_id, uint8_t priv_flags,                                    // | || [B.2.2] FN_CA4  ||
    uint8_t caller_priv, omnicode_trap_frame_t *OMNI_RESTRICT out_frame,                                             // | || [B.2.2] FN_CA5  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.2] FN_CA6  ||
  omnicode_regbank_t *live_ptr = (live_abank != OMNI_NULL)                                                           // | || [B.2.2] CA_LV1  ||
      ? &live_abank->bank : (omnicode_regbank_t *)OMNI_NULL;                                                         // | || [B.2.2] CA_LV2  ||
  if (src_abank == OMNI_NULL) {                                                                                      // | || [B.2.2] CA_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_FRAME_ERR_CFG_CORRIDOR; }                              // | || [B.2.2] CA_NE   ||
    return OMNI_ISA_FRAME_ROLLBACK;                                                                                  // | || [B.2.2] CA_NR   ||
  }                                                                                                                  // | || [B.2.2] CA_EN   ||
  return omni_isa_frame_capture(                                                                                     // | || [B.2.2] CA_DL1  ||
      &src_abank->bank, live_ptr, syn, saved_pc, saved_sp, fault_addr, frame_tag,                                    // | || [B.2.2] CA_DL2  ||
      arch_id, priv_flags, caller_priv, out_frame, out_err);                                                       // ==| || [B.2.2] CA_DL3  ||
}                                                                                                                    // | || [B.2.2] END_CA  ||
/** @brief Restore verified 256B trap frame into 256B AlignedRegBank & scrub 48B pad. */                             // | || [B.2.2] DOC_RA  ||
OMNI_NODISCARD static inline enum omnicode_isa_frame_status omni_isa_frame_restore_aligned(                          // | || [B.2.2] FN_RA1  ||
    const omnicode_trap_frame_t *frame, omnicode_aligned_regbank_t *OMNI_RESTRICT out_abank,                         // | || [B.2.2] FN_RA2  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.2] FN_RA3  ||
  enum omnicode_isa_frame_status st;                                                                                 // | || [B.2.2] RA_ST   ||
  if ((frame == OMNI_NULL) || (out_abank == OMNI_NULL)) {                                                            // | || [B.2.2] RA_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_FRAME_ERR_CFG_CORRIDOR; }                              // | || [B.2.2] RA_NE   ||
    return OMNI_ISA_FRAME_ROLLBACK;                                                                                  // | || [B.2.2] RA_NR   ||
  }                                                                                                                  // | || [B.2.2] RA_EN   ||
  st = omni_isa_frame_restore_regbank(frame, &out_abank->bank, out_err);                                             // | || [B.2.2] RA_DL   ||
  if (st != OMNI_ISA_FRAME_PROCEED) { return st; }                                                                   // | || [B.2.2] RA_CHK  ||
  omni_memzero_fixed((void *)out_abank->pad, sizeof(out_abank->pad));                                                // | || [B.2.2] RA_SCR  ||
  return OMNI_ISA_FRAME_PROCEED;                                                                                   // ==| || [B.2.2] RA_OK   ||
}                                                                                                                    // | || [B.2.2] END_RA  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Policy Resolver, Provenance Helpers & Twin-Rail Bridges | Z=0 POLICY ]------------------------+ || [B.3] POLICY    ||
// || | DOC: WHAT - Exposes default/fallback cfg, Null-Sink-Dominant resolver & CPI-<->-SI bridges for Leaf 3.          | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK > AWAIT > PROCEED lattice cleanly across Leaf 3 config resolution.         | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 supplies defaults + provenance; B.3.2 validates/resolves 8B policy PODs cleanly.              | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Defaults, Provenance Helpers & Twin-Rail Bridges ]------------------------------------------------- | || [B.3.1] HELPERS ||
/** @brief Return compiled active 8B Leaf 3 isa/frame policy card. */                                                // | || [B.3.1] DOC_DC  ||
OMNI_NODISCARD static inline omnicode_isa_frame_cfg_t                                                                // | || [B.3.1] FN_DC0  ||
omni_isa_frame_default_cfg(void) OMNI_NOEXCEPT {                                                                     // | || [B.3.1] FN_DC   ||
  const omnicode_isa_frame_cfg_t c = OMNI_ISA_FRAME_DEFAULT_CFG;                                                     // | || [B.3.1] DC_C    ||
  return c;                                                                                                        // ==| || [B.3.1] DC_RET  ||
}                                                                                                                    // | || [B.3.1] END_DC  ||
/** @brief Return pure un-overridden 8B Leaf 3 survival fallback policy card. */                                     // | || [B.3.1] DOC_FC  ||
OMNI_NODISCARD static inline omnicode_isa_frame_cfg_t                                                                // | || [B.3.1] FN_FC0  ||
omni_isa_frame_fallback_cfg(void) OMNI_NOEXCEPT {                                                                    // | || [B.3.1] FN_FC   ||
  const omnicode_isa_frame_cfg_t c = OMNI_ISA_FRAME_FALLBACK_CFG;                                                    // | || [B.3.1] FC_C    ||
  return c;                                                                                                        // ==| || [B.3.1] FC_RET  ||
}                                                                                                                    // | || [B.3.1] END_FC  ||
/** @brief Combine two Leaf 3 T4 statuses via meet-semilattice (-2 < -1 < 0 < +1). */                                // | || [B.3.1] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_isa_frame_status omni_isa_frame_t4_meet(                                  // | || [B.3.1] FN_MT   ||
    enum omnicode_isa_frame_status a, enum omnicode_isa_frame_status b) OMNI_NOEXCEPT {                              // | || [B.3.1] ARG_MT  ||
  return OMNI_CATCH_OR(a < b, a, b);                                                                               // ==| || [B.3.1] MT_RET  ||
}                                                                                                                    // | || [B.3.1] END_MT  ||
/** @brief Project Macro CPI- signal onto Micro -SI control floor. */                                                // | || [B.3.1] DOC_CS  ||
OMNI_NODISCARD static inline enum omnicode_isa_frame_status omni_isa_frame_cpi_to_si(                                // | || [B.3.1] FN_CS   ||
    enum omnicode_isa_frame_cpi_signal cpi) OMNI_NOEXCEPT {                                                          // | || [B.3.1] ARG_CS  ||
  if (cpi == OMNI_ISA_FRAME_CPI_TRIP) { return OMNI_ISA_FRAME_HALT; }                                                // | || [B.3.1] CS_TRP  ||
  if (cpi == OMNI_ISA_FRAME_CPI_THROW) { return OMNI_ISA_FRAME_ROLLBACK; }                                           // | || [B.3.1] CS_THW  ||
  if (cpi == OMNI_ISA_FRAME_CPI_CATCH) { return OMNI_ISA_FRAME_AWAIT; }                                              // | || [B.3.1] CS_CAT  ||
  return OMNI_ISA_FRAME_PROCEED;                                                                                   // ==| || [B.3.1] CS_CLR  ||
}                                                                                                                    // | || [B.3.1] END_CS  ||
/** @brief Derive Macro CPI- ground clarity from section ground status + config provenance. */                       // | || [B.3.1] DOC_MG  ||
OMNI_NODISCARD static inline enum omnicode_isa_frame_cpi_signal                                                      // | || [B.3.1] FN_MG0  ||
omni_isa_frame_macro_from_ground(enum omnicode_isa_frame_status ground) OMNI_NOEXCEPT {                              // | || [B.3.1] FN_MG   ||
  if (ground == OMNI_ISA_FRAME_HALT) { return OMNI_ISA_FRAME_CPI_TRIP; }                                             // | || [B.3.1] MG_HLT  ||
  if (ground == OMNI_ISA_FRAME_ROLLBACK) { return OMNI_ISA_FRAME_CPI_THROW; }                                        // | || [B.3.1] MG_RBK  ||
  if ((ground == OMNI_ISA_FRAME_AWAIT) || (OMNI_ISA_FRAME_CFG_INJECTED > 0)) {                                       // | || [B.3.1] MG_CAT  ||
    return OMNI_ISA_FRAME_CPI_CATCH;                                                                                 // | || [B.3.1] MG_CR   ||
  }                                                                                                                  // | || [B.3.1] MG_EC   ||
  return OMNI_ISA_FRAME_CPI_CLEAR;                                                                                 // ==| || [B.3.1] MG_OK   ||
}                                                                                                                    // | || [B.3.1] END_MG  ||
/** @brief Provenance tag classifiers (valid, fallback, config bit, data bit). */                                    // | || [B.3.1] DOC_PR  ||
OMNI_NODISCARD static inline bool omni_isa_frame_source_is_valid(                                                    // | || [B.3.1] FN_SV   ||
    omnicode_isa_frame_source_t s) OMNI_NOEXCEPT {                                                                   // | || [B.3.1] ARG_SV  ||
  return (unsigned int)s <= (unsigned int)OMNI_ISA_FRAME_SRC_CONFIG_DATA;                                          // ==| || [B.3.1] SV_RET  ||
}                                                                                                                    // | || [B.3.1] END_SV  ||
OMNI_NODISCARD static inline bool omni_isa_frame_source_is_fallback(                                                 // | || [B.3.1] FN_SF   ||
    omnicode_isa_frame_source_t s) OMNI_NOEXCEPT { return s == OMNI_ISA_FRAME_SRC_FALLBACK; }                        // | || [B.3.1] SF_RET  ||
OMNI_NODISCARD static inline bool omni_isa_frame_source_has_config(                                                  // | || [B.3.1] FN_SC   ||
    omnicode_isa_frame_source_t s) OMNI_NOEXCEPT {                                                                   // | || [B.3.1] ARG_SC  ||
  return omni_isa_frame_source_is_valid(s) && (((unsigned int)s & 1U) != 0U);                                      // ==| || [B.3.1] SC_RET  ||
}                                                                                                                    // | || [B.3.1] END_SC  ||
OMNI_NODISCARD static inline bool omni_isa_frame_source_has_data(                                                    // | || [B.3.1] FN_SD   ||
    omnicode_isa_frame_source_t s) OMNI_NOEXCEPT {                                                                   // | || [B.3.1] ARG_SD  ||
  return (s == OMNI_ISA_FRAME_SRC_DATA) || (s == OMNI_ISA_FRAME_SRC_CONFIG_DATA);                                  // ==| || [B.3.1] SD_RET  ||
}                                                                                                                    // | || [B.3.1] END_SD  ||
// || | ---[ B.3.2: 8B Policy Validator & Null-Sink-Dominant Atomic Resolver ]----------------------------------------- | || [B.3.2] RESOLVE ||
/** @brief Validate 8B Leaf 3 frame policy card (+1 PROCEED, 0 AWAIT, -1 ROLLBACK, -2 HALT). */                      // | || [B.3.2] DOC_VC  ||
OMNI_NODISCARD static inline enum omnicode_isa_frame_status omni_isa_frame_validate_cfg(                             // | || [B.3.2] FN_VC1  ||
    const omnicode_isa_frame_cfg_t *cfg, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                            // | || [B.3.2] FN_VC2  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.3.2] VC_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_FRAME_ERR_CFG_CORRIDOR; }                              // | || [B.3.2] VC_NE   ||
    return OMNI_ISA_FRAME_ROLLBACK;                                                                                  // | || [B.3.2] VC_NR   ||
  }                                                                                                                  // | || [B.3.2] VC_EN   ||
  if ((cfg->interface_rev == OMNI_ISA_FRAME_VOID_REV0)                                                               // | || [B.3.2] VC_VR1  ||
      || (cfg->interface_rev == OMNI_ISA_FRAME_VOID_REV16)) {                                                        // | || [B.3.2] VC_VR2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_FRAME_ERR_VOID_REV; }                                  // | || [B.3.2] VC_VE   ||
    return OMNI_ISA_FRAME_HALT;                                                                                      // | || [B.3.2] VC_VH   ||
  }                                                                                                                  // | || [B.3.2] VC_EV   ||
  if (((cfg->mode_mask & (uint8_t)OMNI_ISA_FRAME_MODE_WX_LOCK) == 0U)                                                // | || [B.3.2] VC_LK1  ||
      || (cfg->enforce_wx != 1U) || (cfg->scrub_on_clear != 1U)) {                                                   // | || [B.3.2] VC_LK2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_FRAME_ERR_WX_LOCK; }                                   // | || [B.3.2] VC_LE   ||
    return OMNI_ISA_FRAME_HALT;                                                                                      // | || [B.3.2] VC_LH   ||
  }                                                                                                                  // | || [B.3.2] VC_EL   ||
  if ((cfg->interface_rev != (uint16_t)OMNI_ISA_FRAME_INTERFACE_REV)                                                 // | || [B.3.2] VC_B1   ||
      || (cfg->csr_slot != (int8_t)OMNI_ISA_FRAME_CSR_SLOT_ABS)                                                      // | || [B.3.2] VC_B2   ||
      || (cfg->mode_mask > (uint8_t)OMNI_ISA_FRAME_MODE_ALL)                                                         // | || [B.3.2] VC_B3   ||
      || (cfg->reserved[0] != 0U) || (cfg->reserved[1] != 0U)) {                                                     // | || [B.3.2] VC_B4   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_FRAME_ERR_CFG_CORRIDOR; }                              // | || [B.3.2] VC_BE   ||
    return OMNI_ISA_FRAME_ROLLBACK;                                                                                  // | || [B.3.2] VC_BR   ||
  }                                                                                                                  // | || [B.3.2] VC_EB   ||
  if (cfg->mode_mask != (uint8_t)OMNI_ISA_FRAME_MODE_ALL) {                                                          // | || [B.3.2] VC_AW   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_FRAME_ERR_AWAIT_HOLD; }                                // | || [B.3.2] VC_AE   ||
    return OMNI_ISA_FRAME_AWAIT;                                                                                     // | || [B.3.2] VC_AR   ||
  }                                                                                                                  // | || [B.3.2] VC_EA   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.3.2] VC_E0   ||
  return OMNI_ISA_FRAME_PROCEED;                                                                                   // ==| || [B.3.2] VC_OK   ||
}                                                                                                                    // | || [B.3.2] END_VC  ||
/** @brief Internal resolver exporting cfg, src & exact Rank-0 error (Null-Sink Dominance). */                       // | || [B.3.2] DOC_RE  ||
OMNI_NODISCARD static inline enum omnicode_isa_frame_status                                                          // | || [B.3.2] FN_RE0  ||
omni_isa_frame_resolve_cfg_err_(                                                                                     // | || [B.3.2] FN_RE1  ||
    const omnicode_isa_frame_cfg_t *raw_cfg, omnicode_isa_frame_source_t caller_src,                                 // | || [B.3.2] FN_RE2  ||
    omnicode_isa_frame_cfg_t *OMNI_RESTRICT out_cfg,                                                                 // | || [B.3.2] FN_RE3  ||
    omnicode_isa_frame_source_t *OMNI_RESTRICT out_src,                                                              // | || [B.3.2] FN_RE4  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.3.2] FN_RE5  ||
  const omnicode_isa_frame_cfg_t def_cfg = omni_isa_frame_default_cfg();                                             // | || [B.3.2] RE_DEF  ||
  const bool injected = (OMNI_ISA_FRAME_CFG_INJECTED > 0);                                                           // | || [B.3.2] RE_INJ  ||
  uint16_t verr = 0U;                                                                                                // | || [B.3.2] RE_VE   ||
  enum omnicode_isa_frame_status vst;                                                                                // | || [B.3.2] RE_VS   ||
  if ((out_cfg == OMNI_NULL) || !omni_isa_frame_source_is_valid(caller_src)) {                                       // | || [B.3.2] RE_SNK  ||
    if ((raw_cfg != OMNI_NULL)                                                                                       // | || [B.3.2] RE_SH1  ||
        && (omni_isa_frame_validate_cfg(raw_cfg, &verr) == OMNI_ISA_FRAME_HALT)) {                                   // | || [B.3.2] RE_SH2  ||
      if (out_err != OMNI_NULL) { *out_err = verr; }                                                                 // | || [B.3.2] RE_SHE  ||
      return OMNI_ISA_FRAME_HALT;                                                                                    // | || [B.3.2] RE_SHR  ||
    }                                                                                                                // | || [B.3.2] RE_ESH  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_FRAME_ERR_CFG_CORRIDOR; }                              // | || [B.3.2] RE_SE   ||
    return OMNI_ISA_FRAME_ROLLBACK;                                                                                  // | || [B.3.2] RE_SR   ||
  }                                                                                                                  // | || [B.3.2] RE_ESK  ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.3.2] RE_FB   ||
    *out_cfg = def_cfg;                                                                                              // | || [B.3.2] RE_FW   ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [B.3.2] RE_FS1  ||
      *out_src = OMNI_CATCH_OR(injected, OMNI_ISA_FRAME_SRC_CONFIG, OMNI_ISA_FRAME_SRC_FALLBACK);                    // | || [B.3.2] RE_FS2  ||
    }                                                                                                                // | || [B.3.2] RE_FS3  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_FRAME_ERR_AWAIT_HOLD; }                                // | || [B.3.2] RE_FE   ||
    return OMNI_ISA_FRAME_AWAIT;                                                                                     // | || [B.3.2] RE_FR   ||
  }                                                                                                                  // | || [B.3.2] RE_EFB  ||
  vst = omni_isa_frame_validate_cfg(raw_cfg, &verr);                                                                 // | || [B.3.2] RE_VL   ||
  if (out_err != OMNI_NULL) { *out_err = verr; }                                                                     // | || [B.3.2] RE_VWE  ||
  OMNI_TRIPWIRE_GATE(vst != OMNI_ISA_FRAME_HALT, OMNI_ISA_FRAME_HALT);                                               // | || [B.3.2] RE_VHL  ||
  OMNI_THROW_IF(vst < OMNI_ISA_FRAME_AWAIT, vst);                                                                    // | || [B.3.2] RE_VTW  ||
  {                                                                                                                  // | || [B.3.2] RE_OK   ||
    const omnicode_isa_frame_source_t eff_src = OMNI_CATCH_OR(                                                       // | || [B.3.2] RE_ES1  ||
        caller_src == OMNI_ISA_FRAME_SRC_FALLBACK, OMNI_ISA_FRAME_SRC_DATA, caller_src);                             // | || [B.3.2] RE_ES2  ||
    *out_cfg = *raw_cfg;                                                                                             // | || [B.3.2] RE_WC   ||
    if (out_src != OMNI_NULL) { *out_src = eff_src; }                                                                // | || [B.3.2] RE_WS   ||
    if (omni_isa_frame_source_has_config(eff_src)) {                                                                 // | || [B.3.2] RE_CF   ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_FRAME_ERR_AWAIT_HOLD; }                              // | || [B.3.2] RE_CE   ||
      return OMNI_ISA_FRAME_AWAIT;                                                                                   // | || [B.3.2] RE_CR   ||
    }                                                                                                                // | || [B.3.2] RE_ECF  ||
  }                                                                                                                  // | || [B.3.2] RE_EOK  ||
  return vst;                                                                                                      // ==| || [B.3.2] RE_RT   ||
}                                                                                                                    // | || [B.3.2] END_RE  ||
/** @brief Resolve Leaf 3 policy card with explicit 2-bit caller provenance. */                                      // | || [B.3.2] DOC_RF  ||
OMNI_NODISCARD static inline enum omnicode_isa_frame_status                                                          // | || [B.3.2] FN_RF0  ||
omni_isa_frame_resolve_cfg_from(                                                                                     // | || [B.3.2] FN_RF1  ||
    const omnicode_isa_frame_cfg_t *raw_cfg, omnicode_isa_frame_source_t caller_src,                                 // | || [B.3.2] FN_RF2  ||
    omnicode_isa_frame_cfg_t *OMNI_RESTRICT out_cfg,                                                                 // | || [B.3.2] FN_RF3  ||
    omnicode_isa_frame_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                              // | || [B.3.2] FN_RF4  ||
  return omni_isa_frame_resolve_cfg_err_(                                                                            // | || [B.3.2] RF_R1   ||
      raw_cfg, caller_src, out_cfg, out_src, (uint16_t *)OMNI_NULL);                                               // ==| || [B.3.2] RF_RET  ||
}                                                                                                                    // | || [B.3.2] END_RF  ||
/** @brief Resolve Leaf 3 policy card using default SRC_DATA provenance. */                                          // | || [B.3.2] DOC_RS  ||
OMNI_NODISCARD static inline enum omnicode_isa_frame_status omni_isa_frame_resolve_cfg(                              // | || [B.3.2] FN_RS1  ||
    const omnicode_isa_frame_cfg_t *raw_cfg, omnicode_isa_frame_cfg_t *OMNI_RESTRICT out_cfg,                        // | || [B.3.2] FN_RS2  ||
    omnicode_isa_frame_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                              // | || [B.3.2] FN_RS3  ||
  return omni_isa_frame_resolve_cfg_from(                                                                            // | || [B.3.2] RS_R1   ||
      raw_cfg, OMNI_ISA_FRAME_SRC_DATA, out_cfg, out_src);                                                         // ==| || [B.3.2] RS_RET  ||
}                                                                                                                    // | || [B.3.2] END_RS  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Captures every CPU register safely when a trap happens, verifies return addresses stay : || [B.4] HUMAN     ||
// ||   :   aligned and non-writable, and wipes all 256 bytes clean so old secrets never linger after recovery.         : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Zero-heap 256B trap frame capture/validate/restore/scrub engine pinned  : || [B.4] ENGINE    ||
// ||   :   to CSR @-9 symbolic tags, 3-ISA PC/SP alignment & W+X hard lock (0x0354); yielding cleanly to Block 4.      : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=3 | no_leak=true          : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 3 4x4 Bench       | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: ISA Frame 4x4 Proof Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ]---------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 10 static calipers (256B/208B/8B/20B, CSR @-9, baton 0x0F) + sec1 gate.       | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : Capture/validate/restore, W+X HALT (0x0354), align reject (0x0355) & scrub.   | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Live 4-Signal Quad resolver gate enforcing HALT > ROLLBACK dominance.         | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward 0x0F baton & supervisor @-9 tag round-trip + DAR_MAP 0x0353..0x0358.  | || [A.0] ITEM_4    ||
// || | - [A.5..A.6] [PROOF] O(1) upstream sealed joints, Proof Sheet (VALID+SOUND) & @audit_contract sanctuary.        | || [A.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers & Live Gate) | Z=0 VERIFY ]--------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 10 compile-time POD/offset/CSR calipers and runtime sec1_always_pass() across Leaf 3.         | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero ABI padding drift or 208B->256B layout skew survives compilation on 32b or 64b hosts.          | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Static asserts pin 256B/208B/8B/20B PODs & CSR @-9; sec1 gate mirrors T4_COND at runtime.           | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED all 10 calipers & seals ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT upstream breach.  | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers & Section 1 Runtime Verification Gate ]---------------------------------------- | || [A.1.1] VERIFY  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_trap_frame_t) == 256U, isa_frm_256b, "256B");                                     // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_regbank_t) == 208U, isa_frm_rb208b, "208B");                                      // | || [A.1.1] SA_02   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_isa_frame_cfg_t) == 8U, isa_frm_cfg8b, "8B");                                     // | || [A.1.1] SA_03   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_isa_frame_flight_card_t) == 20U, isa_frm_fc20b, "20B");                           // | || [A.1.1] SA_04   ||
OMNI_STATIC_ASSERT(OMNI_ISA_FRAME_INTERFACE_REV == 5U, isa_frm_rev5, "rev5");                                        // | || [A.1.1] SA_05   ||
OMNI_STATIC_ASSERT(OMNI_ISA_FRAME_CSR_SLOT_ABS == -9, isa_frm_csr_m9, "csr-9");                                      // | || [A.1.1] SA_06   ||
OMNI_STATIC_ASSERT(OMNI_ISA_FRAME_MAGIC == 0x46524D35U, isa_frm_mag, "FRM5");                                        // | || [A.1.1] SA_07   ||
OMNI_STATIC_ASSERT(OMNI_ISA_FRAME_FLAG_WX_BOTH == 0x0CU, isa_frm_wx0c, "wx0c");                                      // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(OMNI_ISA_FRAME_CUMULATIVE_MASK == 0x0FU, isa_frm_b0f, "0x0F");                                    // | || [A.1.1] SA_09   ||
OMNI_TRIPWIRE(OMNI_ISA_DAR_SEALED == 1U, isa_frm_up_dar, "dar_sealed");                                              // | || [A.1.1] SA_10   ||
/** @brief Section 1 always-pass verifier checking Leaf 3 ABI bounds & upstream seals. */                            // | || [A.1.1] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_isa_frame_status                                                          // | || [A.1.1] FN_S1   ||
omni_isa_frame_sec1_always_pass(bool require_proceed) OMNI_NOEXCEPT {                                                // | || [A.1.1] ARG_S1  ||
  const bool ok = (OMNI_ISA_FRAME_INTERFACE_REV == OMNI_U_CONST(5))                                                  // | || [A.1.1] S1_OK1  ||
      && (OMNI_ISA_FRAME_CSR_SLOT_ABS == -9) && ((uint32_t)OMNI_PRELUDE_BYTES_SEALED != 0U)                          // | || [A.1.1] S1_OK2  ||
      && ((uint32_t)OMNI_REGISTERS_BANK_SEALED != 0U) && ((uint32_t)OMNI_ISA_OPCODES_SEALED != 0U)                   // | || [A.1.1] S1_OK3  ||
      && ((uint32_t)OMNI_ISA_SYNDROME_SEALED != 0U) && ((uint32_t)OMNI_ISA_DAR_SEALED != 0U);                        // | || [A.1.1] S1_OK4  ||
  OMNI_TRIPWIRE_GATE(ok, OMNI_ISA_FRAME_HALT);                                                                       // | || [A.1.1] S1_TRP  ||
  return require_proceed ? OMNI_ISA_FRAME_PROCEED : OMNI_ISA_FRAME_AWAIT;                                          // ==| || [A.1.1] S1_RET  ||
}                                                                                                                    // | || [A.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (W^X HALT, 3-ISA Align, Scrub & Cfg Traps) | Z=0 VALIDATE ]----------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies W+X HALT (0x0354), AArch64/SP alignment reject (0x0355), scrub & cfg traps.                | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees W+X returns and unaligned stacks can never slip through restore_regbank().               | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Exercises check_return_align, capture, validate, restore, scrub & validate_cfg non-destructively.   | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED golden/traps ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT frame/W^X lock breach.       | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Live 256B Frame Capture/Scrub & Negative Fault Inversion Bench ]----------------------------------- | || [A.2.1] VALID   ||
/** @brief Section 2 never-fail bench verifying W+X HALT, align reject, capture/restore & scrub. */                  // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_isa_frame_status                                                          // | || [A.2.1] FN_S20  ||
omni_isa_frame_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                 // | || [A.2.1] FN_S2   ||
  omnicode_regbank_t src = {{0ULL}, {0ULL}, {0ULL}};                                                                 // | || [A.2.1] VAR_SR  ||
  omnicode_regbank_t dst = {{0ULL}, {0ULL}, {0ULL}};                                                                 // | || [A.2.1] VAR_DS  ||
  omnicode_trap_syndrome_t syn = {0ULL, 0U, 0U, 0U, 0U, 0U};                                                         // | || [A.2.1] VAR_SN  ||
  omnicode_trap_frame_t frm;                                                                                         // | || [A.2.1] VAR_FR  ||
  omnicode_isa_frame_cfg_t bad = omni_isa_frame_fallback_cfg();                                                      // | || [A.2.1] VAR_BD  ||
  uint64_t r1_val = 0ULL;                                                                                            // | || [A.2.1] VAR_R1  ||
  uint16_t err = 0U;                                                                                                 // | || [A.2.1] VAR_ER  ||
  bool ok = true;                                                                                                    // | || [A.2.1] VAR_OK  ||
  omni_isa_frame_init(&frm);                                                                                         // | || [A.2.1] T_INI   ||
  ok = ok && (frm.frame_magic == (uint32_t)OMNI_ISA_FRAME_MAGIC);                                                    // | || [A.2.1] T_MG    ||
  ok = ok && (omni_isa_frame_check_return_align(                                                                     // | || [A.2.1] T_WX1   ||
                  (uint8_t)OMNI_ARCH_X86_64, OMNI_ISA_FRAME_PROBE_PC_OK, OMNI_ISA_FRAME_PROBE_SP_OK,                 // | || [A.2.1] T_WX2   ||
                  OMNI_ISA_FRAME_PROBE_WX, &err) == OMNI_ISA_FRAME_HALT)                                             // | || [A.2.1] T_WX3   ||
      && (err == (uint16_t)OMNI_ISA_FRAME_ERR_WX_LOCK);                                                              // | || [A.2.1] T_WX4   ||
  ok = ok && (omni_isa_frame_check_return_align(                                                                     // | || [A.2.1] T_AL1   ||
                  (uint8_t)OMNI_ARCH_AARCH64, OMNI_ISA_FRAME_PROBE_PC_BAD2,                                          // | || [A.2.1] T_AL2   ||
                  OMNI_ISA_FRAME_PROBE_SP_OK, OMNI_ISA_FRAME_PROBE_RX, &err)                                         // | || [A.2.1] T_AL3   ||
              == OMNI_ISA_FRAME_ROLLBACK) && (err == (uint16_t)OMNI_ISA_FRAME_ERR_RETURN_ALIGN);                     // | || [A.2.1] T_AL4   ||
  ok = ok && (omni_isa_frame_check_return_align(                                                                     // | || [A.2.1] T_SP1   ||
                  (uint8_t)OMNI_ARCH_RISCV64, OMNI_ISA_FRAME_PROBE_PC_BAD2,                                          // | || [A.2.1] T_SP2   ||
                  OMNI_ISA_FRAME_PROBE_SP_BAD, OMNI_ISA_FRAME_PROBE_RX, &err)                                        // | || [A.2.1] T_SP3   ||
              == OMNI_ISA_FRAME_ROLLBACK) && (err == (uint16_t)OMNI_ISA_FRAME_ERR_RETURN_ALIGN);                     // | || [A.2.1] T_SP4   ||
  ok = ok && (omni_isa_syndrome_pack(                                                                                // | || [A.2.1] T_PK1   ||
                  (uint8_t)OMNI_TRAP_IRQ_PREEMPT, (uint8_t)OMNI_ARCH_AARCH64, true, false,                           // | || [A.2.1] T_PK2   ||
                  (uint8_t)OMNI_REG_PRIV_SUPERVISOR, 0x0350U, (uint16_t)OMNI_ISA_OP_AWAIT, 0x0010U,                  // | || [A.2.1] T_PK3   ||
                  &syn, &err) == OMNI_ISA_SYNDROME_PROCEED);                                                         // | || [A.2.1] T_PK4   ||
  ok = ok && omni_regbank_write(&src, 1, OMNI_ISA_FRAME_PROBE_TAG);                                                  // | || [A.2.1] T_P0    ||
  ok = ok && (omni_isa_frame_capture(                                                                                // | || [A.2.1] T_CP1   ||
                  &src, (omnicode_regbank_t *)OMNI_NULL, &syn, OMNI_ISA_FRAME_PROBE_PC_OK,                           // | || [A.2.1] T_CP2   ||
                  OMNI_ISA_FRAME_PROBE_SP_OK, OMNI_ISA_FRAME_PROBE_FAULT, OMNI_ISA_FRAME_PROBE_TAG,                  // | || [A.2.1] T_CP3   ||
                  (uint8_t)OMNI_ARCH_AARCH64, OMNI_ISA_FRAME_PROBE_RX,                                               // | || [A.2.1] T_CP4   ||
                  (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &frm, &err) == OMNI_ISA_FRAME_PROCEED);                         // | || [A.2.1] T_CP5   ||
  ok = ok && (omni_isa_frame_restore_regbank(&frm, &dst, &err) == OMNI_ISA_FRAME_PROCEED)                            // | || [A.2.1] T_RS1   ||
      && omni_regbank_read(&dst, 1, &r1_val) && (r1_val == OMNI_ISA_FRAME_PROBE_TAG);                                // | || [A.2.1] T_RS2   ||
  omni_isa_frame_scrub(&frm);                                                                                        // | || [A.2.1] T_SCR   ||
  ok = ok && (frm.frame_magic == 0U) && (frm.frame_tag == 0ULL)                                                      // | || [A.2.1] T_SCV1  ||
      && omni_regbank_read(&frm.regs, 1, &r1_val) && (r1_val == 0ULL);                                               // | || [A.2.1] T_SCV2  ||
  bad.interface_rev = OMNI_ISA_FRAME_VOID_REV0;                                                                      // | || [A.2.1] C_V0    ||
  ok = ok && (omni_isa_frame_validate_cfg(&bad, &err) == OMNI_ISA_FRAME_HALT)                                        // | || [A.2.1] C_V0A   ||
      && (err == (uint16_t)OMNI_ISA_FRAME_ERR_VOID_REV);                                                             // | || [A.2.1] C_V0B   ||
  bad = omni_isa_frame_fallback_cfg();                                                                               // | || [A.2.1] C_LK0   ||
  bad.mode_mask = OMNI_ISA_FRAME_POISON_NO_LOCK;                                                                     // | || [A.2.1] C_LK1   ||
  ok = ok && (omni_isa_frame_validate_cfg(&bad, &err) == OMNI_ISA_FRAME_HALT)                                        // | || [A.2.1] C_LK2   ||
      && (err == (uint16_t)OMNI_ISA_FRAME_ERR_WX_LOCK);                                                              // | || [A.2.1] C_LK3   ||
  bad = omni_isa_frame_fallback_cfg();                                                                               // | || [A.2.1] C_AW0   ||
  bad.mode_mask = OMNI_ISA_FRAME_NARROWED_MODE;                                                                      // | || [A.2.1] C_AW1   ||
  ok = ok && (omni_isa_frame_validate_cfg(&bad, &err) == OMNI_ISA_FRAME_AWAIT)                                       // | || [A.2.1] C_AW2   ||
      && (err == (uint16_t)OMNI_ISA_FRAME_ERR_AWAIT_HOLD);                                                           // | || [A.2.1] C_AW3   ||
  return ok ? OMNI_ISA_FRAME_PROCEED : OMNI_ISA_FRAME_HALT;                                                        // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Triad Gate & Zero-Mutation Resolver | Z=0 TRIAD ]----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs live 4-Signal Quad resolver gate over caller policy card without mutating faulted sinks.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK dominance cleanly before Block 5 builds the 20B Flight Card.               | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Section 2 soundness + 1x resolve_cfg_err_() before committing caller out_res/out_src.     | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED valid cfg | 0:AWAIT fallback/narrow | -1:ROLLBACK OOB | NULL:HALT void or W^X lock breach.  | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Internal Single-Pass Triad Gate Core & Public Triad Gate ]----------------------------------------- | || [A.3.1] TRIAD   ||
/** @brief Internal Section 3 triad gate core returning resolved cfg, provenance & exact error. */                   // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_isa_frame_status                                                          // | || [A.3.1] FN_TGC0 ||
omni_isa_frame_triad_gate_core_(                                                                                     // | || [A.3.1] FN_TGC1 ||
    const omnicode_isa_frame_cfg_t *cfg, omnicode_isa_frame_source_t caller_src, bool sec2_ok,                       // | || [A.3.1] FN_TGC2 ||
    omnicode_isa_frame_cfg_t *OMNI_RESTRICT out_res,                                                                 // | || [A.3.1] FN_TGC3 ||
    omnicode_isa_frame_source_t *OMNI_RESTRICT out_src,                                                              // | || [A.3.1] FN_TGC4 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [A.3.1] FN_TGC5 ||
  omnicode_isa_frame_cfg_t tmp_cfg = omni_isa_frame_default_cfg();                                                   // | || [A.3.1] TG_CF   ||
  omnicode_isa_frame_source_t tmp_src = OMNI_ISA_FRAME_SRC_FALLBACK;                                                 // | || [A.3.1] TG_SR   ||
  uint16_t rerr = 0U;                                                                                                // | || [A.3.1] TG_ER   ||
  enum omnicode_isa_frame_status rst;                                                                                // | || [A.3.1] TG_ST   ||
  if (!sec2_ok) {                                                                                                    // | || [A.3.1] TG_TRP  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_FRAME_ERR_WX_LOCK; }                                   // | || [A.3.1] TG_TRE  ||
    return OMNI_ISA_FRAME_HALT;                                                                                      // | || [A.3.1] TG_TRH  ||
  }                                                                                                                  // | || [A.3.1] TG_ETR  ||
  rst = omni_isa_frame_resolve_cfg_err_(cfg, caller_src, &tmp_cfg, &tmp_src, &rerr);                                 // | || [A.3.1] TG_RES  ||
  if (out_err != OMNI_NULL) { *out_err = rerr; }                                                                     // | || [A.3.1] TG_WER  ||
  OMNI_TRIPWIRE_GATE(rst != OMNI_ISA_FRAME_HALT, OMNI_ISA_FRAME_HALT);                                               // | || [A.3.1] TG_HLT  ||
  OMNI_THROW_IF(rst == OMNI_ISA_FRAME_ROLLBACK, OMNI_ISA_FRAME_ROLLBACK);                                            // | || [A.3.1] TG_RBK  ||
  if (out_res != OMNI_NULL) { *out_res = tmp_cfg; }                                                                  // | || [A.3.1] TG_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = tmp_src; }                                                                  // | || [A.3.1] TG_WSR  ||
  OMNI_CLEAR_IF(rst == OMNI_ISA_FRAME_PROCEED, OMNI_ISA_FRAME_PROCEED);                                              // | || [A.3.1] TG_CLR  ||
  return OMNI_CATCH_OR(rst == OMNI_ISA_FRAME_AWAIT,                                                                  // | || [A.3.1] TG_R1   ||
                       OMNI_ISA_FRAME_AWAIT, OMNI_ISA_FRAME_HALT);                                                 // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Public Section 3 live triad gate validating caller isa/frame policy card. */                              // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_isa_frame_status omni_isa_frame_triad_gate(                               // | || [A.3.1] FN_TG   ||
    const omnicode_isa_frame_cfg_t *cfg) OMNI_NOEXCEPT {                                                             // | || [A.3.1] ARG_TG  ||
  return omni_isa_frame_triad_gate_core_(                                                                            // | || [A.3.1] TG_DL1  ||
      cfg, OMNI_ISA_FRAME_SRC_DATA,                                                                                  // | || [A.3.1] TG_DL2A ||
      omni_isa_frame_sec2_never_fail() == OMNI_ISA_FRAME_PROCEED,                                                    // | || [A.3.1] TG_DL2B ||
      (omnicode_isa_frame_cfg_t *)OMNI_NULL, (omnicode_isa_frame_source_t *)OMNI_NULL,                               // | || [A.3.1] TG_DL3  ||
      (uint16_t *)OMNI_NULL);                                                                                      // ==| || [A.3.1] TG_DL4  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
/** @brief Alias Section 3 assertions entrypoint delegating cleanly to triad_gate(). */                              // | || [A.3.1] DOC_S3A ||
OMNI_NODISCARD static inline enum omnicode_isa_frame_status omni_isa_frame_sec3_assertions(                          // | || [A.3.1] FN_S3A  ||
    const omnicode_isa_frame_cfg_t *cfg) OMNI_NOEXCEPT {                                                             // | || [A.3.1] ARG_S3A ||
  return omni_isa_frame_triad_gate(cfg);                                                                           // ==| || [A.3.1] S3A_RET ||
}                                                                                                                    // | || [A.3.1] END_S3A ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR Map | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Verifies forward 0x0F baton & supervisor CSR @-4/@-9 live latch round-trip + DAR_MAP 0353..58.      | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 3 completes all 4 Floor 3B leaves & latches @-9 symbolically ahead of isa.h sub-hub.  | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 probes 0x0F baton + live RegBank @-4/@-9 latch; A.4.2 maps Signal Quad & DAR_MAP.             | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED baton 0x0F & @-9 latch ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT emergence err.     | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up Forward Baton & Supervisor CSR @-4/@-9 Live Latch Probe ]----------------------------- | || [A.4.1] EDGE    ||
/** @brief Section 4 emergence probe checking 0x0F baton & live supervisor @-4/@-9 latch. */                         // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_isa_frame_status                                                          // | || [A.4.1] FN_EDG0 ||
omni_isa_frame_edge_probe(void) OMNI_NOEXCEPT {                                                                      // | || [A.4.1] FN_EDG  ||
  omnicode_regbank_t src = {{0ULL}, {0ULL}, {0ULL}};                                                                 // | || [A.4.1] EDG_SR  ||
  omnicode_regbank_t live = {{0ULL}, {0ULL}, {0ULL}};                                                                // | || [A.4.1] EDG_LV  ||
  omnicode_trap_syndrome_t syn = {0ULL, 0U, 0U, 0U, 0U, 0U};                                                         // | || [A.4.1] EDG_SN  ||
  omnicode_trap_frame_t frm;                                                                                         // | || [A.4.1] EDG_FR  ||
  uint64_t tag_rb = 0ULL;                                                                                            // | || [A.4.1] EDG_TG  ||
  uint16_t err = 0U;                                                                                                 // | || [A.4.1] EDG_ER  ||
  bool ok = ((uint32_t)OMNI_ISA_FRAME_BATON_BIT == 0x08U)                                                            // | || [A.4.1] E_OK1   ||
      && ((uint32_t)OMNI_ISA_FRAME_CUMULATIVE_MASK == 0x0FU);                                                        // | || [A.4.1] E_OK2   ||
  ok = ok && (omni_isa_syndrome_pack(                                                                                // | || [A.4.1] E_OK3A  ||
                  (uint8_t)OMNI_TRAP_WATCHDOG, (uint8_t)OMNI_ARCH_RISCV64, true, false,                              // | || [A.4.1] E_OK3B  ||
                  (uint8_t)OMNI_REG_PRIV_SUPERVISOR, 0x0355U, (uint16_t)OMNI_ISA_OP_FENCE, 0x0012U,                  // | || [A.4.1] E_OK3C  ||
                  &syn, &err) == OMNI_ISA_SYNDROME_PROCEED);                                                         // | || [A.4.1] E_OK3D  ||
  ok = ok && (omni_isa_frame_capture(                                                                                // | || [A.4.1] E_OK4A  ||
                  &src, &live, &syn, OMNI_ISA_FRAME_PROBE_PC_BAD2, OMNI_ISA_FRAME_PROBE_SP_OK,                       // | || [A.4.1] E_OK4B  ||
                  0ULL, OMNI_ISA_FRAME_PROBE_TAG, (uint8_t)OMNI_ARCH_RISCV64,                                        // | || [A.4.1] E_OK4C  ||
                  OMNI_ISA_FRAME_PROBE_RX, (uint8_t)OMNI_REG_PRIV_GUEST, &frm, &err)                                 // | || [A.4.1] E_OK4D  ||
              == OMNI_ISA_FRAME_ROLLBACK);                                                                           // | || [A.4.1] E_OK4E  ||
  ok = ok && (omni_isa_frame_capture(                                                                                // | || [A.4.1] E_OK5A  ||
                  &src, &live, &syn, OMNI_ISA_FRAME_PROBE_PC_BAD2, OMNI_ISA_FRAME_PROBE_SP_OK,                       // | || [A.4.1] E_OK5B  ||
                  0ULL, OMNI_ISA_FRAME_PROBE_TAG, (uint8_t)OMNI_ARCH_RISCV64,                                        // | || [A.4.1] E_OK5C  ||
                  OMNI_ISA_FRAME_PROBE_RX, (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &frm, &err)                            // | || [A.4.1] E_OK5D  ||
              == OMNI_ISA_FRAME_PROCEED)                                                                             // | || [A.4.1] E_OK5E  ||
      && omni_regbank_read(&live, (int8_t)OMNI_ISA_FRAME_CSR_SLOT_ABS, &tag_rb)                                      // | || [A.4.1] E_OK6A  ||
      && (tag_rb == OMNI_ISA_FRAME_PROBE_TAG);                                                                       // | || [A.4.1] E_OK6B  ||
  omni_isa_frame_scrub(&frm);                                                                                        // | || [A.4.1] E_SCR   ||
  return ok ? OMNI_ISA_FRAME_PROCEED : OMNI_ISA_FRAME_HALT;                                                        // ==| || [A.4.1] E_RET   ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad Semantics & DAR Fault-Localization Coordinates (0x0353..0x0358) ]----------------- | || [A.4.2] DAR     ||
// || | SIGNAL_QUAD: +1:CLEAR -> 256B frame, W^X & CSR @-9 tag ok | 0:CATCH -> fallback/narrow mode (0x0358)            | || [A.4.2] QUAD_1  ||
// || | SIGNAL_QUAD: -1:THROW -> align/corrupt/guest CSR/cfg (0x0355..57) | NULL:TRIP -> W+X return/void (0x0353..54)   | || [A.4.2] QUAD_2  ||
// || | DAR_MAP 1: sec=A.1 | target=isa/frame.h:O.3..O.4  | res=R20 | code=T0.F3B.FRM.WX_OR_FRAME_LOCK_BREACH | 0xF3    | || [A.4.2] DAR_A1  ||
// || | DAR_MAP 2: sec=A.2 | target=isa/frame.h:B.1       | res=R10 | code=T0.F3B.FRM.PC_SP_ALIGNMENT_FAULT | 0xF8      | || [A.4.2] DAR_A2  ||
// || | DAR_MAP 3: sec=A.3 | target=isa/frame.h:B.3..cfg  | res=R15 | code=T0.F3B.FRM.CFG_CORRIDOR | 0xF4               | || [A.4.2] DAR_A3  ||
// || | DAR_MAP 4: sec=A.4 | target=isa/isa+registers/bnk | res=R5  | code=T0.F3B.FRM.REGBANK_BIND_REJECT | 0xF9        | || [A.4.2] DAR_A4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Section 5 - O(1) Sealed Joints, Macro Clarity & Proof Sheet | Z=0 PROOF_SHEET ]----------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes O(1) upstream sealed joints, Macro CPI- clarity & VALID+SOUND proof sheet summary.      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Zero cross-ladder runtime re-climbs: checks Floor 0/3A + Leaf 0..2 SEALED macros in O(1).           | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Meets A.1..A.4 verdicts cleanly ahead of Block 5 Flight Card synthesis.                             | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: O(1) Upstream Sealed-Joint Helper, Macro Clarity & Self-Audit ]------------------------------------ | || [A.5.1] PROOF   ||
/** @brief Internal O(1) upstream sealed-joint probe (Floor 0/3A & Leaf 0..2). */                                    // | || [A.5.1] DOC_UPR ||
OMNI_NODISCARD static inline bool omni_isa_frame_upstreams_ready_(void) OMNI_NOEXCEPT {                              // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_PRELUDE_BYTES_SEALED != 0U)                                                                 // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_FNV_SEALED != 0U)                                                                           // | || [A.5.1] UPR_1B  ||
      && ((uint32_t)OMNI_REGISTERS_BANK_SEALED != 0U)                                                                // | || [A.5.1] UPR_2   ||
      && ((uint32_t)OMNI_ISA_OPCODES_SEALED != 0U)                                                                   // | || [A.5.1] UPR_3   ||
      && ((uint32_t)OMNI_ISA_SYNDROME_SEALED != 0U)                                                                  // | || [A.5.1] UPR_4   ||
      && ((uint32_t)OMNI_ISA_DAR_SEALED != 0U)                                                                       // | || [A.5.1] UPR_5   ||
      && omni_isa_dar_is_ready();                                                                                  // ==| || [A.5.1] UPR_6   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/edge & O(1) upstream sealed joints. */                       // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_isa_frame_cpi_signal                                                      // | || [A.5.1] RET_MAC ||
omni_isa_frame_macro_clarity(void) OMNI_NOEXCEPT {                                                                   // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_isa_frame_upstreams_ready_();                                                              // | || [A.5.1] MAC_UP  ||
  enum omnicode_isa_frame_status s24;                                                                                // | || [A.5.1] MAC_24  ||
  enum omnicode_isa_frame_status s_ground;                                                                           // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_ISA_FRAME_CPI_TRIP);                                                                // | || [A.5.1] MAC_TRP ||
  s24 = omni_isa_frame_t4_meet(                                                                                      // | || [A.5.1] MAC_C1A ||
      omni_isa_frame_sec2_never_fail(), omni_isa_frame_edge_probe());                                                // | || [A.5.1] MAC_C1B ||
  s_ground = omni_isa_frame_t4_meet(omni_isa_frame_sec1_always_pass(true), s24);                                     // | || [A.5.1] MAC_CGN ||
  return omni_isa_frame_macro_from_ground(s_ground);                                                               // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 isa/frame proof sections & Twin-Rail ground via T4 meet-lattice. */                         // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_isa_frame_status omni_isa_frame_audit_verdict(                            // | || [A.5.1] FN_VRD  ||
    const omnicode_isa_frame_cfg_t *cfg) OMNI_NOEXCEPT {                                                             // | || [A.5.1] ARG_VRD ||
  const bool up_ok = omni_isa_frame_upstreams_ready_();                                                              // | || [A.5.1] VRD_UP  ||
  const enum omnicode_isa_frame_status s1 = OMNI_CATCH_OR(                                                           // | || [A.5.1] RUN_S1A ||
      up_ok, omni_isa_frame_sec1_always_pass(true), OMNI_ISA_FRAME_HALT);                                            // | || [A.5.1] RUN_S1B ||
  const enum omnicode_isa_frame_status s2 = omni_isa_frame_sec2_never_fail();                                        // | || [A.5.1] RUN_S2  ||
  const enum omnicode_isa_frame_status s3 = omni_isa_frame_triad_gate_core_(                                         // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_ISA_FRAME_SRC_DATA, s2 == OMNI_ISA_FRAME_PROCEED,                                                    // | || [A.5.1] RUN_S3B ||
      (omnicode_isa_frame_cfg_t *)OMNI_NULL, (omnicode_isa_frame_source_t *)OMNI_NULL,                               // | || [A.5.1] RUN_S3C ||
      (uint16_t *)OMNI_NULL);                                                                                        // | || [A.5.1] RUN_S3D ||
  const enum omnicode_isa_frame_status s4 = omni_isa_frame_edge_probe();                                             // | || [A.5.1] RUN_S4  ||
  const enum omnicode_isa_frame_status gnd =                                                                         // | || [A.5.1] VRD_GN1 ||
      omni_isa_frame_t4_meet(s1, omni_isa_frame_t4_meet(s2, s4));                                                    // | || [A.5.1] VRD_GN2 ||
  const enum omnicode_isa_frame_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                // | || [A.5.1] VRD_M1  ||
      up_ok, omni_isa_frame_macro_from_ground(gnd), OMNI_ISA_FRAME_CPI_TRIP);                                        // | || [A.5.1] VRD_M2  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] VRD_R1  ||
      up_ok, omni_isa_frame_t4_meet(omni_isa_frame_cpi_to_si(macro_cpi), s3),                                        // | || [A.5.1] VRD_R2  ||
      OMNI_ISA_FRAME_HALT);                                                                                        // ==| || [A.5.1] VRD_RET ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
/** @brief Compat bool self-audit verifying Floor 3B Leaf 3 256B trap frame ground. */                               // | || [A.5.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_isa_frame_self_audit(void) OMNI_NOEXCEPT {                                    // | || [A.5.1] FN_SA   ||
  return omni_isa_frame_upstreams_ready_()                                                                           // | || [A.5.1] SA_1    ||
      && (omni_isa_frame_sec1_always_pass(true) >= OMNI_ISA_FRAME_AWAIT)                                             // | || [A.5.1] SA_2    ||
      && (omni_isa_frame_sec2_never_fail() == OMNI_ISA_FRAME_PROCEED)                                                // | || [A.5.1] SA_3    ||
      && (omni_isa_frame_edge_probe() == OMNI_ISA_FRAME_PROCEED);                                                  // ==| || [A.5.1] SA_4    ||
}                                                                                                                    // | || [A.5.1] END_SA  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms every 256-byte trap frame checks W^X safety, checks return stack alignment,   : || [A.6] HUMAN     ||
// ||   :   latches CSR @-9 strictly in supervisor mode, and scrubs clean before handing the full baton to isa.h.       : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 3 4x4 bench pinning 9 static calipers, 1 OMNI_TRIPWIRE,       : || [A.6] ENGINE    ||
// ||   :   256B layout, W+X HALT (0x0354), 3-ISA PC/SP alignment, volatile scrub & O(1) upstream sealed joints.        : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=bedrock | subsystems=3 | archetype=operational                        : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=10 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | t4_conditions=true | four_sections=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ signal_quad=true                                                                             : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & TWIN-RAIL GATE | AUDIT --> CLOSING | Leaf 3 Baton    | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Sandwich & Flight Card | [C.2] Safe-Stop | [C.3] Record | [C.4] Commit | [C.5]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 3 closing port (0x0F baton -> isa.h).        | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Execution & 20B Flight Card | Z=0 EXECUTION ]----------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Flight Card, runs Block 4 proofs once & exports omni_isa_frame_is_ready().          | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures full 0x0F leaf baton passes to isa.h only after W^X, alignment & scrub proofs clear.        | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, checks null/HALT dominance & emits 20B Flight Card.                     | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis & Readiness Probe ]------------------------------------------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 3 Flight Card builder returning cfg, src & exact last_err. */                            // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_isa_frame_status                                                          // | || [C.1.1] FN_FCR0 ||
omni_isa_frame_flight_card_resolved_(                                                                                // | || [C.1.1] FN_FCR1 ||
    const omnicode_isa_frame_cfg_t *cfg, omnicode_isa_frame_source_t caller_src,                                     // | || [C.1.1] FN_FCR2 ||
    omnicode_isa_frame_cfg_t *OMNI_RESTRICT out_res,                                                                 // | || [C.1.1] FN_FCR3 ||
    omnicode_isa_frame_source_t *OMNI_RESTRICT out_src,                                                              // | || [C.1.1] FN_FCR4 ||
    omnicode_isa_frame_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                        // | || [C.1.1] FN_FCR5 ||
  omnicode_isa_frame_cfg_t res_cfg = omni_isa_frame_default_cfg();                                                   // | || [C.1.1] RES_CF  ||
  omnicode_isa_frame_source_t res_src = OMNI_ISA_FRAME_SRC_FALLBACK;                                                 // | || [C.1.1] RES_SR  ||
  uint16_t triad_err = 0U;                                                                                           // | || [C.1.1] TRD_ER  ||
  const bool up_ok = omni_isa_frame_upstreams_ready_();                                                              // | || [C.1.1] UP_OK   ||
  const enum omnicode_isa_frame_status s1 = OMNI_CATCH_OR(                                                           // | || [C.1.1] RUN_S1A ||
      up_ok, omni_isa_frame_sec1_always_pass(true), OMNI_ISA_FRAME_HALT);                                            // | || [C.1.1] RUN_S1B ||
  const enum omnicode_isa_frame_status s2 = omni_isa_frame_sec2_never_fail();                                        // | || [C.1.1] RUN_S2  ||
  const enum omnicode_isa_frame_status s3 = omni_isa_frame_triad_gate_core_(                                         // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_ISA_FRAME_PROCEED, &res_cfg, &res_src, &triad_err);                                // | || [C.1.1] RUN_S3B ||
  const enum omnicode_isa_frame_status s4 = omni_isa_frame_edge_probe();                                             // | || [C.1.1] RUN_S4  ||
  const enum omnicode_isa_frame_status s_g =                                                                         // | || [C.1.1] RUN_MG1 ||
      omni_isa_frame_t4_meet(s1, omni_isa_frame_t4_meet(s2, s4));                                                    // | || [C.1.1] RUN_MG2 ||
  const enum omnicode_isa_frame_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_isa_frame_macro_from_ground(s_g), OMNI_ISA_FRAME_CPI_TRIP);                                        // | || [C.1.1] RUN_MC2 ||
  const enum omnicode_isa_frame_status final_st = OMNI_CATCH_OR(                                                     // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_isa_frame_t4_meet(omni_isa_frame_cpi_to_si(macro_cpi), s3),                                        // | || [C.1.1] TWIN_M2 ||
      OMNI_ISA_FRAME_HALT);                                                                                          // | || [C.1.1] TWIN_M3 ||
  uint16_t card_err = 0U;                                                                                            // | || [C.1.1] VAR_ER  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF1 ||
    return omni_isa_frame_t4_meet(final_st, OMNI_ISA_FRAME_ROLLBACK);                                                // | || [C.1.1] NUL_IF2 ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_ISA_FRAME_AWAIT)) {                                                                 // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_ISA_FRAME_CUMULATIVE_MASK;                                                            // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  if (!up_ok) { card_err = (uint16_t)OMNI_ISA_FRAME_ERR_WX_LOCK; }                                                   // | || [C.1.1] ER_UP   ||
  else if (final_st == OMNI_ISA_FRAME_PROCEED) { card_err = 0U; }                                                    // | || [C.1.1] ER_OK   ||
  else if (triad_err != 0U) { card_err = triad_err; }                                                                // | || [C.1.1] ER_TD   ||
  else if (final_st == OMNI_ISA_FRAME_AWAIT) { card_err = (uint16_t)OMNI_ISA_FRAME_ERR_AWAIT_HOLD; }                 // | || [C.1.1] ER_AW   ||
  else { card_err = (uint16_t)OMNI_ISA_FRAME_ERR_WX_LOCK; }                                                          // | || [C.1.1] ER_EL   ||
  out_card->interface_rev = (uint32_t)OMNI_ISA_FRAME_INTERFACE_REV;                                                  // | || [C.1.1] ST_REV  ||
  out_card->csr_slot = res_cfg.csr_slot;                                                                             // | || [C.1.1] ST_CSR  ||
  out_card->scrub_on_clear = res_cfg.scrub_on_clear;                                                                 // | || [C.1.1] ST_SCR  ||
  out_card->last_err = card_err;                                                                                     // | || [C.1.1] ST_ERR  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->upstream_mask = (uint8_t)OMNI_ISA_FRAME_UPSTREAM_MASK;                                                   // | || [C.1.1] ST_UPM  ||
  out_card->source = (uint8_t)res_src;                                                                               // | || [C.1.1] ST_SRC  ||
  out_card->commit_ok = commit_ok;                                                                                   // | || [C.1.1] ST_CMT  ||
  out_card->sec1_verify = (int8_t)s1;                                                                                // | || [C.1.1] ST_S1   ||
  out_card->sec2_validate = (int8_t)s2;                                                                              // | || [C.1.1] ST_S2   ||
  out_card->sec3_triad = (int8_t)s3;                                                                                 // | || [C.1.1] ST_S3   ||
  out_card->sec4_emerge = (int8_t)s4;                                                                                // | || [C.1.1] ST_S4   ||
  out_card->macro_cpi = (int8_t)macro_cpi;                                                                           // | || [C.1.1] ST_MAC  ||
  out_card->micro_si = (int8_t)s3;                                                                                   // | || [C.1.1] ST_MIC  ||
  out_card->final_t4 = (int8_t)final_st;                                                                             // | || [C.1.1] ST_FIN  ||
  out_card->baton_mask = baton_mask;                                                                                 // | || [C.1.1] ST_BTN  ||
  return final_st;                                                                                                 // ==| || [C.1.1] FC_RET  ||
}                                                                                                                    // | || [C.1.1] END_FCR ||
/** @brief Populate Leaf 3 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0x0F baton. */                    // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_isa_frame_status omni_isa_frame_flight_card_from(                         // | || [C.1.1] FN_FC1  ||
    const omnicode_isa_frame_cfg_t *cfg, omnicode_isa_frame_source_t caller_src,                                     // | || [C.1.1] FN_FC2  ||
    omnicode_isa_frame_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                        // | || [C.1.1] FN_FC3  ||
  return omni_isa_frame_flight_card_resolved_(                                                                       // | || [C.1.1] FCF_D0  ||
      cfg, caller_src, (omnicode_isa_frame_cfg_t *)OMNI_NULL,                                                        // | || [C.1.1] FCF_D1  ||
      (omnicode_isa_frame_source_t *)OMNI_NULL, out_card);                                                         // ==| || [C.1.1] FCF_D2  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Populate Leaf 3 20B Flight Card using default SRC_DATA provenance. */                                     // | || [C.1.1] DOC_FC2 ||
OMNI_NODISCARD static inline enum omnicode_isa_frame_status omni_isa_frame_flight_card(                              // | || [C.1.1] FN_FCW1 ||
    const omnicode_isa_frame_cfg_t *cfg,                                                                             // | || [C.1.1] FN_FCW2 ||
    omnicode_isa_frame_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                        // | || [C.1.1] FN_FCW3 ||
  return omni_isa_frame_flight_card_from(cfg, OMNI_ISA_FRAME_SRC_DATA, out_card);                                  // ==| || [C.1.1] FCW_RET ||
}                                                                                                                    // | || [C.1.1] END_FCW ||
/** @brief Sandwich-Effect closing gate with explicit 2-bit provenance & Null-Sink Dominance. */                     // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_isa_frame_status omni_isa_frame_execute_from(                             // | || [C.1.1] FN_EXF1 ||
    const omnicode_isa_frame_cfg_t *cfg, omnicode_isa_frame_source_t caller_src,                                     // | || [C.1.1] FN_EXF2 ||
    omnicode_isa_frame_cfg_t *OMNI_RESTRICT out_cfg,                                                                 // | || [C.1.1] FN_EXF3 ||
    omnicode_isa_frame_source_t *OMNI_RESTRICT out_src,                                                              // | || [C.1.1] FN_EXF4 ||
    omnicode_isa_frame_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                        // | || [C.1.1] FN_EXF5 ||
  omnicode_isa_frame_flight_card_t card = {0U, 0, 0U, 0U, 0U, 0U, 0U, 0U, 0, 0, 0, 0, 0, 0, 0, 0U};                  // | || [C.1.1] EX_CRD  ||
  omnicode_isa_frame_cfg_t res_cfg = omni_isa_frame_default_cfg();                                                   // | || [C.1.1] EX_RCF  ||
  omnicode_isa_frame_source_t res_src = OMNI_ISA_FRAME_SRC_FALLBACK;                                                 // | || [C.1.1] EX_RSR  ||
  const enum omnicode_isa_frame_status card_st =                                                                     // | || [C.1.1] EX_BL1  ||
      omni_isa_frame_flight_card_resolved_(cfg, caller_src, &res_cfg, &res_src, &card);                              // | || [C.1.1] EX_BL2  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.final_t4 == (int8_t)OMNI_ISA_FRAME_HALT);                                            // | || [C.1.1] EX_WHL  ||
    const enum omnicode_isa_frame_status final_st =                                                                  // | || [C.1.1] EX_NR1A ||
        omni_isa_frame_t4_meet(card_st, OMNI_ISA_FRAME_ROLLBACK);                                                    // | || [C.1.1] EX_NR1B ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_ISA_FRAME_HALT, OMNI_ISA_FRAME_ROLLBACK);                   // | || [C.1.1] EX_NM1  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    if (!was_halt) { card.last_err = (uint16_t)OMNI_ISA_FRAME_ERR_CFG_CORRIDOR; }                                    // | || [C.1.1] EX_NER  ||
    card.commit_ok = 0U;                                                                                             // | || [C.1.1] EX_NCM  ||
    card.baton_mask = 0U;                                                                                            // | || [C.1.1] EX_NBT  ||
    if (out_card != OMNI_NULL) { *out_card = card; }                                                                 // | || [C.1.1] EX_NCW  ||
    return final_st;                                                                                                 // | || [C.1.1] EX_NRT  ||
  }                                                                                                                  // | || [C.1.1] EX_NEN  ||
  if (card.commit_ok == 0U) {                                                                                        // | || [C.1.1] EX_RF1  ||
    if (out_card != OMNI_NULL) { *out_card = card; }                                                                 // | || [C.1.1] EX_RFW  ||
    return card_st;                                                                                                  // | || [C.1.1] EX_RFR  ||
  }                                                                                                                  // | || [C.1.1] EX_RFE  ||
  *out_cfg = res_cfg;                                                                                                // | || [C.1.1] EX_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                  // | || [C.1.1] EX_WSR  ||
  if (out_card != OMNI_NULL) { *out_card = card; }                                                                   // | || [C.1.1] EX_WCD  ||
  return card_st;                                                                                                  // ==| || [C.1.1] EX_RET  ||
}                                                                                                                    // | || [C.1.1] END_EXF ||
/** @brief Sandwich-Effect closing gate routing through Block 4 Flight Card before commit. */                        // | || [C.1.1] DOC_EX  ||
OMNI_NODISCARD static inline enum omnicode_isa_frame_status omni_isa_frame_execute(                                  // | || [C.1.1] FN_EX1  ||
    const omnicode_isa_frame_cfg_t *cfg, omnicode_isa_frame_cfg_t *OMNI_RESTRICT out_cfg,                            // | || [C.1.1] FN_EX2  ||
    omnicode_isa_frame_source_t *OMNI_RESTRICT out_src,                                                              // | || [C.1.1] FN_EX3  ||
    omnicode_isa_frame_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                        // | || [C.1.1] FN_EX4  ||
  return omni_isa_frame_execute_from(                                                                                // | || [C.1.1] EX_DL1  ||
      cfg, OMNI_ISA_FRAME_SRC_DATA, out_cfg, out_src, out_card);                                                   // ==| || [C.1.1] EX_DL2  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 3 Flight Card commits baton 0x0F cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_isa_frame_is_ready(void) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_RDY  ||
  const omnicode_isa_frame_cfg_t act_cfg = omni_isa_frame_default_cfg();                                             // | || [C.1.1] RDY_CF  ||
  omnicode_isa_frame_flight_card_t card = {0U, 0, 0U, 0U, 0U, 0U, 0U, 0U, 0, 0, 0, 0, 0, 0, 0, 0U};                  // | || [C.1.1] RDY_CD  ||
  const enum omnicode_isa_frame_status st = omni_isa_frame_flight_card(&act_cfg, &card);                             // | || [C.1.1] RDY_G1  ||
  return (st >= OMNI_ISA_FRAME_AWAIT) && (card.commit_ok != 0U)                                                      // | || [C.1.1] RDY_OK1 ||
      && (card.baton_mask == (uint8_t)OMNI_ISA_FRAME_CUMULATIVE_MASK);                                             // ==| || [C.1.1] RDY_OK2 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 3 ABI) ]--------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 256B frame, W^X & CSR @-9 ok; baton 0x0F )             | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback/injected config or narrow mode 0358 )  | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> align, corrupt frame or cfg 0355..57 )     | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> W+X return violation, void rev or lock disarm 0353..54 )   | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 3 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives isa.h sub-hub & ASM TUs verifiable Floor 3B Leaf 3 identity & clean C++ extern closure.       | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[isa.h, track_1, track_2, track_5]                   | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 3B Leaf 3 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_ISA_FRAME_HEADER_ID "omnicode.track0.bedrock.isa.frame.h"                                               // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 3B Leaf 3 Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_ISA_FRAME_SEALED OMNI_U_CONST(1)                                                                      // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x0F strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving saved 256-byte trap frames stay W^X-safe, aligned, : || [C.5] HUMAN     ||
// ||   :   and cleanly scrubbed before handing the full 0x0F baton up to the isa.h sub-hub.                            : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating over O(1) Floor 0/3A + Leaf 0..2    : || [C.5] ENGINE    ||
// ||   :   sealed joints, exporting OMNI_ISA_FRAME_HEADER_ID/SEALED and closing extern "C" cleanly ahead of isa/isa.h. : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 256B frame, W^X & CSR @-9 ok, full 0x0F baton out.           : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback/injected config rests cleanly (0358).  : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; align, corrupt frame or cfg fault (0355..57).         : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; W+X return violation, void rev or lock disarm (0353..54).        : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Numbers 15:25 (open:WEB) [C17.47[-0+-+]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "The priest shall make atonement for all the congregation of the children of Israel, and they shall be      : || [C.5] THIRD_TXT ||
// ||   :    forgiven; for it was an error, and they have brought their offering, an offering made by fire to Yahweh,   : || [C.5] THIRD_TX2 ||
// ||   :    and their sin offering before Yahweh, for their error:"                                                    : || [C.5] THIRD_TX3 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_ISA_FRAME_H */
