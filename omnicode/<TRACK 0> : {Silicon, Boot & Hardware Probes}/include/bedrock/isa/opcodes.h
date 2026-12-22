// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 3B Leaf 0 ISA Opcodes     | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, paged 16b opcodes, 3-ISA encoder & laws. | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 0 opcodes.h brief. | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/isa/opcodes.h                      | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.isa.opcodes.h                                                            | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 3B Leaf 0 (16-Bit Paged Opcodes, Ext Pages & 3-ISA Native Byte Encoder)  | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_isa_leaf_0                                                               | || [M.2] KIND      ||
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
// || | @system        OmniCode Track 0 Floor 3B ISA & Machine Lowering Substrate (Limb 0x0100, Leaf 0 Opcodes Base)    | || [M.4] SYSTEM    ||
// || | @role          16-Bit Paged Opcode Space (29 Seed + 239 Ext Pages), Reg Lowering & Passive 3-ISA Byte Encoder   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 3B Leaf 0 Foundation, 0x01)                             | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | zero_float | zero_libc | c99..c23 + c++11..23 | asm | || [M.5] PROFILE   ||
// || | @scale         O(1) paged opcode lookup, reg lowering & 3-ISA byte encoding; 8/16/20/32B PODs (0 pad 32/64b)    | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_isa_opcodes | asm_safe                                              | || [EXT] FORMAT    ||
// || | @width_ladder  4b -> 8b -> 16b -> 32b -> 64b -> 128b-pair (x86_64 1..15B | aarch64 4B LE | riscv64 2/4B LE)     | || [EXT] LADDER    ||
// || | @envelope      SENTINEL_LOCK | 0x00 Seed29 | 0x01..0xEF Ext | 0xF0..0xFF Fence | BATON=0x01 | 0x0341..0x0346    | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:isa_opcodes subsystems:3 class:c_header floor:3 leaf:0                  | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude.h, target.h, codes.h, registers/types.h | out: isa/{syndrome..isa}.h, track_2        | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Cross-ladder O(1) sealed joints ONLY: zero runtime *_is_ready() calls into Floor 0/1/2A/3A.   | || [M.6] INVAR 2   ||
// || |                3. W^X passive byte encoding only (never executes emitted bytes); 0xF0..0xFF trips 0x0342 HALT.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Psalms 50:21                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "These things hast thou done, and I kept silence; thou thoughtest that I was altogether such an one as      : || [Z:-1] ANCHOR   ||
// ||   :    thyself: but I will reprove thee, and set them in order before thine eyes."                                : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Numbers 31:22                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "however the gold, and the silver, the brass, the iron, the tin, and the lead,"                             : || [Z:-1] LIGHT    ||
// ||   : @principle     Anchor extensible paged opcodes, 29 seed primitives, and passive 3-ISA native CPU byte encoders: || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:f0914be6736b3b1646096df8:55ffe63303c3edba1e2ef9d2672369d2e94675a6f7872ada      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Sets OmniCode's growable dictionary of real computer instructions -- 29 core verbs   : || [M.8] HUMAN     ||
// ||   :     on page 0, 239 extension pages ready for growth, and exact CPU bytes for x86_64, AArch64, and RISC-V.     : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 3B Leaf 0 (0x01, Limb 0x0100) locking 16-bit paged       : || [M.8] ENGINE    ||
// ||   :     opcodes, sentinel fence 0xF0..0xFF, 16B/32B PODs, reg lowering, passive 3-ISA encoders & 0x0341..0x0346.  : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, paged opcode axioms, 3-ISA encoder contracts & V2 seal locked; yielding Static X -> Block 2.        : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Paged Opcodes Intake & PODs       | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 3B Leaf 0 Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 3B Leaf 0 foundation.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Floor 0/1/2A/3A Firewall     : Includes prelude.h, target.h, codes.h, registers/types.h & extern C.  | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, Limb 0x0100, 29 seed ops, 0x01..0xEF pages, fence & 0341..46.  | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 3 clamped valves & 16B/32B/8B/20B zero-pad ABI PODs.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience ISA model + verified class=c_header intake seal.        | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 3B Leaf 0 once-guard closed at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops re-entry cycles across syndrome.h..isa.h while anchoring clangd to isa/opcodes.h.             | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_ISA_OPCODES_H outside !__ASSEMBLER__ for full GAS .S parity.          | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 3B Leaf 0 16-bit paged opcodes, ext pages & 3-ISA native encoder. */                  // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_ISA_OPCODES_H                                                                        // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_ISA_OPCODES_H                                                                      // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0/1/2A/3A Intake Firewall & Extern-C Guard | Z=0 FIREWALL ]--------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls prelude.h, chassis/target.h, sentinels/codes.h, registers/types.h & opens extern "C".         | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps downward DAG acyclic (Floor 3B -> Floor 0/1/2A/3A) while importing OMNI_ARCH_* & RegBank ids. | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes ASM-safe bases before !__ASSEMBLER__; checks cross-ladder SEALED joints in O(1).           | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/chassis/target.h"                                                                                  // | || [O.2] TARGET    ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
#include "bedrock/registers/types.h"                                                                                 // | || [O.2] REG_TYP   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, Paged Opcode Space, 29 Seed Ops, 0x0341..0x0346 & Baton | Z=0 AXIOMS ]-----------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, Limb 0x0100, 16b page layout, 29 canonical seed opcodes, POD sizes, errors & 0x01.     | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Zero magic opcode IDs or byte ceilings leak past Block 2 across C, C++, ASM, Rust & Track 2.        | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe Leaf 0 constants; O.3.2 mirrors axioms as hoverable enums & fault-probe tokens. | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Limb, Paged Opcode Space, 29 Seed Ops, Error & Baton Pins ]----------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 3B Leaf 0 isa/opcodes ABI interface revision pin (Rev 5). */                              // | || [O.3.1] DOC_REV ||
#define OMNI_ISA_OPCODES_INTERFACE_REV OMNI_U_CONST(5)                                                             // ==| || [PIN] REV=5     ||
#ifndef OMNI_ISA_INTERFACE_REV                                                                                       // | || [O.3.1] IRV_IF  ||
/** @brief Canonical Track 0 Floor 3B ISA interface revision pinned to Rev 5 (5). */                                 // | || [O.3.1] DOC_IRV ||
#define OMNI_ISA_INTERFACE_REV OMNI_U_CONST(5)                                                                     // ==| || [PIN] IREV=5    ||
#endif /* OMNI_ISA_INTERFACE_REV */                                                                                  // | || [O.3.1] IRV_END ||
#if (OMNI_ISA_INTERFACE_REV != OMNI_ISA_OPCODES_INTERFACE_REV)                                                       // | || [O.3.1] CLM_IRV ||
#error "O.3 OMNI_ISA_INTERFACE_REV diverged from OMNI_ISA_OPCODES_INTERFACE_REV (5)"                                 // | || [O.3.1] ERR_IRV ||
#endif                                                                                                               // | || [O.3.1] END_IRV ||
#ifndef OMNI_ISA_BEDROCK_LIMB_BIT                                                                                    // | || [O.3.1] LMB_IF  ||
/** @brief Future Bedrock Bit 8 limb assignment for Floor 3B isa/ (0x0100 = 256, Wave D mount). */                   // | || [O.3.1] DOC_LMB ||
#define OMNI_ISA_BEDROCK_LIMB_BIT OMNI_U_CONST(0x0100)                                                             // ==| || [PIN] LIMB_100  ||
#endif /* OMNI_ISA_BEDROCK_LIMB_BIT */                                                                               // | || [O.3.1] LMB_END ||
/** @brief Illegal zero opcode (0x0000) that always fails closed cleanly. */                                         // | || [O.3.1] DOC_VOP ||
#define OMNI_ISA_OP_VOID OMNI_U_CONST(0x0000)                                                                        // | || [PIN] OP_VOID   ||
/** @brief Page 0x00: 29 asm_codes seed primitives (0x0001..0x001D) + open 0x001E..0x00EF. */                        // | || [O.3.1] DOC_P00 ||
#define OMNI_ISA_PAGE_SEED_CORE OMNI_U_CONST(0x00)                                                                   // | || [PIN] PG_SEED   ||
/** @brief Extension page bands (0x01..0xEF = 239 growable pages; 0xF0..0xFF sentinel fence). */                     // | || [O.3.1] DOC_PEX ||
#define OMNI_ISA_PAGE_BIT_SWAR OMNI_U_CONST(0x01)                                                                    // | || [PIN] PG_SWAR   ||
#define OMNI_ISA_PAGE_ATOMIC_SYNC OMNI_U_CONST(0x02)                                                                 // | || [PIN] PG_ATOM   ||
#define OMNI_ISA_PAGE_CSR_CAP OMNI_U_CONST(0x03)                                                                     // | || [PIN] PG_CSR    ||
#define OMNI_ISA_PAGE_MEM_BULK OMNI_U_CONST(0x04)                                                                    // | || [PIN] PG_MEMB   ||
#define OMNI_ISA_PAGE_INTEGRITY_CRYPTO OMNI_U_CONST(0x05)                                                            // | || [PIN] PG_CRYP   ||
#define OMNI_ISA_PAGE_CHRONO_PACER OMNI_U_CONST(0x06)                                                                // | || [PIN] PG_CHRN   ||
#define OMNI_ISA_PAGE_REEL_FLOW OMNI_U_CONST(0x07)                                                                   // | || [PIN] PG_REEL   ||
#define OMNI_ISA_PAGE_STD_GROWTH_MIN OMNI_U_CONST(0x08)                                                              // | || [PIN] PG_STDN   ||
#define OMNI_ISA_PAGE_STD_GROWTH_MAX OMNI_U_CONST(0x7F)                                                              // | || [PIN] PG_STDX   ||
#define OMNI_ISA_PAGE_TARGET_MIN OMNI_U_CONST(0x80)                                                                  // | || [PIN] PG_TGTN   ||
#define OMNI_ISA_PAGE_TARGET_MAX OMNI_U_CONST(0xEF)                                                                  // | || [PIN] PG_TGTX   ||
#define OMNI_ISA_EXT_PAGE_MIN OMNI_U_CONST(0x01)                                                                     // | || [PIN] EX_MIN    ||
#define OMNI_ISA_EXT_PAGE_MAX OMNI_U_CONST(0xEF)                                                                     // | || [PIN] EX_MAX    ||
#define OMNI_ISA_SENTINEL_PAGE_MIN OMNI_U_CONST(0xF0)                                                              // ==| || [PIN] SNT_PG    ||
#define OMNI_ISA_SUBOP_SENTINEL_MIN OMNI_U_CONST(0xF3)                                                             // ==| || [PIN] SNT_SUB   ||
/** @brief Compose & decompose 16-bit paged opcodes: (page_u8 << 8) | sub_op_u8. */                                  // | || [O.3.1] DOC_MK  ||
#define OMNI_ISA_MAKE_OPCODE(pg, sub) ((((pg) & 0xFFU) << 8) | ((sub) & 0xFFU))                                      // | || [PIN] MK_OP     ||
#define OMNI_ISA_OPCODE_PAGE(op) (((op) >> 8) & OMNI_U_CONST(0xFF))                                                  // | || [PIN] OP_PG     ||
#define OMNI_ISA_OPCODE_SUB(op) ((op) & OMNI_U_CONST(0xFF))                                                          // | || [PIN] OP_SUB    ||
/** @brief Immutable seed count, family count, target arch count & native byte ceilings. */                          // | || [O.3.1] DOC_CNT ||
#define OMNI_ISA_SEED_OP_COUNT OMNI_U_CONST(29)                                                                    // ==| || [PIN] SEED=29   ||
#define OMNI_ISA_FAMILY_COUNT OMNI_U_CONST(5)                                                                        // | || [PIN] FAM=5     ||
#define OMNI_ISA_TARGET_ARCH_COUNT OMNI_U_CONST(3)                                                                   // | || [PIN] ARCH=3    ||
#define OMNI_ISA_WIDTH_RUNG_COUNT OMNI_U_CONST(6)                                                                    // | || [PIN] WIDTH=6   ||
#define OMNI_ISA_WALL_POLICY_COUNT OMNI_U_CONST(4)                                                                   // | || [PIN] WALL=4    ||
#define OMNI_ISA_MAX_INST_BYTES_MIN OMNI_U_CONST(1)                                                                  // | || [PIN] INS_MN1   ||
#define OMNI_ISA_MAX_INST_BYTES_ABS OMNI_U_CONST(15)                                                               // ==| || [PIN] INS_15B   ||
#define OMNI_ISA_MACH_BUF_BYTES OMNI_U_CONST(16)                                                                     // | || [PIN] MBUF_16   ||
#define OMNI_ISA_MAX_SEQ_LEN OMNI_U_CONST(4)                                                                         // | || [PIN] SEQ_4     ||
#define OMNI_ISA_PAGE_DESC_MAGIC OMNI_U_CONST(0x49535047)                                                            // | || [PIN] ISPG_MG   ||
/** @brief Family 1 (Arithmetic & Bit-Ops, 7 seed ops: 0x0001..0x0007). */                                           // | || [O.3.1] DOC_F1  ||
#define OMNI_ISA_OP_ADD OMNI_U_CONST(0x0001)                                                                         // | || [OP] ADD        ||
#define OMNI_ISA_OP_SUBTRACT OMNI_U_CONST(0x0002)                                                                    // | || [OP] SUBTRACT   ||
#define OMNI_ISA_OP_MULTIPLY OMNI_U_CONST(0x0003)                                                                    // | || [OP] MULTIPLY   ||
#define OMNI_ISA_OP_DIVIDE OMNI_U_CONST(0x0004)                                                                      // | || [OP] DIVIDE     ||
#define OMNI_ISA_OP_NEGATE OMNI_U_CONST(0x0005)                                                                      // | || [OP] NEGATE     ||
#define OMNI_ISA_OP_ROT OMNI_U_CONST(0x0006)                                                                         // | || [OP] ROT        ||
#define OMNI_ISA_OP_BITSCAN OMNI_U_CONST(0x0007)                                                                     // | || [OP] BITSCAN    ||
/** @brief Family 2 (Logical & Bit-Lane Connectives, 7 seed ops: 0x0008..0x000E). */                                 // | || [O.3.1] DOC_F2  ||
#define OMNI_ISA_OP_WITH OMNI_U_CONST(0x0008)                                                                        // | || [OP] WITH       ||
#define OMNI_ISA_OP_OR OMNI_U_CONST(0x0009)                                                                          // | || [OP] OR         ||
#define OMNI_ISA_OP_EITHER OMNI_U_CONST(0x000A)                                                                      // | || [OP] EITHER     ||
#define OMNI_ISA_OP_WITHOUT OMNI_U_CONST(0x000B)                                                                     // | || [OP] WITHOUT    ||
#define OMNI_ISA_OP_NOT_BOTH OMNI_U_CONST(0x000C)                                                                    // | || [OP] NOT_BOTH   ||
#define OMNI_ISA_OP_NEITHER OMNI_U_CONST(0x000D)                                                                     // | || [OP] NEITHER    ||
#define OMNI_ISA_OP_CONSENSUS OMNI_U_CONST(0x000E)                                                                   // | || [OP] CONSENSUS  ||
/** @brief Family 3 (Memory, Bind & Scrub, 6 seed ops: 0x000F..0x0014). */                                           // | || [O.3.1] DOC_F3  ||
#define OMNI_ISA_OP_BIND OMNI_U_CONST(0x000F)                                                                        // | || [OP] BIND       ||
#define OMNI_ISA_OP_LOAD OMNI_U_CONST(0x0010)                                                                        // | || [OP] LOAD       ||
#define OMNI_ISA_OP_STORE OMNI_U_CONST(0x0011)                                                                       // | || [OP] STORE      ||
#define OMNI_ISA_OP_SWAP OMNI_U_CONST(0x0012)                                                                        // | || [OP] SWAP       ||
#define OMNI_ISA_OP_BALANCE OMNI_U_CONST(0x0013)                                                                     // | || [OP] BALANCE    ||
#define OMNI_ISA_OP_SCRUB OMNI_U_CONST(0x0014)                                                                       // | || [OP] SCRUB      ||
/** @brief Family 4 (Control Flow & Call Dispatch, 4 seed ops: 0x0015..0x0018). */                                   // | || [O.3.1] DOC_F4  ||
#define OMNI_ISA_OP_ACT OMNI_U_CONST(0x0015)                                                                         // | || [OP] ACT        ||
#define OMNI_ISA_OP_REPEAT OMNI_U_CONST(0x0016)                                                                      // | || [OP] REPEAT     ||
#define OMNI_ISA_OP_PLAY OMNI_U_CONST(0x0017)                                                                        // | || [OP] PLAY       ||
#define OMNI_ISA_OP_RETURN OMNI_U_CONST(0x0018)                                                                      // | || [OP] RETURN     ||
/** @brief Family 5 (Sanctuary, Wait, Fence, Guard & Halt, 5 seed ops: 0x0019..0x001D). */                           // | || [O.3.1] DOC_F5  ||
#define OMNI_ISA_OP_AWAIT OMNI_U_CONST(0x0019)                                                                       // | || [OP] AWAIT      ||
#define OMNI_ISA_OP_REST OMNI_U_CONST(0x001A)                                                                        // | || [OP] REST       ||
#define OMNI_ISA_OP_FENCE OMNI_U_CONST(0x001B)                                                                       // | || [OP] FENCE      ||
#define OMNI_ISA_OP_GUARD OMNI_U_CONST(0x001C)                                                                       // | || [OP] GUARD      ||
#define OMNI_ISA_OP_HALT OMNI_U_CONST(0x001D)                                                                        // | || [OP] HALT       ||
/** @brief Canonical extension-page opcodes & semantic aliases for direct native lowering. */                        // | || [O.3.1] DOC_EX  ||
#define OMNI_ISA_OP_CMP OMNI_U_CONST(0x0101)                                                                         // | || [OP] CMP        ||
#define OMNI_ISA_OP_SYSCALL OMNI_U_CONST(0x0301)                                                                     // | || [OP] SYSCALL    ||
#define OMNI_ISA_OP_CPUID OMNI_U_CONST(0x0302)                                                                       // | || [OP] CPUID      ||
#define OMNI_ISA_OP_PAUSE OMNI_ISA_OP_AWAIT                                                                          // | || [OP] AL_PAUSE   ||
#define OMNI_ISA_OP_TRIPWIRE OMNI_ISA_OP_HALT                                                                        // | || [OP] AL_TRIP    ||
#define OMNI_ISA_OP_RET OMNI_ISA_OP_RETURN                                                                           // | || [OP] AL_RET     ||
#define OMNI_ISA_OP_NOP OMNI_ISA_OP_BALANCE                                                                          // | || [OP] AL_NOP     ||
#define OMNI_ISA_OP_SUB OMNI_ISA_OP_SUBTRACT                                                                         // | || [OP] AL_SUB     ||
#define OMNI_ISA_OP_AND OMNI_ISA_OP_WITH                                                                             // | || [OP] AL_AND     ||
#define OMNI_ISA_OP_XOR OMNI_ISA_OP_EITHER                                                                           // | || [OP] AL_XOR     ||
/** @brief Leaf 0 mode lane bits (0x01 PAGED | 0x02 REGLOW | 0x04 ENCODE | 0x08 SENTINEL_LOCK). */                   // | || [O.3.1] DOC_MOD ||
#define OMNI_ISA_OPCODES_MODE_PAGED OMNI_U_CONST(0x01)                                                               // | || [PIN] M_PAGED   ||
#define OMNI_ISA_OPCODES_MODE_REGLOW OMNI_U_CONST(0x02)                                                              // | || [PIN] M_REGLOW  ||
#define OMNI_ISA_OPCODES_MODE_ENCODE OMNI_U_CONST(0x04)                                                              // | || [PIN] M_ENCODE  ||
#define OMNI_ISA_OPCODES_MODE_SENTINEL_LOCK OMNI_U_CONST(0x08)                                                     // ==| || [PIN] S_LOCK    ||
#define OMNI_ISA_OPCODES_MODE_ALL OMNI_U_CONST(0x0F)                                                               // ==| || [PIN] MODE_0F   ||
/** @brief Required upstream cross-ladder compile-time masks (Floor 0 0xFF, Floor 2A 0x01). */                       // | || [O.3.1] DOC_UP  ||
#define OMNI_ISA_OPCODES_UPSTREAM_PRELUDE_MASK OMNI_U_CONST(0xFF)                                                    // | || [PIN] UP_PRE    ||
#define OMNI_ISA_OPCODES_UPSTREAM_CODES_BIT OMNI_U_CONST(0x01)                                                       // | || [PIN] UP_COD    ||
/** @brief Floor 3B Leaf 0 DAG bit & cumulative baton mask (0x01 = opcodes.h). */                                    // | || [O.3.1] DOC_BT  ||
#define OMNI_ISA_OPCODES_LEAF_BIT OMNI_U_CONST(0x01)                                                                 // | || [PIN] LEAF_01   ||
#define OMNI_ISA_OPCODES_BATON_BIT OMNI_ISA_OPCODES_LEAF_BIT                                                       // ==| || [PIN] BATON_01  ||
#define OMNI_ISA_OPCODES_CUMULATIVE_MASK OMNI_U_CONST(0x01)                                                        // ==| || [PIN] CUMUL_01  ||
#define OMNI_ISA_OPCODES_BATON_MASK OMNI_ISA_OPCODES_CUMULATIVE_MASK                                                 // | || [PIN] BMASK_01  ||
/** @brief Exact ABI POD byte sizes for Leaf 0 (8B cfg, 20B FC, 16B desc/opnd/plan, 32B inst). */                    // | || [O.3.1] DOC_SZ  ||
#define OMNI_ISA_OPCODES_CFG_BYTES OMNI_U_CONST(8)                                                                   // | || [PIN] CFG_8B    ||
#define OMNI_ISA_OPCODES_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                          // | || [PIN] FC_20B    ||
#define OMNI_ISA_OP_DESC_BYTES OMNI_U_CONST(16)                                                                    // ==| || [PIN] OPD_16B   ||
#define OMNI_ISA_PAGE_DESC_BYTES OMNI_U_CONST(16)                                                                  // ==| || [PIN] PGD_16B   ||
#define OMNI_ISA_OPERAND_BYTES OMNI_U_CONST(16)                                                                    // ==| || [PIN] OPN_16B   ||
#define OMNI_ISA_MACH_INST_BYTES OMNI_U_CONST(32)                                                                  // ==| || [PIN] MCH_32B   ||
#define OMNI_ISA_LOWERING_PLAN_BYTES OMNI_U_CONST(16)                                                              // ==| || [PIN] PLN_16B   ||
/** @brief Exact Rank-0 error codes for bedrock/isa/opcodes.h (0x0341..0x0346). */                                   // | || [O.3.1] DOC_EC  ||
#define OMNI_ISA_OPCODES_ERR_VOID_REV OMNI_U_CONST(0x0341)                                                           // | || [ERR] 0x0341    ||
#define OMNI_ISA_OPCODES_ERR_SENTINEL_LOCK OMNI_U_CONST(0x0342)                                                      // | || [ERR] 0x0342    ||
#define OMNI_ISA_OPCODES_ERR_UNKNOWN_OP OMNI_U_CONST(0x0343)                                                         // | || [ERR] 0x0343    ||
#define OMNI_ISA_OPCODES_ERR_ENCODE_BOUNDS OMNI_U_CONST(0x0344)                                                      // | || [ERR] 0x0344    ||
#define OMNI_ISA_OPCODES_ERR_CFG_CORRIDOR OMNI_U_CONST(0x0345)                                                       // | || [ERR] 0x0345    ||
#define OMNI_ISA_OPCODES_ERR_AWAIT_HOLD OMNI_U_CONST(0x0346)                                                         // | || [ERR] 0x0346    ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors, Families, Widths, Walls & Fault Probes (!__ASSEMBLER__) ]----------------- | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirroring immutable Floor 3B Leaf 0 axioms for IDE tooling. */                             // | || [O.3.2] DOC_AX  ||
enum omnicode_isa_opcodes_axioms {                                                                                   // | || [O.3.2] EN_AX   ||
  OMNI_ISA_OPCODES_AXIOM_REV = 5,        /**< Immutable Rev 5 Leaf 0 ABI version pin. */                             // | || [AX] REV=5      ||
  OMNI_ISA_OPCODES_AXIOM_SEED = 29,      /**< Canonical Page 0x00 seed opcode count (29). */                         // | || [AX] SEED=29    ||
  OMNI_ISA_OPCODES_AXIOM_MAX_INST = 15,  /**< Hardware x86_64 instruction byte ceiling (15 B). */                    // | || [AX] INST=15    ||
  OMNI_ISA_OPCODES_AXIOM_DESC_B = 16,    /**< Fixed 16B op_desc / page_desc / operand / plan POD. */                 // | || [AX] DESC=16    ||
  OMNI_ISA_OPCODES_AXIOM_MACH_B = 32,    /**< Fixed 32B omnicode_mach_inst_t passive byte POD. */                    // | || [AX] MACH=32    ||
  OMNI_ISA_OPCODES_AXIOM_CFG_B = 8,      /**< Fixed 8B Leaf 0 policy POD size. */                                    // | || [AX] CFG=8      ||
  OMNI_ISA_OPCODES_AXIOM_FC_B = 20,      /**< Fixed 20B Leaf 0 Flight Card size. */                                  // | || [AX] FC=20      ||
  OMNI_ISA_OPCODES_AXIOM_BATON = 0x01    /**< Floor 3B Leaf 0 baton bit (0x01). */                                   // | || [AX] BATON=0X01 ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Five canonical OmniCode seed opcode families matching data/abi/asm_codes. */                              // | || [O.3.2] DOC_FM  ||
typedef enum omnicode_isa_family {                                                                                   // | || [O.3.2] EN_FM   ||
  OMNI_ISA_FAM_ARITH = 0,     /**< 0: Arithmetic & bit-ops (7 seed ops: ADD..BITSCAN). */                            // | || [FM] ARITH=0    ||
  OMNI_ISA_FAM_LOGIC = 1,     /**< 1: Connectives & SWAR logic (7 seed ops: WITH..CONSENSUS). */                     // | || [FM] LOGIC=1    ||
  OMNI_ISA_FAM_MEM_BIND = 2,  /**< 2: Binding, RegBank load/store & scrub (6 ops: BIND..SCRUB). */                   // | || [FM] MEM=2      ||
  OMNI_ISA_FAM_CONTROL = 3,   /**< 3: Control flow & call link (4 seed ops: ACT..RETURN). */                         // | || [FM] CTRL=3     ||
  OMNI_ISA_FAM_SANCTUARY = 4  /**< 4: Sanctuary wait, fence, shield & halt (5 ops: AWAIT..HALT). */                  // | || [FM] SANCT=4    ||
} omnicode_isa_family_t;                                                                                             // | || [O.3.2] END_FM  ||
/** @brief Four overflow wall policies matching Floor 2C trit/types.h & asm_codes. */                                // | || [O.3.2] DOC_WL  ||
typedef enum omnicode_isa_wall_policy {                                                                              // | || [O.3.2] EN_WL   ||
  OMNI_ISA_WALL_TRAP = 0,  /**< 0: Trap on overflow/underflow (default strict wall). */                              // | || [WL] TRAP=0     ||
  OMNI_ISA_WALL_SAT = 1,   /**< 1: Clamp saturating at signed/unsigned min or max. */                                // | || [WL] SAT=1      ||
  OMNI_ISA_WALL_WRAP = 2,  /**< 2: Modular two's-complement wrap. */                                                 // | || [WL] WRAP=2     ||
  OMNI_ISA_WALL_CARRY = 3  /**< 3: Emit explicit carry/borrow lane into pair/flag. */                                // | || [WL] CARRY=3    ||
} omnicode_isa_wall_policy_t;                                                                                        // | || [O.3.2] END_WL  ||
/** @brief Operand discriminator kind for 16B omnicode_isa_operand_t PODs. */                                        // | || [O.3.2] DOC_OK  ||
typedef enum omnicode_isa_operand_kind {                                                                             // | || [O.3.2] EN_OK   ||
  OMNI_ISA_OPND_NONE = 0,  /**< 0: Unused / 0-operand slot. */                                                       // | || [OK] NONE=0     ||
  OMNI_ISA_OPND_REG = 1,   /**< 1: Signed OmniCode register slot (-13..0..+13). */                                   // | || [OK] REG=1      ||
  OMNI_ISA_OPND_IMM = 2,   /**< 2: Immediate 64-bit integer constant. */                                             // | || [OK] IMM=2      ||
  OMNI_ISA_OPND_CSR = 3    /**< 3: Negative CSR register lane (-1..-13). */                                          // | || [OK] CSR=3      ||
} omnicode_isa_operand_kind_t;                                                                                       // | || [O.3.2] END_OK  ||
/** @brief Bit flags on omnicode_isa_op_desc_t.enc_flags and omnicode_mach_inst_t.flags. */                          // | || [O.3.2] DOC_EF  ||
#define OMNI_ISA_ENC_FLAG_DIRECT ((uint8_t)OMNI_U_CONST(0x01))                                                       // | || [PIN] EF_DIR    ||
#define OMNI_ISA_ENC_FLAG_COMPOSITE ((uint8_t)OMNI_U_CONST(0x02))                                                    // | || [PIN] EF_CMP    ||
#define OMNI_ISA_ENC_FLAG_PRIV_KERN ((uint8_t)OMNI_U_CONST(0x04))                                                    // | || [PIN] EF_KRN    ||
#define OMNI_ISA_ENC_FLAG_ZERO_OP ((uint8_t)OMNI_U_CONST(0x08))                                                      // | || [PIN] EF_ZOP    ||
#define OMNI_ISA_ENC_FLAG_REG_REG ((uint8_t)OMNI_U_CONST(0x10))                                                      // | || [PIN] EF_RR     ||
#define OMNI_ISA_ENC_FLAG_REG_IMM ((uint8_t)OMNI_U_CONST(0x20))                                                      // | || [PIN] EF_RI     ||
#define OMNI_ISA_ENC_FLAG_UNARY ((uint8_t)OMNI_U_CONST(0x40))                                                        // | || [PIN] EF_UN     ||
#define OMNI_ISA_ENC_FLAG_WX_PASSIVE ((uint8_t)OMNI_U_CONST(0x80))                                                   // | || [PIN] EF_WXP    ||
/** @brief Fault-probe tokens for Section 2 never-fail tests (0x0341..0x0346). */                                    // | || [O.3.2] DOC_FP  ||
#define OMNI_ISA_OPCODES_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                 // | || [PIN] VOID_16   ||
#define OMNI_ISA_OPCODES_VOID_REV0 ((uint16_t)OMNI_U_CONST(0))                                                       // | || [PIN] VOID_0    ||
#define OMNI_ISA_OPCODES_STALE_REV4 ((uint16_t)OMNI_U_CONST(4))                                                      // | || [PIN] STALE_4   ||
#define OMNI_ISA_OPCODES_POISON_NO_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                // | || [PIN] NO_LK     ||
#define OMNI_ISA_OPCODES_POISON_HIGH_MODE ((uint8_t)OMNI_U_CONST(0x1F))                                              // | || [PIN] HI_MD     ||
#define OMNI_ISA_OPCODES_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                 // | || [PIN] NRW_0B    ||
#define OMNI_ISA_OPCODES_POISON_FENCE_OP ((uint16_t)OMNI_U_CONST(0xF300))                                            // | || [PIN] FNC_OP    ||
#define OMNI_ISA_OPCODES_POISON_SUB_OP ((uint16_t)OMNI_U_CONST(0x00F3))                                              // | || [PIN] FNC_SB    ||
/** @brief Named Block 2 constants hoisted for zero-literal Block 3 ROM & 3-ISA encoding. */                         // | || [O.3.2] DOC_EC  ||
enum omnicode_isa_enc_const {                                                                                        // | || [O.3.2] EN_EC   ||
  OMNI_ISA_W4 = 4, OMNI_ISA_W8 = 8, OMNI_ISA_W16 = 16, OMNI_ISA_W32 = 32,                                            // | || [EC] WIDTHS_1   ||
  OMNI_ISA_W64 = 64, OMNI_ISA_W128 = 128, OMNI_ISA_BAND_STD = 8, OMNI_ISA_BAND_TGT = 9,                              // | || [EC] WIDTHS_2   ||
  OMNI_ISA_ARCH_MASK_ALL = 7, OMNI_ISA_POS_REGS = 13, OMNI_ISA_K_AR2 = 2, OMNI_ISA_K_SQ2 = 2,                        // | || [EC] BAND_REG   ||
  OMNI_ISA_K_SQ3 = 3, OMNI_ISA_K_W3F = 0x3F, OMNI_ISA_K_W3E = 0x3E, OMNI_ISA_K_W10 = 0x10,                           // | || [EC] ROM_1      ||
  OMNI_ISA_K_L0F = 0x0F, OMNI_ISA_K_L04 = 0x04, OMNI_ISA_K_E91 = 0x91, OMNI_ISA_K_E92 = 0x92,                        // | || [EC] ROM_2      ||
  OMNI_ISA_K_E82 = 0x82, OMNI_ISA_K_E89 = 0x89, OMNI_ISA_K_E8D = 0x8D, OMNI_ISA_K_B2 = 2,                            // | || [EC] ROM_3      ||
  OMNI_ISA_K_B3 = 3, OMNI_ISA_K_B4 = 4, OMNI_ISA_K_B5 = 5, OMNI_ISA_K_B6 = 6,                                        // | || [EC] ROM_4      ||
  OMNI_ISA_K_B7 = 7, OMNI_ISA_WBIT_4 = 0x01, OMNI_ISA_WBIT_8 = 0x02, OMNI_ISA_WBIT_16 = 0x04,                        // | || [EC] WBITS_1    ||
  OMNI_ISA_WBIT_32 = 0x08, OMNI_ISA_WBIT_64 = 0x10, OMNI_ISA_WBIT_128 = 0x20,                                        // | || [EC] WBITS_2    ||
  OMNI_ISA_BYTE_MASK = 0xFF, OMNI_ISA_SH8 = 8, OMNI_ISA_SH16 = 16, OMNI_ISA_SH24 = 24,                               // | || [EC] SHIFTS_1   ||
  OMNI_ISA_A64_ZR = 31, OMNI_ISA_REG5_MASK = 31, OMNI_ISA_REG3_MASK = 7, OMNI_ISA_SH2 = 2,                           // | || [EC] SHIFTS_2   ||
  OMNI_ISA_SH3 = 3, OMNI_ISA_SH5 = 5, OMNI_ISA_SH7 = 7, OMNI_ISA_SH12 = 12,                                          // | || [EC] BIT_SH1    ||
  OMNI_ISA_SH15 = 15, OMNI_ISA_SH20 = 20, OMNI_ISA_SH25 = 25                                                         // | || [EC] BIT_SH2    ||
};                                                                                                                   // | || [O.3.2] END_EC  ||
/** @brief Physical 3-ISA register numbers for OmniCode slots +1..+13 (x86_64/ARM64/RV64). */                        // | || [O.3.2] DOC_RG  ||
enum omnicode_isa_hw_reg_id {                                                                                        // | || [O.3.2] EN_RG   ||
  OMNI_HW_R0 = 0, OMNI_HW_R1 = 1, OMNI_HW_R2 = 2, OMNI_HW_R3 = 3, OMNI_HW_R4 = 4, OMNI_HW_R5 = 5,                    // | || [RG] R0..R5     ||
  OMNI_HW_R6 = 6, OMNI_HW_R7 = 7, OMNI_HW_R8 = 8, OMNI_HW_R9 = 9, OMNI_HW_R10 = 10,                                  // | || [RG] R6..R10    ||
  OMNI_HW_R11 = 11, OMNI_HW_R12 = 12, OMNI_HW_R13 = 13, OMNI_HW_R14 = 14, OMNI_HW_R15 = 15,                          // | || [RG] R11..R15   ||
  OMNI_HW_R16 = 16, OMNI_HW_R17 = 17, OMNI_HW_R18 = 18, OMNI_HW_R19 = 19, OMNI_HW_R20 = 20,                          // | || [RG] R16..R20   ||
  OMNI_HW_R21 = 21, OMNI_HW_R30 = 30                                                                                 // | || [RG] R21..R30   ||
};                                                                                                                   // | || [O.3.2] END_RG  ||
/** @brief Native x86_64, AArch64 & RISC-V 64 instruction byte/word constants (W^X-passive). */                      // | || [O.3.2] DOC_MC  ||
#define OMNI_X86_REX_W OMNI_U_CONST(0x48)                                                                            // | || [MC] X_REXW     ||
#define OMNI_X86_MODRM_REG OMNI_U_CONST(0xC0)                                                                        // | || [MC] X_MRM      ||
#define OMNI_X86_MODRM_NEG OMNI_U_CONST(0xD8)                                                                        // | || [MC] X_MRMN     ||
#define OMNI_X86_OP_0F OMNI_U_CONST(0x0F)                                                                            // | || [MC] X_0F       ||
#define OMNI_X86_OP_AE OMNI_U_CONST(0xAE)                                                                            // | || [MC] X_AE       ||
#define OMNI_X86_OP_ADD OMNI_U_CONST(0x01)                                                                           // | || [MC] X_ADD      ||
#define OMNI_X86_OP_SUB OMNI_U_CONST(0x29)                                                                           // | || [MC] X_SUB      ||
#define OMNI_X86_OP_AND OMNI_U_CONST(0x21)                                                                           // | || [MC] X_AND      ||
#define OMNI_X86_OP_OR OMNI_U_CONST(0x09)                                                                            // | || [MC] X_OR       ||
#define OMNI_X86_OP_XOR OMNI_U_CONST(0x31)                                                                           // | || [MC] X_XOR      ||
#define OMNI_X86_OP_MOV OMNI_U_CONST(0x89)                                                                           // | || [MC] X_MOV      ||
#define OMNI_X86_OP_MOV_IMM32 OMNI_U_CONST(0xC7)                                                                     // | || [MC] X_MOVI     ||
#define OMNI_X86_OP_UNARY_GRP3 OMNI_U_CONST(0xF7)                                                                    // | || [MC] X_GRP3     ||
#define OMNI_X86_OP_CMP OMNI_U_CONST(0x39)                                                                           // | || [MC] X_CMP      ||
#define OMNI_X86_PAUSE_B0 OMNI_U_CONST(0xF3)                                                                         // | || [MC] X_PAB0     ||
#define OMNI_X86_PAUSE_B1 OMNI_U_CONST(0x90)                                                                         // | || [MC] X_PAB1     ||
#define OMNI_X86_PAUSE_W OMNI_U_CONST(0x000090F3)                                                                    // | || [MC] X_PAW      ||
#define OMNI_X86_MFENCE_B2 OMNI_U_CONST(0xF0)                                                                        // | || [MC] X_MFB2     ||
#define OMNI_X86_MFENCE_W OMNI_U_CONST(0x00F0AE0F)                                                                   // | || [MC] X_MFW      ||
#define OMNI_X86_LFENCE_B2 OMNI_U_CONST(0xE8)                                                                        // | || [MC] X_LFB2     ||
#define OMNI_X86_LFENCE_W OMNI_U_CONST(0x00E8AE0F)                                                                   // | || [MC] X_LFW      ||
#define OMNI_X86_UD2_B1 OMNI_U_CONST(0x0B)                                                                           // | || [MC] X_UDB1     ||
#define OMNI_X86_UD2_W OMNI_U_CONST(0x00000B0F)                                                                      // | || [MC] X_UDW      ||
#define OMNI_X86_HLT_B0 OMNI_U_CONST(0xF4)                                                                           // | || [MC] X_HLB0     ||
#define OMNI_X86_RET_B0 OMNI_U_CONST(0xC3)                                                                           // | || [MC] X_RTB0     ||
#define OMNI_X86_NOP_B0 OMNI_U_CONST(0x90)                                                                           // | || [MC] X_NPB0     ||
#define OMNI_X86_SYSCALL_B1 OMNI_U_CONST(0x05)                                                                       // | || [MC] X_SYB1     ||
#define OMNI_X86_SYSCALL_W OMNI_U_CONST(0x0000050F)                                                                  // | || [MC] X_SYW      ||
#define OMNI_X86_CPUID_B1 OMNI_U_CONST(0xA2)                                                                         // | || [MC] X_CPB1     ||
#define OMNI_X86_CPUID_W OMNI_U_CONST(0x0000A20F)                                                                    // | || [MC] X_CPW      ||
#define OMNI_A64_YIELD_W OMNI_U_CONST(0xD503203F)                                                                    // | || [MC] A_YLD      ||
#define OMNI_A64_DSB_SY_W OMNI_U_CONST(0xD5033FBF)                                                                   // | || [MC] A_DSB      ||
#define OMNI_A64_CSDB_W OMNI_U_CONST(0xD503229F)                                                                     // | || [MC] A_CSD      ||
#define OMNI_A64_BRK0_W OMNI_U_CONST(0xD4200000)                                                                     // | || [MC] A_BRK      ||
#define OMNI_A64_WFI_W OMNI_U_CONST(0xD503207F)                                                                      // | || [MC] A_WFI      ||
#define OMNI_A64_RET_W OMNI_U_CONST(0xD65F03C0)                                                                      // | || [MC] A_RET      ||
#define OMNI_A64_NOP_W OMNI_U_CONST(0xD503201F)                                                                      // | || [MC] A_NOP      ||
#define OMNI_A64_SVC0_W OMNI_U_CONST(0xD4000001)                                                                     // | || [MC] A_SVC      ||
#define OMNI_A64_MIDR_W OMNI_U_CONST(0xD5380000)                                                                     // | || [MC] A_MID      ||
#define OMNI_A64_ADD_BASE OMNI_U_CONST(0x8B000000)                                                                   // | || [MC] A_ADD      ||
#define OMNI_A64_SUB_BASE OMNI_U_CONST(0xCB000000)                                                                   // | || [MC] A_SUB      ||
#define OMNI_A64_AND_BASE OMNI_U_CONST(0x8A000000)                                                                   // | || [MC] A_AND      ||
#define OMNI_A64_ORR_BASE OMNI_U_CONST(0xAA000000)                                                                   // | || [MC] A_ORR      ||
#define OMNI_A64_EOR_BASE OMNI_U_CONST(0xCA000000)                                                                   // | || [MC] A_EOR      ||
#define OMNI_A64_MOV_BASE OMNI_U_CONST(0xAA0003E0)                                                                   // | || [MC] A_MOV      ||
#define OMNI_A64_MOVZ_BASE OMNI_U_CONST(0xD2800000)                                                                  // | || [MC] A_MOVZ     ||
#define OMNI_A64_NEG_BASE OMNI_U_CONST(0xCB0003E0)                                                                   // | || [MC] A_NEG      ||
#define OMNI_A64_CMP_BASE OMNI_U_CONST(0xEB00001F)                                                                   // | || [MC] A_CMP      ||
#define OMNI_RV64_PAUSE_W OMNI_U_CONST(0x0100000F)                                                                   // | || [MC] R_PAU      ||
#define OMNI_RV64_FENCE_W OMNI_U_CONST(0x0FF0000F)                                                                   // | || [MC] R_FNC      ||
#define OMNI_RV64_GUARD_W OMNI_U_CONST(0x0330000F)                                                                   // | || [MC] R_GRD      ||
#define OMNI_RV64_EBREAK_W OMNI_U_CONST(0x00100073)                                                                  // | || [MC] R_EBK      ||
#define OMNI_RV64_WFI_W OMNI_U_CONST(0x10500073)                                                                     // | || [MC] R_WFI      ||
#define OMNI_RV64_RET_W OMNI_U_CONST(0x00008067)                                                                     // | || [MC] R_RET      ||
#define OMNI_RV64_NOP_W OMNI_U_CONST(0x00000013)                                                                     // | || [MC] R_NOP      ||
#define OMNI_RV64_ECALL_W OMNI_U_CONST(0x00000073)                                                                   // | || [MC] R_ECL      ||
#define OMNI_RV64_CSRR_W OMNI_U_CONST(0xC0002573)                                                                    // | || [MC] R_CSR      ||
#define OMNI_RV64_OP_REG OMNI_U_CONST(0x33)                                                                          // | || [MC] R_OPR      ||
#define OMNI_RV64_OP_IMM OMNI_U_CONST(0x13)                                                                          // | || [MC] R_OPI      ||
#define OMNI_RV64_F7_SUB OMNI_U_CONST(0x20)                                                                          // | || [MC] R_F7S      ||
#define OMNI_RV64_F3_AND OMNI_U_CONST(7)                                                                             // | || [MC] R_F3A      ||
#define OMNI_RV64_F3_OR OMNI_U_CONST(6)                                                                              // | || [MC] R_F3O      ||
#define OMNI_RV64_F3_XOR OMNI_U_CONST(4)                                                                             // | || [MC] R_F3X      ||
#define OMNI_RV64_F3_SLT OMNI_U_CONST(2)                                                                             // | || [MC] R_F3C      ||
#define OMNI_RV64_NEG_BASE OMNI_U_CONST(0x40000033)                                                                  // | || [MC] R_NEG      ||
#define OMNI_RV64_IMM12_MASK OMNI_U_CONST(0xFFF)                                                                     // | || [MC] R_IM12     ||
#define OMNI_ISA_IMM32_MAX ((uint64_t)0x7FFFFFFFULL)                                                                 // | || [MC] IMM_32     ||
#define OMNI_ISA_IMM16_MAX ((uint64_t)0xFFFFULL)                                                                     // | || [MC] IMM_16     ||
#define OMNI_ISA_IMM11_MAX ((uint64_t)0x7FFULL)                                                                      // | || [MC] IMM_11     ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Clamps & Fixed 16B/32B/8B/20B Opcodes PODs | Z=0 FALLBACK ]-------------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 3 Leaf 0 valves & defines 16B/32B/8B/20B zero-pad PODs.         | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps mode_mask, seed_count & max_inst_bytes bound to config/bedrock_config.toml with zero drift.   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps valves; O.4.3 defines provenance, status & fixed-width PODs.      | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 0 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_ISA_OPCODES_HAS_GEN_CONFIG 1                                                                            // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_ISA_OPCODES_HAS_GEN_CONFIG                                                                              // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_ISA_OPCODES_HAS_GEN_CONFIG 0                                                                            // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 3B Leaf 0 O.4.1 intake seam. */                             // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_ISA_OPCODES_HAS_GEN_CONFIG                                                  // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if !defined(OMNI_ISA_OPCODES_DEF_MODE_MASK) && defined(OMNI_ISA_OPCODES_DEF_MODE_HEX)                               // | || [O.4.1] BR_HEX  ||
#define OMNI_ISA_OPCODES_DEF_MODE_MASK OMNI_ISA_OPCODES_DEF_MODE_HEX                                                 // | || [O.4.1] SET_BHX ||
#endif                                                                                                               // | || [O.4.1] END_BHX ||
#if (OMNI_ISA_OPCODES_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                       // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_ISA_OPCODES_CFG_INJECTED 1                                                                              // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_ISA_OPCODES_DEF_MODE_MASK) || defined(OMNI_ISA_OPCODES_SEED_COUNT)                                // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or SEED_COUNT override was set. */                       // | || [O.4.1] DOC_IN2 ||
#define OMNI_ISA_OPCODES_CFG_INJECTED 1                                                                              // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_ISA_OPCODES_MAX_INST_BYTES)                                                                       // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D MAX_INST_BYTES override was set. */                                    // | || [O.4.1] DOC_IN3 ||
#define OMNI_ISA_OPCODES_CFG_INJECTED 1                                                                              // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 fallback defaults apply. */                            // | || [O.4.1] DOC_IN0 ||
#define OMNI_ISA_OPCODES_CFG_INJECTED 0                                                                              // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined ISA Opcodes Policy Valves & Immutable O.3 Axiom Clamps ]------------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_ISA_OPCODES_DEF_MODE_MASK                                                                               // | || [O.4.2] IF_MOD  ||
#define OMNI_ISA_OPCODES_DEF_MODE_MASK OMNI_ISA_OPCODES_MODE_ALL                                                     // | || [DFLT] MOD=0X0F ||
#endif                                                                                                               // | || [O.4.2] END_MOD ||
#ifndef OMNI_ISA_OPCODES_SEED_COUNT                                                                                  // | || [O.4.2] IF_SED  ||
#define OMNI_ISA_OPCODES_SEED_COUNT OMNI_ISA_SEED_OP_COUNT                                                           // | || [DFLT] SEED=29  ||
#endif                                                                                                               // | || [O.4.2] END_SED ||
#ifndef OMNI_ISA_OPCODES_MAX_INST_BYTES                                                                              // | || [O.4.2] IF_MXI  ||
#define OMNI_ISA_OPCODES_MAX_INST_BYTES OMNI_ISA_MAX_INST_BYTES_ABS                                                  // | || [DFLT] MAX=15   ||
#endif                                                                                                               // | || [O.4.2] END_MXI ||
#if (OMNI_ISA_OPCODES_DEF_MODE_MASK > OMNI_ISA_OPCODES_MODE_ALL)                                                     // | || [O.4.2] CLM_MHI ||
#error "O.4 OMNI_ISA_OPCODES_DEF_MODE_MASK breached O.3 4-bit ceiling (0x0F)"                                        // | || [O.4.2] ERR_MHI ||
#endif                                                                                                               // | || [O.4.2] END_CMH ||
#if ((OMNI_ISA_OPCODES_DEF_MODE_MASK & OMNI_ISA_OPCODES_MODE_SENTINEL_LOCK) == 0U)                                   // | || [O.4.2] CLM_MLK ||
#error "O.4 OMNI_ISA_OPCODES_DEF_MODE_MASK disarmed mandatory bit 3 SENTINEL_LOCK (0x08)"                            // | || [O.4.2] ERR_MLK ||
#endif                                                                                                               // | || [O.4.2] END_CML ||
#if (OMNI_ISA_OPCODES_SEED_COUNT != OMNI_ISA_SEED_OP_COUNT)                                                          // | || [O.4.2] CLM_SED ||
#error "O.4 OMNI_ISA_OPCODES_SEED_COUNT must equal canonical Page 0x00 seed count (29)"                              // | || [O.4.2] ERR_SED ||
#endif                                                                                                               // | || [O.4.2] END_CSD ||
#if (OMNI_ISA_OPCODES_MAX_INST_BYTES < OMNI_ISA_MAX_INST_BYTES_MIN)                                                  // | || [O.4.2] CLM_ILO ||
#error "O.4 OMNI_ISA_OPCODES_MAX_INST_BYTES breached lower bound (1)"                                                // | || [O.4.2] ERR_ILO ||
#endif                                                                                                               // | || [O.4.2] END_CIL ||
#if (OMNI_ISA_OPCODES_MAX_INST_BYTES > OMNI_ISA_MAX_INST_BYTES_ABS)                                                  // | || [O.4.2] CLM_IHI ||
#error "O.4 OMNI_ISA_OPCODES_MAX_INST_BYTES breached x86_64 15B ceiling"                                             // | || [O.4.2] ERR_IHI ||
#endif                                                                                                               // | || [O.4.2] END_CIH ||
// || | ---[ O.4.3: Twin-Rail Enums & Portable Zero-Pad 16B/32B/8B/20B Opcodes PODs ]---------------------------------- | || [O.4.3] PODS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Orthogonal 2-bit provenance bitmask (FALLBACK=0, CONFIG=1, DATA=2, CONFIG_DATA=3). */                     // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_isa_opcodes_source OMNI_ENUM_U32 {                                                             // | || [O.4.3] EN_SRC  ||
  OMNI_ISA_OPCODES_SRC_FALLBACK = 0,    /**< Pure O.4.2 survival fallback (0:AWAIT). */                              // | || [O.4.3] SRC_FLB ||
  OMNI_ISA_OPCODES_SRC_CONFIG = 1,      /**< Config bit: header/-D or config/ (0:AWAIT). */                          // | || [O.4.3] SRC_CFG ||
  OMNI_ISA_OPCODES_SRC_DATA = 2,        /**< Data bit: caller or data/abi/ payload. */                               // | || [O.4.3] SRC_DAT ||
  OMNI_ISA_OPCODES_SRC_CONFIG_DATA = 3  /**< Combined CONFIG|DATA overlay (0:AWAIT). */                              // | || [O.4.3] SRC_CFD ||
} omnicode_isa_opcodes_source_t;                                                                                     // | || [O.4.3] END_SRC ||
/** @brief Quad-state -SI control status for Floor 3B Leaf 0 isa/opcodes (+1/0/-1/-2). */                            // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_isa_opcodes_status {                                                                           // | || [O.4.3] EN_ST   ||
  OMNI_ISA_OPCODES_PROCEED = 1,   /**< +1:PROCEED: opcode, page, reg lower & bytes verified. */                      // | || [+1] PROCEED    ||
  OMNI_ISA_OPCODES_AWAIT = 0,     /**< 0:AWAIT: fallback/config hold or narrowed mode (0x0346). */                   // | || [0] AWAIT       ||
  OMNI_ISA_OPCODES_ROLLBACK = -1, /**< -1:ROLLBACK: unknown op/page/width/operand (0343..45). */                     // | || [-1] ROLLBACK   ||
  OMNI_ISA_OPCODES_HALT = -2      /**< NULL:HALT (-2): void rev or sentinel fence (0341..42). */                     // | || [NULL] HALT     ||
} omnicode_isa_opcodes_status_t;                                                                                     // | || [O.4.3] END_ST  ||
/** @brief Quad-state CPI- perceptual clarity rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                   // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_isa_opcodes_cpi_signal {                                                                       // | || [O.4.3] EN_CPI  ||
  OMNI_ISA_OPCODES_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed Leaf 0 paged ISA ground. */                           // | || [+1] CPI_CLEAR  ||
  OMNI_ISA_OPCODES_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on config or narrow mode. */                         // | || [0] CPI_CATCH   ||
  OMNI_ISA_OPCODES_CPI_THROW = -1, /**< -1:THROW: Kinetic throw on opcode/encoding fault. */                         // | || [-1] CPI_THROW  ||
  OMNI_ISA_OPCODES_CPI_TRIP = -2   /**< NULL:TRIP (-2): Fail-closed breaker on void/fence. */                        // | || [NULL] CPI_TRIP ||
} omnicode_isa_opcodes_cpi_signal_t;                                                                                 // | || [O.4.3] END_CPI ||
/** @brief Portable 16B opcode descriptor POD (2B align, 0 pad on 32b & 64b ABIs). */                                // | || [O.4.3] DOC_OPD ||
typedef struct omnicode_isa_op_desc {                                                                                // | || [O.4.3] STR_OPD ||
  uint16_t opcode_id;  /**< 16-bit paged opcode (page << 8) | sub_op (bytes 0..1). */                                // | || [POD] OP_ID     ||
  uint8_t family;      /**< Opcode family omnicode_isa_family_t (0..4, byte 2). */                                   // | || [POD] OP_FAM    ||
  uint8_t arity;       /**< Operand arity count [0..3] (byte 3). */                                                  // | || [POD] OP_ART    ||
  uint8_t width_mask;  /**< Supported 6-rung width bitmask (bit0=4b..bit5=128b, byte 4). */                          // | || [POD] OP_WMSK   ||
  uint8_t wall_mask;   /**< Supported 4-wall policy bitmask (0x01..0x0F, byte 5). */                                 // | || [POD] OP_WLMK   ||
  uint8_t priv_req;    /**< Privilege floor (0=GUEST, 1=SUPERVISOR, byte 6). */                                      // | || [POD] OP_PRV    ||
  uint8_t enc_flags;   /**< Encoding capability flags (DIRECT/COMPOSITE/ZERO_OP/REG_REG, byte 7). */                 // | || [POD] OP_EFLG   ||
  uint8_t x86_min_len; /**< Minimum x86_64 native byte width (1..15, byte 8). */                                     // | || [POD] OP_X86L   ||
  uint8_t arm64_len;   /**< Canonical AArch64 instruction bytes (4, byte 9). */                                      // | || [POD] OP_ARML   ||
  uint8_t rv64_len;    /**< Canonical RISC-V RV64 instruction bytes (2 or 4, byte 10). */                            // | || [POD] OP_RV64L  ||
  uint8_t seq_min;     /**< Minimum native instruction sequence length [1..4] (byte 11). */                          // | || [POD] OP_SEQ    ||
  char mnemonic[4];    /**< 4-char uppercase ASCII mnemonic tag (non-NUL padded, bytes 12..15). */                   // | || [POD] OP_MNEM   ||
} omnicode_isa_op_desc_t;                                                                                          // ==| || [POD] END_OPD   ||
/** @brief Portable 16B extension-page descriptor POD (4B align, 0 pad, zero embedded raw ptrs). */                  // | || [O.4.3] DOC_PGD ||
typedef struct omnicode_isa_page_desc {                                                                              // | || [O.4.3] STR_PGD ||
  uint32_t page_magic; /**< ASCII magic "ISPG" (0x49535047, bytes 0..3). */                                          // | || [POD] PG_MAG    ||
  uint16_t op_count;   /**< Valid descriptors hosted in this page [1..242] (bytes 4..5). */                          // | || [POD] PG_CNT    ||
  uint16_t abi_rev;    /**< Interface revision pinned at Rev 5 (bytes 6..7). */                                      // | || [POD] PG_REV    ||
  uint8_t page_id;     /**< Page index in [0x01..0xEF] (0xF0..0xFF hard-fenced, byte 8). */                          // | || [POD] PG_ID     ||
  uint8_t band_kind;   /**< Growth band tag (1=SWAR..7=REEL, 8=STD, 9=TARGET, byte 9). */                            // | || [POD] PG_BAND   ||
  uint8_t arch_mask;   /**< Target ISA mask (bit0=x86_64, bit1=arm64, bit2=rv64, byte 10). */                        // | || [POD] PG_ARCH   ||
  uint8_t flags;       /**< Page capability flags (bit0=active, bit7=wx_passive, byte 11). */                        // | || [POD] PG_FLG    ||
  uint8_t priv_floor;  /**< Minimum privilege level for page (0=GUEST, 1=SUPERVISOR, byte 12). */                    // | || [POD] PG_PRV    ||
  uint8_t reserved[3]; /**< Explicit zero tail pad (must remain 0, bytes 13..15). */                                 // | || [POD] PG_RSV    ||
} omnicode_isa_page_desc_t;                                                                                        // ==| || [POD] END_PGD   ||
/** @brief Portable 16B instruction operand POD (8B align, 0 pad on 32b & 64b ABIs). */                              // | || [O.4.3] DOC_OPN ||
typedef struct omnicode_isa_operand {                                                                                // | || [O.4.3] STR_OPN ||
  uint64_t imm64;      /**< Immediate 64-bit payload when kind == OMNI_ISA_OPND_IMM (bytes 0..7). */                 // | || [POD] ON_IMM    ||
  int8_t reg_slot;     /**< Signed OmniCode register slot [-13..+13] (byte 8). */                                    // | || [POD] ON_REG    ||
  uint8_t kind;        /**< Discriminator omnicode_isa_operand_kind_t (0..3, byte 9). */                             // | || [POD] ON_KND    ||
  uint8_t width_bits;  /**< Operand bit width rung in {4, 8, 16, 32, 64, 128} (byte 10). */                          // | || [POD] ON_WID    ||
  uint8_t flags;       /**< Operand flags (bit0=dst, bit1=src, byte 11). */                                          // | || [POD] ON_FLG    ||
  uint32_t reserved;   /**< Zero-initialized ABI pad word (must stay 0, bytes 12..15). */                            // | || [POD] ON_RSV    ||
} omnicode_isa_operand_t;                                                                                          // ==| || [POD] END_OPN   ||
/** @brief Portable 32B W^X-passive encoded native machine instruction POD (4B align, 0 pad). */                     // | || [O.4.3] DOC_MCH ||
typedef struct omnicode_mach_inst {                                                                                  // | || [O.4.3] STR_MCH ||
  uint8_t bytes[OMNI_ISA_MACH_BUF_BYTES]; /**< Passive encoded CPU bytes (x86 1..15B, ARM/RV 4B). */                 // | || [POD] MC_BYT    ||
  uint32_t hw_encoding_word; /**< 32b LE word (ARM64/RV64) or packed x86 bytes (bytes 16..19). */                    // | || [POD] MC_WRD    ||
  uint16_t opcode_id;        /**< Source 16-bit OmniCode paged opcode ID (bytes 20..21). */                          // | || [POD] MC_OP     ||
  uint16_t err_code;         /**< Rank-0 error (0 on PROCEED, else 0x0341..0x0346, bytes 22..23). */                 // | || [POD] MC_ERR    ||
  uint8_t arch_id;           /**< Target ISA (1=x86_64, 2=aarch64, 3=riscv64, byte 24). */                           // | || [POD] MC_ARCH   ||
  uint8_t byte_len;          /**< Active encoded byte count in bytes[] [1..15] (byte 25). */                         // | || [POD] MC_LEN    ||
  uint8_t width_bits;        /**< Lowered operation bit width rung (byte 26). */                                     // | || [POD] MC_WID    ||
  uint8_t wall_policy;       /**< Overflow wall policy (0=TRAP..3=CARRY, byte 27). */                                // | || [POD] MC_WAL    ||
  uint8_t flags;             /**< Bit7=WX_PASSIVE always set on valid output (byte 28). */                           // | || [POD] MC_FLG    ||
  uint8_t reserved[3];       /**< Zero-initialized ABI tail pad (must stay 0, bytes 29..31). */                      // | || [POD] MC_RSV    ||
} omnicode_mach_inst_t;                                                                                            // ==| || [POD] END_MCH   ||
/** @brief Portable 16B multi-op native lowering plan POD (2B align, 0 pad). */                                      // | || [O.4.3] DOC_PLN ||
typedef struct omnicode_isa_lowering_plan {                                                                          // | || [O.4.3] STR_PLN ||
  uint16_t opcode_id;      /**< Source 16-bit OmniCode paged opcode ID (bytes 0..1). */                              // | || [POD] PL_OP     ||
  uint16_t native_hint;    /**< Target lowering hint/family tag (bytes 2..3). */                                     // | || [POD] PL_HNT    ||
  uint8_t arch_id;         /**< Target ISA (1=x86_64, 2=aarch64, 3=riscv64, byte 4). */                              // | || [POD] PL_ARCH   ||
  uint8_t seq_len;         /**< Native instruction count [1..4] (byte 5). */                                         // | || [POD] PL_SEQ    ||
  uint8_t total_min_bytes; /**< Lower bound on emitted machine bytes (byte 6). */                                    // | || [POD] PL_MINB   ||
  uint8_t total_max_bytes; /**< Upper bound on emitted machine bytes (byte 7). */                                    // | || [POD] PL_MAXB   ||
  uint8_t width_bits;      /**< Target operand bit width rung (byte 8). */                                           // | || [POD] PL_WID    ||
  uint8_t wall_policy;     /**< Requested overflow wall policy (byte 9). */                                          // | || [POD] PL_WAL    ||
  uint8_t clobber_flags;   /**< Architectural flag/reg clobber mask (byte 10). */                                    // | || [POD] PL_CLB    ||
  uint8_t need_scratch;    /**< Scratch register count required [0..2] (byte 11). */                                 // | || [POD] PL_SCR    ||
  uint8_t flags;           /**< Lowering flags (DIRECT/COMPOSITE/PRIV_KERN, byte 12). */                             // | || [POD] PL_FLG    ||
  uint8_t reserved[3];     /**< Zero-initialized ABI tail pad (bytes 13..15). */                                     // | || [POD] PL_RSV    ||
} omnicode_isa_lowering_plan_t;                                                                                    // ==| || [POD] END_PLN   ||
/** @brief Stack-only 8B POD Leaf 0 isa/opcodes policy card (2B align, 0 pad, #[repr(C)] ready). */                  // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_isa_opcodes_cfg {                                                                            // | || [O.4.3] STR_CFG ||
  uint16_t interface_rev;        /**< Interface rev pinned at 5 (bytes 0..1). */                                     // | || [POD] REV       ||
  uint8_t mode_mask;             /**< Mode lane mask (0x08..0x0F; bit 3 SENTINEL_LOCK, byte 2). */                   // | || [POD] MODE_MSK  ||
  uint8_t seed_count;            /**< Page 0x00 seed opcode count pinned at 29 (byte 3). */                          // | || [POD] SEED_29   ||
  uint8_t max_inst_bytes;        /**< Max single-instruction bytes [1..15] (byte 4). */                              // | || [POD] MAX_INS   ||
  uint8_t allow_ext_pages;       /**< Extension pages 0x01..0xEF switch [0..1] (byte 5). */                          // | || [POD] EXT_ON    ||
  uint8_t strict_sentinel_fence; /**< Hard fence 0xF0..0xFF & sub>=0xF3 switch [0..1] (byte 6). */                   // | || [POD] FENCE     ||
  uint8_t reserved_pad;          /**< Zero-initialized ABI pad byte (must stay 0, byte 7). */                        // | || [POD] PAD_ZERO  ||
} omnicode_isa_opcodes_cfg_t;                                                                                      // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 0 posture & 0x01 baton. */                                   // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_isa_opcodes_flight_card {                                                                    // | || [O.4.3] STR_FC  ||
  uint32_t interface_rev; /**< Interface rev pinned to 5 (bytes 0..3). */                                            // | || [FC] REV        ||
  uint16_t seed_count;    /**< Canonical Page 0x00 seed count (29, bytes 4..5). */                                   // | || [FC] SEED_CNT   ||
  uint16_t last_err;      /**< Diagnostic error code (0 or 0x0341..0x0346, bytes 6..7). */                           // | || [FC] LAST_ERR   ||
  uint8_t mode_mask;      /**< Resolved 4-lane mode mask (0x08..0x0F, byte 8). */                                    // | || [FC] MODE_MSK   ||
  uint8_t upstream_mask;  /**< Verified upstream Floor 2A codes bit (0x01, byte 9). */                               // | || [FC] UP_MASK    ||
  uint8_t source;         /**< Provenance omnicode_isa_opcodes_source_t (0..3, byte 10). */                          // | || [FC] SOURCE     ||
  uint8_t commit_ok;      /**< Commit gate latch (1 = committed, 0 = refused, byte 11). */                           // | || [FC] COMMIT     ||
  int8_t sec1_verify;     /**< Section 1 Always-Pass T4 signal (byte 12). */                                         // | || [FC] SEC1       ||
  int8_t sec2_validate;   /**< Section 2 Never-Fail T4 signal (byte 13). */                                          // | || [FC] SEC2       ||
  int8_t sec3_triad;      /**< Section 3 Triad Gate T4 signal (byte 14). */                                          // | || [FC] SEC3       ||
  int8_t sec4_emerge;     /**< Section 4 Emergence T4 signal (byte 15). */                                           // | || [FC] SEC4       ||
  int8_t macro_cpi;       /**< Macro CPI- clarity (+1/0/-1/-2, byte 16). */                                          // | || [FC] MACRO_CPI  ||
  int8_t micro_si;        /**< Micro -SI execution control (+1/0/-1/-2, byte 17). */                                 // | || [FC] MICRO_SI   ||
  int8_t final_t4;        /**< Twin-rail composite verdict (byte 18). */                                             // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;     /**< Cumulative Floor 3B baton (0x01 on commit, else 0, byte 19). */                       // | || [FC] BATON_MSK  ||
} omnicode_isa_opcodes_flight_card_t;                                                                              // ==| || [FC] END_FC     ||
/** @brief Internal short aliases for single-line default & fallback policy initializers. */                         // | || [O.4.3] DOC_INI ||
#define OMNI_IO_R ((uint16_t)OMNI_ISA_OPCODES_AXIOM_REV)                                                             // | || [O.4.3] IO_R    ||
#define OMNI_IO_M ((uint8_t)OMNI_ISA_OPCODES_DEF_MODE_MASK)                                                          // | || [O.4.3] IO_M    ||
#define OMNI_IO_S ((uint8_t)OMNI_ISA_OPCODES_SEED_COUNT)                                                             // | || [O.4.3] IO_S    ||
#define OMNI_IO_X ((uint8_t)OMNI_ISA_OPCODES_MAX_INST_BYTES)                                                         // | || [O.4.3] IO_X    ||
#define OMNI_ISA_OPCODES_DEFAULT_CFG {OMNI_IO_R, OMNI_IO_M, OMNI_IO_S, OMNI_IO_X, 1U, 1U, 0U}                        // | || [O.4.3] DFLT_CF ||
#define OMNI_IO_FM ((uint8_t)OMNI_ISA_OPCODES_MODE_ALL)                                                              // | || [O.4.3] IO_FM   ||
#define OMNI_IO_FS ((uint8_t)OMNI_ISA_SEED_OP_COUNT)                                                                 // | || [O.4.3] IO_FS   ||
#define OMNI_IO_FX ((uint8_t)OMNI_ISA_MAX_INST_BYTES_ABS)                                                            // | || [O.4.3] IO_FX   ||
#define OMNI_ISA_OPCODES_FALLBACK_CFG {OMNI_IO_R, OMNI_IO_FM, OMNI_IO_FS, OMNI_IO_FX, 1U, 1U, 0U}                    // | || [O.4.3] FLBK_CF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & O.6: Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - + || [O.5/O.6] Z=-1  ||
// ||   : For Everyday Builders: Page 0 holds the 29 core OmniCode actions, pages 1..239 leave clean room to grow,      : || [O.5] HUMAN     ||
// ||   :   and pages 240..255 stay fenced off as alarm lanes so real CPU bytes stay tidy and never confuse alarms.     : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Establishes 16-bit paged opcode space, zero-pad 16B/32B PODs, register  : || [O.5] ENGINE    ||
// ||   :   lowering, W^X-passive 3-ISA byte encoding & 0x0341..0x0346 error contracts ahead of Block 3 engines.        : || [O.5] ENGINE+   ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Paged Opcodes, Reg Lower & 3-ISA Encoder  | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Paged Opcodes | [B.2] Reg Lower & 3-ISA Enc | [B.3] Policy | [B.4] Contract     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Subsystem Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4) | Z=0 NAVIGATION ]--------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Paged Opcode Core : Sentinel fence, 29-op ROM table, ext page descriptor & lookup helpers.   | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> Native Lowering   : 3-ISA physical reg lowering, passive byte encoder & multi-op plans.      | || [B.0] COG_2     ||
// || | - [B.3] {Circle}   Policy & Twin-Rail: Default/fallback cfg, Null-Sink-Dominant resolver & CPI-<->-SI bridges.  | || [B.0] COG_3     ||
// || | - [B.4] {Circle}   Dual WHY & Contract: Yields Floor 3B Leaf 0 engine cleanly to Block 4 4x4 proof bench.       | || [B.0] COG_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] Paged Opcode Sentinel Fence, 29-Op Seed ROM & Ext Page Lookup | Z=0 OPCODES ]-----------------+ || [B.1] OPCODES   ||
// || | DOC: WHAT - Enforces 0xF0..0xFF sentinel fence, serves 29 Page-0 seed ops & validates pluggable ext pages.      | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets isa/ expand smoothly across 239 extension pages while guaranteeing sentinel collisions HALT.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 guards fence & width/arch predicates; B.1.2 serves ROM seed table & ext page lookup cleanly.  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Sentinel Fence, Arch & Width-Rung Classifiers ]---------------------------------------------------- | || [B.1.1] GUARD   ||
/** @brief True iff 16-bit opcode collides with 0xF0..0xFF page fence or sub_op >= 0xF3. */                          // | || [B.1.1] DOC_FNC ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.1.1] FN_FNC0 ||
omni_isa_opcode_is_sentinel_collision(uint16_t opcode_id) OMNI_NOEXCEPT {                                            // | || [B.1.1] FN_FNC  ||
  const uint8_t pg = (uint8_t)OMNI_ISA_OPCODE_PAGE((uint32_t)opcode_id);                                             // | || [B.1.1] FNC_PG  ||
  const uint8_t sub = (uint8_t)OMNI_ISA_OPCODE_SUB((uint32_t)opcode_id);                                             // | || [B.1.1] FNC_SB  ||
  return (pg >= (uint8_t)OMNI_ISA_SENTINEL_PAGE_MIN)                                                                 // | || [B.1.1] FNC_R1  ||
      || (sub >= (uint8_t)OMNI_ISA_SUBOP_SENTINEL_MIN);                                                            // ==| || [B.1.1] FNC_RET ||
}                                                                                                                    // | || [B.1.1] END_FNC ||
/** @brief True iff arch_id names one of the 3 primary native 64b targets (x86_64/aarch64/rv64). */                  // | || [B.1.1] DOC_ARC ||
OMNI_NODISCARD static inline bool omni_isa_arch_is_supported(uint8_t arch_id) OMNI_NOEXCEPT {                        // | || [B.1.1] FN_ARC  ||
  return (arch_id == (uint8_t)OMNI_ARCH_X86_64) || (arch_id == (uint8_t)OMNI_ARCH_AARCH64)                           // | || [B.1.1] ARC_1   ||
      || (arch_id == (uint8_t)OMNI_ARCH_RISCV64);                                                                  // ==| || [B.1.1] ARC_2   ||
}                                                                                                                    // | || [B.1.1] END_ARC ||
/** @brief True iff width_bits is one of the 6 canonical rungs {4, 8, 16, 32, 64, 128}. */                           // | || [B.1.1] DOC_WID ||
OMNI_NODISCARD static inline bool omni_isa_width_is_valid(uint8_t width_bits) OMNI_NOEXCEPT {                        // | || [B.1.1] FN_WID  ||
  return omni_width_is_lane_bits((uint16_t)width_bits);                                                            // ==| || [B.1.1] WID_RET ||
}                                                                                                                    // | || [B.1.1] END_WID ||
/** @brief Map valid 6-rung width {4..128} to descriptor width_mask bit (0x01..0x20), else 0. */                     // | || [B.1.1] DOC_W2M ||
OMNI_NODISCARD static inline uint8_t omni_isa_width_to_mask(uint8_t width_bits) OMNI_NOEXCEPT {                      // | || [B.1.1] FN_W2M  ||
  switch (width_bits) {                                                                                              // | || [B.1.1] W2M_SW  ||
    case OMNI_ISA_W4: return (uint8_t)OMNI_ISA_WBIT_4;                                                               // | || [B.1.1] W2M_4   ||
    case OMNI_ISA_W8: return (uint8_t)OMNI_ISA_WBIT_8;                                                               // | || [B.1.1] W2M_8   ||
    case OMNI_ISA_W16: return (uint8_t)OMNI_ISA_WBIT_16;                                                             // | || [B.1.1] W2M_16  ||
    case OMNI_ISA_W32: return (uint8_t)OMNI_ISA_WBIT_32;                                                             // | || [B.1.1] W2M_32  ||
    case OMNI_ISA_W64: return (uint8_t)OMNI_ISA_WBIT_64;                                                             // | || [B.1.1] W2M_64  ||
    case OMNI_ISA_W128: return (uint8_t)OMNI_ISA_WBIT_128;                                                           // | || [B.1.1] W2M_128 ||
    default: return 0U;                                                                                              // | || [B.1.1] W2M_DEF ||
  }                                                                                                                  // | || [B.1.1] W2M_END ||
}                                                                                                                    // | || [B.1.1] END_W2M ||
/** @brief True iff wall_policy is one of the 4 canonical walls (0=TRAP..3=CARRY). */                                // | || [B.1.1] DOC_WAL ||
OMNI_NODISCARD static inline bool omni_isa_wall_is_valid(uint8_t wall_policy) OMNI_NOEXCEPT {                        // | || [B.1.1] FN_WAL  ||
  return wall_policy < (uint8_t)OMNI_ISA_WALL_POLICY_COUNT;                                                        // ==| || [B.1.1] WAL_RET ||
}                                                                                                                    // | || [B.1.1] END_WAL ||
/** @brief True iff descriptor supports requested width rung and overflow wall policy. */                            // | || [B.1.1] DOC_SWW ||
OMNI_NODISCARD static inline bool omni_isa_op_supports_width_wall(                                                   // | || [B.1.1] FN_SWW1 ||
    const omnicode_isa_op_desc_t *desc, uint8_t width_bits, uint8_t wall_policy) OMNI_NOEXCEPT {                     // | || [B.1.1] FN_SWW2 ||
  const uint8_t wm = omni_isa_width_to_mask(width_bits);                                                             // | || [B.1.1] SWW_WM  ||
  if ((desc == OMNI_NULL) || (wm == 0U) || !omni_isa_wall_is_valid(wall_policy)) { return false; }                   // | || [B.1.1] SWW_CHK ||
  return ((desc->width_mask & wm) != 0U)                                                                             // | || [B.1.1] SWW_W1  ||
      && ((desc->wall_mask & (uint8_t)(1U << wall_policy)) != 0U);                                                 // ==| || [B.1.1] SWW_W2  ||
}                                                                                                                    // | || [B.1.1] END_SWW ||
/** @brief Classify page_id into band (0=SEED, 1..7=named, 8=STD, 9=TARGET, 0xFF=FENCE). */                          // | || [B.1.1] DOC_BND ||
OMNI_NODISCARD static inline uint8_t omni_isa_page_band(uint8_t page_id) OMNI_NOEXCEPT {                             // | || [B.1.1] FN_BND  ||
  if (page_id == (uint8_t)OMNI_ISA_PAGE_SEED_CORE) { return 0U; }                                                    // | || [B.1.1] BND_0   ||
  if (page_id <= (uint8_t)OMNI_ISA_PAGE_REEL_FLOW) { return page_id; }                                               // | || [B.1.1] BND_17  ||
  if (page_id <= (uint8_t)OMNI_ISA_PAGE_STD_GROWTH_MAX) { return (uint8_t)OMNI_ISA_BAND_STD; }                       // | || [B.1.1] BND_8   ||
  if (page_id <= (uint8_t)OMNI_ISA_PAGE_TARGET_MAX) { return (uint8_t)OMNI_ISA_BAND_TGT; }                           // | || [B.1.1] BND_9   ||
  return (uint8_t)OMNI_SENTINEL_NULL;                                                                              // ==| || [B.1.1] BND_FF  ||
}                                                                                                                    // | || [B.1.1] END_BND ||
// || | ---[ B.1.2: Canonical 29-Op Page 0x00 ROM Table & Pluggable Extension Page Lookup ]---------------------------- | || [B.1.2] ROM_EXT ||
/** @brief Return pointer to immutable 29-entry Page 0x00 seed opcode ROM table. */                                  // | || [B.1.2] DOC_ROM ||
OMNI_NODISCARD static inline const omnicode_isa_op_desc_t *omni_isa_seed_rom_(void) OMNI_NOEXCEPT {                  // | || [B.1.2] FN_ROM  ||
  static const omnicode_isa_op_desc_t k_seed[OMNI_ISA_SEED_OP_COUNT] = {                                             // | || [B.1.2] ROM_TB  ||
      {OMNI_ISA_OP_ADD, OMNI_ISA_FAM_ARITH, OMNI_ISA_K_AR2, OMNI_ISA_K_W3F, OMNI_ISA_K_L0F, 0U,                      // | || [ROM] 01 ADD_A  ||
       OMNI_ISA_K_E91, OMNI_ISA_K_B3, OMNI_ISA_K_B4, OMNI_ISA_K_B4, 1U, {'A', 'D', 'D', ' '}},                       // | || [ROM] 01 ADD_B  ||
      {OMNI_ISA_OP_SUBTRACT, OMNI_ISA_FAM_ARITH, OMNI_ISA_K_AR2, OMNI_ISA_K_W3F, OMNI_ISA_K_L0F, 0U,                 // | || [ROM] 02 SUB_A  ||
       OMNI_ISA_K_E91, OMNI_ISA_K_B3, OMNI_ISA_K_B4, OMNI_ISA_K_B4, 1U, {'S', 'U', 'B', ' '}},                       // | || [ROM] 02 SUB_B  ||
      {OMNI_ISA_OP_MULTIPLY, OMNI_ISA_FAM_ARITH, OMNI_ISA_K_AR2, OMNI_ISA_K_W3F, OMNI_ISA_K_L0F, 0U,                 // | || [ROM] 03 MUL_A  ||
       OMNI_ISA_K_E92, OMNI_ISA_K_B4, OMNI_ISA_K_B4, OMNI_ISA_K_B4, 1U, {'M', 'U', 'L', ' '}},                       // | || [ROM] 03 MUL_B  ||
      {OMNI_ISA_OP_DIVIDE, OMNI_ISA_FAM_ARITH, OMNI_ISA_K_AR2, OMNI_ISA_K_W3F, 1U, 0U,                               // | || [ROM] 04 DIV_A  ||
       OMNI_ISA_K_E92, OMNI_ISA_K_B3, OMNI_ISA_K_B4, OMNI_ISA_K_B4,                                                  // | || [ROM] 04 DIV_B  ||
       OMNI_ISA_K_SQ2, {'D', 'I', 'V', ' '}},                                                                        // | || [ROM] 04 DIV_C  ||
      {OMNI_ISA_OP_NEGATE, OMNI_ISA_FAM_ARITH, 1U, OMNI_ISA_K_W3F, OMNI_ISA_K_L0F, 0U,                               // | || [ROM] 05 NEG_A  ||
       OMNI_ISA_K_E92, OMNI_ISA_K_B3, OMNI_ISA_K_B4, OMNI_ISA_K_B4, 1U, {'N', 'E', 'G', ' '}},                       // | || [ROM] 05 NEG_B  ||
      {OMNI_ISA_OP_ROT, OMNI_ISA_FAM_ARITH, OMNI_ISA_K_AR2, OMNI_ISA_K_W3F, OMNI_ISA_K_L04, 0U,                      // | || [ROM] 06 ROT_A  ||
       OMNI_ISA_K_E92, OMNI_ISA_K_B3, OMNI_ISA_K_B4, OMNI_ISA_K_B4, 1U, {'R', 'O', 'T', ' '}},                       // | || [ROM] 06 ROT_B  ||
      {OMNI_ISA_OP_BITSCAN, OMNI_ISA_FAM_ARITH, 1U, OMNI_ISA_K_W3E, 1U, 0U, OMNI_ISA_K_E92,                          // | || [ROM] 07 BSC_A  ||
       OMNI_ISA_K_B4, OMNI_ISA_K_B4, OMNI_ISA_K_B4, 1U, {'B', 'S', 'C', 'N'}},                                       // | || [ROM] 07 BSC_B  ||
      {OMNI_ISA_OP_WITH, OMNI_ISA_FAM_LOGIC, OMNI_ISA_K_AR2, OMNI_ISA_K_W3F, 1U, 0U, OMNI_ISA_K_E91,                 // | || [ROM] 08 WTH_A  ||
       OMNI_ISA_K_B3, OMNI_ISA_K_B4, OMNI_ISA_K_B4, 1U, {'W', 'I', 'T', 'H'}},                                       // | || [ROM] 08 WTH_B  ||
      {OMNI_ISA_OP_OR, OMNI_ISA_FAM_LOGIC, OMNI_ISA_K_AR2, OMNI_ISA_K_W3F, 1U, 0U, OMNI_ISA_K_E91,                   // | || [ROM] 09 OR_A   ||
       OMNI_ISA_K_B3, OMNI_ISA_K_B4, OMNI_ISA_K_B4, 1U, {'O', 'R', ' ', ' '}},                                       // | || [ROM] 09 OR_B   ||
      {OMNI_ISA_OP_EITHER, OMNI_ISA_FAM_LOGIC, OMNI_ISA_K_AR2, OMNI_ISA_K_W3F, 1U, 0U,                               // | || [ROM] 10 ETH_A  ||
       OMNI_ISA_K_E91, OMNI_ISA_K_B3, OMNI_ISA_K_B4, OMNI_ISA_K_B4, 1U, {'E', 'I', 'T', 'H'}},                       // | || [ROM] 10 ETH_B  ||
      {OMNI_ISA_OP_WITHOUT, OMNI_ISA_FAM_LOGIC, OMNI_ISA_K_AR2, OMNI_ISA_K_W3F, 1U, 0U,                              // | || [ROM] 11 WOT_A  ||
       OMNI_ISA_K_E92, OMNI_ISA_K_B4, OMNI_ISA_K_B4, OMNI_ISA_K_B4,                                                  // | || [ROM] 11 WOT_B  ||
       OMNI_ISA_K_SQ2, {'W', 'O', 'U', 'T'}},                                                                        // | || [ROM] 11 WOT_C  ||
      {OMNI_ISA_OP_NOT_BOTH, OMNI_ISA_FAM_LOGIC, OMNI_ISA_K_AR2, OMNI_ISA_K_W3F, 1U, 0U,                             // | || [ROM] 12 NBT_A  ||
       OMNI_ISA_K_E92, OMNI_ISA_K_B6, OMNI_ISA_K_B4, OMNI_ISA_K_B4,                                                  // | || [ROM] 12 NBT_B  ||
       OMNI_ISA_K_SQ2, {'N', 'B', 'T', 'H'}},                                                                        // | || [ROM] 12 NBT_C  ||
      {OMNI_ISA_OP_NEITHER, OMNI_ISA_FAM_LOGIC, OMNI_ISA_K_AR2, OMNI_ISA_K_W3F, 1U, 0U,                              // | || [ROM] 13 NET_A  ||
       OMNI_ISA_K_E92, OMNI_ISA_K_B6, OMNI_ISA_K_B4, OMNI_ISA_K_B4,                                                  // | || [ROM] 13 NET_B  ||
       OMNI_ISA_K_SQ2, {'N', 'E', 'I', 'T'}},                                                                        // | || [ROM] 13 NET_C  ||
      {OMNI_ISA_OP_CONSENSUS, OMNI_ISA_FAM_LOGIC, OMNI_ISA_K_AR2, OMNI_ISA_K_W3F, 1U, 0U,                            // | || [ROM] 14 CNS_A  ||
       OMNI_ISA_K_E92, OMNI_ISA_K_B6, OMNI_ISA_K_B4, OMNI_ISA_K_B4,                                                  // | || [ROM] 14 CNS_B  ||
       OMNI_ISA_K_SQ2, {'C', 'O', 'N', 'S'}},                                                                        // | || [ROM] 14 CNS_C  ||
      {OMNI_ISA_OP_BIND, OMNI_ISA_FAM_MEM_BIND, OMNI_ISA_K_AR2, OMNI_ISA_K_W3F, 1U, 0U,                              // | || [ROM] 15 BND_A  ||
       OMNI_ISA_K_E91, OMNI_ISA_K_B3, OMNI_ISA_K_B4, OMNI_ISA_K_B4, 1U, {'B', 'I', 'N', 'D'}},                       // | || [ROM] 15 BND_B  ||
      {OMNI_ISA_OP_LOAD, OMNI_ISA_FAM_MEM_BIND, OMNI_ISA_K_AR2, OMNI_ISA_K_W3F, 1U, 0U,                              // | || [ROM] 16 LOD_A  ||
       OMNI_ISA_K_E82, OMNI_ISA_K_B4, OMNI_ISA_K_B4, OMNI_ISA_K_B4, 1U, {'L', 'O', 'A', 'D'}},                       // | || [ROM] 16 LOD_B  ||
      {OMNI_ISA_OP_STORE, OMNI_ISA_FAM_MEM_BIND, OMNI_ISA_K_AR2, OMNI_ISA_K_W3F, 1U, 0U,                             // | || [ROM] 17 STR_A  ||
       OMNI_ISA_K_E82, OMNI_ISA_K_B4, OMNI_ISA_K_B4, OMNI_ISA_K_B4, 1U, {'S', 'T', 'O', 'R'}},                       // | || [ROM] 17 STR_B  ||
      {OMNI_ISA_OP_SWAP, OMNI_ISA_FAM_MEM_BIND, OMNI_ISA_K_AR2, OMNI_ISA_K_W3F, 1U, 0U,                              // | || [ROM] 18 SWP_A  ||
       OMNI_ISA_K_E92, OMNI_ISA_K_B3, OMNI_ISA_K_B4, OMNI_ISA_K_B4,                                                  // | || [ROM] 18 SWP_B  ||
       OMNI_ISA_K_SQ3, {'S', 'W', 'A', 'P'}},                                                                        // | || [ROM] 18 SWP_C  ||
      {OMNI_ISA_OP_BALANCE, OMNI_ISA_FAM_MEM_BIND, 0U, OMNI_ISA_K_W3F, 1U, 0U, OMNI_ISA_K_E89, 1U,                   // | || [ROM] 19 BAL_A  ||
       OMNI_ISA_K_B4, OMNI_ISA_K_B4, 1U, {'B', 'A', 'L', ' '}},                                                      // | || [ROM] 19 BAL_B  ||
      {OMNI_ISA_OP_SCRUB, OMNI_ISA_FAM_MEM_BIND, OMNI_ISA_K_AR2, OMNI_ISA_K_W3E, 1U, 0U,                             // | || [ROM] 20 SCR_A  ||
       OMNI_ISA_K_E82, OMNI_ISA_K_B4, OMNI_ISA_K_B4, OMNI_ISA_K_B4,                                                  // | || [ROM] 20 SCR_B  ||
       OMNI_ISA_K_SQ3, {'S', 'C', 'R', 'B'}},                                                                        // | || [ROM] 20 SCR_C  ||
      {OMNI_ISA_OP_ACT, OMNI_ISA_FAM_CONTROL, OMNI_ISA_K_AR2, OMNI_ISA_K_W10, 1U, 0U,                                // | || [ROM] 21 ACT_A  ||
       OMNI_ISA_K_E82, OMNI_ISA_K_B4, OMNI_ISA_K_B4, OMNI_ISA_K_B4,                                                  // | || [ROM] 21 ACT_B  ||
       OMNI_ISA_K_SQ2, {'A', 'C', 'T', ' '}},                                                                        // | || [ROM] 21 ACT_C  ||
      {OMNI_ISA_OP_REPEAT, OMNI_ISA_FAM_CONTROL, OMNI_ISA_K_AR2, OMNI_ISA_K_W10, 1U, 0U,                             // | || [ROM] 22 RPT_A  ||
       OMNI_ISA_K_E82, OMNI_ISA_K_B6, OMNI_ISA_K_B4, OMNI_ISA_K_B4,                                                  // | || [ROM] 22 RPT_B  ||
       OMNI_ISA_K_SQ2, {'R', 'E', 'P', 'T'}},                                                                        // | || [ROM] 22 RPT_C  ||
      {OMNI_ISA_OP_PLAY, OMNI_ISA_FAM_CONTROL, 1U, OMNI_ISA_K_W10, 1U, 0U, OMNI_ISA_K_E82,                           // | || [ROM] 23 PLY_A  ||
       OMNI_ISA_K_B5, OMNI_ISA_K_B4, OMNI_ISA_K_B4, 1U, {'P', 'L', 'A', 'Y'}},                                       // | || [ROM] 23 PLY_B  ||
      {OMNI_ISA_OP_RETURN, OMNI_ISA_FAM_CONTROL, 0U, OMNI_ISA_K_W10, 1U, 0U, OMNI_ISA_K_E89, 1U,                     // | || [ROM] 24 RET_A  ||
       OMNI_ISA_K_B4, OMNI_ISA_K_B4, 1U, {'R', 'E', 'T', ' '}},                                                      // | || [ROM] 24 RET_B  ||
      {OMNI_ISA_OP_AWAIT, OMNI_ISA_FAM_SANCTUARY, 0U, OMNI_ISA_K_W10, 1U, 0U, OMNI_ISA_K_E89,                        // | || [ROM] 25 AWT_A  ||
       OMNI_ISA_K_B2, OMNI_ISA_K_B4, OMNI_ISA_K_B4, 1U, {'A', 'W', 'A', 'I'}},                                       // | || [ROM] 25 AWT_B  ||
      {OMNI_ISA_OP_REST, OMNI_ISA_FAM_SANCTUARY, 0U, OMNI_ISA_K_W10, 1U, 1U, OMNI_ISA_K_E8D, 1U,                     // | || [ROM] 26 RST_A  ||
       OMNI_ISA_K_B4, OMNI_ISA_K_B4, 1U, {'R', 'E', 'S', 'T'}},                                                      // | || [ROM] 26 RST_B  ||
      {OMNI_ISA_OP_FENCE, OMNI_ISA_FAM_SANCTUARY, 0U, OMNI_ISA_K_W10, 1U, 0U, OMNI_ISA_K_E89,                        // | || [ROM] 27 FNC_A  ||
       OMNI_ISA_K_B3, OMNI_ISA_K_B4, OMNI_ISA_K_B4, 1U, {'F', 'E', 'N', 'C'}},                                       // | || [ROM] 27 FNC_B  ||
      {OMNI_ISA_OP_GUARD, OMNI_ISA_FAM_SANCTUARY, 0U, OMNI_ISA_K_W10, 1U, 0U, OMNI_ISA_K_E89,                        // | || [ROM] 28 GRD_A  ||
       OMNI_ISA_K_B3, OMNI_ISA_K_B4, OMNI_ISA_K_B4, 1U, {'G', 'U', 'A', 'R'}},                                       // | || [ROM] 28 GRD_B  ||
      {OMNI_ISA_OP_HALT, OMNI_ISA_FAM_SANCTUARY, 0U, OMNI_ISA_K_W10, 1U, 0U, OMNI_ISA_K_E89,                         // | || [ROM] 29 HLT_A  ||
       OMNI_ISA_K_B2, OMNI_ISA_K_B4, OMNI_ISA_K_B4, 1U, {'H', 'A', 'L', 'T'}}                                        // | || [ROM] 29 HLT_B  ||
  };                                                                                                                 // | || [B.1.2] ROM_EN  ||
  return k_seed;                                                                                                   // ==| || [B.1.2] ROM_RT  ||
}                                                                                                                    // | || [B.1.2] END_ROM ||
/** @brief Lookup a Page 0x00 canonical seed opcode (0x0001..0x001D); fences 0xF0..0xFF -> HALT. */                  // | || [B.1.2] DOC_LKS ||
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_status omni_isa_lookup_seed_op(                               // | || [B.1.2] FN_LKS1 ||
    uint16_t opcode_id, omnicode_isa_op_desc_t *OMNI_RESTRICT out_desc,                                              // | || [B.1.2] FN_LKS2 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.2] FN_LKS3 ||
  if (omni_isa_opcode_is_sentinel_collision(opcode_id)) {                                                            // | || [B.1.2] LKS_FN  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_SENTINEL_LOCK; }                           // | || [B.1.2] LKS_FE  ||
    return OMNI_ISA_OPCODES_HALT;                                                                                    // | || [B.1.2] LKS_FH  ||
  }                                                                                                                  // | || [B.1.2] LKS_EF  ||
  if (out_desc == OMNI_NULL) {                                                                                       // | || [B.1.2] LKS_NL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_CFG_CORRIDOR; }                            // | || [B.1.2] LKS_NE  ||
    return OMNI_ISA_OPCODES_ROLLBACK;                                                                                // | || [B.1.2] LKS_NR  ||
  }                                                                                                                  // | || [B.1.2] LKS_EN  ||
  if ((opcode_id == (uint16_t)OMNI_ISA_OP_VOID) || (opcode_id > (uint16_t)OMNI_ISA_SEED_OP_COUNT)) {                 // | || [B.1.2] LKS_OB  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_UNKNOWN_OP; }                              // | || [B.1.2] LKS_OE  ||
    return OMNI_ISA_OPCODES_ROLLBACK;                                                                                // | || [B.1.2] LKS_OR  ||
  }                                                                                                                  // | || [B.1.2] LKS_EO  ||
  {                                                                                                                  // | || [B.1.2] LKS_OK  ||
    const size_t idx = omni_index_nospec((size_t)(opcode_id - 1U), (size_t)OMNI_ISA_SEED_OP_COUNT);                  // | || [B.1.2] LKS_IX  ||
    *out_desc = omni_isa_seed_rom_()[idx];                                                                           // | || [B.1.2] LKS_WR  ||
    if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                     // | || [B.1.2] LKS_E0  ||
    return OMNI_ISA_OPCODES_PROCEED;                                                                               // ==| || [B.1.2] LKS_RT  ||
  }                                                                                                                  // | || [B.1.2] LKS_EOK ||
}                                                                                                                    // | || [B.1.2] END_LKS ||
/** @brief Validate a pluggable 16B extension-page descriptor (pages 0x01..0xEF; fence -> HALT). */                  // | || [B.1.2] DOC_VPG ||
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_status omni_isa_validate_page_desc(                           // | || [B.1.2] FN_VPG1 ||
    const omnicode_isa_page_desc_t *page, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                           // | || [B.1.2] FN_VPG2 ||
  if (page == OMNI_NULL) {                                                                                           // | || [B.1.2] VPG_NL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_CFG_CORRIDOR; }                            // | || [B.1.2] VPG_NE  ||
    return OMNI_ISA_OPCODES_ROLLBACK;                                                                                // | || [B.1.2] VPG_NR  ||
  }                                                                                                                  // | || [B.1.2] VPG_EN  ||
  if ((page->abi_rev == OMNI_ISA_OPCODES_VOID_REV0)                                                                  // | || [B.1.2] VPG_VR1 ||
      || (page->abi_rev == OMNI_ISA_OPCODES_VOID_REV16)) {                                                           // | || [B.1.2] VPG_VR2 ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_VOID_REV; }                                // | || [B.1.2] VPG_VE  ||
    return OMNI_ISA_OPCODES_HALT;                                                                                    // | || [B.1.2] VPG_VH  ||
  }                                                                                                                  // | || [B.1.2] VPG_EV  ||
  if (page->page_id >= (uint8_t)OMNI_ISA_SENTINEL_PAGE_MIN) {                                                        // | || [B.1.2] VPG_FN  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_SENTINEL_LOCK; }                           // | || [B.1.2] VPG_FE  ||
    return OMNI_ISA_OPCODES_HALT;                                                                                    // | || [B.1.2] VPG_FH  ||
  }                                                                                                                  // | || [B.1.2] VPG_EF  ||
  if ((page->page_magic != (uint32_t)OMNI_ISA_PAGE_DESC_MAGIC)                                                       // | || [B.1.2] VPG_B1  ||
      || (page->abi_rev != (uint16_t)OMNI_ISA_OPCODES_INTERFACE_REV)                                                 // | || [B.1.2] VPG_B2  ||
      || (page->page_id < (uint8_t)OMNI_ISA_EXT_PAGE_MIN)                                                            // | || [B.1.2] VPG_B3A ||
      || (page->page_id > (uint8_t)OMNI_ISA_EXT_PAGE_MAX)                                                            // | || [B.1.2] VPG_B3B ||
      || (page->op_count == 0U) || (page->op_count >= (uint16_t)OMNI_ISA_SUBOP_SENTINEL_MIN)                         // | || [B.1.2] VPG_B4  ||
      || (page->band_kind != omni_isa_page_band(page->page_id)) || (page->arch_mask == 0U)                           // | || [B.1.2] VPG_B5  ||
      || (page->arch_mask > (uint8_t)OMNI_ISA_ARCH_MASK_ALL) || (page->priv_floor > 1U)                              // | || [B.1.2] VPG_B6  ||
      || ((page->flags & OMNI_ISA_ENC_FLAG_WX_PASSIVE) == 0U)                                                        // | || [B.1.2] VPG_B7  ||
      || (page->reserved[0] != 0U) || (page->reserved[1] != 0U)                                                      // | || [B.1.2] VPG_B8A ||
      || (page->reserved[OMNI_ISA_K_B2] != 0U)) {                                                                    // | || [B.1.2] VPG_B8B ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_UNKNOWN_OP; }                              // | || [B.1.2] VPG_BE  ||
    return OMNI_ISA_OPCODES_ROLLBACK;                                                                                // | || [B.1.2] VPG_BR  ||
  }                                                                                                                  // | || [B.1.2] VPG_EB  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.2] VPG_E0  ||
  return OMNI_ISA_OPCODES_PROCEED;                                                                                 // ==| || [B.1.2] VPG_OK  ||
}                                                                                                                    // | || [B.1.2] END_VPG ||
/** @brief Lookup opcode in Page 0x00 ROM or a caller-mounted extension page descriptor + table. */                  // | || [B.1.2] DOC_LKE ||
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_status omni_isa_lookup_op_ext(                                // | || [B.1.2] FN_LKE1 ||
    const omnicode_isa_page_desc_t *ext_page, const omnicode_isa_op_desc_t *ext_ops,                                 // | || [B.1.2] FN_LKE2 ||
    uint16_t opcode_id, omnicode_isa_op_desc_t *OMNI_RESTRICT out_desc,                                              // | || [B.1.2] FN_LKE3 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.2] FN_LKE4 ||
  const uint8_t pg = (uint8_t)OMNI_ISA_OPCODE_PAGE((uint32_t)opcode_id);                                             // | || [B.1.2] LKE_PG  ||
  if (omni_isa_opcode_is_sentinel_collision(opcode_id)) {                                                            // | || [B.1.2] LKE_FN  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_SENTINEL_LOCK; }                           // | || [B.1.2] LKE_FE  ||
    return OMNI_ISA_OPCODES_HALT;                                                                                    // | || [B.1.2] LKE_FH  ||
  }                                                                                                                  // | || [B.1.2] LKE_EF  ||
  if (pg == (uint8_t)OMNI_ISA_PAGE_SEED_CORE) {                                                                      // | || [B.1.2] LKE_P0  ||
    return omni_isa_lookup_seed_op(opcode_id, out_desc, out_err);                                                    // | || [B.1.2] LKE_P0R ||
  }                                                                                                                  // | || [B.1.2] LKE_EP0 ||
  if ((ext_page == OMNI_NULL) || (ext_ops == OMNI_NULL) || (out_desc == OMNI_NULL)) {                                // | || [B.1.2] LKE_NL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_UNKNOWN_OP; }                              // | || [B.1.2] LKE_NE  ||
    return OMNI_ISA_OPCODES_ROLLBACK;                                                                                // | || [B.1.2] LKE_NR  ||
  }                                                                                                                  // | || [B.1.2] LKE_EN  ||
  {                                                                                                                  // | || [B.1.2] LKE_VL  ||
    const enum omnicode_isa_opcodes_status pst = omni_isa_validate_page_desc(ext_page, out_err);                     // | || [B.1.2] LKE_VP  ||
    size_t i;                                                                                                        // | || [B.1.2] LKE_I   ||
    if (pst != OMNI_ISA_OPCODES_PROCEED) { return pst; }                                                             // | || [B.1.2] LKE_VR  ||
    if (ext_page->page_id != pg) {                                                                                   // | || [B.1.2] LKE_PM  ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_UNKNOWN_OP; }                            // | || [B.1.2] LKE_PE  ||
      return OMNI_ISA_OPCODES_ROLLBACK;                                                                              // | || [B.1.2] LKE_PR  ||
    }                                                                                                                // | || [B.1.2] LKE_EP  ||
    for (i = 0U; i < (size_t)ext_page->op_count; ++i) {                                                              // | || [B.1.2] LKE_LP  ||
      if (ext_ops[i].opcode_id == opcode_id) {                                                                       // | || [B.1.2] LKE_HT  ||
        *out_desc = ext_ops[i];                                                                                      // | || [B.1.2] LKE_WR  ||
        if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                 // | || [B.1.2] LKE_E0  ||
        return OMNI_ISA_OPCODES_PROCEED;                                                                             // | || [B.1.2] LKE_OK  ||
      }                                                                                                              // | || [B.1.2] LKE_EH  ||
    }                                                                                                                // | || [B.1.2] LKE_EL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_UNKNOWN_OP; }                              // | || [B.1.2] LKE_MF  ||
    return OMNI_ISA_OPCODES_ROLLBACK;                                                                              // ==| || [B.1.2] LKE_RT  ||
  }                                                                                                                  // | || [B.1.2] LKE_EV  ||
}                                                                                                                    // | || [B.1.2] END_LKE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> 3-ISA Physical Register Lowering, Passive Byte Encoder & Plans | Z=0 LOWERING ]-------------+ || [B.2] LOWERING  ||
// || | DOC: WHAT - Maps OmniCode signed tribble regs -> x86_64/aarch64/riscv64 & emits real passive CPU machine bytes. | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Track 0 directly to real CPU silicon bytes so Track 2 codegen lowers natively without drift.| || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 lowers regs; B.2.2 encodes 0-op & 64b reg-reg ops into 32B PODs + 16B multi-op lowering plans.| || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Physical 3-ISA Register Lowering (omni_isa_lower_reg) ]-------------------------------------------- | || [B.2.1] REGLOW  ||
/** @brief Lower signed OmniCode slot (0 or +1..+13) onto x86_64/aarch64/riscv64 hardware reg ID. */                 // | || [B.2.1] DOC_RL  ||
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_status omni_isa_lower_reg(                                    // | || [B.2.1] FN_RL1  ||
    int8_t omni_slot, uint8_t arch_id, uint8_t *OMNI_RESTRICT out_hw_reg,                                            // | || [B.2.1] FN_RL2  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_RL3  ||
  static const uint8_t k_x86[OMNI_ISA_POS_REGS] = {                                                                  // | || [B.2.1] TB_X86A ||
      OMNI_HW_R3, OMNI_HW_R5, OMNI_HW_R12, OMNI_HW_R0, OMNI_HW_R1, OMNI_HW_R2, OMNI_HW_R6,                           // | || [B.2.1] TB_X86B ||
      OMNI_HW_R7, OMNI_HW_R8, OMNI_HW_R9, OMNI_HW_R10, OMNI_HW_R11, OMNI_HW_R15};                                    // | || [B.2.1] TB_X86C ||
  static const uint8_t k_arm[OMNI_ISA_POS_REGS] = {                                                                  // | || [B.2.1] TB_ARMA ||
      OMNI_HW_R19, OMNI_HW_R20, OMNI_HW_R21, OMNI_HW_R0, OMNI_HW_R1, OMNI_HW_R2, OMNI_HW_R3,                         // | || [B.2.1] TB_ARMB ||
      OMNI_HW_R4, OMNI_HW_R5, OMNI_HW_R6, OMNI_HW_R7, OMNI_HW_R9, OMNI_HW_R30};                                      // | || [B.2.1] TB_ARMC ||
  static const uint8_t k_rv[OMNI_ISA_POS_REGS] = {                                                                   // | || [B.2.1] TB_RVA  ||
      OMNI_HW_R9, OMNI_HW_R18, OMNI_HW_R19, OMNI_HW_R10, OMNI_HW_R11, OMNI_HW_R12, OMNI_HW_R13,                      // | || [B.2.1] TB_RVB  ||
      OMNI_HW_R14, OMNI_HW_R15, OMNI_HW_R16, OMNI_HW_R17, OMNI_HW_R5, OMNI_HW_R1};                                   // | || [B.2.1] TB_RVC  ||
  if ((out_hw_reg == OMNI_NULL) || !omni_isa_arch_is_supported(arch_id)) {                                           // | || [B.2.1] RL_BAD  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_ENCODE_BOUNDS; }                           // | || [B.2.1] RL_BE   ||
    return OMNI_ISA_OPCODES_ROLLBACK;                                                                                // | || [B.2.1] RL_BR   ||
  }                                                                                                                  // | || [B.2.1] RL_EB   ||
  if (omni_slot == (int8_t)OMNI_REG_ZERO_SINK_INDEX) {                                                               // | || [B.2.1] RL_Z0   ||
    if (arch_id == (uint8_t)OMNI_ARCH_AARCH64) {                                                                     // | || [B.2.1] RL_ZA   ||
      *out_hw_reg = (uint8_t)OMNI_ISA_A64_ZR;                                                                        // | || [B.2.1] RL_ZAW  ||
      if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                   // | || [B.2.1] RL_ZAE  ||
      return OMNI_ISA_OPCODES_PROCEED;                                                                               // | || [B.2.1] RL_ZAR  ||
    }                                                                                                                // | || [B.2.1] RL_EZA  ||
    if (arch_id == (uint8_t)OMNI_ARCH_RISCV64) {                                                                     // | || [B.2.1] RL_ZR   ||
      *out_hw_reg = 0U;                                                                                              // | || [B.2.1] RL_ZRW  ||
      if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                   // | || [B.2.1] RL_ZRE  ||
      return OMNI_ISA_OPCODES_PROCEED;                                                                               // | || [B.2.1] RL_ZRR  ||
    }                                                                                                                // | || [B.2.1] RL_EZR  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_ENCODE_BOUNDS; }                           // | || [B.2.1] RL_ZXE  ||
    return OMNI_ISA_OPCODES_ROLLBACK;                                                                                // | || [B.2.1] RL_ZXR  ||
  }                                                                                                                  // | || [B.2.1] RL_EZ0  ||
  if ((omni_slot < 1) || (omni_slot > (int8_t)OMNI_REG_ADDR_MAX)) {                                                  // | || [B.2.1] RL_RNG  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_ENCODE_BOUNDS; }                           // | || [B.2.1] RL_RE   ||
    return OMNI_ISA_OPCODES_ROLLBACK;                                                                                // | || [B.2.1] RL_RR   ||
  }                                                                                                                  // | || [B.2.1] RL_ERG  ||
  {                                                                                                                  // | || [B.2.1] RL_MAP  ||
    const size_t ix = omni_index_nospec((size_t)(omni_slot - 1), (size_t)OMNI_ISA_POS_REGS);                         // | || [B.2.1] RL_IX   ||
    if (arch_id == (uint8_t)OMNI_ARCH_X86_64) { *out_hw_reg = k_x86[ix]; }                                           // | || [B.2.1] RL_MX   ||
    else if (arch_id == (uint8_t)OMNI_ARCH_AARCH64) { *out_hw_reg = k_arm[ix]; }                                     // | || [B.2.1] RL_MA   ||
    else { *out_hw_reg = k_rv[ix]; }                                                                                 // | || [B.2.1] RL_MR   ||
    if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                     // | || [B.2.1] RL_E0   ||
    return OMNI_ISA_OPCODES_PROCEED;                                                                               // ==| || [B.2.1] RL_OK   ||
  }                                                                                                                  // | || [B.2.1] RL_EMP  ||
}                                                                                                                    // | || [B.2.1] END_RL  ||
/** @brief True iff slot +1..+13 is callee-saved per OMNI_REG_CALLEE_SAVED_MASK. */                                  // | || [B.2.1] DOC_CS  ||
OMNI_NODISCARD static inline bool omni_isa_reg_is_callee_saved(int8_t omni_slot) OMNI_NOEXCEPT {                     // | || [B.2.1] FN_CS   ||
  if ((omni_slot < 1) || (omni_slot > (int8_t)OMNI_REG_ADDR_MAX)) { return false; }                                  // | || [B.2.1] CS_CHK  ||
  return (((uint32_t)OMNI_REG_CALLEE_SAVED_MASK                                                                      // | || [B.2.1] CS_RT1  ||
           >> (unsigned int)(omni_slot - 1)) & 1U) != 0U;                                                          // ==| || [B.2.1] CS_RET  ||
}                                                                                                                    // | || [B.2.1] END_CS  ||
// || | ---[ B.2.2: W^X-Passive 3-ISA Native Byte Encoder & Multi-Op Lowering Plan ]----------------------------------- | || [B.2.2] ENCODE  ||
/** @brief Internal helper storing a 32-bit little-endian ARM64/RV64 instruction word into POD. */                   // | || [B.2.2] DOC_L4  ||
static inline void omni_isa_emit_le32_(                                                                              // | || [B.2.2] FN_L4A  ||
    uint32_t word, omnicode_mach_inst_t *OMNI_RESTRICT out) OMNI_NOEXCEPT {                                          // | || [B.2.2] FN_L4B  ||
  omni_store_le32_unaligned(out->bytes, word);                                                                       // | || [B.2.2] L4_STR  ||
  out->hw_encoding_word = word;                                                                                      // | || [B.2.2] L4_WD   ||
  out->byte_len = (uint8_t)OMNI_ISA_K_B4;                                                                            // | || [B.2.2] L4_LN   ||
}                                                                                                                    // | || [B.2.2] END_L4  ||
/** @brief Internal helper encoding 0-operand sanctuary/control/CSR ops across 3 ISAs. */                            // | || [B.2.2] DOC_E0  ||
OMNI_NODISCARD static inline bool omni_isa_encode_zero_op_(                                                          // | || [B.2.2] FN_E0A  ||
    uint16_t opcode_id, uint8_t arch_id, omnicode_mach_inst_t *OMNI_RESTRICT out) OMNI_NOEXCEPT {                    // | || [B.2.2] FN_E0B  ||
  if (arch_id == (uint8_t)OMNI_ARCH_X86_64) {                                                                        // | || [B.2.2] E0_X86  ||
    switch (opcode_id) {                                                                                             // | || [B.2.2] X_SW    ||
      case OMNI_ISA_OP_AWAIT:                                                                                        // | || [B.2.2] X_AWT   ||
        out->bytes[0] = (uint8_t)OMNI_X86_PAUSE_B0; out->bytes[1] = (uint8_t)OMNI_X86_PAUSE_B1;                      // | || [B.2.2] X_AWTB  ||
        out->byte_len = (uint8_t)OMNI_ISA_K_B2;                                                                      // | || [B.2.2] X_AWTL  ||
        out->hw_encoding_word = (uint32_t)OMNI_X86_PAUSE_W; return true;                                             // | || [B.2.2] X_AWTR  ||
      case OMNI_ISA_OP_FENCE:                                                                                        // | || [B.2.2] X_FNC   ||
        out->bytes[0] = (uint8_t)OMNI_X86_OP_0F; out->bytes[1] = (uint8_t)OMNI_X86_OP_AE;                            // | || [B.2.2] X_FNCB1 ||
        out->bytes[OMNI_ISA_K_B2] = (uint8_t)OMNI_X86_MFENCE_B2;                                                     // | || [B.2.2] X_FNCB2 ||
        out->byte_len = (uint8_t)OMNI_ISA_K_B3;                                                                      // | || [B.2.2] X_FNCL  ||
        out->hw_encoding_word = (uint32_t)OMNI_X86_MFENCE_W; return true;                                            // | || [B.2.2] X_FNCR  ||
      case OMNI_ISA_OP_GUARD:                                                                                        // | || [B.2.2] X_GRD   ||
        out->bytes[0] = (uint8_t)OMNI_X86_OP_0F; out->bytes[1] = (uint8_t)OMNI_X86_OP_AE;                            // | || [B.2.2] X_GRDB1 ||
        out->bytes[OMNI_ISA_K_B2] = (uint8_t)OMNI_X86_LFENCE_B2;                                                     // | || [B.2.2] X_GRDB2 ||
        out->byte_len = (uint8_t)OMNI_ISA_K_B3;                                                                      // | || [B.2.2] X_GRDL  ||
        out->hw_encoding_word = (uint32_t)OMNI_X86_LFENCE_W; return true;                                            // | || [B.2.2] X_GRDR  ||
      case OMNI_ISA_OP_HALT:                                                                                         // | || [B.2.2] X_HLT   ||
        out->bytes[0] = (uint8_t)OMNI_X86_OP_0F; out->bytes[1] = (uint8_t)OMNI_X86_UD2_B1;                           // | || [B.2.2] X_HLTB  ||
        out->byte_len = (uint8_t)OMNI_ISA_K_B2;                                                                      // | || [B.2.2] X_HLTL  ||
        out->hw_encoding_word = (uint32_t)OMNI_X86_UD2_W; return true;                                               // | || [B.2.2] X_HLTR  ||
      case OMNI_ISA_OP_REST:                                                                                         // | || [B.2.2] X_RST   ||
        out->bytes[0] = (uint8_t)OMNI_X86_HLT_B0; out->byte_len = 1U;                                                // | || [B.2.2] X_RSTB  ||
        out->hw_encoding_word = (uint32_t)OMNI_X86_HLT_B0; return true;                                              // | || [B.2.2] X_RSTR  ||
      case OMNI_ISA_OP_RETURN:                                                                                       // | || [B.2.2] X_RET   ||
        out->bytes[0] = (uint8_t)OMNI_X86_RET_B0; out->byte_len = 1U;                                                // | || [B.2.2] X_RETB  ||
        out->hw_encoding_word = (uint32_t)OMNI_X86_RET_B0; return true;                                              // | || [B.2.2] X_RETR  ||
      case OMNI_ISA_OP_BALANCE:                                                                                      // | || [B.2.2] X_NOP   ||
        out->bytes[0] = (uint8_t)OMNI_X86_NOP_B0; out->byte_len = 1U;                                                // | || [B.2.2] X_NOPB  ||
        out->hw_encoding_word = (uint32_t)OMNI_X86_NOP_B0; return true;                                              // | || [B.2.2] X_NOPR  ||
      case OMNI_ISA_OP_SYSCALL:                                                                                      // | || [B.2.2] X_SYS   ||
        out->bytes[0] = (uint8_t)OMNI_X86_OP_0F; out->bytes[1] = (uint8_t)OMNI_X86_SYSCALL_B1;                       // | || [B.2.2] X_SYSR  ||
        out->byte_len = (uint8_t)OMNI_ISA_K_B2;                                                                      // | || [B.2.2] X_SYSL  ||
        out->hw_encoding_word = (uint32_t)OMNI_X86_SYSCALL_W; return true;                                           // | || [B.2.2] X_SYST  ||
      case OMNI_ISA_OP_CPUID:                                                                                        // | || [B.2.2] X_CID   ||
        out->bytes[0] = (uint8_t)OMNI_X86_OP_0F; out->bytes[1] = (uint8_t)OMNI_X86_CPUID_B1;                         // | || [B.2.2] X_CIDR  ||
        out->byte_len = (uint8_t)OMNI_ISA_K_B2;                                                                      // | || [B.2.2] X_CIDL  ||
        out->hw_encoding_word = (uint32_t)OMNI_X86_CPUID_W; return true;                                             // | || [B.2.2] X_CIDT  ||
      default: return false;                                                                                         // | || [B.2.2] X_NO    ||
    }                                                                                                                // | || [B.2.2] X_ESW   ||
  }                                                                                                                  // | || [B.2.2] E0_EX86 ||
  {                                                                                                                  // | || [B.2.2] E0_LE32 ||
    const bool is_arm = (arch_id == (uint8_t)OMNI_ARCH_AARCH64);                                                     // | || [B.2.2] E0_ARM  ||
    uint32_t w = 0U;                                                                                                 // | || [B.2.2] E0_W    ||
    switch (opcode_id) {                                                                                             // | || [B.2.2] E0_SW   ||
      case OMNI_ISA_OP_AWAIT: w = (uint32_t)(is_arm ? OMNI_A64_YIELD_W : OMNI_RV64_PAUSE_W); break;                  // | || [B.2.2] SW_AWT  ||
      case OMNI_ISA_OP_FENCE: w = (uint32_t)(is_arm ? OMNI_A64_DSB_SY_W : OMNI_RV64_FENCE_W); break;                 // | || [B.2.2] SW_FNC  ||
      case OMNI_ISA_OP_GUARD: w = (uint32_t)(is_arm ? OMNI_A64_CSDB_W : OMNI_RV64_GUARD_W); break;                   // | || [B.2.2] SW_GRD  ||
      case OMNI_ISA_OP_HALT: w = (uint32_t)(is_arm ? OMNI_A64_BRK0_W : OMNI_RV64_EBREAK_W); break;                   // | || [B.2.2] SW_HLT  ||
      case OMNI_ISA_OP_REST: w = (uint32_t)(is_arm ? OMNI_A64_WFI_W : OMNI_RV64_WFI_W); break;                       // | || [B.2.2] SW_RST  ||
      case OMNI_ISA_OP_RETURN: w = (uint32_t)(is_arm ? OMNI_A64_RET_W : OMNI_RV64_RET_W); break;                     // | || [B.2.2] SW_RET  ||
      case OMNI_ISA_OP_BALANCE: w = (uint32_t)(is_arm ? OMNI_A64_NOP_W : OMNI_RV64_NOP_W); break;                    // | || [B.2.2] SW_NOP  ||
      case OMNI_ISA_OP_SYSCALL: w = (uint32_t)(is_arm ? OMNI_A64_SVC0_W : OMNI_RV64_ECALL_W); break;                 // | || [B.2.2] SW_SYS  ||
      case OMNI_ISA_OP_CPUID: w = (uint32_t)(is_arm ? OMNI_A64_MIDR_W : OMNI_RV64_CSRR_W); break;                    // | || [B.2.2] SW_CID  ||
      default: return false;                                                                                         // | || [B.2.2] SW_DEF  ||
    }                                                                                                                // | || [B.2.2] E0_ESW  ||
    omni_isa_emit_le32_(w, out);                                                                                     // | || [B.2.2] E0_EM   ||
    return true;                                                                                                   // ==| || [B.2.2] E0_OK   ||
  }                                                                                                                  // | || [B.2.2] E0_EL32 ||
}                                                                                                                    // | || [B.2.2] END_E0  ||
/** @brief Internal helper encoding 64-bit reg-reg ALU/bitwise/bind/cmp across 3 ISAs. */                            // | || [B.2.2] DOC_ER  ||
OMNI_NODISCARD static inline bool omni_isa_encode_rr64_(                                                             // | || [B.2.2] FN_ERA  ||
    uint16_t opcode_id, uint8_t arch_id, uint8_t dst_hw, uint8_t src_hw,                                             // | || [B.2.2] FN_ERB  ||
    omnicode_mach_inst_t *OMNI_RESTRICT out) OMNI_NOEXCEPT {                                                         // | || [B.2.2] FN_ERC  ||
  if (arch_id == (uint8_t)OMNI_ARCH_X86_64) {                                                                        // | || [B.2.2] ER_X86  ||
    uint8_t opb = 0U;                                                                                                // | || [B.2.2] X_OPB   ||
    const uint8_t sh3 = (uint8_t)OMNI_ISA_SH3;                                                                       // | || [B.2.2] X_S3    ||
    const uint8_t m3 = (uint8_t)OMNI_ISA_REG3_MASK;                                                                  // | || [B.2.2] X_M3    ||
    const uint8_t rex = (uint8_t)((uint32_t)OMNI_X86_REX_W                                                           // | || [B.2.2] X_REX1  ||
        | ((((uint32_t)src_hw >> sh3) & 1U) << OMNI_ISA_SH2)                                                         // | || [B.2.2] X_REX2  ||
        | (((uint32_t)dst_hw >> sh3) & 1U));                                                                         // | || [B.2.2] X_REX3  ||
    const uint8_t mrm = (uint8_t)((uint8_t)OMNI_X86_MODRM_REG                                                        // | || [B.2.2] X_MRM1  ||
        | ((src_hw & m3) << sh3) | (dst_hw & m3));                                                                   // | || [B.2.2] X_MRM2  ||
    switch (opcode_id) {                                                                                             // | || [B.2.2] X_RSW   ||
      case OMNI_ISA_OP_ADD: opb = (uint8_t)OMNI_X86_OP_ADD; break;                                                   // | || [B.2.2] X_ADD   ||
      case OMNI_ISA_OP_SUBTRACT: opb = (uint8_t)OMNI_X86_OP_SUB; break;                                              // | || [B.2.2] X_SUB   ||
      case OMNI_ISA_OP_WITH: opb = (uint8_t)OMNI_X86_OP_AND; break;                                                  // | || [B.2.2] X_AND   ||
      case OMNI_ISA_OP_OR: opb = (uint8_t)OMNI_X86_OP_OR; break;                                                     // | || [B.2.2] X_OR    ||
      case OMNI_ISA_OP_EITHER: opb = (uint8_t)OMNI_X86_OP_XOR; break;                                                // | || [B.2.2] X_XOR   ||
      case OMNI_ISA_OP_BIND: opb = (uint8_t)OMNI_X86_OP_MOV; break;                                                  // | || [B.2.2] X_MOV   ||
      case OMNI_ISA_OP_CMP: opb = (uint8_t)OMNI_X86_OP_CMP; break;                                                   // | || [B.2.2] X_CMP   ||
      default: return false;                                                                                         // | || [B.2.2] X_NO    ||
    }                                                                                                                // | || [B.2.2] X_ERSW  ||
    out->bytes[0] = rex; out->bytes[1] = opb; out->bytes[OMNI_ISA_K_B2] = mrm;                                       // | || [B.2.2] X_EMIT1 ||
    out->byte_len = (uint8_t)OMNI_ISA_K_B3;                                                                          // | || [B.2.2] X_EMIT2 ||
    out->hw_encoding_word =                                                                                          // | || [B.2.2] X_WRD1  ||
        ((uint32_t)mrm << OMNI_ISA_SH16) | ((uint32_t)opb << OMNI_ISA_SH8) | (uint32_t)rex;                          // | || [B.2.2] X_WRD2  ||
    return true;                                                                                                     // | || [B.2.2] X_OK    ||
  }                                                                                                                  // | || [B.2.2] ER_EX86 ||
  if (arch_id == (uint8_t)OMNI_ARCH_AARCH64) {                                                                       // | || [B.2.2] ER_ARM  ||
    const uint32_t d = (uint32_t)(dst_hw & (uint8_t)OMNI_ISA_REG5_MASK);                                             // | || [B.2.2] A_D     ||
    const uint32_t s = (uint32_t)(src_hw & (uint8_t)OMNI_ISA_REG5_MASK);                                             // | || [B.2.2] A_S     ||
    uint32_t w = 0U;                                                                                                 // | || [B.2.2] A_W     ||
    const uint32_t sd = (s << OMNI_ISA_SH16) | (d << OMNI_ISA_SH5) | d;                                              // | || [B.2.2] A_SD    ||
    switch (opcode_id) {                                                                                             // | || [B.2.2] A_SW    ||
      case OMNI_ISA_OP_ADD: w = (uint32_t)OMNI_A64_ADD_BASE | sd; break;                                             // | || [B.2.2] A_ADD   ||
      case OMNI_ISA_OP_SUBTRACT: w = (uint32_t)OMNI_A64_SUB_BASE | sd; break;                                        // | || [B.2.2] A_SUB   ||
      case OMNI_ISA_OP_WITH: w = (uint32_t)OMNI_A64_AND_BASE | sd; break;                                            // | || [B.2.2] A_AND   ||
      case OMNI_ISA_OP_OR: w = (uint32_t)OMNI_A64_ORR_BASE | sd; break;                                              // | || [B.2.2] A_OR    ||
      case OMNI_ISA_OP_EITHER: w = (uint32_t)OMNI_A64_EOR_BASE | sd; break;                                          // | || [B.2.2] A_XOR   ||
      case OMNI_ISA_OP_BIND: w = (uint32_t)OMNI_A64_MOV_BASE | (s << OMNI_ISA_SH16) | d; break;                      // | || [B.2.2] A_MOV   ||
      case OMNI_ISA_OP_CMP:                                                                                          // | || [B.2.2] A_CMP1  ||
        w = (uint32_t)OMNI_A64_CMP_BASE | (s << OMNI_ISA_SH16) | (d << OMNI_ISA_SH5); break;                         // | || [B.2.2] A_CMP2  ||
      default: return false;                                                                                         // | || [B.2.2] A_NO    ||
    }                                                                                                                // | || [B.2.2] A_ESW   ||
    omni_isa_emit_le32_(w, out);                                                                                     // | || [B.2.2] A_EMIT  ||
    return true;                                                                                                     // | || [B.2.2] A_OK    ||
  }                                                                                                                  // | || [B.2.2] ER_EARM ||
  {                                                                                                                  // | || [B.2.2] ER_RV   ||
    const uint32_t d = (uint32_t)(dst_hw & (uint8_t)OMNI_ISA_REG5_MASK);                                             // | || [B.2.2] R_D     ||
    const uint32_t s = (uint32_t)(src_hw & (uint8_t)OMNI_ISA_REG5_MASK);                                             // | || [B.2.2] R_S     ||
    const uint32_t base = (s << OMNI_ISA_SH20) | (d << OMNI_ISA_SH15)                                                // | || [B.2.2] R_BS1   ||
        | (d << OMNI_ISA_SH7) | (uint32_t)OMNI_RV64_OP_REG;                                                          // | || [B.2.2] R_BS2   ||
    uint32_t w = 0U;                                                                                                 // | || [B.2.2] R_W     ||
    switch (opcode_id) {                                                                                             // | || [B.2.2] R_SW    ||
      case OMNI_ISA_OP_ADD: w = base; break;                                                                         // | || [B.2.2] R_ADD   ||
      case OMNI_ISA_OP_SUBTRACT: w = ((uint32_t)OMNI_RV64_F7_SUB << OMNI_ISA_SH25) | base; break;                    // | || [B.2.2] R_SUB   ||
      case OMNI_ISA_OP_WITH: w = ((uint32_t)OMNI_RV64_F3_AND << OMNI_ISA_SH12) | base; break;                        // | || [B.2.2] R_AND   ||
      case OMNI_ISA_OP_OR: w = ((uint32_t)OMNI_RV64_F3_OR << OMNI_ISA_SH12) | base; break;                           // | || [B.2.2] R_OR    ||
      case OMNI_ISA_OP_EITHER: w = ((uint32_t)OMNI_RV64_F3_XOR << OMNI_ISA_SH12) | base; break;                      // | || [B.2.2] R_XOR   ||
      case OMNI_ISA_OP_BIND:                                                                                         // | || [B.2.2] R_MOV1  ||
        w = (s << OMNI_ISA_SH15) | (d << OMNI_ISA_SH7) | (uint32_t)OMNI_RV64_OP_IMM; break;                          // | || [B.2.2] R_MOV2  ||
      case OMNI_ISA_OP_CMP: w = ((uint32_t)OMNI_RV64_F3_SLT << OMNI_ISA_SH12) | base; break;                         // | || [B.2.2] R_CMP   ||
      default: return false;                                                                                         // | || [B.2.2] R_NO    ||
    }                                                                                                                // | || [B.2.2] R_ESW   ||
    omni_isa_emit_le32_(w, out);                                                                                     // | || [B.2.2] R_EMIT  ||
    return true;                                                                                                   // ==| || [B.2.2] R_OK    ||
  }                                                                                                                  // | || [B.2.2] ER_ERV  ||
}                                                                                                                    // | || [B.2.2] END_ER  ||
/** @brief Internal helper encoding 64-bit unary in-place NEGATE across 3 ISAs. */                                   // | || [B.2.2] DOC_EU  ||
OMNI_NODISCARD static inline bool omni_isa_encode_unary64_(                                                          // | || [B.2.2] FN_EUA  ||
    uint16_t opcode_id, uint8_t arch_id, uint8_t dst_hw,                                                             // | || [B.2.2] FN_EUB  ||
    omnicode_mach_inst_t *OMNI_RESTRICT out) OMNI_NOEXCEPT {                                                         // | || [B.2.2] FN_EUC  ||
  if (opcode_id != (uint16_t)OMNI_ISA_OP_NEGATE) { return false; }                                                   // | || [B.2.2] EU_CHK  ||
  if (arch_id == (uint8_t)OMNI_ARCH_X86_64) {                                                                        // | || [B.2.2] EU_X86  ||
    const uint8_t rex = (uint8_t)((uint32_t)OMNI_X86_REX_W                                                           // | || [B.2.2] EU_RX1  ||
        | (((uint32_t)dst_hw >> OMNI_ISA_SH3) & 1U));                                                                // | || [B.2.2] EU_RX2  ||
    const uint8_t opb = (uint8_t)OMNI_X86_OP_UNARY_GRP3;                                                             // | || [B.2.2] EU_OPB  ||
    const uint8_t mrm = (uint8_t)((uint32_t)OMNI_X86_MODRM_NEG                                                       // | || [B.2.2] EU_MR1  ||
        | ((uint32_t)dst_hw & (uint32_t)OMNI_ISA_REG3_MASK));                                                        // | || [B.2.2] EU_MR2  ||
    out->bytes[0] = rex; out->bytes[1] = opb; out->bytes[OMNI_ISA_K_B2] = mrm;                                       // | || [B.2.2] EU_XEM  ||
    out->byte_len = (uint8_t)OMNI_ISA_K_B3;                                                                          // | || [B.2.2] EU_XLN  ||
    out->hw_encoding_word = ((uint32_t)mrm << OMNI_ISA_SH16)                                                         // | || [B.2.2] EU_XW1  ||
        | ((uint32_t)opb << OMNI_ISA_SH8) | (uint32_t)rex;                                                           // | || [B.2.2] EU_XW2  ||
    return true;                                                                                                     // | || [B.2.2] EU_XOK  ||
  }                                                                                                                  // | || [B.2.2] EU_EX8  ||
  {                                                                                                                  // | || [B.2.2] EU_ARMV ||
    const uint32_t d = (uint32_t)(dst_hw & (uint8_t)OMNI_ISA_REG5_MASK);                                             // | || [B.2.2] EU_D    ||
    const uint32_t w = (arch_id == (uint8_t)OMNI_ARCH_AARCH64)                                                       // | || [B.2.2] EU_W1   ||
        ? ((uint32_t)OMNI_A64_NEG_BASE | (d << OMNI_ISA_SH16) | d)                                                   // | || [B.2.2] EU_WA   ||
        : ((uint32_t)OMNI_RV64_NEG_BASE | (d << OMNI_ISA_SH20) | (d << OMNI_ISA_SH7));                               // | || [B.2.2] EU_WR   ||
    omni_isa_emit_le32_(w, out);                                                                                     // | || [B.2.2] EU_EM   ||
    return true;                                                                                                   // ==| || [B.2.2] EU_OK   ||
  }                                                                                                                  // | || [B.2.2] EU_EA   ||
}                                                                                                                    // | || [B.2.2] END_EU  ||
/** @brief Internal helper encoding 64-bit reg-imm BIND across 3 ISAs (bounds-checked). */                           // | || [B.2.2] DOC_EI  ||
OMNI_NODISCARD static inline bool omni_isa_encode_ri64_(                                                             // | || [B.2.2] FN_EIA  ||
    uint16_t opcode_id, uint8_t arch_id, uint8_t dst_hw, uint64_t imm_val,                                           // | || [B.2.2] FN_EIB  ||
    omnicode_mach_inst_t *OMNI_RESTRICT out) OMNI_NOEXCEPT {                                                         // | || [B.2.2] FN_EIC  ||
  if (opcode_id != (uint16_t)OMNI_ISA_OP_BIND) { return false; }                                                     // | || [B.2.2] EI_CHK  ||
  if (arch_id == (uint8_t)OMNI_ARCH_X86_64) {                                                                        // | || [B.2.2] EI_X86  ||
    const uint8_t rex = (uint8_t)((uint32_t)OMNI_X86_REX_W                                                           // | || [B.2.2] EI_RX1  ||
        | (((uint32_t)dst_hw >> OMNI_ISA_SH3) & 1U));                                                                // | || [B.2.2] EI_RX2  ||
    const uint8_t mrm = (uint8_t)((uint32_t)OMNI_X86_MODRM_REG                                                       // | || [B.2.2] EI_MR1  ||
        | ((uint32_t)dst_hw & (uint32_t)OMNI_ISA_REG3_MASK));                                                        // | || [B.2.2] EI_MR2  ||
    if (imm_val > OMNI_ISA_IMM32_MAX) { return false; }                                                              // | || [B.2.2] EI_XBD  ||
    out->bytes[0] = rex;                                                                                             // | || [B.2.2] EI_XB0  ||
    out->bytes[1] = (uint8_t)OMNI_X86_OP_MOV_IMM32;                                                                  // | || [B.2.2] EI_XB1  ||
    out->bytes[OMNI_ISA_K_B2] = mrm;                                                                                 // | || [B.2.2] EI_XB2  ||
    omni_store_le32_unaligned(&out->bytes[OMNI_ISA_K_B3], (uint32_t)imm_val);                                        // | || [B.2.2] EI_XST  ||
    out->byte_len = (uint8_t)OMNI_ISA_K_B7;                                                                          // | || [B.2.2] EI_XLN  ||
    out->hw_encoding_word = (uint32_t)imm_val;                                                                       // | || [B.2.2] EI_XWD  ||
    return true;                                                                                                     // | || [B.2.2] EI_XOK  ||
  }                                                                                                                  // | || [B.2.2] EI_EX8  ||
  if (arch_id == (uint8_t)OMNI_ARCH_AARCH64) {                                                                       // | || [B.2.2] EI_ARM  ||
    const uint32_t d = (uint32_t)(dst_hw & (uint8_t)OMNI_ISA_REG5_MASK);                                             // | || [B.2.2] EI_AD   ||
    if (imm_val > OMNI_ISA_IMM16_MAX) { return false; }                                                              // | || [B.2.2] EI_ABD  ||
    omni_isa_emit_le32_((uint32_t)OMNI_A64_MOVZ_BASE                                                                 // | || [B.2.2] EI_AE1  ||
        | ((uint32_t)imm_val << OMNI_ISA_SH5) | d, out);                                                             // | || [B.2.2] EI_AE2  ||
    return true;                                                                                                     // | || [B.2.2] EI_AOK  ||
  }                                                                                                                  // | || [B.2.2] EI_EARM ||
  {                                                                                                                  // | || [B.2.2] EI_RV   ||
    const uint32_t d = (uint32_t)(dst_hw & (uint8_t)OMNI_ISA_REG5_MASK);                                             // | || [B.2.2] EI_RD   ||
    if (imm_val > OMNI_ISA_IMM11_MAX) { return false; }                                                              // | || [B.2.2] EI_RBD  ||
    omni_isa_emit_le32_((((uint32_t)imm_val & (uint32_t)OMNI_RV64_IMM12_MASK) << OMNI_ISA_SH20)                      // | || [B.2.2] EI_RE1  ||
        | (d << OMNI_ISA_SH7) | (uint32_t)OMNI_RV64_OP_IMM, out);                                                    // | || [B.2.2] EI_RE2  ||
    return true;                                                                                                   // ==| || [B.2.2] EI_ROK  ||
  }                                                                                                                  // | || [B.2.2] EI_ERV  ||
}                                                                                                                    // | || [B.2.2] END_EI  ||
/** @brief Encode OmniCode opcode + operands passively into real x86_64/aarch64/riscv64 bytes. */                    // | || [B.2.2] DOC_ENC ||
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_status omni_isa_encode_native(                                // | || [B.2.2] FN_ENC1 ||
    uint16_t opcode_id, uint8_t arch_id, uint8_t width_bits, uint8_t wall_policy,                                    // | || [B.2.2] FN_ENC2 ||
    const omnicode_isa_operand_t *op0, const omnicode_isa_operand_t *op1,                                            // | || [B.2.2] FN_ENC3 ||
    omnicode_mach_inst_t *OMNI_RESTRICT out_inst, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                   // | || [B.2.2] FN_ENC4 ||
  omnicode_mach_inst_t tmp = {{0U}, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, {0U, 0U, 0U}};                                   // | || [B.2.2] ENC_TMP ||
  if (omni_isa_opcode_is_sentinel_collision(opcode_id)) {                                                            // | || [B.2.2] ENC_FN  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_SENTINEL_LOCK; }                           // | || [B.2.2] ENC_FE  ||
    return OMNI_ISA_OPCODES_HALT;                                                                                    // | || [B.2.2] ENC_FH  ||
  }                                                                                                                  // | || [B.2.2] ENC_EF  ||
  if ((out_inst == OMNI_NULL) || (opcode_id == (uint16_t)OMNI_ISA_OP_VOID)                                           // | || [B.2.2] ENC_B1  ||
      || !omni_isa_arch_is_supported(arch_id) || !omni_isa_width_is_valid(width_bits)                                // | || [B.2.2] ENC_B2  ||
      || !omni_isa_wall_is_valid(wall_policy)) {                                                                     // | || [B.2.2] ENC_B3  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_ENCODE_BOUNDS; }                           // | || [B.2.2] ENC_BE  ||
    return OMNI_ISA_OPCODES_ROLLBACK;                                                                                // | || [B.2.2] ENC_BR  ||
  }                                                                                                                  // | || [B.2.2] ENC_EB  ||
  tmp.opcode_id = opcode_id;                                                                                         // | || [B.2.2] ENC_OP  ||
  tmp.arch_id = arch_id;                                                                                             // | || [B.2.2] ENC_AR  ||
  tmp.width_bits = width_bits;                                                                                       // | || [B.2.2] ENC_WD  ||
  tmp.wall_policy = wall_policy;                                                                                     // | || [B.2.2] ENC_WL  ||
  tmp.flags = (uint8_t)(OMNI_ISA_ENC_FLAG_DIRECT | OMNI_ISA_ENC_FLAG_WX_PASSIVE);                                    // | || [B.2.2] ENC_FL  ||
  if (omni_isa_encode_zero_op_(opcode_id, arch_id, &tmp)) {                                                          // | || [B.2.2] ENC_Z0  ||
    tmp.flags = (uint8_t)(tmp.flags | OMNI_ISA_ENC_FLAG_ZERO_OP);                                                    // | || [B.2.2] ENC_ZF  ||
    *out_inst = tmp;                                                                                                 // | || [B.2.2] ENC_ZW  ||
    if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                     // | || [B.2.2] ENC_ZE  ||
    return OMNI_ISA_OPCODES_PROCEED;                                                                                 // | || [B.2.2] ENC_ZR  ||
  }                                                                                                                  // | || [B.2.2] ENC_EZ  ||
  if ((op0 != OMNI_NULL) && (op1 == OMNI_NULL) && (width_bits == (uint8_t)OMNI_ISA_W64)                              // | || [B.2.2] ENC_UN1 ||
      && (op0->kind == (uint8_t)OMNI_ISA_OPND_REG)                                                                   // | || [B.2.2] ENC_UN2 ||
      && (op0->reg_slot != (int8_t)OMNI_REG_ZERO_SINK_INDEX)) {                                                      // | || [B.2.2] ENC_UN3 ||
    uint8_t d_hw = 0U;                                                                                               // | || [B.2.2] ENC_UDH ||
    uint16_t lerr = 0U;                                                                                              // | || [B.2.2] ENC_ULE ||
    if (omni_isa_lower_reg(op0->reg_slot, arch_id, &d_hw, &lerr) != OMNI_ISA_OPCODES_PROCEED) {                      // | || [B.2.2] ENC_ULD ||
      if (out_err != OMNI_NULL) { *out_err = lerr; }                                                                 // | || [B.2.2] ENC_ULR ||
      return OMNI_ISA_OPCODES_ROLLBACK;                                                                              // | || [B.2.2] ENC_ULB ||
    }                                                                                                                // | || [B.2.2] ENC_EUL ||
    if (omni_isa_encode_unary64_(opcode_id, arch_id, d_hw, &tmp)) {                                                  // | || [B.2.2] ENC_EU  ||
      tmp.flags = (uint8_t)(tmp.flags | OMNI_ISA_ENC_FLAG_UNARY);                                                    // | || [B.2.2] ENC_UF  ||
      *out_inst = tmp;                                                                                               // | || [B.2.2] ENC_UW  ||
      if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                   // | || [B.2.2] ENC_UE  ||
      return OMNI_ISA_OPCODES_PROCEED;                                                                               // | || [B.2.2] ENC_UO  ||
    }                                                                                                                // | || [B.2.2] ENC_EEU ||
  }                                                                                                                  // | || [B.2.2] ENC_EUN ||
  if ((op0 != OMNI_NULL) && (op1 != OMNI_NULL) && (width_bits == (uint8_t)OMNI_ISA_W64)                              // | || [B.2.2] ENC_RR1 ||
      && (op0->kind == (uint8_t)OMNI_ISA_OPND_REG) && (op1->kind == (uint8_t)OMNI_ISA_OPND_REG)) {                   // | || [B.2.2] ENC_RR2 ||
    uint8_t d_hw = 0U;                                                                                               // | || [B.2.2] ENC_DH  ||
    uint8_t s_hw = 0U;                                                                                               // | || [B.2.2] ENC_SH  ||
    uint16_t lerr = 0U;                                                                                              // | || [B.2.2] ENC_LE  ||
    if ((opcode_id != (uint16_t)OMNI_ISA_OP_CMP)                                                                     // | || [B.2.2] ENC_Z0A ||
        && (op0->reg_slot == (int8_t)OMNI_REG_ZERO_SINK_INDEX)) {                                                    // | || [B.2.2] ENC_Z0B ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_ENCODE_BOUNDS; }                         // | || [B.2.2] ENC_Z0E ||
      return OMNI_ISA_OPCODES_ROLLBACK;                                                                              // | || [B.2.2] ENC_Z0R ||
    }                                                                                                                // | || [B.2.2] ENC_EZ0 ||
    if ((omni_isa_lower_reg(op0->reg_slot, arch_id, &d_hw, &lerr) != OMNI_ISA_OPCODES_PROCEED)                       // | || [B.2.2] ENC_LD  ||
        || (omni_isa_lower_reg(op1->reg_slot, arch_id, &s_hw, &lerr) != OMNI_ISA_OPCODES_PROCEED)) {                 // | || [B.2.2] ENC_LS  ||
      if (out_err != OMNI_NULL) { *out_err = lerr; }                                                                 // | || [B.2.2] ENC_LR  ||
      return OMNI_ISA_OPCODES_ROLLBACK;                                                                              // | || [B.2.2] ENC_LB  ||
    }                                                                                                                // | || [B.2.2] ENC_EL  ||
    if (omni_isa_encode_rr64_(opcode_id, arch_id, d_hw, s_hw, &tmp)) {                                               // | || [B.2.2] ENC_ER  ||
      tmp.flags = (uint8_t)(tmp.flags | OMNI_ISA_ENC_FLAG_REG_REG);                                                  // | || [B.2.2] ENC_RF  ||
      *out_inst = tmp;                                                                                               // | || [B.2.2] ENC_RW  ||
      if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                   // | || [B.2.2] ENC_RE  ||
      return OMNI_ISA_OPCODES_PROCEED;                                                                               // | || [B.2.2] ENC_RO  ||
    }                                                                                                                // | || [B.2.2] ENC_EER ||
  }                                                                                                                  // | || [B.2.2] ENC_ERR ||
  if ((op0 != OMNI_NULL) && (op1 != OMNI_NULL) && (width_bits == (uint8_t)OMNI_ISA_W64)                              // | || [B.2.2] ENC_RI1 ||
      && (op0->kind == (uint8_t)OMNI_ISA_OPND_REG) && (op1->kind == (uint8_t)OMNI_ISA_OPND_IMM)                      // | || [B.2.2] ENC_RI2 ||
      && (op0->reg_slot != (int8_t)OMNI_REG_ZERO_SINK_INDEX)) {                                                      // | || [B.2.2] ENC_RI3 ||
    uint8_t d_hw = 0U;                                                                                               // | || [B.2.2] ENC_IDH ||
    uint16_t lerr = 0U;                                                                                              // | || [B.2.2] ENC_ILE ||
    if (omni_isa_lower_reg(op0->reg_slot, arch_id, &d_hw, &lerr) != OMNI_ISA_OPCODES_PROCEED) {                      // | || [B.2.2] ENC_ILD ||
      if (out_err != OMNI_NULL) { *out_err = lerr; }                                                                 // | || [B.2.2] ENC_ILR ||
      return OMNI_ISA_OPCODES_ROLLBACK;                                                                              // | || [B.2.2] ENC_ILB ||
    }                                                                                                                // | || [B.2.2] ENC_EIL ||
    if (omni_isa_encode_ri64_(opcode_id, arch_id, d_hw, op1->imm64, &tmp)) {                                         // | || [B.2.2] ENC_EI  ||
      tmp.flags = (uint8_t)(tmp.flags | OMNI_ISA_ENC_FLAG_REG_IMM);                                                  // | || [B.2.2] ENC_IF  ||
      *out_inst = tmp;                                                                                               // | || [B.2.2] ENC_IW  ||
      if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                   // | || [B.2.2] ENC_IE  ||
      return OMNI_ISA_OPCODES_PROCEED;                                                                               // | || [B.2.2] ENC_IO  ||
    }                                                                                                                // | || [B.2.2] ENC_EEI ||
  }                                                                                                                  // | || [B.2.2] ENC_ERI ||
  if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_ENCODE_BOUNDS; }                             // | || [B.2.2] ENC_FE2 ||
  return OMNI_ISA_OPCODES_ROLLBACK;                                                                                // ==| || [B.2.2] ENC_RT  ||
}                                                                                                                    // | || [B.2.2] END_ENC ||
/** @brief Query multi-op native lowering plan across Page 0x00 or a mounted extension page. */                      // | || [B.2.2] DOC_QLE ||
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_status omni_isa_query_lowering_ext(                           // | || [B.2.2] FN_QLE1 ||
    const omnicode_isa_page_desc_t *ext_page, const omnicode_isa_op_desc_t *ext_ops,                                 // | || [B.2.2] FN_QLE2 ||
    uint16_t opcode_id, uint8_t arch_id, uint8_t width_bits, uint8_t wall_policy,                                    // | || [B.2.2] FN_QLE3 ||
    omnicode_isa_lowering_plan_t *OMNI_RESTRICT out_plan,                                                            // | || [B.2.2] FN_QLE4 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.2] FN_QLE5 ||
  omnicode_isa_op_desc_t desc = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, {0, 0, 0, 0}};                          // | || [B.2.2] QLN_DSC ||
  omnicode_isa_lowering_plan_t pl = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, {0U, 0U, 0U}};                      // | || [B.2.2] QLN_PL  ||
  const uint8_t pg = (uint8_t)OMNI_ISA_OPCODE_PAGE((uint32_t)opcode_id);                                             // | || [B.2.2] QLN_PG  ||
  enum omnicode_isa_opcodes_status lst;                                                                              // | || [B.2.2] QLN_ST  ||
  if (omni_isa_opcode_is_sentinel_collision(opcode_id)) {                                                            // | || [B.2.2] QLN_FN  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_SENTINEL_LOCK; }                           // | || [B.2.2] QLN_FE  ||
    return OMNI_ISA_OPCODES_HALT;                                                                                    // | || [B.2.2] QLN_FH  ||
  }                                                                                                                  // | || [B.2.2] QLN_EF  ||
  if ((out_plan == OMNI_NULL) || !omni_isa_arch_is_supported(arch_id)                                                // | || [B.2.2] QLN_B1  ||
      || !omni_isa_width_is_valid(width_bits) || !omni_isa_wall_is_valid(wall_policy)) {                             // | || [B.2.2] QLN_B2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_ENCODE_BOUNDS; }                           // | || [B.2.2] QLN_BE  ||
    return OMNI_ISA_OPCODES_ROLLBACK;                                                                                // | || [B.2.2] QLN_BR  ||
  }                                                                                                                  // | || [B.2.2] QLN_EB  ||
  lst = omni_isa_lookup_op_ext(ext_page, ext_ops, opcode_id, &desc, out_err);                                        // | || [B.2.2] QLN_LK  ||
  if (lst != OMNI_ISA_OPCODES_PROCEED) { return lst; }                                                               // | || [B.2.2] QLN_LR  ||
  if ((pg != (uint8_t)OMNI_ISA_PAGE_SEED_CORE)                                                                       // | || [B.2.2] QLN_EA1 ||
      && ((ext_page->arch_mask & (uint8_t)(1U << (arch_id - 1U))) == 0U)) {                                          // | || [B.2.2] QLN_EA2 ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_ENCODE_BOUNDS; }                           // | || [B.2.2] QLN_EAE ||
    return OMNI_ISA_OPCODES_ROLLBACK;                                                                                // | || [B.2.2] QLN_EAR ||
  }                                                                                                                  // | || [B.2.2] QLN_EAK ||
  if (!omni_isa_op_supports_width_wall(&desc, width_bits, wall_policy)) {                                            // | || [B.2.2] QLN_WW1 ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_ENCODE_BOUNDS; }                           // | || [B.2.2] QLN_WWE ||
    return OMNI_ISA_OPCODES_ROLLBACK;                                                                                // | || [B.2.2] QLN_WWR ||
  }                                                                                                                  // | || [B.2.2] QLN_EWW ||
  pl.opcode_id = desc.opcode_id;                                                                                     // | || [B.2.2] QLN_OP  ||
  pl.native_hint = (uint16_t)(((uint16_t)desc.family << OMNI_ISA_SH8) | (uint16_t)desc.arity);                       // | || [B.2.2] QLN_HN  ||
  pl.arch_id = arch_id;                                                                                              // | || [B.2.2] QLN_AR  ||
  pl.seq_len = desc.seq_min;                                                                                         // | || [B.2.2] QLN_SQ  ||
  pl.width_bits = width_bits;                                                                                        // | || [B.2.2] QLN_WD  ||
  pl.wall_policy = wall_policy;                                                                                      // | || [B.2.2] QLN_WL  ||
  pl.flags = desc.enc_flags;                                                                                         // | || [B.2.2] QLN_FL  ||
  pl.need_scratch = (desc.seq_min > (uint8_t)OMNI_ISA_K_SQ2) ? 1U : 0U;                                              // | || [B.2.2] QLN_SC  ||
  pl.clobber_flags = (desc.family <= (uint8_t)OMNI_ISA_FAM_LOGIC) ? 1U : 0U;                                         // | || [B.2.2] QLN_CL  ||
  if (arch_id == (uint8_t)OMNI_ARCH_X86_64) {                                                                        // | || [B.2.2] QLN_X8  ||
    pl.total_min_bytes = desc.x86_min_len;                                                                           // | || [B.2.2] QLN_XM  ||
    pl.total_max_bytes = (uint8_t)((uint32_t)desc.seq_min * (uint32_t)OMNI_ISA_MAX_INST_BYTES_ABS);                  // | || [B.2.2] QLN_XX  ||
  } else {                                                                                                           // | || [B.2.2] QLN_ARV ||
    const uint8_t per = (arch_id == (uint8_t)OMNI_ARCH_AARCH64) ? desc.arm64_len : desc.rv64_len;                    // | || [B.2.2] QLN_PR  ||
    pl.total_min_bytes = (uint8_t)(per * desc.seq_min);                                                              // | || [B.2.2] QLN_PM  ||
    pl.total_max_bytes = (uint8_t)((uint32_t)OMNI_ISA_K_B4 * (uint32_t)desc.seq_min);                                // | || [B.2.2] QLN_PX  ||
  }                                                                                                                  // | || [B.2.2] QLN_EA  ||
  *out_plan = pl;                                                                                                    // | || [B.2.2] QLN_WR  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.2] QLN_E0  ||
  return OMNI_ISA_OPCODES_PROCEED;                                                                                 // ==| || [B.2.2] QLN_OK  ||
}                                                                                                                    // | || [B.2.2] END_QLE ||
/** @brief Query multi-op native lowering plan (1..4 instructions) for any Page 0x00 seed opcode. */                 // | || [B.2.2] DOC_QLN ||
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_status omni_isa_query_lowering(                               // | || [B.2.2] FN_QLN1 ||
    uint16_t opcode_id, uint8_t arch_id, uint8_t width_bits, uint8_t wall_policy,                                    // | || [B.2.2] FN_QLN2 ||
    omnicode_isa_lowering_plan_t *OMNI_RESTRICT out_plan,                                                            // | || [B.2.2] FN_QLN3 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.2] FN_QLN4 ||
  return omni_isa_query_lowering_ext(                                                                                // | || [B.2.2] QLN_DL1 ||
      (const omnicode_isa_page_desc_t *)OMNI_NULL, (const omnicode_isa_op_desc_t *)OMNI_NULL,                        // | || [B.2.2] QLN_DL2 ||
      opcode_id, arch_id, width_bits, wall_policy, out_plan, out_err);                                             // ==| || [B.2.2] QLN_DL3 ||
}                                                                                                                    // | || [B.2.2] END_QLN ||
/** @brief Append passive encoded machine bytes to caller buffer (zero mutation on error). */                        // | || [B.2.2] DOC_APB ||
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_status omni_isa_append_inst_bytes(                            // | || [B.2.2] FN_APB1 ||
    const omnicode_mach_inst_t *inst, uint8_t *OMNI_RESTRICT dst_buf, size_t dst_cap,                                // | || [B.2.2] FN_APB2 ||
    size_t *OMNI_RESTRICT inout_cursor, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                             // | || [B.2.2] FN_APB3 ||
  if ((inst != OMNI_NULL) && omni_isa_opcode_is_sentinel_collision(inst->opcode_id)) {                               // | || [B.2.2] APB_FN  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_SENTINEL_LOCK; }                           // | || [B.2.2] APB_FE  ||
    return OMNI_ISA_OPCODES_HALT;                                                                                    // | || [B.2.2] APB_FH  ||
  }                                                                                                                  // | || [B.2.2] APB_EF  ||
  if ((inst == OMNI_NULL) || (dst_buf == OMNI_NULL) || (inout_cursor == OMNI_NULL)                                   // | || [B.2.2] APB_B1  ||
      || (inst->byte_len < (uint8_t)OMNI_ISA_MAX_INST_BYTES_MIN)                                                     // | || [B.2.2] APB_B2  ||
      || (inst->byte_len > (uint8_t)OMNI_ISA_MAX_INST_BYTES_ABS)                                                     // | || [B.2.2] APB_B3  ||
      || ((inst->flags & OMNI_ISA_ENC_FLAG_WX_PASSIVE) == 0U)                                                        // | || [B.2.2] APB_B4  ||
      || (*inout_cursor > dst_cap) || ((size_t)inst->byte_len > (dst_cap - *inout_cursor))) {                        // | || [B.2.2] APB_B5  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_ENCODE_BOUNDS; }                           // | || [B.2.2] APB_BE  ||
    return OMNI_ISA_OPCODES_ROLLBACK;                                                                                // | || [B.2.2] APB_BR  ||
  }                                                                                                                  // | || [B.2.2] APB_EB  ||
  if (omni_memcpy_bytes(&dst_buf[*inout_cursor], inst->bytes, (size_t)inst->byte_len)                                // | || [B.2.2] APB_CP1 ||
      != OMNI_BYTES_PROCEED) {                                                                                       // | || [B.2.2] APB_CP2 ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_ENCODE_BOUNDS; }                           // | || [B.2.2] APB_CE  ||
    return OMNI_ISA_OPCODES_ROLLBACK;                                                                                // | || [B.2.2] APB_CR  ||
  }                                                                                                                  // | || [B.2.2] APB_ECP ||
  *inout_cursor += (size_t)inst->byte_len;                                                                           // | || [B.2.2] APB_ADV ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.2] APB_E0  ||
  return OMNI_ISA_OPCODES_PROCEED;                                                                                 // ==| || [B.2.2] APB_OK  ||
}                                                                                                                    // | || [B.2.2] END_APB ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Policy Resolver, Provenance Helpers & Twin-Rail Bridges | Z=0 POLICY ]------------------------+ || [B.3] POLICY    ||
// || | DOC: WHAT - Exposes default/fallback cfg, Null-Sink-Dominant resolver & CPI-<->-SI bridges for Leaf 0.          | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK > AWAIT > PROCEED lattice cleanly across Leaf 0 config resolution.         | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 supplies defaults + provenance; B.3.2 validates/resolves 8B policy PODs cleanly.              | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Defaults, Provenance Helpers & Twin-Rail Bridges ]------------------------------------------------- | || [B.3.1] HELPERS ||
/** @brief Return compiled active 8B Leaf 0 isa/opcodes policy card. */                                              // | || [B.3.1] DOC_DC  ||
OMNI_NODISCARD static inline omnicode_isa_opcodes_cfg_t                                                              // | || [B.3.1] FN_DC0  ||
omni_isa_opcodes_default_cfg(void) OMNI_NOEXCEPT {                                                                   // | || [B.3.1] FN_DC   ||
  const omnicode_isa_opcodes_cfg_t c = OMNI_ISA_OPCODES_DEFAULT_CFG;                                                 // | || [B.3.1] DC_C    ||
  return c;                                                                                                        // ==| || [B.3.1] DC_RET  ||
}                                                                                                                    // | || [B.3.1] END_DC  ||
/** @brief Return pure un-overridden 8B Leaf 0 survival fallback policy card. */                                     // | || [B.3.1] DOC_FC  ||
OMNI_NODISCARD static inline omnicode_isa_opcodes_cfg_t                                                              // | || [B.3.1] FN_FC0  ||
omni_isa_opcodes_fallback_cfg(void) OMNI_NOEXCEPT {                                                                  // | || [B.3.1] FN_FC   ||
  const omnicode_isa_opcodes_cfg_t c = OMNI_ISA_OPCODES_FALLBACK_CFG;                                                // | || [B.3.1] FC_C    ||
  return c;                                                                                                        // ==| || [B.3.1] FC_RET  ||
}                                                                                                                    // | || [B.3.1] END_FC  ||
/** @brief Combine two Leaf 0 T4 statuses via meet-semilattice (-2 < -1 < 0 < +1). */                                // | || [B.3.1] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_status omni_isa_opcodes_t4_meet(                              // | || [B.3.1] FN_MT   ||
    enum omnicode_isa_opcodes_status a, enum omnicode_isa_opcodes_status b) OMNI_NOEXCEPT {                          // | || [B.3.1] ARG_MT  ||
  return OMNI_CATCH_OR(a < b, a, b);                                                                               // ==| || [B.3.1] MT_RET  ||
}                                                                                                                    // | || [B.3.1] END_MT  ||
/** @brief Project Macro CPI- signal onto Micro -SI control floor. */                                                // | || [B.3.1] DOC_CS  ||
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_status omni_isa_opcodes_cpi_to_si(                            // | || [B.3.1] FN_CS   ||
    enum omnicode_isa_opcodes_cpi_signal cpi) OMNI_NOEXCEPT {                                                        // | || [B.3.1] ARG_CS  ||
  if (cpi == OMNI_ISA_OPCODES_CPI_TRIP) { return OMNI_ISA_OPCODES_HALT; }                                            // | || [B.3.1] CS_TRP  ||
  if (cpi == OMNI_ISA_OPCODES_CPI_THROW) { return OMNI_ISA_OPCODES_ROLLBACK; }                                       // | || [B.3.1] CS_THW  ||
  if (cpi == OMNI_ISA_OPCODES_CPI_CATCH) { return OMNI_ISA_OPCODES_AWAIT; }                                          // | || [B.3.1] CS_CAT  ||
  return OMNI_ISA_OPCODES_PROCEED;                                                                                 // ==| || [B.3.1] CS_CLR  ||
}                                                                                                                    // | || [B.3.1] END_CS  ||
/** @brief Derive Macro CPI- ground clarity from section ground status + config provenance. */                       // | || [B.3.1] DOC_MG  ||
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_cpi_signal                                                    // | || [B.3.1] FN_MG0  ||
omni_isa_opcodes_macro_from_ground(enum omnicode_isa_opcodes_status ground) OMNI_NOEXCEPT {                          // | || [B.3.1] FN_MG   ||
  if (ground == OMNI_ISA_OPCODES_HALT) { return OMNI_ISA_OPCODES_CPI_TRIP; }                                         // | || [B.3.1] MG_HLT  ||
  if (ground == OMNI_ISA_OPCODES_ROLLBACK) { return OMNI_ISA_OPCODES_CPI_THROW; }                                    // | || [B.3.1] MG_RBK  ||
  if ((ground == OMNI_ISA_OPCODES_AWAIT) || (OMNI_ISA_OPCODES_CFG_INJECTED > 0)) {                                   // | || [B.3.1] MG_CAT  ||
    return OMNI_ISA_OPCODES_CPI_CATCH;                                                                               // | || [B.3.1] MG_CR   ||
  }                                                                                                                  // | || [B.3.1] MG_EC   ||
  return OMNI_ISA_OPCODES_CPI_CLEAR;                                                                               // ==| || [B.3.1] MG_OK   ||
}                                                                                                                    // | || [B.3.1] END_MG  ||
/** @brief Provenance tag classifiers (valid, fallback, config bit, data bit). */                                    // | || [B.3.1] DOC_PR  ||
OMNI_NODISCARD static inline bool omni_isa_opcodes_source_is_valid(                                                  // | || [B.3.1] FN_SV   ||
    omnicode_isa_opcodes_source_t s) OMNI_NOEXCEPT {                                                                 // | || [B.3.1] ARG_SV  ||
  return (unsigned int)s <= (unsigned int)OMNI_ISA_OPCODES_SRC_CONFIG_DATA;                                        // ==| || [B.3.1] SV_RET  ||
}                                                                                                                    // | || [B.3.1] END_SV  ||
OMNI_NODISCARD static inline bool omni_isa_opcodes_source_is_fallback(                                               // | || [B.3.1] FN_SF   ||
    omnicode_isa_opcodes_source_t s) OMNI_NOEXCEPT { return s == OMNI_ISA_OPCODES_SRC_FALLBACK; }                    // | || [B.3.1] SF_RET  ||
OMNI_NODISCARD static inline bool omni_isa_opcodes_source_has_config(                                                // | || [B.3.1] FN_SC   ||
    omnicode_isa_opcodes_source_t s) OMNI_NOEXCEPT {                                                                 // | || [B.3.1] ARG_SC  ||
  return omni_isa_opcodes_source_is_valid(s) && (((unsigned int)s & 1U) != 0U);                                    // ==| || [B.3.1] SC_RET  ||
}                                                                                                                    // | || [B.3.1] END_SC  ||
OMNI_NODISCARD static inline bool omni_isa_opcodes_source_has_data(                                                  // | || [B.3.1] FN_SD   ||
    omnicode_isa_opcodes_source_t s) OMNI_NOEXCEPT {                                                                 // | || [B.3.1] ARG_SD  ||
  return (s == OMNI_ISA_OPCODES_SRC_DATA) || (s == OMNI_ISA_OPCODES_SRC_CONFIG_DATA);                              // ==| || [B.3.1] SD_RET  ||
}                                                                                                                    // | || [B.3.1] END_SD  ||
// || | ---[ B.3.2: 8B Policy Validator & Null-Sink-Dominant Atomic Resolver ]----------------------------------------- | || [B.3.2] RESOLVE ||
/** @brief Validate 8B Leaf 0 opcodes policy card (+1 PROCEED, 0 AWAIT, -1 ROLLBACK, -2 HALT). */                    // | || [B.3.2] DOC_VC  ||
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_status omni_isa_opcodes_validate_cfg(                         // | || [B.3.2] FN_VC1  ||
    const omnicode_isa_opcodes_cfg_t *cfg, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                          // | || [B.3.2] FN_VC2  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.3.2] VC_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_CFG_CORRIDOR; }                            // | || [B.3.2] VC_NE   ||
    return OMNI_ISA_OPCODES_ROLLBACK;                                                                                // | || [B.3.2] VC_NR   ||
  }                                                                                                                  // | || [B.3.2] VC_EN   ||
  if ((cfg->interface_rev == OMNI_ISA_OPCODES_VOID_REV0)                                                             // | || [B.3.2] VC_VR1  ||
      || (cfg->interface_rev == OMNI_ISA_OPCODES_VOID_REV16)) {                                                      // | || [B.3.2] VC_VR2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_VOID_REV; }                                // | || [B.3.2] VC_VE   ||
    return OMNI_ISA_OPCODES_HALT;                                                                                    // | || [B.3.2] VC_VH   ||
  }                                                                                                                  // | || [B.3.2] VC_EV   ||
  if (((cfg->mode_mask & (uint8_t)OMNI_ISA_OPCODES_MODE_SENTINEL_LOCK) == 0U)                                        // | || [B.3.2] VC_LK1  ||
      || (cfg->strict_sentinel_fence == 0U)) {                                                                       // | || [B.3.2] VC_LK2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_SENTINEL_LOCK; }                           // | || [B.3.2] VC_LE   ||
    return OMNI_ISA_OPCODES_HALT;                                                                                    // | || [B.3.2] VC_LH   ||
  }                                                                                                                  // | || [B.3.2] VC_EL   ||
  if ((cfg->interface_rev != (uint16_t)OMNI_ISA_OPCODES_INTERFACE_REV)                                               // | || [B.3.2] VC_B1   ||
      || (cfg->mode_mask > (uint8_t)OMNI_ISA_OPCODES_MODE_ALL)                                                       // | || [B.3.2] VC_B2   ||
      || (cfg->seed_count != (uint8_t)OMNI_ISA_SEED_OP_COUNT)                                                        // | || [B.3.2] VC_B3   ||
      || (cfg->max_inst_bytes < (uint8_t)OMNI_ISA_MAX_INST_BYTES_MIN)                                                // | || [B.3.2] VC_B4   ||
      || (cfg->max_inst_bytes > (uint8_t)OMNI_ISA_MAX_INST_BYTES_ABS) || (cfg->allow_ext_pages > 1U)                 // | || [B.3.2] VC_B5   ||
      || (cfg->strict_sentinel_fence > 1U) || (cfg->reserved_pad != 0U)) {                                           // | || [B.3.2] VC_B6   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_CFG_CORRIDOR; }                            // | || [B.3.2] VC_BE   ||
    return OMNI_ISA_OPCODES_ROLLBACK;                                                                                // | || [B.3.2] VC_BR   ||
  }                                                                                                                  // | || [B.3.2] VC_EB   ||
  if (cfg->mode_mask != (uint8_t)OMNI_ISA_OPCODES_MODE_ALL) {                                                        // | || [B.3.2] VC_AW   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_AWAIT_HOLD; }                              // | || [B.3.2] VC_AE   ||
    return OMNI_ISA_OPCODES_AWAIT;                                                                                   // | || [B.3.2] VC_AR   ||
  }                                                                                                                  // | || [B.3.2] VC_EA   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.3.2] VC_E0   ||
  return OMNI_ISA_OPCODES_PROCEED;                                                                                 // ==| || [B.3.2] VC_OK   ||
}                                                                                                                    // | || [B.3.2] END_VC  ||
/** @brief Internal resolver exporting cfg, src & exact Rank-0 error (Null-Sink Dominance). */                       // | || [B.3.2] DOC_RE  ||
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_status omni_isa_opcodes_resolve_cfg_err_(                     // | || [B.3.2] FN_RE1  ||
    const omnicode_isa_opcodes_cfg_t *raw_cfg, omnicode_isa_opcodes_source_t caller_src,                             // | || [B.3.2] FN_RE2  ||
    omnicode_isa_opcodes_cfg_t *OMNI_RESTRICT out_cfg,                                                               // | || [B.3.2] FN_RE3  ||
    omnicode_isa_opcodes_source_t *OMNI_RESTRICT out_src,                                                            // | || [B.3.2] FN_RE4  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.3.2] FN_RE5  ||
  const omnicode_isa_opcodes_cfg_t def_cfg = omni_isa_opcodes_default_cfg();                                         // | || [B.3.2] RE_DEF  ||
  const bool injected = (OMNI_ISA_OPCODES_CFG_INJECTED > 0);                                                         // | || [B.3.2] RE_INJ  ||
  uint16_t verr = 0U;                                                                                                // | || [B.3.2] RE_VE   ||
  enum omnicode_isa_opcodes_status vst;                                                                              // | || [B.3.2] RE_VS   ||
  if ((out_cfg == OMNI_NULL) || !omni_isa_opcodes_source_is_valid(caller_src)) {                                     // | || [B.3.2] RE_SNK  ||
    if ((raw_cfg != OMNI_NULL)                                                                                       // | || [B.3.2] RE_SH1  ||
        && (omni_isa_opcodes_validate_cfg(raw_cfg, &verr) == OMNI_ISA_OPCODES_HALT)) {                               // | || [B.3.2] RE_SH2  ||
      if (out_err != OMNI_NULL) { *out_err = verr; }                                                                 // | || [B.3.2] RE_SHE  ||
      return OMNI_ISA_OPCODES_HALT;                                                                                  // | || [B.3.2] RE_SHR  ||
    }                                                                                                                // | || [B.3.2] RE_ESH  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_CFG_CORRIDOR; }                            // | || [B.3.2] RE_SE   ||
    return OMNI_ISA_OPCODES_ROLLBACK;                                                                                // | || [B.3.2] RE_SR   ||
  }                                                                                                                  // | || [B.3.2] RE_ESK  ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.3.2] RE_FB   ||
    *out_cfg = def_cfg;                                                                                              // | || [B.3.2] RE_FW   ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [B.3.2] RE_FS1  ||
      *out_src = OMNI_CATCH_OR(                                                                                      // | || [B.3.2] RE_FS2A ||
          injected, OMNI_ISA_OPCODES_SRC_CONFIG, OMNI_ISA_OPCODES_SRC_FALLBACK);                                     // | || [B.3.2] RE_FS2B ||
    }                                                                                                                // | || [B.3.2] RE_FS3  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_AWAIT_HOLD; }                              // | || [B.3.2] RE_FE   ||
    return OMNI_ISA_OPCODES_AWAIT;                                                                                   // | || [B.3.2] RE_FR   ||
  }                                                                                                                  // | || [B.3.2] RE_EFB  ||
  vst = omni_isa_opcodes_validate_cfg(raw_cfg, &verr);                                                               // | || [B.3.2] RE_VL   ||
  if (out_err != OMNI_NULL) { *out_err = verr; }                                                                     // | || [B.3.2] RE_VWE  ||
  OMNI_TRIPWIRE_GATE(vst != OMNI_ISA_OPCODES_HALT, OMNI_ISA_OPCODES_HALT);                                           // | || [B.3.2] RE_VHL  ||
  OMNI_THROW_IF(vst < OMNI_ISA_OPCODES_AWAIT, vst);                                                                  // | || [B.3.2] RE_VTW  ||
  {                                                                                                                  // | || [B.3.2] RE_OK   ||
    const omnicode_isa_opcodes_source_t eff_src = OMNI_CATCH_OR(                                                     // | || [B.3.2] RE_ES1  ||
        caller_src == OMNI_ISA_OPCODES_SRC_FALLBACK, OMNI_ISA_OPCODES_SRC_DATA, caller_src);                         // | || [B.3.2] RE_ES2  ||
    *out_cfg = *raw_cfg;                                                                                             // | || [B.3.2] RE_WC   ||
    if (out_src != OMNI_NULL) { *out_src = eff_src; }                                                                // | || [B.3.2] RE_WS   ||
    if (omni_isa_opcodes_source_has_config(eff_src)) {                                                               // | || [B.3.2] RE_CF   ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_AWAIT_HOLD; }                            // | || [B.3.2] RE_CE   ||
      return OMNI_ISA_OPCODES_AWAIT;                                                                                 // | || [B.3.2] RE_CR   ||
    }                                                                                                                // | || [B.3.2] RE_ECF  ||
  }                                                                                                                  // | || [B.3.2] RE_EOK  ||
  return vst;                                                                                                      // ==| || [B.3.2] RE_RT   ||
}                                                                                                                    // | || [B.3.2] END_RE  ||
/** @brief Resolve Leaf 0 policy card with explicit 2-bit caller provenance. */                                      // | || [B.3.2] DOC_RF  ||
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_status omni_isa_opcodes_resolve_cfg_from(                     // | || [B.3.2] FN_RF1  ||
    const omnicode_isa_opcodes_cfg_t *raw_cfg, omnicode_isa_opcodes_source_t caller_src,                             // | || [B.3.2] FN_RF2  ||
    omnicode_isa_opcodes_cfg_t *OMNI_RESTRICT out_cfg,                                                               // | || [B.3.2] FN_RF3  ||
    omnicode_isa_opcodes_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                            // | || [B.3.2] FN_RF4  ||
  return omni_isa_opcodes_resolve_cfg_err_(                                                                          // | || [B.3.2] RF_R1   ||
      raw_cfg, caller_src, out_cfg, out_src, (uint16_t *)OMNI_NULL);                                               // ==| || [B.3.2] RF_RET  ||
}                                                                                                                    // | || [B.3.2] END_RF  ||
/** @brief Resolve Leaf 0 policy card using default SRC_DATA provenance. */                                          // | || [B.3.2] DOC_RS  ||
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_status omni_isa_opcodes_resolve_cfg(                          // | || [B.3.2] FN_RS1  ||
    const omnicode_isa_opcodes_cfg_t *raw_cfg, omnicode_isa_opcodes_cfg_t *OMNI_RESTRICT out_cfg,                    // | || [B.3.2] FN_RS2  ||
    omnicode_isa_opcodes_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                            // | || [B.3.2] FN_RS3  ||
  return omni_isa_opcodes_resolve_cfg_from(raw_cfg, OMNI_ISA_OPCODES_SRC_DATA, out_cfg, out_src);                  // ==| || [B.3.2] RS_RET  ||
}                                                                                                                    // | || [B.3.2] END_RS  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Turns OmniCode's core action words into real x86_64, ARM64 & RISC-V CPU bytes cleanly, : || [B.4] HUMAN     ||
// ||   :   with 239 empty extension pages ready to add future hardware instructions without rewriting the foundation.  : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Zero-heap, W^X-passive 16-bit paged opcode ROM, pluggable page tables,  : || [B.4] ENGINE    ||
// ||   :   bijective 3-ISA register maps & direct/composite lowering plans pinned to 16B/32B PODs; yielding -> Audit.  : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=3 | no_leak=true          : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 0 4x4 Bench       | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: ISA Opcodes 4x4 Proof Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ]-------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 10 static calipers (16B/32B/8B/20B PODs, Rev 5, Limb 0x0100) + sec1 gate.     | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : Golden 3-ISA byte checks, sentinel fence 0x0342 HALT & cfg trap probes.       | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Live 4-Signal Quad resolver gate enforcing HALT > ROLLBACK dominance.         | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward 0x01 baton & multi-op plan check + Signal Quad & DAR_MAP 0341..46.    | || [A.0] ITEM_4    ||
// || | - [A.5..A.6] [PROOF] O(1) cross-ladder sealed joints, Proof Sheet (VALID+SOUND) & @audit_contract sanctuary.    | || [A.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers & Live Gate) | Z=0 VERIFY ]--------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 10 compile-time POD/axiom calipers and runtime sec1_always_pass() across Leaf 0.              | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero ABI padding drift or silent sentinel/rev mismatch survives compilation on 32b or 64b hosts.    | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Static asserts pin 16B/32B/8B/20B PODs & O.3 constants; sec1 gate mirrors T4_COND at runtime.       | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED all 10 calipers & seals ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT upstream breach.  | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers & Section 1 Runtime Verification Gate ]---------------------------------------- | || [A.1.1] VERIFY  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_isa_op_desc_t) == 16U, isa_op_desc_16b, "16B");                                   // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_isa_page_desc_t) == 16U, isa_pg_desc_16b, "16B");                                 // | || [A.1.1] SA_02   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_isa_operand_t) == 16U, isa_opnd_16b, "16B");                                      // | || [A.1.1] SA_03   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_mach_inst_t) == 32U, isa_mach_32b, "32B");                                        // | || [A.1.1] SA_04   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_isa_lowering_plan_t) == 16U, isa_plan_16b, "16B");                                // | || [A.1.1] SA_05   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_isa_opcodes_cfg_t) == 8U, isa_op_cfg_8b, "8B");                                   // | || [A.1.1] SA_06   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_isa_opcodes_flight_card_t) == 20U, isa_op_fc, "20B");                             // | || [A.1.1] SA_07   ||
OMNI_STATIC_ASSERT(OMNI_ISA_OPCODES_INTERFACE_REV == 5U, isa_op_rev5, "rev5");                                       // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(OMNI_ISA_BEDROCK_LIMB_BIT == 0x0100U, isa_limb_0100, "0x0100");                                   // | || [A.1.1] SA_09   ||
OMNI_TRIPWIRE(OMNI_ISA_SEED_OP_COUNT == 29U, isa_seed_29, "seed29");                                                 // | || [A.1.1] SA_10   ||
/** @brief Section 1 always-pass verifier checking Leaf 0 ABI bounds & upstream seals. */                            // | || [A.1.1] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_status                                                        // | || [A.1.1] FN_S1   ||
omni_isa_opcodes_sec1_always_pass(bool require_proceed) OMNI_NOEXCEPT {                                              // | || [A.1.1] ARG_S1  ||
  const bool ok = (OMNI_ISA_OPCODES_INTERFACE_REV == OMNI_U_CONST(5))                                                // | || [A.1.1] S1_OK1  ||
      && (OMNI_ISA_SEED_OP_COUNT == OMNI_U_CONST(29))                                                                // | || [A.1.1] S1_OK2A ||
      && (OMNI_ISA_MAX_INST_BYTES_ABS == OMNI_U_CONST(15)) && ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                  // | || [A.1.1] S1_OK2B ||
      && ((uint32_t)OMNI_CHASSIS_TARGET_SEALED != 0U)                                                                // | || [A.1.1] S1_OK3A ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.1.1] S1_OK3B ||
      && ((uint32_t)OMNI_REGISTERS_TYPES_SEALED != 0U);                                                              // | || [A.1.1] S1_OK4  ||
  OMNI_TRIPWIRE_GATE(ok, OMNI_ISA_OPCODES_HALT);                                                                     // | || [A.1.1] S1_TRP  ||
  return require_proceed ? OMNI_ISA_OPCODES_PROCEED : OMNI_ISA_OPCODES_AWAIT;                                      // ==| || [A.1.1] S1_RET  ||
}                                                                                                                    // | || [A.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (3-ISA Golden Encodings & Trap Inversion) | Z=0 VALIDATE ]-----------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies 29 seed ops, ext page lookup, 3-ISA PAUSE/ADD bytes & sentinel/cfg trap codes 0341..46.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees bit-exact native machine bytes & fail-closed sentinel fences before handing baton 0x01.  | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Exercises live lookup, lower_reg, encode_native, ext page & void/fence fault probes non-destruct.   | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED golden/traps ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT encoding or fence breach.    | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Live Golden Encoding & Negative Trap Inversion Bench ]--------------------------------------------- | || [A.2.1] VALID   ||
/** @brief Section 2 never-fail bench verifying 3-ISA PAUSE/ADD bytes, ext pages & fence traps. */                   // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_status                                                        // | || [A.2.1] FN_S20  ||
omni_isa_opcodes_sec2_never_fail(void) OMNI_NOEXCEPT {                                                               // | || [A.2.1] FN_S2   ||
  omnicode_isa_op_desc_t d = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, {0, 0, 0, 0}};                             // | || [A.2.1] VAR_D   ||
  omnicode_mach_inst_t mi = {{0U}, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, {0U, 0U, 0U}};                                    // | || [A.2.1] VAR_MI  ||
  omnicode_isa_operand_t r4 = {0ULL, 4, (uint8_t)OMNI_ISA_OPND_REG, 64U, 1U, 0U};                                    // | || [A.2.1] VAR_R4  ||
  omnicode_isa_operand_t r5 = {0ULL, 5, (uint8_t)OMNI_ISA_OPND_REG, 64U, 2U, 0U};                                    // | || [A.2.1] VAR_R5  ||
  omnicode_isa_opcodes_cfg_t bad = omni_isa_opcodes_fallback_cfg();                                                  // | || [A.2.1] VAR_BD  ||
  uint8_t hw = 0U;                                                                                                   // | || [A.2.1] VAR_HW  ||
  uint16_t err = 0U;                                                                                                 // | || [A.2.1] VAR_ER  ||
  bool ok = (omni_isa_lookup_seed_op((uint16_t)OMNI_ISA_OP_ADD, &d, &err)                                            // | || [A.2.1] T_LK1   ||
             == OMNI_ISA_OPCODES_PROCEED) && (d.opcode_id == 0x0001U) && (err == 0U)                                 // | || [A.2.1] T_LK2   ||
      && (omni_isa_lookup_seed_op((uint16_t)OMNI_ISA_OP_VOID, &d, &err)                                              // | || [A.2.1] T_VD1   ||
          == OMNI_ISA_OPCODES_ROLLBACK) && (err == (uint16_t)OMNI_ISA_OPCODES_ERR_UNKNOWN_OP)                        // | || [A.2.1] T_VD2   ||
      && (omni_isa_lookup_seed_op(OMNI_ISA_OPCODES_POISON_FENCE_OP, &d, &err)                                        // | || [A.2.1] T_FN1   ||
          == OMNI_ISA_OPCODES_HALT) && (err == (uint16_t)OMNI_ISA_OPCODES_ERR_SENTINEL_LOCK)                         // | || [A.2.1] T_FN2   ||
      && (omni_isa_lookup_seed_op(OMNI_ISA_OPCODES_POISON_SUB_OP, &d, &err)                                          // | || [A.2.1] T_FN3   ||
          == OMNI_ISA_OPCODES_HALT);                                                                                 // | || [A.2.1] T_FN4   ||
  ok = ok && (omni_isa_lower_reg(4, (uint8_t)OMNI_ARCH_X86_64, &hw, &err)                                            // | || [A.2.1] T_RL1   ||
              == OMNI_ISA_OPCODES_PROCEED) && (hw == 0U)                                                             // | || [A.2.1] T_RL2   ||
      && (omni_isa_lower_reg(0, (uint8_t)OMNI_ARCH_AARCH64, &hw, &err)                                               // | || [A.2.1] T_RL3A  ||
          == OMNI_ISA_OPCODES_PROCEED) && (hw == 31U)                                                                // | || [A.2.1] T_RL3B  ||
      && (omni_isa_lower_reg(13, (uint8_t)OMNI_ARCH_RISCV64, &hw, &err)                                              // | || [A.2.1] T_RL4A  ||
          == OMNI_ISA_OPCODES_PROCEED) && (hw == 1U);                                                                // | || [A.2.1] T_RL4B  ||
  ok = ok && (omni_isa_encode_native(                                                                                // | || [A.2.1] T_XP1   ||
                  (uint16_t)OMNI_ISA_OP_PAUSE, (uint8_t)OMNI_ARCH_X86_64, 64U, 0U,                                   // | || [A.2.1] T_XP2   ||
                  (const omnicode_isa_operand_t *)OMNI_NULL,                                                         // | || [A.2.1] T_XP3   ||
                  (const omnicode_isa_operand_t *)OMNI_NULL, &mi, &err)                                              // | || [A.2.1] T_XP4   ||
              == OMNI_ISA_OPCODES_PROCEED) && (mi.byte_len == 2U) && (mi.bytes[0] == 0xF3U)                          // | || [A.2.1] T_XP5   ||
      && (mi.bytes[1] == 0x90U);                                                                                     // | || [A.2.1] T_XP6   ||
  ok = ok && (omni_isa_encode_native(                                                                                // | || [A.2.1] T_XA1   ||
                  (uint16_t)OMNI_ISA_OP_ADD, (uint8_t)OMNI_ARCH_X86_64, 64U, 0U, &r4, &r5,                           // | || [A.2.1] T_XA2   ||
                  &mi, &err) == OMNI_ISA_OPCODES_PROCEED) && (mi.byte_len == 3U)                                     // | || [A.2.1] T_XA3   ||
      && (mi.bytes[0] == 0x48U) && (mi.bytes[1] == 0x01U) && (mi.bytes[2] == 0xC8U);                                 // | || [A.2.1] T_XA4   ||
  ok = ok && (omni_isa_encode_native(                                                                                // | || [A.2.1] T_AA1   ||
                  (uint16_t)OMNI_ISA_OP_ADD, (uint8_t)OMNI_ARCH_AARCH64, 64U, 0U, &r4, &r5,                          // | || [A.2.1] T_AA2   ||
                  &mi, &err) == OMNI_ISA_OPCODES_PROCEED) && (mi.hw_encoding_word == 0x8B010000U);                   // | || [A.2.1] T_AA3   ||
  ok = ok && (omni_isa_encode_native(                                                                                // | || [A.2.1] T_RA1   ||
                  (uint16_t)OMNI_ISA_OP_ADD, (uint8_t)OMNI_ARCH_RISCV64, 64U, 0U, &r4, &r5,                          // | || [A.2.1] T_RA2   ||
                  &mi, &err) == OMNI_ISA_OPCODES_PROCEED) && (mi.hw_encoding_word == 0x00B50533U);                   // | || [A.2.1] T_RA3   ||
  bad.interface_rev = OMNI_ISA_OPCODES_VOID_REV0;                                                                    // | || [A.2.1] C_V0    ||
  ok = ok && (omni_isa_opcodes_validate_cfg(&bad, &err) == OMNI_ISA_OPCODES_HALT)                                    // | || [A.2.1] C_V0A   ||
      && (err == (uint16_t)OMNI_ISA_OPCODES_ERR_VOID_REV);                                                           // | || [A.2.1] C_V0B   ||
  bad = omni_isa_opcodes_fallback_cfg();                                                                             // | || [A.2.1] C_LK0   ||
  bad.mode_mask = OMNI_ISA_OPCODES_POISON_NO_LOCK;                                                                   // | || [A.2.1] C_LK1   ||
  ok = ok && (omni_isa_opcodes_validate_cfg(&bad, &err) == OMNI_ISA_OPCODES_HALT)                                    // | || [A.2.1] C_LK2   ||
      && (err == (uint16_t)OMNI_ISA_OPCODES_ERR_SENTINEL_LOCK);                                                      // | || [A.2.1] C_LK3   ||
  bad = omni_isa_opcodes_fallback_cfg();                                                                             // | || [A.2.1] C_AW0   ||
  bad.mode_mask = OMNI_ISA_OPCODES_NARROWED_MODE;                                                                    // | || [A.2.1] C_AW1   ||
  ok = ok && (omni_isa_opcodes_validate_cfg(&bad, &err) == OMNI_ISA_OPCODES_AWAIT)                                   // | || [A.2.1] C_AW2   ||
      && (err == (uint16_t)OMNI_ISA_OPCODES_ERR_AWAIT_HOLD);                                                         // | || [A.2.1] C_AW3   ||
  return ok ? OMNI_ISA_OPCODES_PROCEED : OMNI_ISA_OPCODES_HALT;                                                    // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Triad Gate & Zero-Mutation Resolver | Z=0 TRIAD ]----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs live 4-Signal Quad resolver gate over caller policy card without mutating faulted sinks.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK dominance cleanly before Block 5 builds the 20B Flight Card.               | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Section 2 soundness + 1x resolve_cfg_err_() before committing caller out_res/out_src.     | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED valid cfg | 0:AWAIT fallback/narrow | -1:ROLLBACK OOB | NULL:HALT void or fence breach.     | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Internal Single-Pass Triad Gate Core & Public Triad Gate ]----------------------------------------- | || [A.3.1] TRIAD   ||
/** @brief Internal Section 3 triad gate core returning resolved cfg, provenance & exact error. */                   // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_status omni_isa_opcodes_triad_gate_core_(                     // | || [A.3.1] FN_TGC1 ||
    const omnicode_isa_opcodes_cfg_t *cfg, omnicode_isa_opcodes_source_t caller_src, bool sec2_ok,                   // | || [A.3.1] FN_TGC2 ||
    omnicode_isa_opcodes_cfg_t *OMNI_RESTRICT out_res,                                                               // | || [A.3.1] FN_TGC3 ||
    omnicode_isa_opcodes_source_t *OMNI_RESTRICT out_src,                                                            // | || [A.3.1] FN_TGC4 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [A.3.1] FN_TGC5 ||
  omnicode_isa_opcodes_cfg_t tmp_cfg = omni_isa_opcodes_default_cfg();                                               // | || [A.3.1] TG_CF   ||
  omnicode_isa_opcodes_source_t tmp_src = OMNI_ISA_OPCODES_SRC_FALLBACK;                                             // | || [A.3.1] TG_SR   ||
  uint16_t rerr = 0U;                                                                                                // | || [A.3.1] TG_ER   ||
  enum omnicode_isa_opcodes_status rst;                                                                              // | || [A.3.1] TG_ST   ||
  if (!sec2_ok) {                                                                                                    // | || [A.3.1] TG_TRP  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_OPCODES_ERR_SENTINEL_LOCK; }                           // | || [A.3.1] TG_TRE  ||
    return OMNI_ISA_OPCODES_HALT;                                                                                    // | || [A.3.1] TG_TRH  ||
  }                                                                                                                  // | || [A.3.1] TG_ETR  ||
  rst = omni_isa_opcodes_resolve_cfg_err_(cfg, caller_src, &tmp_cfg, &tmp_src, &rerr);                               // | || [A.3.1] TG_RES  ||
  if (out_err != OMNI_NULL) { *out_err = rerr; }                                                                     // | || [A.3.1] TG_WER  ||
  OMNI_TRIPWIRE_GATE(rst != OMNI_ISA_OPCODES_HALT, OMNI_ISA_OPCODES_HALT);                                           // | || [A.3.1] TG_HLT  ||
  OMNI_THROW_IF(rst == OMNI_ISA_OPCODES_ROLLBACK, OMNI_ISA_OPCODES_ROLLBACK);                                        // | || [A.3.1] TG_RBK  ||
  if (out_res != OMNI_NULL) { *out_res = tmp_cfg; }                                                                  // | || [A.3.1] TG_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = tmp_src; }                                                                  // | || [A.3.1] TG_WSR  ||
  OMNI_CLEAR_IF(rst == OMNI_ISA_OPCODES_PROCEED, OMNI_ISA_OPCODES_PROCEED);                                          // | || [A.3.1] TG_CLR  ||
  return OMNI_CATCH_OR(rst == OMNI_ISA_OPCODES_AWAIT,                                                                // | || [A.3.1] TG_R1   ||
                       OMNI_ISA_OPCODES_AWAIT, OMNI_ISA_OPCODES_HALT);                                             // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Public Section 3 live triad gate validating caller isa/opcodes policy card. */                            // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_status omni_isa_opcodes_triad_gate(                           // | || [A.3.1] FN_TG   ||
    const omnicode_isa_opcodes_cfg_t *cfg) OMNI_NOEXCEPT {                                                           // | || [A.3.1] ARG_TG  ||
  return omni_isa_opcodes_triad_gate_core_(                                                                          // | || [A.3.1] TG_DL1  ||
      cfg, OMNI_ISA_OPCODES_SRC_DATA,                                                                                // | || [A.3.1] TG_DL2A ||
      omni_isa_opcodes_sec2_never_fail() == OMNI_ISA_OPCODES_PROCEED,                                                // | || [A.3.1] TG_DL2B ||
      (omnicode_isa_opcodes_cfg_t *)OMNI_NULL, (omnicode_isa_opcodes_source_t *)OMNI_NULL,                           // | || [A.3.1] TG_DL3  ||
      (uint16_t *)OMNI_NULL);                                                                                      // ==| || [A.3.1] TG_DL4  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
/** @brief Alias Section 3 assertions entrypoint delegating cleanly to triad_gate(). */                              // | || [A.3.1] DOC_S3A ||
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_status omni_isa_opcodes_sec3_assertions(                      // | || [A.3.1] FN_S3A  ||
    const omnicode_isa_opcodes_cfg_t *cfg) OMNI_NOEXCEPT {                                                           // | || [A.3.1] ARG_S3A ||
  return omni_isa_opcodes_triad_gate(cfg);                                                                         // ==| || [A.3.1] S3A_RET ||
}                                                                                                                    // | || [A.3.1] END_S3A ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR Map | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Verifies forward 0x01 baton & multi-op lowering plan for syndrome.h..isa.h, Signal Quad & DAR_MAP.  | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 0 exports deterministic paged opcodes & lowering plans one layer up without cycles.   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 probes 0x01 baton + lowering plan; A.4.2 maps all 4 signals & DAR_MAP 0x0341..0x0346.         | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED baton 0x01 & lowering plan ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT emergence err. | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up Forward Baton & Lowering Plan Emergence Probe ]--------------------------------------- | || [A.4.1] EDGE    ||
/** @brief Section 4 emergence probe checking 0x01 baton & multi-op lowering plan synthesis. */                      // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_status                                                        // | || [A.4.1] FN_EDG0 ||
omni_isa_opcodes_edge_probe(void) OMNI_NOEXCEPT {                                                                    // | || [A.4.1] FN_EDG  ||
  omnicode_isa_lowering_plan_t pl = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, {0U, 0U, 0U}};                      // | || [A.4.1] EDG_PL  ||
  uint16_t err = 0U;                                                                                                 // | || [A.4.1] EDG_ER  ||
  const bool ok = ((uint32_t)OMNI_ISA_OPCODES_BATON_BIT == 0x01U)                                                    // | || [A.4.1] E_OK1   ||
      && ((uint32_t)OMNI_ISA_OPCODES_CUMULATIVE_MASK == 0x01U)                                                       // | || [A.4.1] E_OK2   ||
      && (omni_isa_query_lowering((uint16_t)OMNI_ISA_OP_SWAP,                                                        // | || [A.4.1] E_OK3A  ||
                                  (uint8_t)OMNI_ARCH_AARCH64, 64U, 0U, &pl, &err)                                    // | || [A.4.1] E_OK3B  ||
          == OMNI_ISA_OPCODES_PROCEED)                                                                               // | || [A.4.1] E_OK4A  ||
      && (pl.seq_len == 3U) && (pl.need_scratch == 1U) && (err == 0U);                                               // | || [A.4.1] E_OK4B  ||
  return ok ? OMNI_ISA_OPCODES_PROCEED : OMNI_ISA_OPCODES_HALT;                                                    // ==| || [A.4.1] E_RET   ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad Semantics & DAR Fault-Localization Coordinates (0x0341..0x0346) ]----------------- | || [A.4.2] DAR     ||
// || | SIGNAL_QUAD: +1:CLEAR -> 29 seed ops, ext pages & 3-ISA bytes clean | 0:CATCH -> fallback/narrow (0x0346)       | || [A.4.2] QUAD_1  ||
// || | SIGNAL_QUAD: -1:THROW -> unknown op/page/operand/cfg (0x0343..45) | NULL:TRIP -> void/fence collision (41..42)  | || [A.4.2] QUAD_2  ||
// || | DAR_MAP 1: sec=A.1 | target=opcodes.h:O.3..O.4 | res=R20 | code=T0.F3B.OPC.SENTINEL_COLLISION_OR_LOCK | 0xF3    | || [A.4.2] DAR_A1  ||
// || | DAR_MAP 2: sec=A.2 | target=opcodes.h:B.1..B.2 | res=R10 | code=T0.F3B.OPC.VOID_REV | 0xFF                      | || [A.4.2] DAR_A2  ||
// || | DAR_MAP 3: sec=A.3 | target=opcodes.h:B.3..cfg | res=R15 | code=T0.F3B.OPC.UNKNOWN_PAGE_OR_OPCODE | 0xF9        | || [A.4.2] DAR_A3  ||
// || | DAR_MAP 4: sec=A.4 | target=syndrome+track_2   | res=R5  | code=T0.F3B.OPC.ENCODING_OPERAND_OR_WIDTH | 0xFB     | || [A.4.2] DAR_A4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Section 5 - O(1) Sealed Joints, Macro Clarity & Proof Sheet | Z=0 PROOF_SHEET ]----------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes O(1) cross-ladder sealed joints, Macro CPI- clarity & VALID+SOUND proof sheet summary.  | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Zero cross-ladder runtime re-climbs: checks Floor 0/1/2A/3A compile-time SEALED macros in O(1).     | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Meets A.1..A.4 verdicts cleanly ahead of Block 5 Flight Card synthesis.                             | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: O(1) Upstream Sealed-Joint Helper, Macro Clarity & Self-Audit ]------------------------------------ | || [A.5.1] PROOF   ||
/** @brief Internal O(1) cross-ladder sealed-joint probe (Floor 0/1/2A/3A). */                                       // | || [A.5.1] DOC_UPR ||
OMNI_NODISCARD static inline bool omni_isa_opcodes_upstreams_ready_(void) OMNI_NOEXCEPT {                            // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                                       // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_PRELUDE_ACTIVE_MASK == (uint32_t)OMNI_ISA_OPCODES_UPSTREAM_PRELUDE_MASK)                    // | || [A.5.1] UPR_2   ||
      && ((uint32_t)OMNI_CHASSIS_TARGET_SEALED != 0U)                                                                // | || [A.5.1] UPR_3A  ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.5.1] UPR_3B  ||
      && ((uint32_t)OMNI_CODES_BATON_BIT == (uint32_t)OMNI_ISA_OPCODES_UPSTREAM_CODES_BIT)                           // | || [A.5.1] UPR_4   ||
      && ((uint32_t)OMNI_REGISTERS_TYPES_SEALED != 0U);                                                            // ==| || [A.5.1] UPR_5   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/edge & Floor 0/1/2A/3A sealed joints. */                     // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_cpi_signal                                                    // | || [A.5.1] RET_MAC ||
omni_isa_opcodes_macro_clarity(void) OMNI_NOEXCEPT {                                                                 // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_isa_opcodes_upstreams_ready_();                                                            // | || [A.5.1] MAC_UP  ||
  enum omnicode_isa_opcodes_status s24;                                                                              // | || [A.5.1] MAC_24  ||
  enum omnicode_isa_opcodes_status s_ground;                                                                         // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_ISA_OPCODES_CPI_TRIP);                                                              // | || [A.5.1] MAC_TRP ||
  s24 = omni_isa_opcodes_t4_meet(omni_isa_opcodes_sec2_never_fail(), omni_isa_opcodes_edge_probe());                 // | || [A.5.1] MAC_C1  ||
  s_ground = omni_isa_opcodes_t4_meet(omni_isa_opcodes_sec1_always_pass(true), s24);                                 // | || [A.5.1] MAC_CGN ||
  return omni_isa_opcodes_macro_from_ground(s_ground);                                                             // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 isa/opcodes proof sections & Twin-Rail ground via T4 meet-lattice. */                       // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_status omni_isa_opcodes_audit_verdict(                        // | || [A.5.1] FN_VRD  ||
    const omnicode_isa_opcodes_cfg_t *cfg) OMNI_NOEXCEPT {                                                           // | || [A.5.1] ARG_VRD ||
  const bool up_ok = omni_isa_opcodes_upstreams_ready_();                                                            // | || [A.5.1] VRD_UP  ||
  const enum omnicode_isa_opcodes_status s1 = OMNI_CATCH_OR(                                                         // | || [A.5.1] RUN_S1A ||
      up_ok, omni_isa_opcodes_sec1_always_pass(true), OMNI_ISA_OPCODES_HALT);                                        // | || [A.5.1] RUN_S1B ||
  const enum omnicode_isa_opcodes_status s2 = omni_isa_opcodes_sec2_never_fail();                                    // | || [A.5.1] RUN_S2  ||
  const enum omnicode_isa_opcodes_status s3 = omni_isa_opcodes_triad_gate_core_(                                     // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_ISA_OPCODES_SRC_DATA, s2 == OMNI_ISA_OPCODES_PROCEED,                                                // | || [A.5.1] RUN_S3B ||
      (omnicode_isa_opcodes_cfg_t *)OMNI_NULL, (omnicode_isa_opcodes_source_t *)OMNI_NULL,                           // | || [A.5.1] RUN_S3C ||
      (uint16_t *)OMNI_NULL);                                                                                        // | || [A.5.1] RUN_S3D ||
  const enum omnicode_isa_opcodes_status s4 = omni_isa_opcodes_edge_probe();                                         // | || [A.5.1] RUN_S4  ||
  const enum omnicode_isa_opcodes_status gnd =                                                                       // | || [A.5.1] VRD_GN1 ||
      omni_isa_opcodes_t4_meet(s1, omni_isa_opcodes_t4_meet(s2, s4));                                                // | || [A.5.1] VRD_GN2 ||
  const enum omnicode_isa_opcodes_cpi_signal macro_cpi = OMNI_CATCH_OR(                                              // | || [A.5.1] VRD_M1  ||
      up_ok, omni_isa_opcodes_macro_from_ground(gnd), OMNI_ISA_OPCODES_CPI_TRIP);                                    // | || [A.5.1] VRD_M2  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] VRD_R1  ||
      up_ok, omni_isa_opcodes_t4_meet(omni_isa_opcodes_cpi_to_si(macro_cpi), s3),                                    // | || [A.5.1] VRD_R2  ||
      OMNI_ISA_OPCODES_HALT);                                                                                      // ==| || [A.5.1] VRD_RET ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
/** @brief Compat bool self-audit verifying Floor 3B Leaf 0 paged opcodes & 3-ISA encoder ground. */                 // | || [A.5.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_isa_opcodes_self_audit(void) OMNI_NOEXCEPT {                                  // | || [A.5.1] FN_SA   ||
  return omni_isa_opcodes_upstreams_ready_()                                                                         // | || [A.5.1] SA_1    ||
      && (omni_isa_opcodes_sec1_always_pass(true) >= OMNI_ISA_OPCODES_AWAIT)                                         // | || [A.5.1] SA_2    ||
      && (omni_isa_opcodes_sec2_never_fail() == OMNI_ISA_OPCODES_PROCEED)                                            // | || [A.5.1] SA_3    ||
      && (omni_isa_opcodes_edge_probe() == OMNI_ISA_OPCODES_PROCEED);                                              // ==| || [A.5.1] SA_4    ||
}                                                                                                                    // | || [A.5.1] END_SA  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms all 29 core opcodes, extension pages, and real CPU bytes obey exact rules     : || [A.6] HUMAN     ||
// ||   :   and reject forbidden alarm zones before trap syndrome, DAR, or saved-frame headers stack on top.            : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 0 4x4 bench pinning 9 static calipers, 1 OMNI_TRIPWIRE,       : || [A.6] ENGINE    ||
// ||   :   3-ISA golden encodings, 0x0341..0x0346 traps, O(1) sealed joints & DAR_MAP coordinates.                     : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=bedrock | subsystems=3 | archetype=operational                        : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=10 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | t4_conditions=true | four_sections=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ signal_quad=true                                                                             : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & TWIN-RAIL GATE | AUDIT --> CLOSING | Leaf 0 Baton    | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Sandwich & Flight Card | [C.2] Safe-Stop | [C.3] Record | [C.4] Commit | [C.5]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 0 closing port (0x01 baton -> syndrome.h).   | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Execution & 20B Flight Card | Z=0 EXECUTION ]----------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Flight Card, runs Block 4 proofs once & exports omni_isa_opcodes_is_ready().        | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x01 passes forward only after paged opcodes, 3-ISA bytes & sealed joints clear.      | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, checks null/HALT dominance & emits 20B Flight Card.                     | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis & Readiness Probe ]------------------------------------------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 0 Flight Card builder returning cfg, src & exact last_err. */                            // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_status                                                        // | || [C.1.1] FN_FCR0 ||
omni_isa_opcodes_flight_card_resolved_(                                                                              // | || [C.1.1] FN_FCR1 ||
    const omnicode_isa_opcodes_cfg_t *cfg, omnicode_isa_opcodes_source_t caller_src,                                 // | || [C.1.1] FN_FCR2 ||
    omnicode_isa_opcodes_cfg_t *OMNI_RESTRICT out_res,                                                               // | || [C.1.1] FN_FCR3 ||
    omnicode_isa_opcodes_source_t *OMNI_RESTRICT out_src,                                                            // | || [C.1.1] FN_FCR4 ||
    omnicode_isa_opcodes_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_FCR5 ||
  omnicode_isa_opcodes_cfg_t res_cfg = omni_isa_opcodes_default_cfg();                                               // | || [C.1.1] RES_CF  ||
  omnicode_isa_opcodes_source_t res_src = OMNI_ISA_OPCODES_SRC_FALLBACK;                                             // | || [C.1.1] RES_SR  ||
  uint16_t triad_err = 0U;                                                                                           // | || [C.1.1] TRD_ER  ||
  const bool up_ok = omni_isa_opcodes_upstreams_ready_();                                                            // | || [C.1.1] UP_OK   ||
  const enum omnicode_isa_opcodes_status s1 = OMNI_CATCH_OR(                                                         // | || [C.1.1] RUN_S1A ||
      up_ok, omni_isa_opcodes_sec1_always_pass(true), OMNI_ISA_OPCODES_HALT);                                        // | || [C.1.1] RUN_S1B ||
  const enum omnicode_isa_opcodes_status s2 = omni_isa_opcodes_sec2_never_fail();                                    // | || [C.1.1] RUN_S2  ||
  const enum omnicode_isa_opcodes_status s3 = omni_isa_opcodes_triad_gate_core_(                                     // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_ISA_OPCODES_PROCEED, &res_cfg, &res_src, &triad_err);                              // | || [C.1.1] RUN_S3B ||
  const enum omnicode_isa_opcodes_status s4 = omni_isa_opcodes_edge_probe();                                         // | || [C.1.1] RUN_S4  ||
  const enum omnicode_isa_opcodes_status s_g =                                                                       // | || [C.1.1] RUN_MG  ||
      omni_isa_opcodes_t4_meet(s1, omni_isa_opcodes_t4_meet(s2, s4));                                                // | || [C.1.1] RUN_MG2 ||
  const enum omnicode_isa_opcodes_cpi_signal macro_cpi = OMNI_CATCH_OR(                                              // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_isa_opcodes_macro_from_ground(s_g), OMNI_ISA_OPCODES_CPI_TRIP);                                    // | || [C.1.1] RUN_MC2 ||
  const enum omnicode_isa_opcodes_status final_st = OMNI_CATCH_OR(                                                   // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_isa_opcodes_t4_meet(omni_isa_opcodes_cpi_to_si(macro_cpi), s3),                                    // | || [C.1.1] TWIN_M2 ||
      OMNI_ISA_OPCODES_HALT);                                                                                        // | || [C.1.1] TWIN_M3 ||
  uint16_t card_err = 0U;                                                                                            // | || [C.1.1] VAR_ER  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_isa_opcodes_t4_meet(final_st, OMNI_ISA_OPCODES_ROLLBACK);                                            // | || [C.1.1] NUL_RT  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_ISA_OPCODES_AWAIT)) {                                                               // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_ISA_OPCODES_CUMULATIVE_MASK;                                                          // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  if (!up_ok) { card_err = (uint16_t)OMNI_ISA_OPCODES_ERR_SENTINEL_LOCK; }                                           // | || [C.1.1] ER_UP   ||
  else if (final_st == OMNI_ISA_OPCODES_PROCEED) { card_err = 0U; }                                                  // | || [C.1.1] ER_OK   ||
  else if (triad_err != 0U) { card_err = triad_err; }                                                                // | || [C.1.1] ER_TD   ||
  else if (final_st == OMNI_ISA_OPCODES_AWAIT) {                                                                     // | || [C.1.1] ER_AW1  ||
    card_err = (uint16_t)OMNI_ISA_OPCODES_ERR_AWAIT_HOLD;                                                            // | || [C.1.1] ER_AW2  ||
  }                                                                                                                  // | || [C.1.1] ER_AW3  ||
  else { card_err = (uint16_t)OMNI_ISA_OPCODES_ERR_SENTINEL_LOCK; }                                                  // | || [C.1.1] ER_EL   ||
  out_card->interface_rev = (uint32_t)OMNI_ISA_OPCODES_INTERFACE_REV;                                                // | || [C.1.1] ST_REV  ||
  out_card->seed_count = (uint16_t)res_cfg.seed_count;                                                               // | || [C.1.1] ST_SED  ||
  out_card->last_err = card_err;                                                                                     // | || [C.1.1] ST_ERR  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->upstream_mask = (uint8_t)OMNI_ISA_OPCODES_UPSTREAM_CODES_BIT;                                            // | || [C.1.1] ST_UPM  ||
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
/** @brief Populate Leaf 0 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0x01 baton. */                    // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_status omni_isa_opcodes_flight_card_from(                     // | || [C.1.1] FN_FC1  ||
    const omnicode_isa_opcodes_cfg_t *cfg, omnicode_isa_opcodes_source_t caller_src,                                 // | || [C.1.1] FN_FC2  ||
    omnicode_isa_opcodes_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_FC3  ||
  return omni_isa_opcodes_flight_card_resolved_(                                                                     // | || [C.1.1] FCF_D0  ||
      cfg, caller_src, (omnicode_isa_opcodes_cfg_t *)OMNI_NULL,                                                      // | || [C.1.1] FCF_D1  ||
      (omnicode_isa_opcodes_source_t *)OMNI_NULL, out_card);                                                       // ==| || [C.1.1] FCF_D2  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Populate Leaf 0 20B Flight Card using default SRC_DATA provenance. */                                     // | || [C.1.1] DOC_FC2 ||
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_status omni_isa_opcodes_flight_card(                          // | || [C.1.1] FN_FCW1 ||
    const omnicode_isa_opcodes_cfg_t *cfg,                                                                           // | || [C.1.1] FN_FCW2 ||
    omnicode_isa_opcodes_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_FCW3 ||
  return omni_isa_opcodes_flight_card_from(cfg, OMNI_ISA_OPCODES_SRC_DATA, out_card);                              // ==| || [C.1.1] FCW_RET ||
}                                                                                                                    // | || [C.1.1] END_FCW ||
/** @brief Sandwich-Effect closing gate with explicit 2-bit provenance & Null-Sink Dominance. */                     // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_status omni_isa_opcodes_execute_from(                         // | || [C.1.1] FN_EXF1 ||
    const omnicode_isa_opcodes_cfg_t *cfg, omnicode_isa_opcodes_source_t caller_src,                                 // | || [C.1.1] FN_EXF2 ||
    omnicode_isa_opcodes_cfg_t *OMNI_RESTRICT out_cfg,                                                               // | || [C.1.1] FN_EXF3 ||
    omnicode_isa_opcodes_source_t *OMNI_RESTRICT out_src,                                                            // | || [C.1.1] FN_EXF4 ||
    omnicode_isa_opcodes_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_EXF5 ||
  omnicode_isa_opcodes_flight_card_t card = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0, 0, 0, 0, 0, 0, 0, 0U};                   // | || [C.1.1] EX_CRD  ||
  omnicode_isa_opcodes_cfg_t res_cfg = omni_isa_opcodes_default_cfg();                                               // | || [C.1.1] EX_RCF  ||
  omnicode_isa_opcodes_source_t res_src = OMNI_ISA_OPCODES_SRC_FALLBACK;                                             // | || [C.1.1] EX_RSR  ||
  const enum omnicode_isa_opcodes_status card_st =                                                                   // | || [C.1.1] EX_BL1  ||
      omni_isa_opcodes_flight_card_resolved_(cfg, caller_src, &res_cfg, &res_src, &card);                            // | || [C.1.1] EX_BL2  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.final_t4 == (int8_t)OMNI_ISA_OPCODES_HALT);                                          // | || [C.1.1] EX_WHL  ||
    const enum omnicode_isa_opcodes_status final_st =                                                                // | || [C.1.1] EX_NR1  ||
        omni_isa_opcodes_t4_meet(card_st, OMNI_ISA_OPCODES_ROLLBACK);                                                // | || [C.1.1] EX_NR2  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(                                                                           // | || [C.1.1] EX_NM1  ||
        was_halt, OMNI_ISA_OPCODES_HALT, OMNI_ISA_OPCODES_ROLLBACK);                                                 // | || [C.1.1] EX_NM2  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    if (!was_halt) { card.last_err = (uint16_t)OMNI_ISA_OPCODES_ERR_CFG_CORRIDOR; }                                  // | || [C.1.1] EX_NER  ||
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
OMNI_NODISCARD static inline enum omnicode_isa_opcodes_status omni_isa_opcodes_execute(                              // | || [C.1.1] FN_EX1  ||
    const omnicode_isa_opcodes_cfg_t *cfg, omnicode_isa_opcodes_cfg_t *OMNI_RESTRICT out_cfg,                        // | || [C.1.1] FN_EX2  ||
    omnicode_isa_opcodes_source_t *OMNI_RESTRICT out_src,                                                            // | || [C.1.1] FN_EX3  ||
    omnicode_isa_opcodes_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_EX4  ||
  return omni_isa_opcodes_execute_from(cfg, OMNI_ISA_OPCODES_SRC_DATA, out_cfg, out_src, out_card);                // ==| || [C.1.1] EX_DL   ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 0 Flight Card commits baton 0x01 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_isa_opcodes_is_ready(void) OMNI_NOEXCEPT {                                    // | || [C.1.1] FN_RDY  ||
  const omnicode_isa_opcodes_cfg_t act_cfg = omni_isa_opcodes_default_cfg();                                         // | || [C.1.1] RDY_CF  ||
  omnicode_isa_opcodes_flight_card_t card = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0, 0, 0, 0, 0, 0, 0, 0U};                   // | || [C.1.1] RDY_CD  ||
  const enum omnicode_isa_opcodes_status st = omni_isa_opcodes_flight_card(&act_cfg, &card);                         // | || [C.1.1] RDY_G1  ||
  return (st >= OMNI_ISA_OPCODES_AWAIT) && (card.commit_ok != 0U)                                                    // | || [C.1.1] RDY_OK1 ||
      && (card.baton_mask == (uint8_t)OMNI_ISA_OPCODES_CUMULATIVE_MASK);                                           // ==| || [C.1.1] RDY_OK2 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 0 ABI) ]--------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> paged opcodes, ext pages & 3-ISA bytes ok; baton 0x01) | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback/injected config or narrow mode 0346 )  | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> unknown op/page/operand/width/null 43..45) | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> sentinel fence 0xF0..0xFF, void rev or lock disarm 41..42) | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 0 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives syndrome.h..isa.h & ASM TUs verifiable Floor 3B Leaf 0 identity & clean C++ extern closure.   | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[syndrome.h, dar.h, frame.h, isa.h, track_2]         | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 3B Leaf 0 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_ISA_OPCODES_HEADER_ID "omnicode.track0.bedrock.isa.opcodes.h"                                           // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 3B Leaf 0 Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_ISA_OPCODES_SEALED OMNI_U_CONST(1)                                                                    // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x01 strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving OmniCode's 29 core opcodes, 239 extension pages,   : || [C.5] HUMAN     ||
// ||   :   and passive x86_64/AArch64/RISC-V CPU byte encoders hold steady before passing baton 0x01 to syndrome.h.    : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating over O(1) Floor 0/1/2A/3A sealed    : || [C.5] ENGINE    ||
// ||   :   joints, exporting OMNI_ISA_OPCODES_HEADER_ID/SEALED and closing extern "C" cleanly ahead of isa/syndrome.h. : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; paged opcodes, ext pages & 3-ISA bytes ok, baton 0x01 out.   : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback/injected config rests cleanly (0346).  : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; unknown op/page/operand/width/null sink (0343..45).   : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; sentinel fence 0xF0..0xFF, void rev or lock disarm (0341..42).   : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Ezekiel 28:2 (open:WEB) [C87.23[--+0+]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "Son of man, tell the prince of Tyre, Thus says the Lord Yahweh: Because your heart is lifted up, and you   : || [C.5] THIRD_TXT ||
// ||   :    have said, I am a god, I sit in the seat of God, in the midst of the seas; yet you are man, and not God."  : || [C.5] THIRD_TX2 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_ISA_OPCODES_H */
