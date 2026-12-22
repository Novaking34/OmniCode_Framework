// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 3B Leaf 2 Passive DAR ABI | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 24B DAR ticket, BlastRing 0..4 & grace.  | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 2 dar.h brief.     | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/isa/dar.h                          | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.isa.dar.h                                                                | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 3B Leaf 2 (24B Passive DAR Ticket, BlastRing 0..4, 3-Grace & Academy)    | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_isa_leaf_2                                                               | || [M.2] KIND      ||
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
// || | @system        OmniCode Track 0 Floor 3B ISA & Trap Substrate (Limb 0x0100, Leaf 2 Passive DAR Recovery ABI)    | || [M.4] SYSTEM    ||
// || | @role          Pure Passive 24B DAR Ticket Prescription, BlastRing 0..4, 3-Attempt Grace & Academy Trial Flag   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 3B Leaf 2, Baton 0x04 -> 0x07)                          | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | zero_float | zero_libc | c99..c23 + c++11..23 | asm | || [M.5] PROFILE   ||
// || | @scale         O(1) passive DAR classification & ticket verification; 24B Ticket + 8B cfg + 20B Flight Card     | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_isa_dar | asm_safe                                                  | || [EXT] FORMAT    ||
// || | @width_ladder  BlastRing 0..4 | HaltClass 0..3 | DarVerb 0..5 | Grace [1..16] default=3 | Academy 0x04          | || [EXT] LADDER    ||
// || | @envelope      DOUBLE_LOCK | 24B Ticket | 3-Grace | OMNI_MODE_ACADEMY_TRIAL | BATON=0x07 | 0x034D..0x0352       | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:isa_dar subsystems:3 class:c_header floor:3 leaf:2                      | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: isa/opcodes.h, isa/syndrome.h | out: isa/{frame,isa}.h (0x0F), track_1 immune daemon         | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Strictly passive Track 0 ABI: classifies & prescribes 24B tickets; zero active thread loops.  | || [M.6] INVAR 2   ||
// || |                3. Unrecoverable traps or attempt >= grace ALWAYS escalate to DOUBLE_HALT_LOCK (0x034E).         | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Isaiah 57:18                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "I have seen his ways, and will heal him: I will lead him also, and restore comforts unto him and to his    : || [Z:-1] ANCHOR   ||
// ||   :    mourners."                                                                                                 : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web 2 Chronicles 24:12                                                                             : || [Z:-1] WEB (+1) ||
// ||   :   "The king and Jehoiada gave it to such as did the work of the service of the house of Yahweh; and they      : || [Z:-1] LIGHT    ||
// ||   :    hired masons and carpenters to restore the house of Yahweh, and also such as worked iron and brass to      : || [Z:-1] LIGHT+   ||
// ||   :    repair the house of Yahweh."                                                                               : || [Z:-1] LIGHT2   ||
// ||   : @principle     Prescribe calm 24-byte passive DAR tickets across BlastRings, 3-attempt grace & Academy mode   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:1c552c8c8462194c2f9ba940:4343ad21ede4da27fdfa9b25c4d2fb7f0aced28573d0705a      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Turns a fault record into a calm 24-byte recovery prescription -- allowing up to     : || [M.8] HUMAN     ||
// ||   :     three careful retries for fixable slips before escalating cleanly to the Operator on serious faults.      : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 3B Leaf 2 (0x04->0x07, Limb 0x0100) locking BlastRing    : || [M.8] ENGINE    ||
// ||   :     0..4, HaltClass 0..3, DarRecoveryVerb 0..5, OMNI_MODE_ACADEMY_TRIAL, 24B DAR ticket POD & 0x034D..0x0352. : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 24B passive DAR ticket, 3-attempt grace law & V2 seal locked; yielding Static X -> Block 2.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Passive DAR Intake & 24B POD      | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 3B Leaf 2 Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 3B Leaf 2 passive DAR.  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Leaf 0 + Leaf 1 Firewall     : Includes isa/opcodes.h, isa/syndrome.h & opens extern "C".            | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, BlastRing 0..4, HaltClass 0..3, Grace 1..16, 034D..52 & 0x07.  | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 3 clamped valves & 24B/8B/20B zero-pad ABI PODs.         | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience DAR model + verified class=c_header intake seal.        | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 3B Leaf 2 once-guard closed at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops re-entry cycles across frame.h & isa.h while anchoring clangd to isa/dar.h.                   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_ISA_DAR_H outside !__ASSEMBLER__ for full GAS .S parity.              | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 3B Leaf 2 Passive 24B DAR Ticket, BlastRing & Grace ABI. */                           // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_ISA_DAR_H                                                                            // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_ISA_DAR_H                                                                          // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Leaf 0 Opcodes & Leaf 1 Syndrome Intake Firewall | Z=0 FIREWALL ]--------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls Floor 3B Leaf 0 isa/opcodes.h, Leaf 1 isa/syndrome.h & opens extern "C".                      | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict linear Floor 3B DAG (opcodes -> syndrome -> dar) with zero backward includes.       | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes ASM-safe bases before !__ASSEMBLER__; checks O(1) sealed joints at compile/run time.       | || [O.2] DOC_HOW   ||
#include "bedrock/isa/opcodes.h"                                                                                     // | || [O.2] OPCODES   ||
#include "bedrock/isa/syndrome.h"                                                                                    // | || [O.2] SYNDROME  ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, BlastRings, Grace Rails, Academy Mode & 0x034D..0x0352 | Z=0 AXIOMS ]------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, BlastRing 0..4, HaltClass 0..3, Grace [1..16], Academy 0x04, 24B POD, errors & 0x07.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Zero magic grace limits or escalation codes drift between Track 0 ABI and Track 1 immune handlers.  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe Leaf 2 constants; O.3.2 mirrors axioms as hoverable enums & fault-probe tokens. | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, BlastRing, Grace Bounds, Academy Mode, Error & Baton Pins ]----------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 3B Leaf 2 isa/dar ABI interface revision pin (Rev 5). */                                  // | || [O.3.1] DOC_REV ||
#define OMNI_ISA_DAR_INTERFACE_REV OMNI_U_CONST(5)                                                                 // ==| || [PIN] REV=5     ||
#if (OMNI_ISA_INTERFACE_REV != OMNI_ISA_DAR_INTERFACE_REV)                                                           // | || [O.3.1] CLM_IRV ||
#error "O.3 OMNI_ISA_INTERFACE_REV diverged from OMNI_ISA_DAR_INTERFACE_REV (5)"                                     // | || [O.3.1] ERR_IRV ||
#endif                                                                                                               // | || [O.3.1] END_IRV ||
/** @brief Immutable DAR grace bounds [1..16], default 3-attempt grace & Academy trial flag. */                      // | || [O.3.1] DOC_GRC ||
#define OMNI_ISA_DAR_GRACE_MIN_ABS OMNI_U_CONST(1)                                                                   // | || [PIN] GRC_MN1   ||
#define OMNI_ISA_DAR_GRACE_MAX_ABS OMNI_U_CONST(16)                                                                  // | || [PIN] GRC_MX16  ||
#define OMNI_ISA_DAR_GRACE_DEFAULT_ABS OMNI_U_CONST(3)                                                             // ==| || [PIN] GRC_DEF3  ||
#ifndef OMNI_MODE_ACADEMY_TRIAL                                                                                      // | || [O.3.1] IF_ACD  ||
/** @brief Diagnostic Academy Trial mode flag (0x04; tags trials without disarming Double-Lock). */                  // | || [O.3.1] DOC_ACD ||
#define OMNI_MODE_ACADEMY_TRIAL OMNI_U_CONST(0x04)                                                                 // ==| || [PIN] ACAD_04   ||
#endif /* OMNI_MODE_ACADEMY_TRIAL */                                                                                 // | || [O.3.1] END_ACD ||
/** @brief Passive DAR taxonomy cardinalities & 24B ticket integrity magic ("DAR5"). */                              // | || [O.3.1] DOC_TAX ||
#define OMNI_ISA_DAR_BLAST_RING_COUNT OMNI_U_CONST(5)                                                                // | || [PIN] RINGS=5   ||
#define OMNI_ISA_DAR_HALT_CLASS_COUNT OMNI_U_CONST(4)                                                                // | || [PIN] HCL=4     ||
#define OMNI_ISA_DAR_VERB_COUNT OMNI_U_CONST(6)                                                                      // | || [PIN] VERBS=6   ||
#define OMNI_ISA_DAR_TICKET_MAGIC OMNI_U_CONST(0x44415235)                                                         // ==| || [PIN] DAR5_MG   ||
/** @brief Leaf 2 mode lane bits (0x01 ASSESS | 0x02 GRACE | 0x04 ACADEMY | 0x08 DOUBLE_LOCK). */                    // | || [O.3.1] DOC_MOD ||
#define OMNI_ISA_DAR_MODE_ASSESS OMNI_U_CONST(0x01)                                                                  // | || [PIN] M_ASSESS  ||
#define OMNI_ISA_DAR_MODE_GRACE OMNI_U_CONST(0x02)                                                                   // | || [PIN] M_GRACE   ||
#define OMNI_ISA_DAR_MODE_ACADEMY OMNI_U_CONST(0x04)                                                                 // | || [PIN] M_ACAD    ||
#define OMNI_ISA_DAR_MODE_DOUBLE_LOCK OMNI_U_CONST(0x08)                                                           // ==| || [PIN] D_LOCK    ||
#define OMNI_ISA_DAR_MODE_ALL OMNI_U_CONST(0x0F)                                                                   // ==| || [PIN] MODE_0F   ||
/** @brief Floor 3B Leaf 2 DAG bit & cumulative baton mask (0x04 -> 0x07 = opcodes|syndrome|dar). */                 // | || [O.3.1] DOC_BT  ||
#define OMNI_ISA_DAR_LEAF_BIT OMNI_U_CONST(0x04)                                                                     // | || [PIN] LEAF_04   ||
#define OMNI_ISA_DAR_BATON_BIT OMNI_ISA_DAR_LEAF_BIT                                                               // ==| || [PIN] BATON_04  ||
#define OMNI_ISA_DAR_UPSTREAM_MASK OMNI_U_CONST(0x03)                                                                // | || [PIN] UP_03     ||
#define OMNI_ISA_DAR_CUMULATIVE_MASK OMNI_U_CONST(0x07)                                                            // ==| || [PIN] CUMUL_07  ||
#define OMNI_ISA_DAR_BATON_MASK OMNI_ISA_DAR_CUMULATIVE_MASK                                                         // | || [PIN] BMASK_07  ||
/** @brief Exact ABI POD byte sizes for Leaf 2 (24B DAR ticket, 8B cfg, 20B Flight Card). */                         // | || [O.3.1] DOC_SZ  ||
#define OMNI_ISA_DAR_TICKET_BYTES OMNI_U_CONST(24)                                                                 // ==| || [PIN] DAR_24B   ||
#define OMNI_ISA_DAR_CFG_BYTES OMNI_U_CONST(8)                                                                       // | || [PIN] CFG_8B    ||
#define OMNI_ISA_DAR_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                              // | || [PIN] FC_20B    ||
/** @brief Exact Rank-0 error codes for bedrock/isa/dar.h (0x034D..0x0352). */                                       // | || [O.3.1] DOC_EC  ||
#define OMNI_ISA_DAR_ERR_VOID_REV OMNI_U_CONST(0x034D)                                                               // | || [ERR] 0x034D    ||
#define OMNI_ISA_DAR_ERR_DOUBLE_HALT OMNI_U_CONST(0x034E)                                                            // | || [ERR] 0x034E    ||
#define OMNI_ISA_DAR_ERR_RING_OR_GRACE OMNI_U_CONST(0x034F)                                                          // | || [ERR] 0x034F    ||
#define OMNI_ISA_DAR_ERR_TICKET_PARITY OMNI_U_CONST(0x0350)                                                          // | || [ERR] 0x0350    ||
#define OMNI_ISA_DAR_ERR_CFG_CORRIDOR OMNI_U_CONST(0x0351)                                                           // | || [ERR] 0x0351    ||
#define OMNI_ISA_DAR_ERR_AWAIT_HOLD OMNI_U_CONST(0x0352)                                                             // | || [ERR] 0x0352    ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors, BlastRing/HaltClass/Verb Enums & Probes (!__ASSEMBLER__) ]---------------- | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirroring immutable Floor 3B Leaf 2 axioms for IDE tooling. */                             // | || [O.3.2] DOC_AX  ||
enum omnicode_isa_dar_axioms {                                                                                       // | || [O.3.2] EN_AX   ||
  OMNI_ISA_DAR_AXIOM_REV = 5,      /**< Immutable Rev 5 Leaf 2 ABI version pin. */                                   // | || [AX] REV=5      ||
  OMNI_ISA_DAR_AXIOM_GRACE = 3,    /**< Default 3-attempt Period of Grace before Double-Lock. */                     // | || [AX] GRACE=3    ||
  OMNI_ISA_DAR_AXIOM_TKT_B = 24,   /**< Fixed 24B omnicode_dar_ticket_t POD size. */                                 // | || [AX] TKT=24     ||
  OMNI_ISA_DAR_AXIOM_CFG_B = 8,    /**< Fixed 8B Leaf 2 policy POD size. */                                          // | || [AX] CFG=8      ||
  OMNI_ISA_DAR_AXIOM_FC_B = 20,    /**< Fixed 20B Leaf 2 Flight Card size. */                                        // | || [AX] FC=20      ||
  OMNI_ISA_DAR_AXIOM_BATON = 0x07  /**< Cumulative Floor 3B baton (0x07). */                                         // | || [AX] BATON=0X07 ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Proportional 5-Ring Blast Radius taxonomy (0=ZERO_EXEC .. 4=MACRO). */                                    // | || [O.3.2] DOC_BR  ||
typedef enum omnicode_isa_blast_ring {                                                                               // | || [O.3.2] EN_BR   ||
  OMNI_ISA_RING_ZERO_EXEC = 0, /**< 0: Static/passive schema or compile-time ring. */                                // | || [BR] R0_ZERO    ||
  OMNI_ISA_RING_MICRO = 1,     /**< 1: Single leaf/instruction local blast ring. */                                  // | || [BR] R1_MICRO   ||
  OMNI_ISA_RING_MINOR = 2,     /**< 2: Floor sub-hub / module boundary blast ring. */                                // | || [BR] R2_MINOR   ||
  OMNI_ISA_RING_MAJOR = 3,     /**< 3: Cross-floor Track 0 subsystem blast ring. */                                  // | || [BR] R3_MAJOR   ||
  OMNI_ISA_RING_MACRO = 4      /**< 4: Full system / Operator-level sanctuary ring. */                               // | || [BR] R4_MACRO   ||
} omnicode_isa_blast_ring_t;                                                                                         // | || [O.3.2] END_BR  ||
/** @brief Passive DAR escalation class (NONE -> AWAIT_HOLD -> SINGLE_HALT -> DOUBLE_HALT). */                       // | || [O.3.2] DOC_HC  ||
typedef enum omnicode_isa_halt_class {                                                                               // | || [O.3.2] EN_HC   ||
  OMNI_ISA_HALT_NONE = 0,                 /**< 0: Clear ground, no fault active. */                                  // | || [HC] NONE=0     ||
  OMNI_ISA_HALT_AWAIT_HOLD = 1,           /**< 1: Calm 0:AWAIT pause awaiting cue/review. */                         // | || [HC] AWAIT=1    ||
  OMNI_ISA_HALT_SINGLE_HALT_ROLLBACK = 2, /**< 2: Recoverable Single-HALT inside grace window. */                    // | || [HC] SINGLE=2   ||
  OMNI_ISA_HALT_DOUBLE_HALT_LOCK = 3      /**< 3: Unrecoverable or grace-exhausted Operator lock. */                 // | || [HC] DOUBLE=3   ||
} omnicode_isa_halt_class_t;                                                                                         // | || [O.3.2] END_HC  ||
/** @brief Concrete recovery verb prescribed inside 24B omnicode_dar_ticket_t. */                                    // | || [O.3.2] DOC_VB  ||
typedef enum omnicode_isa_dar_verb {                                                                                 // | || [O.3.2] EN_VB   ||
  OMNI_ISA_DAR_VERB_PROCEED_CLEAR = 0,       /**< 0: Clear; continue execution normally. */                          // | || [VB] PROCEED=0  ||
  OMNI_ISA_DAR_VERB_AWAIT_PAUSE = 1,         /**< 1: Pause calmly at 0:AWAIT equilibrium. */                         // | || [VB] AWAIT=1    ||
  OMNI_ISA_DAR_VERB_RETRY_STEP = 2,          /**< 2: Re-attempt preempted step cleanly. */                           // | || [VB] RETRY=2    ||
  OMNI_ISA_DAR_VERB_ROLLBACK_CHECKPOINT = 3, /**< 3: Revert to prior checkpoint & re-assess. */                      // | || [VB] ROLLBK=3   ||
  OMNI_ISA_DAR_VERB_SHED_CAPABILITY = 4,     /**< 4: Shed thermal/watchdog load tier down. */                        // | || [VB] SHED=4     ||
  OMNI_ISA_DAR_VERB_LOCK_OPERATOR = 5        /**< 5: Freeze state & escalate to Operator. */                         // | || [VB] LOCK=5     ||
} omnicode_isa_dar_verb_t;                                                                                           // | || [O.3.2] END_VB  ||
/** @brief Fault-probe tokens for Section 2 never-fail tests (0x034D..0x0352). */                                    // | || [O.3.2] DOC_FP  ||
#define OMNI_ISA_DAR_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                     // | || [PIN] VOID_16   ||
#define OMNI_ISA_DAR_VOID_REV0 ((uint16_t)OMNI_U_CONST(0))                                                           // | || [PIN] VOID_0    ||
#define OMNI_ISA_DAR_POISON_NO_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                    // | || [PIN] NO_LK     ||
#define OMNI_ISA_DAR_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                     // | || [PIN] NRW_0B    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Clamps & Fixed 24B/8B/20B DAR PODs | Z=0 FALLBACK ]---------------------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 3 Leaf 2 valves & defines 24B/8B/20B zero-pad PODs.             | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps mode_mask, grace_limit [1..16] & academy switch bound to config/bedrock_config.toml cleanly.  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps valves; O.4.3 defines provenance, status & fixed-width PODs.      | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 2 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_ISA_DAR_HAS_GEN_CONFIG 1                                                                                // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_ISA_DAR_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_ISA_DAR_HAS_GEN_CONFIG 0                                                                                // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#if !defined(OMNI_ISA_DAR_DEF_MODE_MASK) && defined(OMNI_ISA_DAR_DEF_MODE_HEX)                                       // | || [O.4.1] BR_HEX  ||
#define OMNI_ISA_DAR_DEF_MODE_MASK OMNI_ISA_DAR_DEF_MODE_HEX                                                         // | || [O.4.1] SET_BHX ||
#endif                                                                                                               // | || [O.4.1] END_BHX ||
#if (OMNI_ISA_DAR_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                           // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_ISA_DAR_CFG_INJECTED 1                                                                                  // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_ISA_DAR_DEF_MODE_MASK) || defined(OMNI_ISA_DAR_GRACE_LIMIT)                                       // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or GRACE_LIMIT override was set. */                      // | || [O.4.1] DOC_IN2 ||
#define OMNI_ISA_DAR_CFG_INJECTED 1                                                                                  // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_ISA_DAR_ACADEMY_TRIAL) || (OMNI_ISA_SYNDROME_CFG_INJECTED > 0)                                    // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D ACADEMY_TRIAL or Leaf 1 override was set. */                           // | || [O.4.1] DOC_IN3 ||
#define OMNI_ISA_DAR_CFG_INJECTED 1                                                                                  // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 fallback defaults apply. */                            // | || [O.4.1] DOC_IN0 ||
#define OMNI_ISA_DAR_CFG_INJECTED 0                                                                                  // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined DAR Policy Valves & Immutable O.3 Axiom Clamps ]--------------------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_ISA_DAR_DEF_MODE_MASK                                                                                   // | || [O.4.2] IF_MOD  ||
#define OMNI_ISA_DAR_DEF_MODE_MASK OMNI_ISA_DAR_MODE_ALL                                                             // | || [DFLT] MOD=0X0F ||
#endif                                                                                                               // | || [O.4.2] END_MOD ||
#ifndef OMNI_ISA_DAR_GRACE_LIMIT                                                                                     // | || [O.4.2] IF_GRC  ||
#define OMNI_ISA_DAR_GRACE_LIMIT OMNI_ISA_DAR_GRACE_DEFAULT_ABS                                                      // | || [DFLT] GRC=3    ||
#endif                                                                                                               // | || [O.4.2] END_GRC ||
#ifndef OMNI_ISA_DAR_ACADEMY_TRIAL                                                                                   // | || [O.4.2] IF_ACD  ||
#define OMNI_ISA_DAR_ACADEMY_TRIAL OMNI_U_CONST(0)                                                                   // | || [DFLT] ACD=0    ||
#endif                                                                                                               // | || [O.4.2] END_ACD ||
#if (OMNI_ISA_DAR_DEF_MODE_MASK > OMNI_ISA_DAR_MODE_ALL)                                                             // | || [O.4.2] CLM_MHI ||
#error "O.4 OMNI_ISA_DAR_DEF_MODE_MASK breached O.3 4-bit ceiling (0x0F)"                                            // | || [O.4.2] ERR_MHI ||
#endif                                                                                                               // | || [O.4.2] END_CMH ||
#if ((OMNI_ISA_DAR_DEF_MODE_MASK & OMNI_ISA_DAR_MODE_DOUBLE_LOCK) == 0U)                                             // | || [O.4.2] CLM_MLK ||
#error "O.4 OMNI_ISA_DAR_DEF_MODE_MASK disarmed mandatory bit 3 DOUBLE_LOCK (0x08)"                                  // | || [O.4.2] ERR_MLK ||
#endif                                                                                                               // | || [O.4.2] END_CML ||
#if (OMNI_ISA_DAR_GRACE_LIMIT < OMNI_ISA_DAR_GRACE_MIN_ABS)                                                          // | || [O.4.2] CLM_GLO ||
#error "O.4 OMNI_ISA_DAR_GRACE_LIMIT breached minimum grace floor (1)"                                               // | || [O.4.2] ERR_GLO ||
#endif                                                                                                               // | || [O.4.2] END_CGL ||
#if (OMNI_ISA_DAR_GRACE_LIMIT > OMNI_ISA_DAR_GRACE_MAX_ABS)                                                          // | || [O.4.2] CLM_GHI ||
#error "O.4 OMNI_ISA_DAR_GRACE_LIMIT breached maximum grace ceiling (16)"                                            // | || [O.4.2] ERR_GHI ||
#endif                                                                                                               // | || [O.4.2] END_CGH ||
#if (OMNI_ISA_DAR_ACADEMY_TRIAL > 1U)                                                                                // | || [O.4.2] CLM_ACD ||
#error "O.4 OMNI_ISA_DAR_ACADEMY_TRIAL must lie in [0..1]"                                                           // | || [O.4.2] ERR_ACD ||
#endif                                                                                                               // | || [O.4.2] END_CAC ||
// || | ---[ O.4.3: Twin-Rail Enums & Portable Zero-Pad 24B/8B/20B DAR PODs ]------------------------------------------ | || [O.4.3] PODS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Orthogonal 2-bit provenance bitmask (FALLBACK=0, CONFIG=1, DATA=2, CONFIG_DATA=3). */                     // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_isa_dar_source OMNI_ENUM_U32 {                                                                 // | || [O.4.3] EN_SRC  ||
  OMNI_ISA_DAR_SRC_FALLBACK = 0,    /**< Pure O.4.2 survival fallback (0:AWAIT). */                                  // | || [O.4.3] SRC_FLB ||
  OMNI_ISA_DAR_SRC_CONFIG = 1,      /**< Config bit: header/-D or config/ (0:AWAIT). */                              // | || [O.4.3] SRC_CFG ||
  OMNI_ISA_DAR_SRC_DATA = 2,        /**< Data bit: caller or data/abi/ payload. */                                   // | || [O.4.3] SRC_DAT ||
  OMNI_ISA_DAR_SRC_CONFIG_DATA = 3  /**< Combined CONFIG|DATA overlay (0:AWAIT). */                                  // | || [O.4.3] SRC_CFD ||
} omnicode_isa_dar_source_t;                                                                                         // | || [O.4.3] END_SRC ||
/** @brief Quad-state -SI control status for Floor 3B Leaf 2 isa/dar (+1/0/-1/-2). */                                // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_isa_dar_status {                                                                               // | || [O.4.3] EN_ST   ||
  OMNI_ISA_DAR_PROCEED = 1,   /**< +1:PROCEED: 24B DAR ticket prescribed or validated cleanly. */                    // | || [+1] PROCEED    ||
  OMNI_ISA_DAR_AWAIT = 0,     /**< 0:AWAIT: calm pause hold or narrow mode (0x0352). */                              // | || [0] AWAIT       ||
  OMNI_ISA_DAR_ROLLBACK = -1, /**< -1:ROLLBACK: bad ring, grace, parity or cfg (034F..51). */                        // | || [-1] ROLLBACK   ||
  OMNI_ISA_DAR_HALT = -2      /**< NULL:HALT (-2): void rev or Double-Lock escalation (4D..4E). */                   // | || [NULL] HALT     ||
} omnicode_isa_dar_status_t;                                                                                         // | || [O.4.3] END_ST  ||
/** @brief Quad-state CPI- perceptual clarity rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                   // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_isa_dar_cpi_signal {                                                                           // | || [O.4.3] EN_CPI  ||
  OMNI_ISA_DAR_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed passive DAR recovery ground. */                           // | || [+1] CPI_CLEAR  ||
  OMNI_ISA_DAR_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on config or narrow mode. */                             // | || [0] CPI_CATCH   ||
  OMNI_ISA_DAR_CPI_THROW = -1, /**< -1:THROW: Kinetic throw on ring/grace/parity reject. */                          // | || [-1] CPI_THROW  ||
  OMNI_ISA_DAR_CPI_TRIP = -2   /**< NULL:TRIP (-2): Fail-closed breaker on Double-Lock/void. */                      // | || [NULL] CPI_TRIP ||
} omnicode_isa_dar_cpi_signal_t;                                                                                     // | || [O.4.3] END_CPI ||
/** @brief Portable 24B passive DAR prescription ticket POD (8B align, 0 pad on 32b & 64b). */                       // | || [O.4.3] DOC_TKT ||
typedef struct omnicode_dar_ticket {                                                                                 // | || [O.4.3] STR_TKT ||
  uint64_t syndrome_word;    /**< Packed 64-bit CSR @-4 witness word (bytes 0..7). */                                // | || [POD] TK_SYN    ||
  uint16_t subcode_hex;      /**< 16-bit Rank-0 error subcode (bytes 8..9). */                                       // | || [POD] TK_SUB    ||
  uint16_t opcode_id;        /**< Faulting 16-bit OmniCode paged opcode (bytes 10..11). */                           // | || [POD] TK_OP     ||
  uint8_t sentinel_byte;     /**< Tryte5 sentinel byte in 0xF3..0xFF (byte 12). */                                   // | || [POD] TK_SNT    ||
  uint8_t blast_ring;        /**< BlastRing 0..4 (byte 13). */                                                       // | || [POD] TK_RNG    ||
  uint8_t halt_class;        /**< HaltClass 0..3 (byte 14). */                                                       // | || [POD] TK_HCL    ||
  uint8_t recovery_verb;     /**< DarRecoveryVerb 0..5 (byte 15). */                                                 // | || [POD] TK_VRB    ||
  uint8_t attempt_idx;       /**< 0-based recovery attempt index (byte 16). */                                       // | || [POD] TK_ATT    ||
  uint8_t grace_limit;       /**< Active grace limit in [1..16] (default 3, byte 17). */                             // | || [POD] TK_GRC    ||
  uint8_t mode_flags;        /**< Active mode flags (bit2 = OMNI_MODE_ACADEMY_TRIAL, byte 18). */                    // | || [POD] TK_MOD    ||
  uint8_t escalate_operator; /**< Operator lock flag (1 = Double-Lock escalation, byte 19). */                       // | || [POD] TK_ESC    ||
  uint32_t ticket_magic;     /**< ASCII magic "DAR5" (0x44415235, bytes 20..23). */                                  // | || [POD] TK_MAG    ||
} omnicode_dar_ticket_t;                                                                                           // ==| || [POD] END_TKT   ||
/** @brief Stack-only 8B POD Leaf 2 isa/dar policy card (2B align, 0 pad). */                                        // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_isa_dar_cfg {                                                                                // | || [O.4.3] STR_CFG ||
  uint16_t interface_rev; /**< Interface rev pinned at 5 (bytes 0..1). */                                            // | || [POD] REV       ||
  uint8_t mode_mask;      /**< Mode lane mask (0x08..0x0F; bit 3 DOUBLE_LOCK, byte 2). */                            // | || [POD] MODE_MSK  ||
  uint8_t grace_limit;    /**< Period of Grace attempts [1..16] (default 3, byte 3). */                              // | || [POD] GRACE     ||
  uint8_t academy_trial;  /**< Default Academy Trial mode switch [0..1] (byte 4). */                                 // | || [POD] ACADEMY   ||
  uint8_t passive_only;   /**< Immutable passive-only Track 0 lock (must be 1, byte 5). */                           // | || [POD] PASSIVE   ||
  uint8_t reserved[2];    /**< Zero-initialized ABI pad bytes (must stay 0, bytes 6..7). */                          // | || [POD] PAD_ZERO  ||
} omnicode_isa_dar_cfg_t;                                                                                          // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 2 posture & 0x07 baton. */                                   // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_isa_dar_flight_card {                                                                        // | || [O.4.3] STR_FC  ||
  uint32_t interface_rev; /**< Interface rev pinned to 5 (bytes 0..3). */                                            // | || [FC] REV        ||
  uint16_t grace_limit;   /**< Resolved Period of Grace attempts (3, bytes 4..5). */                                 // | || [FC] GRACE      ||
  uint16_t last_err;      /**< Diagnostic error code (0 or 0x034D..0x0352, bytes 6..7). */                           // | || [FC] LAST_ERR   ||
  uint8_t mode_mask;      /**< Resolved 4-lane mode mask (0x08..0x0F, byte 8). */                                    // | || [FC] MODE_MSK   ||
  uint8_t upstream_mask;  /**< Verified Leaf 0..1 baton (0x03, byte 9). */                                           // | || [FC] UP_MASK    ||
  uint8_t source;         /**< Provenance omnicode_isa_dar_source_t (0..3, byte 10). */                              // | || [FC] SOURCE     ||
  uint8_t commit_ok;      /**< Commit gate latch (1 = committed, 0 = refused, byte 11). */                           // | || [FC] COMMIT     ||
  int8_t sec1_verify;     /**< Section 1 Always-Pass T4 signal (byte 12). */                                         // | || [FC] SEC1       ||
  int8_t sec2_validate;   /**< Section 2 Never-Fail T4 signal (byte 13). */                                          // | || [FC] SEC2       ||
  int8_t sec3_triad;      /**< Section 3 Triad Gate T4 signal (byte 14). */                                          // | || [FC] SEC3       ||
  int8_t sec4_emerge;     /**< Section 4 Emergence T4 signal (byte 15). */                                           // | || [FC] SEC4       ||
  int8_t macro_cpi;       /**< Macro CPI- clarity (+1/0/-1/-2, byte 16). */                                          // | || [FC] MACRO_CPI  ||
  int8_t micro_si;        /**< Micro -SI execution control (+1/0/-1/-2, byte 17). */                                 // | || [FC] MICRO_SI   ||
  int8_t final_t4;        /**< Twin-rail composite verdict (byte 18). */                                             // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;     /**< Cumulative Floor 3B baton (0x07 on commit, else 0, byte 19). */                       // | || [FC] BATON_MSK  ||
} omnicode_isa_dar_flight_card_t;                                                                                  // ==| || [FC] END_FC     ||
/** @brief Internal short aliases for single-line default & fallback policy initializers. */                         // | || [O.4.3] DOC_INI ||
#define OMNI_ID_R ((uint16_t)OMNI_ISA_DAR_AXIOM_REV)                                                                 // | || [O.4.3] ID_R    ||
#define OMNI_ID_M ((uint8_t)OMNI_ISA_DAR_DEF_MODE_MASK)                                                              // | || [O.4.3] ID_M    ||
#define OMNI_ID_G ((uint8_t)OMNI_ISA_DAR_GRACE_LIMIT)                                                                // | || [O.4.3] ID_G    ||
#define OMNI_ID_A ((uint8_t)OMNI_ISA_DAR_ACADEMY_TRIAL)                                                              // | || [O.4.3] ID_A    ||
#define OMNI_ISA_DAR_DEFAULT_CFG {OMNI_ID_R, OMNI_ID_M, OMNI_ID_G, OMNI_ID_A, 1U, {0U, 0U}}                          // | || [O.4.3] DFLT_CF ||
#define OMNI_ID_FM ((uint8_t)OMNI_ISA_DAR_MODE_ALL)                                                                  // | || [O.4.3] ID_FM   ||
#define OMNI_ISA_DAR_FALLBACK_CFG {OMNI_ID_R, OMNI_ID_FM, 3U, 0U, 1U, {0U, 0U}}                                      // | || [O.4.3] FLBK_CF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & O.6: Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - + || [O.5/O.6] Z=-1  ||
// ||   : For Everyday Builders: Gives every recoverable slip a measured 3-attempt grace window before locking cleanly  : || [O.5] HUMAN     ||
// ||   :   for the Operator, while Academy Trial marks practice runs without ever weakening hard safety walls.         : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure passive 24B DAR prescription engine translating CSR @-4 syndromes  : || [O.5] ENGINE    ||
// ||   :   into BlastRing 0..4, HaltClass 0..3 & DarRecoveryVerb 0..5 for Track 1 immune consumers (zero threads).     : || [O.5] ENGINE+   ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Passive DAR Prescription & Ticket Audit   | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] DAR Prescriber | [B.2] Ticket Validator | [B.3] Policy | [B.4] Contract         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Subsystem Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4) | Z=0 NAVIGATION ]--------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   DAR Prescriber   : BlastRing/grace classifier & 24B passive ticket prescription engine.      | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> Ticket Validator : Cross-checks 24B ticket magic, syndrome parity, ring & Double-Lock law.   | || [B.0] COG_2     ||
// || | - [B.3] {Circle}   Policy & Twin-Rail: Default/fallback cfg, Null-Sink-Dominant resolver & CPI-<->-SI bridges.  | || [B.0] COG_3     ||
// || | - [B.4] {Circle}   Dual WHY & Contract: Yields Floor 3B Leaf 2 engine cleanly to Block 4 4x4 proof bench.       | || [B.0] COG_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] Passive 24B DAR Prescription Engine & 3-Grace Escalation | Z=0 PRESCRIBE ]--------------------+ || [B.1] PRESCRIBE ||
// || | DOC: WHAT - Maps validated 16B TrapSyndrome + BlastRing + attempt_idx into a 24B passive DAR ticket.            | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Enforces 3-attempt grace before Double-Lock while keeping Academy Trial diagnostic-only & safe.     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 picks recovery verb; B.1.2 prescribes ticket & returns HALT (0x034E) on Double-Lock.          | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Recovery Verb Selector & Bound Predicates ]-------------------------------------------------------- | || [B.1.1] VERB    ||
/** @brief Select concrete recovery verb for a recoverable Tryte5 sentinel inside grace window. */                   // | || [B.1.1] DOC_SV  ||
OMNI_NODISCARD static inline uint8_t                                                                                 // | || [B.1.1] FN_SV0  ||
omni_isa_dar_recoverable_verb_(uint8_t sentinel) OMNI_NOEXCEPT {                                                     // | || [B.1.1] FN_SV   ||
  if (sentinel == (uint8_t)OMNI_TRAP_IRQ_PREEMPT) { return (uint8_t)OMNI_ISA_DAR_VERB_RETRY_STEP; }                  // | || [B.1.1] SV_IRQ  ||
  if ((sentinel == (uint8_t)OMNI_TRAP_WATCHDOG)                                                                      // | || [B.1.1] SV_SH1  ||
      || (sentinel == (uint8_t)OMNI_TRAP_THERMAL_POWER)) {                                                           // | || [B.1.1] SV_SH2  ||
    return (uint8_t)OMNI_ISA_DAR_VERB_SHED_CAPABILITY;                                                               // | || [B.1.1] SV_SH3  ||
  }                                                                                                                  // | || [B.1.1] SV_ESH  ||
  return (uint8_t)OMNI_ISA_DAR_VERB_ROLLBACK_CHECKPOINT;                                                           // ==| || [B.1.1] SV_RBK  ||
}                                                                                                                    // | || [B.1.1] END_SV  ||
// || | ---[ B.1.2: Passive 24B DAR Ticket Prescriber (omni_isa_dar_prescribe) ]--------------------------------------- | || [B.1.2] ENGINE  ||
/** @brief Prescribe passive 24B DAR ticket from CSR @-4 syndrome, ring, attempt & policy card. */                   // | || [B.1.2] DOC_PR  ||
OMNI_NODISCARD static inline enum omnicode_isa_dar_status omni_isa_dar_prescribe(                                    // | || [B.1.2] FN_PR1  ||
    const omnicode_trap_syndrome_t *syn, uint8_t blast_ring,                                                         // | || [B.1.2] FN_PR2A ||
    uint8_t attempt_idx, uint8_t mode_flags,                                                                         // | || [B.1.2] FN_PR2B ||
    const omnicode_isa_dar_cfg_t *cfg, omnicode_dar_ticket_t *OMNI_RESTRICT out_ticket,                              // | || [B.1.2] FN_PR3  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.2] FN_PR4  ||
  omnicode_dar_ticket_t tkt = {0ULL, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U};                                    // | || [B.1.2] PR_TKT  ||
  omnicode_trap_syndrome_t unp = {0ULL, 0U, 0U, 0U, 0U, 0U};                                                         // | || [B.1.2] PR_UNP  ||
  const uint8_t g_lim = (cfg != OMNI_NULL) ? cfg->grace_limit : (uint8_t)OMNI_ISA_DAR_GRACE_LIMIT;                   // | || [B.1.2] PR_GL   ||
  const uint8_t ac_def = (cfg != OMNI_NULL)                                                                          // | || [B.1.2] PR_AC1  ||
      ? cfg->academy_trial : (uint8_t)OMNI_ISA_DAR_ACADEMY_TRIAL;                                                    // | || [B.1.2] PR_AC2  ||
  uint16_t uerr = 0U;                                                                                                // | || [B.1.2] PR_UE   ||
  bool rec;                                                                                                          // | || [B.1.2] PR_RC   ||
  if ((syn == OMNI_NULL) || (out_ticket == OMNI_NULL)) {                                                             // | || [B.1.2] PR_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_DAR_ERR_CFG_CORRIDOR; }                                // | || [B.1.2] PR_NE   ||
    return OMNI_ISA_DAR_ROLLBACK;                                                                                    // | || [B.1.2] PR_NR   ||
  }                                                                                                                  // | || [B.1.2] PR_EN   ||
  if ((blast_ring >= (uint8_t)OMNI_ISA_DAR_BLAST_RING_COUNT)                                                         // | || [B.1.2] PR_B1   ||
      || (g_lim < (uint8_t)OMNI_ISA_DAR_GRACE_MIN_ABS)                                                               // | || [B.1.2] PR_B2   ||
      || (g_lim > (uint8_t)OMNI_ISA_DAR_GRACE_MAX_ABS)) {                                                            // | || [B.1.2] PR_B3   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_DAR_ERR_RING_OR_GRACE; }                               // | || [B.1.2] PR_BE   ||
    return OMNI_ISA_DAR_ROLLBACK;                                                                                    // | || [B.1.2] PR_BR   ||
  }                                                                                                                  // | || [B.1.2] PR_EB   ||
  if (omni_isa_syndrome_unpack(syn->raw_word, &unp, &uerr) != OMNI_ISA_SYNDROME_PROCEED) {                           // | || [B.1.2] PR_UP   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_DAR_ERR_TICKET_PARITY; }                               // | || [B.1.2] PR_UPE  ||
    return OMNI_ISA_DAR_ROLLBACK;                                                                                    // | || [B.1.2] PR_UPR  ||
  }                                                                                                                  // | || [B.1.2] PR_EUP  ||
  rec = ((unp.meta_byte & (uint8_t)OMNI_ISA_SYN_META_REC_BIT) != 0U);                                                // | || [B.1.2] PR_REC  ||
  tkt.syndrome_word = unp.raw_word;                                                                                  // | || [B.1.2] PR_SW   ||
  tkt.subcode_hex = unp.subcode_hex;                                                                                 // | || [B.1.2] PR_SC   ||
  tkt.opcode_id = unp.opcode_id;                                                                                     // | || [B.1.2] PR_OP   ||
  tkt.sentinel_byte = unp.sentinel_byte;                                                                             // | || [B.1.2] PR_SN   ||
  tkt.blast_ring = blast_ring;                                                                                       // | || [B.1.2] PR_RG   ||
  tkt.attempt_idx = attempt_idx;                                                                                     // | || [B.1.2] PR_AT   ||
  tkt.grace_limit = g_lim;                                                                                           // | || [B.1.2] PR_GM   ||
  tkt.mode_flags = (uint8_t)(mode_flags | ((ac_def != 0U) ? (uint8_t)OMNI_MODE_ACADEMY_TRIAL : 0U));                 // | || [B.1.2] PR_MF   ||
  tkt.ticket_magic = (uint32_t)OMNI_ISA_DAR_TICKET_MAGIC;                                                            // | || [B.1.2] PR_MG   ||
  if (unp.sentinel_byte == (uint8_t)OMNI_SENTINEL_PROCEED) {                                                         // | || [B.1.2] PR_C1   ||
    tkt.halt_class = (uint8_t)OMNI_ISA_HALT_NONE;                                                                    // | || [B.1.2] PR_C1H  ||
    tkt.recovery_verb = (uint8_t)OMNI_ISA_DAR_VERB_PROCEED_CLEAR;                                                    // | || [B.1.2] PR_C1V  ||
    *out_ticket = tkt;                                                                                               // | || [B.1.2] PR_C1W  ||
    if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                     // | || [B.1.2] PR_C1E  ||
    return OMNI_ISA_DAR_PROCEED;                                                                                     // | || [B.1.2] PR_C1R  ||
  }                                                                                                                  // | || [B.1.2] PR_EC1  ||
  if ((unp.sentinel_byte == (uint8_t)OMNI_SENTINEL_AWAIT)                                                            // | || [B.1.2] PR_C2A  ||
      || (unp.sentinel_byte == (uint8_t)OMNI_SENTINEL_ESCAPE_DOMAIN)) {                                              // | || [B.1.2] PR_C2B  ||
    tkt.halt_class = (uint8_t)OMNI_ISA_HALT_AWAIT_HOLD;                                                              // | || [B.1.2] PR_C2H  ||
    tkt.recovery_verb = (uint8_t)OMNI_ISA_DAR_VERB_AWAIT_PAUSE;                                                      // | || [B.1.2] PR_C2V  ||
    *out_ticket = tkt;                                                                                               // | || [B.1.2] PR_C2W  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_DAR_ERR_AWAIT_HOLD; }                                  // | || [B.1.2] PR_C2E  ||
    return OMNI_ISA_DAR_AWAIT;                                                                                       // | || [B.1.2] PR_C2R  ||
  }                                                                                                                  // | || [B.1.2] PR_EC2  ||
  if (!rec || (unp.sentinel_byte == (uint8_t)OMNI_SENTINEL_HALT)                                                     // | || [B.1.2] PR_C3A  ||
      || (unp.sentinel_byte == (uint8_t)OMNI_SENTINEL_NULL) || (attempt_idx >= g_lim)) {                             // | || [B.1.2] PR_C3B  ||
    tkt.halt_class = (uint8_t)OMNI_ISA_HALT_DOUBLE_HALT_LOCK;                                                        // | || [B.1.2] PR_C3H  ||
    tkt.recovery_verb = (uint8_t)OMNI_ISA_DAR_VERB_LOCK_OPERATOR;                                                    // | || [B.1.2] PR_C3V  ||
    tkt.escalate_operator = 1U;                                                                                      // | || [B.1.2] PR_C3X  ||
    *out_ticket = tkt;                                                                                               // | || [B.1.2] PR_C3W  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_DAR_ERR_DOUBLE_HALT; }                                 // | || [B.1.2] PR_C3E  ||
    return OMNI_ISA_DAR_HALT;                                                                                        // | || [B.1.2] PR_C3R  ||
  }                                                                                                                  // | || [B.1.2] PR_EC3  ||
  tkt.halt_class = (uint8_t)OMNI_ISA_HALT_SINGLE_HALT_ROLLBACK;                                                      // | || [B.1.2] PR_C4H  ||
  tkt.recovery_verb = omni_isa_dar_recoverable_verb_(unp.sentinel_byte);                                             // | || [B.1.2] PR_C4V  ||
  tkt.escalate_operator = 0U;                                                                                        // | || [B.1.2] PR_C4X  ||
  *out_ticket = tkt;                                                                                                 // | || [B.1.2] PR_C4W  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.2] PR_C4E  ||
  return OMNI_ISA_DAR_PROCEED;                                                                                     // ==| || [B.1.2] PR_OK   ||
}                                                                                                                    // | || [B.1.2] END_PR  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> 24-Byte DAR Ticket Parity & Escalation Law Validator | Z=0 TICKET_CHECK ]-------------------+ || [B.2] VALIDATE  ||
// || | DOC: WHAT - Verifies DAR5 magic, embedded 64b syndrome consistency, ring/grace bounds & Double-Lock law.        | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Catches forged or tampered DAR tickets before Track 1 immune handlers apply any recovery verb.      | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 unpacks syndrome_word and cross-checks every ticket field against exact DAR invariants.       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Passive 24B Ticket Integrity Checker (omni_isa_dar_validate_ticket) ]------------------------------ | || [B.2.1] CHECK   ||
/** @brief Validate 24B DAR ticket magic, embedded syndrome parity & Double-Lock escalation law. */                  // | || [B.2.1] DOC_VT  ||
OMNI_NODISCARD static inline enum omnicode_isa_dar_status omni_isa_dar_validate_ticket(                              // | || [B.2.1] FN_VT1  ||
    const omnicode_dar_ticket_t *tkt, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                               // | || [B.2.1] FN_VT2  ||
  omnicode_trap_syndrome_t unp = {0ULL, 0U, 0U, 0U, 0U, 0U};                                                         // | || [B.2.1] VT_UNP  ||
  uint16_t uerr = 0U;                                                                                                // | || [B.2.1] VT_UE   ||
  if (tkt == OMNI_NULL) {                                                                                            // | || [B.2.1] VT_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_DAR_ERR_CFG_CORRIDOR; }                                // | || [B.2.1] VT_NE   ||
    return OMNI_ISA_DAR_ROLLBACK;                                                                                    // | || [B.2.1] VT_NR   ||
  }                                                                                                                  // | || [B.2.1] VT_EN   ||
  if ((tkt->blast_ring >= (uint8_t)OMNI_ISA_DAR_BLAST_RING_COUNT)                                                    // | || [B.2.1] VT_RG1  ||
      || (tkt->grace_limit < (uint8_t)OMNI_ISA_DAR_GRACE_MIN_ABS)                                                    // | || [B.2.1] VT_RG2  ||
      || (tkt->grace_limit > (uint8_t)OMNI_ISA_DAR_GRACE_MAX_ABS)) {                                                 // | || [B.2.1] VT_RG3  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_DAR_ERR_RING_OR_GRACE; }                               // | || [B.2.1] VT_RGE  ||
    return OMNI_ISA_DAR_ROLLBACK;                                                                                    // | || [B.2.1] VT_RGR  ||
  }                                                                                                                  // | || [B.2.1] VT_ERG  ||
  if ((tkt->ticket_magic != (uint32_t)OMNI_ISA_DAR_TICKET_MAGIC)                                                     // | || [B.2.1] VT_P1   ||
      || (omni_isa_syndrome_unpack(tkt->syndrome_word, &unp, &uerr) != OMNI_ISA_SYNDROME_PROCEED)                    // | || [B.2.1] VT_P2   ||
      || (tkt->sentinel_byte != unp.sentinel_byte) || (tkt->subcode_hex != unp.subcode_hex)                          // | || [B.2.1] VT_P3   ||
      || (tkt->opcode_id != unp.opcode_id)                                                                           // | || [B.2.1] VT_P4   ||
      || (tkt->halt_class >= (uint8_t)OMNI_ISA_DAR_HALT_CLASS_COUNT)                                                 // | || [B.2.1] VT_P5   ||
      || (tkt->recovery_verb >= (uint8_t)OMNI_ISA_DAR_VERB_COUNT)                                                    // | || [B.2.1] VT_P6A  ||
      || (tkt->escalate_operator > 1U)) {                                                                            // | || [B.2.1] VT_P6B  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_DAR_ERR_TICKET_PARITY; }                               // | || [B.2.1] VT_PE   ||
    return OMNI_ISA_DAR_ROLLBACK;                                                                                    // | || [B.2.1] VT_PR   ||
  }                                                                                                                  // | || [B.2.1] VT_EP   ||
  if ((tkt->attempt_idx >= tkt->grace_limit)                                                                         // | || [B.2.1] VT_DL1  ||
      && (tkt->halt_class != (uint8_t)OMNI_ISA_HALT_DOUBLE_HALT_LOCK)                                                // | || [B.2.1] VT_DL2  ||
      && (tkt->halt_class != (uint8_t)OMNI_ISA_HALT_NONE)) {                                                         // | || [B.2.1] VT_DL3  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_DAR_ERR_TICKET_PARITY; }                               // | || [B.2.1] VT_DE   ||
    return OMNI_ISA_DAR_ROLLBACK;                                                                                    // | || [B.2.1] VT_DR   ||
  }                                                                                                                  // | || [B.2.1] VT_EDL  ||
  if (tkt->halt_class == (uint8_t)OMNI_ISA_HALT_DOUBLE_HALT_LOCK) {                                                  // | || [B.2.1] VT_HL1  ||
    if ((tkt->escalate_operator != 1U)                                                                               // | || [B.2.1] VT_HL2A ||
        || (tkt->recovery_verb != (uint8_t)OMNI_ISA_DAR_VERB_LOCK_OPERATOR)) {                                       // | || [B.2.1] VT_HL2B ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_DAR_ERR_TICKET_PARITY; }                             // | || [B.2.1] VT_HLE  ||
      return OMNI_ISA_DAR_ROLLBACK;                                                                                  // | || [B.2.1] VT_HLR  ||
    }                                                                                                                // | || [B.2.1] VT_EHL2 ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_DAR_ERR_DOUBLE_HALT; }                                 // | || [B.2.1] VT_HL3  ||
    return OMNI_ISA_DAR_HALT;                                                                                        // | || [B.2.1] VT_HL4  ||
  }                                                                                                                  // | || [B.2.1] VT_EHL  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] VT_E0   ||
  return OMNI_ISA_DAR_PROCEED;                                                                                     // ==| || [B.2.1] VT_OK   ||
}                                                                                                                    // | || [B.2.1] END_VT  ||
/** @brief Remaining recovery attempts before Double-HALT lock (0 if NULL or exhausted). */                          // | || [B.2.1] DOC_RM  ||
OMNI_NODISCARD static inline uint8_t omni_isa_dar_remaining_grace(                                                   // | || [B.2.1] FN_RM   ||
    const omnicode_dar_ticket_t *tkt) OMNI_NOEXCEPT {                                                                // | || [B.2.1] ARG_RM  ||
  if ((tkt == OMNI_NULL) || (tkt->attempt_idx >= tkt->grace_limit)) { return 0U; }                                   // | || [B.2.1] RM_CHK  ||
  return (uint8_t)(tkt->grace_limit - tkt->attempt_idx);                                                           // ==| || [B.2.1] RM_RET  ||
}                                                                                                                    // | || [B.2.1] END_RM  ||
/** @brief Advance a valid unlocked DAR ticket by one retry step (locked -> HALT 0x034E). */                         // | || [B.2.1] DOC_SP  ||
OMNI_NODISCARD static inline enum omnicode_isa_dar_status omni_isa_dar_step_ticket(                                  // | || [B.2.1] FN_SP1  ||
    const omnicode_dar_ticket_t *prev, const omnicode_isa_dar_cfg_t *cfg,                                            // | || [B.2.1] FN_SP2  ||
    omnicode_dar_ticket_t *OMNI_RESTRICT out_next, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                  // | || [B.2.1] FN_SP3  ||
  omnicode_trap_syndrome_t syn = {0ULL, 0U, 0U, 0U, 0U, 0U};                                                         // | || [B.2.1] SP_SYN  ||
  uint16_t verr = 0U;                                                                                                // | || [B.2.1] SP_VER  ||
  uint8_t next_att = 0U;                                                                                             // | || [B.2.1] SP_ATT  ||
  enum omnicode_isa_dar_status vst;                                                                                  // | || [B.2.1] SP_VST  ||
  if ((prev == OMNI_NULL) || (out_next == OMNI_NULL)) {                                                              // | || [B.2.1] SP_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_DAR_ERR_CFG_CORRIDOR; }                                // | || [B.2.1] SP_NE   ||
    return OMNI_ISA_DAR_ROLLBACK;                                                                                    // | || [B.2.1] SP_NR   ||
  }                                                                                                                  // | || [B.2.1] SP_EN   ||
  vst = omni_isa_dar_validate_ticket(prev, &verr);                                                                   // | || [B.2.1] SP_VAL  ||
  if (vst == OMNI_ISA_DAR_HALT) {                                                                                    // | || [B.2.1] SP_HL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_DAR_ERR_DOUBLE_HALT; }                                 // | || [B.2.1] SP_HLE  ||
    return OMNI_ISA_DAR_HALT;                                                                                        // | || [B.2.1] SP_HLR  ||
  }                                                                                                                  // | || [B.2.1] SP_EHL  ||
  if (vst != OMNI_ISA_DAR_PROCEED) {                                                                                 // | || [B.2.1] SP_RB   ||
    if (out_err != OMNI_NULL) { *out_err = verr; }                                                                   // | || [B.2.1] SP_RBE  ||
    return OMNI_ISA_DAR_ROLLBACK;                                                                                    // | || [B.2.1] SP_RBR  ||
  }                                                                                                                  // | || [B.2.1] SP_ERB  ||
  if (omni_isa_syndrome_unpack(prev->syndrome_word, &syn, &verr) != OMNI_ISA_SYNDROME_PROCEED) {                     // | || [B.2.1] SP_UP   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_DAR_ERR_TICKET_PARITY; }                               // | || [B.2.1] SP_UPE  ||
    return OMNI_ISA_DAR_ROLLBACK;                                                                                    // | || [B.2.1] SP_UPR  ||
  }                                                                                                                  // | || [B.2.1] SP_EUP  ||
  next_att = (prev->attempt_idx < prev->grace_limit)                                                                 // | || [B.2.1] SP_NX1  ||
      ? (uint8_t)(prev->attempt_idx + 1U) : prev->grace_limit;                                                       // | || [B.2.1] SP_NX2  ||
  return omni_isa_dar_prescribe(                                                                                     // | || [B.2.1] SP_PR1  ||
      &syn, prev->blast_ring, next_att, prev->mode_flags, cfg, out_next, out_err);                                 // ==| || [B.2.1] SP_PR2  ||
}                                                                                                                    // | || [B.2.1] END_SP  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Policy Resolver, Provenance Helpers & Twin-Rail Bridges | Z=0 POLICY ]------------------------+ || [B.3] POLICY    ||
// || | DOC: WHAT - Exposes default/fallback cfg, Null-Sink-Dominant resolver & CPI-<->-SI bridges for Leaf 2.          | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK > AWAIT > PROCEED lattice cleanly across Leaf 2 config resolution.         | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 supplies defaults + provenance; B.3.2 validates/resolves 8B policy PODs cleanly.              | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Defaults, Provenance Helpers & Twin-Rail Bridges ]------------------------------------------------- | || [B.3.1] HELPERS ||
/** @brief Return compiled active 8B Leaf 2 isa/dar policy card. */                                                  // | || [B.3.1] DOC_DC  ||
OMNI_NODISCARD static inline omnicode_isa_dar_cfg_t omni_isa_dar_default_cfg(void) OMNI_NOEXCEPT {                   // | || [B.3.1] FN_DC   ||
  const omnicode_isa_dar_cfg_t c = OMNI_ISA_DAR_DEFAULT_CFG;                                                         // | || [B.3.1] DC_C    ||
  return c;                                                                                                        // ==| || [B.3.1] DC_RET  ||
}                                                                                                                    // | || [B.3.1] END_DC  ||
/** @brief Return pure un-overridden 8B Leaf 2 survival fallback policy card. */                                     // | || [B.3.1] DOC_FC  ||
OMNI_NODISCARD static inline omnicode_isa_dar_cfg_t omni_isa_dar_fallback_cfg(void) OMNI_NOEXCEPT {                  // | || [B.3.1] FN_FC   ||
  const omnicode_isa_dar_cfg_t c = OMNI_ISA_DAR_FALLBACK_CFG;                                                        // | || [B.3.1] FC_C    ||
  return c;                                                                                                        // ==| || [B.3.1] FC_RET  ||
}                                                                                                                    // | || [B.3.1] END_FC  ||
/** @brief Combine two Leaf 2 T4 statuses via meet-semilattice (-2 < -1 < 0 < +1). */                                // | || [B.3.1] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_isa_dar_status omni_isa_dar_t4_meet(                                      // | || [B.3.1] FN_MT   ||
    enum omnicode_isa_dar_status a, enum omnicode_isa_dar_status b) OMNI_NOEXCEPT {                                  // | || [B.3.1] ARG_MT  ||
  return OMNI_CATCH_OR(a < b, a, b);                                                                               // ==| || [B.3.1] MT_RET  ||
}                                                                                                                    // | || [B.3.1] END_MT  ||
/** @brief Project Macro CPI- signal onto Micro -SI control floor. */                                                // | || [B.3.1] DOC_CS  ||
OMNI_NODISCARD static inline enum omnicode_isa_dar_status omni_isa_dar_cpi_to_si(                                    // | || [B.3.1] FN_CS   ||
    enum omnicode_isa_dar_cpi_signal cpi) OMNI_NOEXCEPT {                                                            // | || [B.3.1] ARG_CS  ||
  if (cpi == OMNI_ISA_DAR_CPI_TRIP) { return OMNI_ISA_DAR_HALT; }                                                    // | || [B.3.1] CS_TRP  ||
  if (cpi == OMNI_ISA_DAR_CPI_THROW) { return OMNI_ISA_DAR_ROLLBACK; }                                               // | || [B.3.1] CS_THW  ||
  if (cpi == OMNI_ISA_DAR_CPI_CATCH) { return OMNI_ISA_DAR_AWAIT; }                                                  // | || [B.3.1] CS_CAT  ||
  return OMNI_ISA_DAR_PROCEED;                                                                                     // ==| || [B.3.1] CS_CLR  ||
}                                                                                                                    // | || [B.3.1] END_CS  ||
/** @brief Derive Macro CPI- ground clarity from section ground status + config provenance. */                       // | || [B.3.1] DOC_MG  ||
OMNI_NODISCARD static inline enum omnicode_isa_dar_cpi_signal                                                        // | || [B.3.1] FN_MG0  ||
omni_isa_dar_macro_from_ground(enum omnicode_isa_dar_status ground) OMNI_NOEXCEPT {                                  // | || [B.3.1] FN_MG   ||
  if (ground == OMNI_ISA_DAR_HALT) { return OMNI_ISA_DAR_CPI_TRIP; }                                                 // | || [B.3.1] MG_HLT  ||
  if (ground == OMNI_ISA_DAR_ROLLBACK) { return OMNI_ISA_DAR_CPI_THROW; }                                            // | || [B.3.1] MG_RBK  ||
  if ((ground == OMNI_ISA_DAR_AWAIT) || (OMNI_ISA_DAR_CFG_INJECTED > 0)) {                                           // | || [B.3.1] MG_CAT  ||
    return OMNI_ISA_DAR_CPI_CATCH;                                                                                   // | || [B.3.1] MG_CR   ||
  }                                                                                                                  // | || [B.3.1] MG_EC   ||
  return OMNI_ISA_DAR_CPI_CLEAR;                                                                                   // ==| || [B.3.1] MG_OK   ||
}                                                                                                                    // | || [B.3.1] END_MG  ||
/** @brief Provenance tag classifiers (valid, fallback, config bit, data bit). */                                    // | || [B.3.1] DOC_PR  ||
OMNI_NODISCARD static inline bool omni_isa_dar_source_is_valid(                                                      // | || [B.3.1] FN_SV   ||
    omnicode_isa_dar_source_t s) OMNI_NOEXCEPT {                                                                     // | || [B.3.1] ARG_SV  ||
  return (unsigned int)s <= (unsigned int)OMNI_ISA_DAR_SRC_CONFIG_DATA;                                            // ==| || [B.3.1] SV_RET  ||
}                                                                                                                    // | || [B.3.1] END_SV  ||
OMNI_NODISCARD static inline bool omni_isa_dar_source_is_fallback(                                                   // | || [B.3.1] FN_SF   ||
    omnicode_isa_dar_source_t s) OMNI_NOEXCEPT { return s == OMNI_ISA_DAR_SRC_FALLBACK; }                            // | || [B.3.1] SF_RET  ||
OMNI_NODISCARD static inline bool omni_isa_dar_source_has_config(                                                    // | || [B.3.1] FN_SC   ||
    omnicode_isa_dar_source_t s) OMNI_NOEXCEPT {                                                                     // | || [B.3.1] ARG_SC  ||
  return omni_isa_dar_source_is_valid(s) && (((unsigned int)s & 1U) != 0U);                                        // ==| || [B.3.1] SC_RET  ||
}                                                                                                                    // | || [B.3.1] END_SC  ||
OMNI_NODISCARD static inline bool omni_isa_dar_source_has_data(                                                      // | || [B.3.1] FN_SD   ||
    omnicode_isa_dar_source_t s) OMNI_NOEXCEPT {                                                                     // | || [B.3.1] ARG_SD  ||
  return (s == OMNI_ISA_DAR_SRC_DATA) || (s == OMNI_ISA_DAR_SRC_CONFIG_DATA);                                      // ==| || [B.3.1] SD_RET  ||
}                                                                                                                    // | || [B.3.1] END_SD  ||
// || | ---[ B.3.2: 8B Policy Validator & Null-Sink-Dominant Atomic Resolver ]----------------------------------------- | || [B.3.2] RESOLVE ||
/** @brief Validate 8B Leaf 2 DAR policy card (+1 PROCEED, 0 AWAIT, -1 ROLLBACK, -2 HALT). */                        // | || [B.3.2] DOC_VC  ||
OMNI_NODISCARD static inline enum omnicode_isa_dar_status omni_isa_dar_validate_cfg(                                 // | || [B.3.2] FN_VC1  ||
    const omnicode_isa_dar_cfg_t *cfg, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                              // | || [B.3.2] FN_VC2  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.3.2] VC_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_DAR_ERR_CFG_CORRIDOR; }                                // | || [B.3.2] VC_NE   ||
    return OMNI_ISA_DAR_ROLLBACK;                                                                                    // | || [B.3.2] VC_NR   ||
  }                                                                                                                  // | || [B.3.2] VC_EN   ||
  if ((cfg->interface_rev == OMNI_ISA_DAR_VOID_REV0)                                                                 // | || [B.3.2] VC_VR1  ||
      || (cfg->interface_rev == OMNI_ISA_DAR_VOID_REV16)) {                                                          // | || [B.3.2] VC_VR2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_DAR_ERR_VOID_REV; }                                    // | || [B.3.2] VC_VE   ||
    return OMNI_ISA_DAR_HALT;                                                                                        // | || [B.3.2] VC_VH   ||
  }                                                                                                                  // | || [B.3.2] VC_EV   ||
  if (((cfg->mode_mask & (uint8_t)OMNI_ISA_DAR_MODE_DOUBLE_LOCK) == 0U)                                              // | || [B.3.2] VC_LK1A ||
      || (cfg->passive_only != 1U)) {                                                                                // | || [B.3.2] VC_LK1B ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_DAR_ERR_DOUBLE_HALT; }                                 // | || [B.3.2] VC_LE   ||
    return OMNI_ISA_DAR_HALT;                                                                                        // | || [B.3.2] VC_LH   ||
  }                                                                                                                  // | || [B.3.2] VC_EL   ||
  if ((cfg->grace_limit < (uint8_t)OMNI_ISA_DAR_GRACE_MIN_ABS)                                                       // | || [B.3.2] VC_G1   ||
      || (cfg->grace_limit > (uint8_t)OMNI_ISA_DAR_GRACE_MAX_ABS)) {                                                 // | || [B.3.2] VC_G2   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_DAR_ERR_RING_OR_GRACE; }                               // | || [B.3.2] VC_GE   ||
    return OMNI_ISA_DAR_ROLLBACK;                                                                                    // | || [B.3.2] VC_GR   ||
  }                                                                                                                  // | || [B.3.2] VC_EG   ||
  if ((cfg->interface_rev != (uint16_t)OMNI_ISA_DAR_INTERFACE_REV)                                                   // | || [B.3.2] VC_B1   ||
      || (cfg->mode_mask > (uint8_t)OMNI_ISA_DAR_MODE_ALL) || (cfg->academy_trial > 1U)                              // | || [B.3.2] VC_B2   ||
      || (cfg->reserved[0] != 0U) || (cfg->reserved[1] != 0U)) {                                                     // | || [B.3.2] VC_B3   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_DAR_ERR_CFG_CORRIDOR; }                                // | || [B.3.2] VC_BE   ||
    return OMNI_ISA_DAR_ROLLBACK;                                                                                    // | || [B.3.2] VC_BR   ||
  }                                                                                                                  // | || [B.3.2] VC_EB   ||
  if (cfg->mode_mask != (uint8_t)OMNI_ISA_DAR_MODE_ALL) {                                                            // | || [B.3.2] VC_AW   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_DAR_ERR_AWAIT_HOLD; }                                  // | || [B.3.2] VC_AE   ||
    return OMNI_ISA_DAR_AWAIT;                                                                                       // | || [B.3.2] VC_AR   ||
  }                                                                                                                  // | || [B.3.2] VC_EA   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.3.2] VC_E0   ||
  return OMNI_ISA_DAR_PROCEED;                                                                                     // ==| || [B.3.2] VC_OK   ||
}                                                                                                                    // | || [B.3.2] END_VC  ||
/** @brief Internal resolver exporting cfg, src & exact Rank-0 error (Null-Sink Dominance). */                       // | || [B.3.2] DOC_RE  ||
OMNI_NODISCARD static inline enum omnicode_isa_dar_status                                                            // | || [B.3.2] FN_RE0  ||
omni_isa_dar_resolve_cfg_err_(                                                                                       // | || [B.3.2] FN_RE1  ||
    const omnicode_isa_dar_cfg_t *raw_cfg, omnicode_isa_dar_source_t caller_src,                                     // | || [B.3.2] FN_RE2  ||
    omnicode_isa_dar_cfg_t *OMNI_RESTRICT out_cfg,                                                                   // | || [B.3.2] FN_RE3  ||
    omnicode_isa_dar_source_t *OMNI_RESTRICT out_src,                                                                // | || [B.3.2] FN_RE4  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.3.2] FN_RE5  ||
  const omnicode_isa_dar_cfg_t def_cfg = omni_isa_dar_default_cfg();                                                 // | || [B.3.2] RE_DEF  ||
  const bool injected = (OMNI_ISA_DAR_CFG_INJECTED > 0);                                                             // | || [B.3.2] RE_INJ  ||
  uint16_t verr = 0U;                                                                                                // | || [B.3.2] RE_VE   ||
  enum omnicode_isa_dar_status vst;                                                                                  // | || [B.3.2] RE_VS   ||
  if ((out_cfg == OMNI_NULL) || !omni_isa_dar_source_is_valid(caller_src)) {                                         // | || [B.3.2] RE_SNK  ||
    if ((raw_cfg != OMNI_NULL)                                                                                       // | || [B.3.2] RE_SH1  ||
        && (omni_isa_dar_validate_cfg(raw_cfg, &verr) == OMNI_ISA_DAR_HALT)) {                                       // | || [B.3.2] RE_SH2  ||
      if (out_err != OMNI_NULL) { *out_err = verr; }                                                                 // | || [B.3.2] RE_SHE  ||
      return OMNI_ISA_DAR_HALT;                                                                                      // | || [B.3.2] RE_SHR  ||
    }                                                                                                                // | || [B.3.2] RE_ESH  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_DAR_ERR_CFG_CORRIDOR; }                                // | || [B.3.2] RE_SE   ||
    return OMNI_ISA_DAR_ROLLBACK;                                                                                    // | || [B.3.2] RE_SR   ||
  }                                                                                                                  // | || [B.3.2] RE_ESK  ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.3.2] RE_FB   ||
    *out_cfg = def_cfg;                                                                                              // | || [B.3.2] RE_FW   ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [B.3.2] RE_FS1  ||
      *out_src = OMNI_CATCH_OR(injected, OMNI_ISA_DAR_SRC_CONFIG, OMNI_ISA_DAR_SRC_FALLBACK);                        // | || [B.3.2] RE_FS2  ||
    }                                                                                                                // | || [B.3.2] RE_FS3  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_DAR_ERR_AWAIT_HOLD; }                                  // | || [B.3.2] RE_FE   ||
    return OMNI_ISA_DAR_AWAIT;                                                                                       // | || [B.3.2] RE_FR   ||
  }                                                                                                                  // | || [B.3.2] RE_EFB  ||
  vst = omni_isa_dar_validate_cfg(raw_cfg, &verr);                                                                   // | || [B.3.2] RE_VL   ||
  if (out_err != OMNI_NULL) { *out_err = verr; }                                                                     // | || [B.3.2] RE_VWE  ||
  OMNI_TRIPWIRE_GATE(vst != OMNI_ISA_DAR_HALT, OMNI_ISA_DAR_HALT);                                                   // | || [B.3.2] RE_VHL  ||
  OMNI_THROW_IF(vst < OMNI_ISA_DAR_AWAIT, vst);                                                                      // | || [B.3.2] RE_VTW  ||
  {                                                                                                                  // | || [B.3.2] RE_OK   ||
    const omnicode_isa_dar_source_t eff_src = OMNI_CATCH_OR(                                                         // | || [B.3.2] RE_ES1  ||
        caller_src == OMNI_ISA_DAR_SRC_FALLBACK, OMNI_ISA_DAR_SRC_DATA, caller_src);                                 // | || [B.3.2] RE_ES2  ||
    *out_cfg = *raw_cfg;                                                                                             // | || [B.3.2] RE_WC   ||
    if (out_src != OMNI_NULL) { *out_src = eff_src; }                                                                // | || [B.3.2] RE_WS   ||
    if (omni_isa_dar_source_has_config(eff_src)) {                                                                   // | || [B.3.2] RE_CF   ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_DAR_ERR_AWAIT_HOLD; }                                // | || [B.3.2] RE_CE   ||
      return OMNI_ISA_DAR_AWAIT;                                                                                     // | || [B.3.2] RE_CR   ||
    }                                                                                                                // | || [B.3.2] RE_ECF  ||
  }                                                                                                                  // | || [B.3.2] RE_EOK  ||
  return vst;                                                                                                      // ==| || [B.3.2] RE_RT   ||
}                                                                                                                    // | || [B.3.2] END_RE  ||
/** @brief Resolve Leaf 2 policy card with explicit 2-bit caller provenance. */                                      // | || [B.3.2] DOC_RF  ||
OMNI_NODISCARD static inline enum omnicode_isa_dar_status omni_isa_dar_resolve_cfg_from(                             // | || [B.3.2] FN_RF1  ||
    const omnicode_isa_dar_cfg_t *raw_cfg, omnicode_isa_dar_source_t caller_src,                                     // | || [B.3.2] FN_RF2  ||
    omnicode_isa_dar_cfg_t *OMNI_RESTRICT out_cfg,                                                                   // | || [B.3.2] FN_RF3  ||
    omnicode_isa_dar_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                                // | || [B.3.2] FN_RF4  ||
  return omni_isa_dar_resolve_cfg_err_(                                                                              // | || [B.3.2] RF_R1   ||
      raw_cfg, caller_src, out_cfg, out_src, (uint16_t *)OMNI_NULL);                                               // ==| || [B.3.2] RF_RET  ||
}                                                                                                                    // | || [B.3.2] END_RF  ||
/** @brief Resolve Leaf 2 policy card using default SRC_DATA provenance. */                                          // | || [B.3.2] DOC_RS  ||
OMNI_NODISCARD static inline enum omnicode_isa_dar_status omni_isa_dar_resolve_cfg(                                  // | || [B.3.2] FN_RS1  ||
    const omnicode_isa_dar_cfg_t *raw_cfg, omnicode_isa_dar_cfg_t *OMNI_RESTRICT out_cfg,                            // | || [B.3.2] FN_RS2  ||
    omnicode_isa_dar_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                                // | || [B.3.2] FN_RS3  ||
  return omni_isa_dar_resolve_cfg_from(raw_cfg, OMNI_ISA_DAR_SRC_DATA, out_cfg, out_src);                          // ==| || [B.3.2] RS_RET  ||
}                                                                                                                    // | || [B.3.2] END_RS  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Turns any fault witness into a clear 24-byte recovery plan -- three honest tries for   : || [B.4] HUMAN     ||
// ||   :   fixable faults, then an automatic Operator lock so runaway loops can never hide or loop forever.            : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Zero-heap, pure passive 24B DAR prescription & parity validator across  : || [B.4] ENGINE    ||
// ||   :   BlastRing 0..4, HaltClass 0..3, DarRecoveryVerb 0..5 & OMNI_MODE_ACADEMY_TRIAL; yielding to Block 4.        : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=3 | no_leak=true          : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 2 4x4 Bench       | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: ISA DAR 4x4 Proof Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ]-----------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 10 static calipers (24B/8B/20B PODs, Rev 5, Grace=3, Academy=0x04) + sec1.    | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : Attempts 0..2 SINGLE_HALT, attempt >= 3 DOUBLE_HALT_LOCK & Academy trial.     | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Live 4-Signal Quad resolver gate enforcing HALT > ROLLBACK dominance.         | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward 0x07 baton & ticket parity check + Signal Quad & DAR_MAP 034D..52.    | || [A.0] ITEM_4    ||
// || | - [A.5..A.6] [PROOF] O(1) upstream sealed joints, Proof Sheet (VALID+SOUND) & @audit_contract sanctuary.        | || [A.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers & Live Gate) | Z=0 VERIFY ]--------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 10 compile-time POD/grace/Academy calipers and runtime sec1_always_pass() across Leaf 2.      | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero ABI padding drift or grace-window inversion survives compilation on 32b or 64b hosts.          | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Static asserts pin 24B/8B/20B PODs & O.3 constants; sec1 gate mirrors T4_COND at runtime.           | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED all 10 calipers & seals ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT upstream breach.  | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers & Section 1 Runtime Verification Gate ]---------------------------------------- | || [A.1.1] VERIFY  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_dar_ticket_t) == 24U, isa_dar_tkt_24b, "24B");                                    // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_isa_dar_cfg_t) == 8U, isa_dar_cfg_8b, "8B");                                      // | || [A.1.1] SA_02   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_isa_dar_flight_card_t) == 20U, isa_dar_fc_20b, "20B");                            // | || [A.1.1] SA_03   ||
OMNI_STATIC_ASSERT(OMNI_ISA_DAR_INTERFACE_REV == 5U, isa_dar_rev5, "rev5");                                          // | || [A.1.1] SA_04   ||
OMNI_STATIC_ASSERT(OMNI_ISA_DAR_GRACE_DEFAULT_ABS == 3U, isa_dar_grc3, "grace3");                                    // | || [A.1.1] SA_05   ||
OMNI_STATIC_ASSERT(OMNI_MODE_ACADEMY_TRIAL == 0x04U, isa_dar_acad04, "0x04");                                        // | || [A.1.1] SA_06   ||
OMNI_STATIC_ASSERT(OMNI_ISA_DAR_BLAST_RING_COUNT == 5U, isa_dar_rng5, "rings5");                                     // | || [A.1.1] SA_07   ||
OMNI_STATIC_ASSERT(OMNI_ISA_DAR_HALT_CLASS_COUNT == 4U, isa_dar_hcl4, "hcl4");                                       // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(OMNI_ISA_DAR_CUMULATIVE_MASK == 0x07U, isa_dar_b07, "0x07");                                      // | || [A.1.1] SA_09   ||
OMNI_TRIPWIRE(OMNI_ISA_SYNDROME_SEALED == 1U, isa_dar_up_syn, "syndrome_sealed");                                    // | || [A.1.1] SA_10   ||
/** @brief Section 1 always-pass verifier checking Leaf 2 ABI bounds & upstream seals. */                            // | || [A.1.1] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_isa_dar_status                                                            // | || [A.1.1] FN_S1   ||
omni_isa_dar_sec1_always_pass(bool require_proceed) OMNI_NOEXCEPT {                                                  // | || [A.1.1] ARG_S1  ||
  const bool ok = (OMNI_ISA_DAR_INTERFACE_REV == OMNI_U_CONST(5))                                                    // | || [A.1.1] S1_OK1  ||
      && (OMNI_ISA_DAR_GRACE_DEFAULT_ABS == OMNI_U_CONST(3))                                                         // | || [A.1.1] S1_OK2A ||
      && ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                                       // | || [A.1.1] S1_OK2B ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U) && ((uint32_t)OMNI_ISA_OPCODES_SEALED != 0U)                  // | || [A.1.1] S1_OK3  ||
      && ((uint32_t)OMNI_ISA_SYNDROME_SEALED != 0U);                                                                 // | || [A.1.1] S1_OK4  ||
  OMNI_TRIPWIRE_GATE(ok, OMNI_ISA_DAR_HALT);                                                                         // | || [A.1.1] S1_TRP  ||
  return require_proceed ? OMNI_ISA_DAR_PROCEED : OMNI_ISA_DAR_AWAIT;                                              // ==| || [A.1.1] S1_RET  ||
}                                                                                                                    // | || [A.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (3-Grace Escalation, Academy & Cfg Traps) | Z=0 VALIDATE ]-----------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies attempts 0..2 -> SINGLE_HALT, attempt 3 -> DOUBLE_HALT_LOCK (0x034E) & Academy safety.     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves Period of Grace escalation & Double-Lock can never be bypassed even in Academy trial mode.   | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Exercises prescribe(), validate_ticket() & cfg traps non-destructively with zero side effects.      | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED grace/traps ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT DAR escalation breach.        | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Live 3-Grace Escalation & Negative Fault Inversion Bench ]----------------------------------------- | || [A.2.1] VALID   ||
/** @brief Section 2 never-fail bench verifying 3-attempt grace, Double-Lock & Academy mode. */                      // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_isa_dar_status                                                            // | || [A.2.1] FN_S20  ||
omni_isa_dar_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                   // | || [A.2.1] FN_S2   ||
  omnicode_trap_syndrome_t syn = {0ULL, 0U, 0U, 0U, 0U, 0U};                                                         // | || [A.2.1] VAR_SN  ||
  omnicode_dar_ticket_t tkt = {0ULL, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U};                                    // | || [A.2.1] VAR_TK  ||
  omnicode_isa_dar_cfg_t fb = omni_isa_dar_fallback_cfg();                                                           // | || [A.2.1] VAR_FB  ||
  omnicode_isa_dar_cfg_t bad = omni_isa_dar_fallback_cfg();                                                          // | || [A.2.1] VAR_BD  ||
  uint16_t err = 0U;                                                                                                 // | || [A.2.1] VAR_ER  ||
  bool ok = (omni_isa_syndrome_pack(                                                                                 // | || [A.2.1] T_PK1   ||
                 (uint8_t)OMNI_TRAP_BOUNDS, (uint8_t)OMNI_ARCH_X86_64, true, true,                                   // | || [A.2.1] T_PK2   ||
                 (uint8_t)OMNI_REG_PRIV_GUEST, 0x0343U, (uint16_t)OMNI_ISA_OP_ADD, 0x000DU,                          // | || [A.2.1] T_PK3   ||
                 &syn, &err) == OMNI_ISA_SYNDROME_PROCEED);                                                          // | || [A.2.1] T_PK4   ||
  ok = ok && (omni_isa_dar_prescribe(&syn, (uint8_t)OMNI_ISA_RING_MICRO, 2U, 0U, &fb, &tkt, &err)                    // | || [A.2.1] T_G2A   ||
              == OMNI_ISA_DAR_PROCEED)                                                                               // | || [A.2.1] T_G2B   ||
      && (tkt.halt_class == (uint8_t)OMNI_ISA_HALT_SINGLE_HALT_ROLLBACK)                                             // | || [A.2.1] T_G2C   ||
      && (tkt.escalate_operator == 0U) && (err == 0U);                                                               // | || [A.2.1] T_G2D   ||
  ok = ok && (omni_isa_dar_prescribe(&syn, (uint8_t)OMNI_ISA_RING_MICRO, 3U,                                         // | || [A.2.1] T_G3A   ||
                                     (uint8_t)OMNI_MODE_ACADEMY_TRIAL, &fb, &tkt, &err)                              // | || [A.2.1] T_G3B   ||
              == OMNI_ISA_DAR_HALT)                                                                                  // | || [A.2.1] T_G3C   ||
      && (tkt.halt_class == (uint8_t)OMNI_ISA_HALT_DOUBLE_HALT_LOCK)                                                 // | || [A.2.1] T_G3D   ||
      && (tkt.escalate_operator == 1U)                                                                               // | || [A.2.1] T_G3EA  ||
      && ((tkt.mode_flags & (uint8_t)OMNI_MODE_ACADEMY_TRIAL) != 0U)                                                 // | || [A.2.1] T_G3EB  ||
      && (err == (uint16_t)OMNI_ISA_DAR_ERR_DOUBLE_HALT);                                                            // | || [A.2.1] T_G3F   ||
  ok = ok && (omni_isa_dar_prescribe(&syn, 9U, 0U, 0U, &fb, &tkt, &err) == OMNI_ISA_DAR_ROLLBACK)                    // | || [A.2.1] T_RG1   ||
      && (err == (uint16_t)OMNI_ISA_DAR_ERR_RING_OR_GRACE);                                                          // | || [A.2.1] T_RG2   ||
  bad.interface_rev = OMNI_ISA_DAR_VOID_REV0;                                                                        // | || [A.2.1] C_V0    ||
  ok = ok && (omni_isa_dar_validate_cfg(&bad, &err) == OMNI_ISA_DAR_HALT)                                            // | || [A.2.1] C_V0A   ||
      && (err == (uint16_t)OMNI_ISA_DAR_ERR_VOID_REV);                                                               // | || [A.2.1] C_V0B   ||
  bad = omni_isa_dar_fallback_cfg();                                                                                 // | || [A.2.1] C_LK0   ||
  bad.mode_mask = OMNI_ISA_DAR_POISON_NO_LOCK;                                                                       // | || [A.2.1] C_LK1   ||
  ok = ok && (omni_isa_dar_validate_cfg(&bad, &err) == OMNI_ISA_DAR_HALT)                                            // | || [A.2.1] C_LK2   ||
      && (err == (uint16_t)OMNI_ISA_DAR_ERR_DOUBLE_HALT);                                                            // | || [A.2.1] C_LK3   ||
  bad = omni_isa_dar_fallback_cfg();                                                                                 // | || [A.2.1] C_AW0   ||
  bad.mode_mask = OMNI_ISA_DAR_NARROWED_MODE;                                                                        // | || [A.2.1] C_AW1   ||
  ok = ok && (omni_isa_dar_validate_cfg(&bad, &err) == OMNI_ISA_DAR_AWAIT)                                           // | || [A.2.1] C_AW2   ||
      && (err == (uint16_t)OMNI_ISA_DAR_ERR_AWAIT_HOLD);                                                             // | || [A.2.1] C_AW3   ||
  return ok ? OMNI_ISA_DAR_PROCEED : OMNI_ISA_DAR_HALT;                                                            // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Triad Gate & Zero-Mutation Resolver | Z=0 TRIAD ]----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs live 4-Signal Quad resolver gate over caller policy card without mutating faulted sinks.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK dominance cleanly before Block 5 builds the 20B Flight Card.               | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Section 2 soundness + 1x resolve_cfg_err_() before committing caller out_res/out_src.     | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED valid cfg | 0:AWAIT fallback/narrow | -1:ROLLBACK OOB | NULL:HALT void or lock breach.      | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Internal Single-Pass Triad Gate Core & Public Triad Gate ]----------------------------------------- | || [A.3.1] TRIAD   ||
/** @brief Internal Section 3 triad gate core returning resolved cfg, provenance & exact error. */                   // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_isa_dar_status                                                            // | || [A.3.1] FN_TGC0 ||
omni_isa_dar_triad_gate_core_(                                                                                       // | || [A.3.1] FN_TGC1 ||
    const omnicode_isa_dar_cfg_t *cfg, omnicode_isa_dar_source_t caller_src, bool sec2_ok,                           // | || [A.3.1] FN_TGC2 ||
    omnicode_isa_dar_cfg_t *OMNI_RESTRICT out_res,                                                                   // | || [A.3.1] FN_TGC3 ||
    omnicode_isa_dar_source_t *OMNI_RESTRICT out_src,                                                                // | || [A.3.1] FN_TGC4 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [A.3.1] FN_TGC5 ||
  omnicode_isa_dar_cfg_t tmp_cfg = omni_isa_dar_default_cfg();                                                       // | || [A.3.1] TG_CF   ||
  omnicode_isa_dar_source_t tmp_src = OMNI_ISA_DAR_SRC_FALLBACK;                                                     // | || [A.3.1] TG_SR   ||
  uint16_t rerr = 0U;                                                                                                // | || [A.3.1] TG_ER   ||
  enum omnicode_isa_dar_status rst;                                                                                  // | || [A.3.1] TG_ST   ||
  if (!sec2_ok) {                                                                                                    // | || [A.3.1] TG_TRP  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_ISA_DAR_ERR_DOUBLE_HALT; }                                 // | || [A.3.1] TG_TRE  ||
    return OMNI_ISA_DAR_HALT;                                                                                        // | || [A.3.1] TG_TRH  ||
  }                                                                                                                  // | || [A.3.1] TG_ETR  ||
  rst = omni_isa_dar_resolve_cfg_err_(cfg, caller_src, &tmp_cfg, &tmp_src, &rerr);                                   // | || [A.3.1] TG_RES  ||
  if (out_err != OMNI_NULL) { *out_err = rerr; }                                                                     // | || [A.3.1] TG_WER  ||
  OMNI_TRIPWIRE_GATE(rst != OMNI_ISA_DAR_HALT, OMNI_ISA_DAR_HALT);                                                   // | || [A.3.1] TG_HLT  ||
  OMNI_THROW_IF(rst == OMNI_ISA_DAR_ROLLBACK, OMNI_ISA_DAR_ROLLBACK);                                                // | || [A.3.1] TG_RBK  ||
  if (out_res != OMNI_NULL) { *out_res = tmp_cfg; }                                                                  // | || [A.3.1] TG_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = tmp_src; }                                                                  // | || [A.3.1] TG_WSR  ||
  OMNI_CLEAR_IF(rst == OMNI_ISA_DAR_PROCEED, OMNI_ISA_DAR_PROCEED);                                                  // | || [A.3.1] TG_CLR  ||
  return OMNI_CATCH_OR(rst == OMNI_ISA_DAR_AWAIT, OMNI_ISA_DAR_AWAIT, OMNI_ISA_DAR_HALT);                          // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Public Section 3 live triad gate validating caller isa/dar policy card. */                                // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_isa_dar_status omni_isa_dar_triad_gate(                                   // | || [A.3.1] FN_TG   ||
    const omnicode_isa_dar_cfg_t *cfg) OMNI_NOEXCEPT {                                                               // | || [A.3.1] ARG_TG  ||
  return omni_isa_dar_triad_gate_core_(                                                                              // | || [A.3.1] TG_DL1  ||
      cfg, OMNI_ISA_DAR_SRC_DATA, omni_isa_dar_sec2_never_fail() == OMNI_ISA_DAR_PROCEED,                            // | || [A.3.1] TG_DL2  ||
      (omnicode_isa_dar_cfg_t *)OMNI_NULL, (omnicode_isa_dar_source_t *)OMNI_NULL,                                   // | || [A.3.1] TG_DL3  ||
      (uint16_t *)OMNI_NULL);                                                                                      // ==| || [A.3.1] TG_DL4  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
/** @brief Alias Section 3 assertions entrypoint delegating cleanly to triad_gate(). */                              // | || [A.3.1] DOC_S3A ||
OMNI_NODISCARD static inline enum omnicode_isa_dar_status omni_isa_dar_sec3_assertions(                              // | || [A.3.1] FN_S3A  ||
    const omnicode_isa_dar_cfg_t *cfg) OMNI_NOEXCEPT {                                                               // | || [A.3.1] ARG_S3A ||
  return omni_isa_dar_triad_gate(cfg);                                                                             // ==| || [A.3.1] S3A_RET ||
}                                                                                                                    // | || [A.3.1] END_S3A ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR Map | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Verifies forward 0x07 baton & full prescribe->validate ticket loop for frame.h + DAR_MAP.           | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 2 exports tamper-verified 24B DAR tickets one layer up without cycles.                | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 probes 0x07 baton + ticket round-trip; A.4.2 maps Signal Quad & DAR_MAP 0x034D..0x0352.       | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED baton 0x07 & ticket loop ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT emergence err.   | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up Forward Baton & Ticket Validation Round-Trip Probe ]---------------------------------- | || [A.4.1] EDGE    ||
/** @brief Section 4 emergence probe checking 0x07 baton & prescribe->validate ticket integrity. */                  // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_isa_dar_status                                                            // | || [A.4.1] FN_EDG0 ||
omni_isa_dar_edge_probe(void) OMNI_NOEXCEPT {                                                                        // | || [A.4.1] FN_EDG  ||
  omnicode_trap_syndrome_t syn = {0ULL, 0U, 0U, 0U, 0U, 0U};                                                         // | || [A.4.1] EDG_SN  ||
  omnicode_dar_ticket_t tkt = {0ULL, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U};                                    // | || [A.4.1] EDG_TK  ||
  omnicode_isa_dar_cfg_t fb = omni_isa_dar_fallback_cfg();                                                           // | || [A.4.1] EDG_FB  ||
  uint16_t err = 0U;                                                                                                 // | || [A.4.1] EDG_ER  ||
  bool ok = ((uint32_t)OMNI_ISA_DAR_BATON_BIT == 0x04U)                                                              // | || [A.4.1] E_OK1   ||
      && ((uint32_t)OMNI_ISA_DAR_CUMULATIVE_MASK == 0x07U);                                                          // | || [A.4.1] E_OK2   ||
  ok = ok && (omni_isa_syndrome_pack(                                                                                // | || [A.4.1] E_OK3A  ||
                  (uint8_t)OMNI_TRAP_THERMAL_POWER, (uint8_t)OMNI_ARCH_RISCV64, true, false,                         // | || [A.4.1] E_OK3B  ||
                  (uint8_t)OMNI_REG_PRIV_SUPERVISOR, 0x0350U, (uint16_t)OMNI_ISA_OP_AWAIT, 0x0040U,                  // | || [A.4.1] E_OK3C  ||
                  &syn, &err) == OMNI_ISA_SYNDROME_PROCEED);                                                         // | || [A.4.1] E_OK3D  ||
  ok = ok && (omni_isa_dar_prescribe(&syn, (uint8_t)OMNI_ISA_RING_MINOR, 1U, 0U, &fb, &tkt, &err)                    // | || [A.4.1] E_OK4A  ||
              == OMNI_ISA_DAR_PROCEED)                                                                               // | || [A.4.1] E_OK4B  ||
      && (tkt.recovery_verb == (uint8_t)OMNI_ISA_DAR_VERB_SHED_CAPABILITY)                                           // | || [A.4.1] E_OK4C  ||
      && (omni_isa_dar_validate_ticket(&tkt, &err) == OMNI_ISA_DAR_PROCEED) && (err == 0U);                          // | || [A.4.1] E_OK5   ||
  return ok ? OMNI_ISA_DAR_PROCEED : OMNI_ISA_DAR_HALT;                                                            // ==| || [A.4.1] E_RET   ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad Semantics & DAR Fault-Localization Coordinates (0x034D..0x0352) ]----------------- | || [A.4.2] DAR     ||
// || | SIGNAL_QUAD: +1:CLEAR -> 24B DAR ticket & 3-grace law clean | 0:CATCH -> calm pause/narrow mode (0x0352)        | || [A.4.2] QUAD_1  ||
// || | SIGNAL_QUAD: -1:THROW -> bad ring/grace/parity/cfg (0x034F..51) | NULL:TRIP -> Double-Lock/void (0x034D..4E)    | || [A.4.2] QUAD_2  ||
// || | DAR_MAP 1: sec=A.1 | target=isa/dar.h:O.3..O.4  | res=R20 | code=T0.F3B.DAR.DOUBLE_HALT_ESCALATION | 0xF3       | || [A.4.2] DAR_A1  ||
// || | DAR_MAP 2: sec=A.2 | target=isa/dar.h:B.1       | res=R10 | code=T0.F3B.DAR.RING_OR_GRACE_BOUNDS | 0xF9         | || [A.4.2] DAR_A2  ||
// || | DAR_MAP 3: sec=A.3 | target=isa/dar.h:B.3..cfg  | res=R15 | code=T0.F3B.DAR.CFG_CORRIDOR | 0xF4                 | || [A.4.2] DAR_A3  ||
// || | DAR_MAP 4: sec=A.4 | target=isa/frame+track_1   | res=R5  | code=T0.F3B.DAR.TICKET_PARITY_DRIFT | 0xFB          | || [A.4.2] DAR_A4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Section 5 - O(1) Sealed Joints, Macro Clarity & Proof Sheet | Z=0 PROOF_SHEET ]----------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes O(1) upstream sealed joints, Macro CPI- clarity & VALID+SOUND proof sheet summary.      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Zero cross-ladder runtime re-climbs: checks Floor 0/2A + Leaf 0/1 SEALED macros in O(1).            | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Meets A.1..A.4 verdicts cleanly ahead of Block 5 Flight Card synthesis.                             | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: O(1) Upstream Sealed-Joint Helper, Macro Clarity & Self-Audit ]------------------------------------ | || [A.5.1] PROOF   ||
/** @brief Internal O(1) upstream sealed-joint probe (Floor 0/2A & Leaf 0/1). */                                     // | || [A.5.1] DOC_UPR ||
OMNI_NODISCARD static inline bool omni_isa_dar_upstreams_ready_(void) OMNI_NOEXCEPT {                                // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                                       // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.5.1] UPR_2   ||
      && ((uint32_t)OMNI_ISA_OPCODES_SEALED != 0U)                                                                   // | || [A.5.1] UPR_3   ||
      && ((uint32_t)OMNI_ISA_SYNDROME_SEALED != 0U)                                                                  // | || [A.5.1] UPR_4   ||
      && omni_isa_syndrome_is_ready();                                                                             // ==| || [A.5.1] UPR_5   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/edge & O(1) upstream sealed joints. */                       // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_isa_dar_cpi_signal                                                        // | || [A.5.1] RET_MAC ||
omni_isa_dar_macro_clarity(void) OMNI_NOEXCEPT {                                                                     // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_isa_dar_upstreams_ready_();                                                                // | || [A.5.1] MAC_UP  ||
  enum omnicode_isa_dar_status s24;                                                                                  // | || [A.5.1] MAC_24  ||
  enum omnicode_isa_dar_status s_ground;                                                                             // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_ISA_DAR_CPI_TRIP);                                                                  // | || [A.5.1] MAC_TRP ||
  s24 = omni_isa_dar_t4_meet(omni_isa_dar_sec2_never_fail(), omni_isa_dar_edge_probe());                             // | || [A.5.1] MAC_C1  ||
  s_ground = omni_isa_dar_t4_meet(omni_isa_dar_sec1_always_pass(true), s24);                                         // | || [A.5.1] MAC_CGN ||
  return omni_isa_dar_macro_from_ground(s_ground);                                                                 // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 isa/dar proof sections & Twin-Rail ground via T4 meet-lattice. */                           // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_isa_dar_status omni_isa_dar_audit_verdict(                                // | || [A.5.1] FN_VRD  ||
    const omnicode_isa_dar_cfg_t *cfg) OMNI_NOEXCEPT {                                                               // | || [A.5.1] ARG_VRD ||
  const bool up_ok = omni_isa_dar_upstreams_ready_();                                                                // | || [A.5.1] VRD_UP  ||
  const enum omnicode_isa_dar_status s1 = OMNI_CATCH_OR(                                                             // | || [A.5.1] RUN_S1A ||
      up_ok, omni_isa_dar_sec1_always_pass(true), OMNI_ISA_DAR_HALT);                                                // | || [A.5.1] RUN_S1B ||
  const enum omnicode_isa_dar_status s2 = omni_isa_dar_sec2_never_fail();                                            // | || [A.5.1] RUN_S2  ||
  const enum omnicode_isa_dar_status s3 = omni_isa_dar_triad_gate_core_(                                             // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_ISA_DAR_SRC_DATA, s2 == OMNI_ISA_DAR_PROCEED,                                                        // | || [A.5.1] RUN_S3B ||
      (omnicode_isa_dar_cfg_t *)OMNI_NULL, (omnicode_isa_dar_source_t *)OMNI_NULL,                                   // | || [A.5.1] RUN_S3C ||
      (uint16_t *)OMNI_NULL);                                                                                        // | || [A.5.1] RUN_S3D ||
  const enum omnicode_isa_dar_status s4 = omni_isa_dar_edge_probe();                                                 // | || [A.5.1] RUN_S4  ||
  const enum omnicode_isa_dar_status gnd = omni_isa_dar_t4_meet(s1, omni_isa_dar_t4_meet(s2, s4));                   // | || [A.5.1] VRD_GN  ||
  const enum omnicode_isa_dar_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                  // | || [A.5.1] VRD_M1  ||
      up_ok, omni_isa_dar_macro_from_ground(gnd), OMNI_ISA_DAR_CPI_TRIP);                                            // | || [A.5.1] VRD_M2  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] VRD_R1  ||
      up_ok, omni_isa_dar_t4_meet(omni_isa_dar_cpi_to_si(macro_cpi), s3), OMNI_ISA_DAR_HALT);                      // ==| || [A.5.1] VRD_RET ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
/** @brief Compat bool self-audit verifying Floor 3B Leaf 2 passive DAR ticket ground. */                            // | || [A.5.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_isa_dar_self_audit(void) OMNI_NOEXCEPT {                                      // | || [A.5.1] FN_SA   ||
  return omni_isa_dar_upstreams_ready_()                                                                             // | || [A.5.1] SA_1    ||
      && (omni_isa_dar_sec1_always_pass(true) >= OMNI_ISA_DAR_AWAIT)                                                 // | || [A.5.1] SA_2    ||
      && (omni_isa_dar_sec2_never_fail() == OMNI_ISA_DAR_PROCEED)                                                    // | || [A.5.1] SA_3    ||
      && (omni_isa_dar_edge_probe() == OMNI_ISA_DAR_PROCEED);                                                      // ==| || [A.5.1] SA_4    ||
}                                                                                                                    // | || [A.5.1] END_SA  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms every DAR ticket obeys the 3-attempt grace window, tags Academy practice runs : || [A.6] HUMAN     ||
// ||   :   honestly, and escalates to Operator lock whenever recovery is exhausted before saved frames stack on top.   : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 2 4x4 bench pinning 9 static calipers, 1 OMNI_TRIPWIRE,       : || [A.6] ENGINE    ||
// ||   :   24B ticket parity, BlastRing 0..4, 3-grace -> Double-Lock (0x034E) & O(1) sealed joints.                    : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=bedrock | subsystems=3 | archetype=operational                        : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=10 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | t4_conditions=true | four_sections=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ signal_quad=true                                                                             : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & TWIN-RAIL GATE | AUDIT --> CLOSING | Leaf 2 Baton    | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Sandwich & Flight Card | [C.2] Safe-Stop | [C.3] Record | [C.4] Commit | [C.5]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 2 closing port (0x07 baton -> frame.h).      | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Execution & 20B Flight Card | Z=0 EXECUTION ]----------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Flight Card, runs Block 4 proofs once & exports omni_isa_dar_is_ready().            | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x07 passes forward only after 3-grace law, Academy flag & sealed joints clear.       | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, checks null/HALT dominance & emits 20B Flight Card.                     | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis & Readiness Probe ]------------------------------------------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 2 Flight Card builder returning cfg, src & exact last_err. */                            // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_isa_dar_status                                                            // | || [C.1.1] FN_FCR0 ||
omni_isa_dar_flight_card_resolved_(                                                                                  // | || [C.1.1] FN_FCR1 ||
    const omnicode_isa_dar_cfg_t *cfg, omnicode_isa_dar_source_t caller_src,                                         // | || [C.1.1] FN_FCR2 ||
    omnicode_isa_dar_cfg_t *OMNI_RESTRICT out_res,                                                                   // | || [C.1.1] FN_FCR3 ||
    omnicode_isa_dar_source_t *OMNI_RESTRICT out_src,                                                                // | || [C.1.1] FN_FCR4 ||
    omnicode_isa_dar_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                          // | || [C.1.1] FN_FCR5 ||
  omnicode_isa_dar_cfg_t res_cfg = omni_isa_dar_default_cfg();                                                       // | || [C.1.1] RES_CF  ||
  omnicode_isa_dar_source_t res_src = OMNI_ISA_DAR_SRC_FALLBACK;                                                     // | || [C.1.1] RES_SR  ||
  uint16_t triad_err = 0U;                                                                                           // | || [C.1.1] TRD_ER  ||
  const bool up_ok = omni_isa_dar_upstreams_ready_();                                                                // | || [C.1.1] UP_OK   ||
  const enum omnicode_isa_dar_status s1 = OMNI_CATCH_OR(                                                             // | || [C.1.1] RUN_S1A ||
      up_ok, omni_isa_dar_sec1_always_pass(true), OMNI_ISA_DAR_HALT);                                                // | || [C.1.1] RUN_S1B ||
  const enum omnicode_isa_dar_status s2 = omni_isa_dar_sec2_never_fail();                                            // | || [C.1.1] RUN_S2  ||
  const enum omnicode_isa_dar_status s3 = omni_isa_dar_triad_gate_core_(                                             // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_ISA_DAR_PROCEED, &res_cfg, &res_src, &triad_err);                                  // | || [C.1.1] RUN_S3B ||
  const enum omnicode_isa_dar_status s4 = omni_isa_dar_edge_probe();                                                 // | || [C.1.1] RUN_S4  ||
  const enum omnicode_isa_dar_status s_g = omni_isa_dar_t4_meet(s1, omni_isa_dar_t4_meet(s2, s4));                   // | || [C.1.1] RUN_MG  ||
  const enum omnicode_isa_dar_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                  // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_isa_dar_macro_from_ground(s_g), OMNI_ISA_DAR_CPI_TRIP);                                            // | || [C.1.1] RUN_MC2 ||
  const enum omnicode_isa_dar_status final_st = OMNI_CATCH_OR(                                                       // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_isa_dar_t4_meet(omni_isa_dar_cpi_to_si(macro_cpi), s3), OMNI_ISA_DAR_HALT);                        // | || [C.1.1] TWIN_M2 ||
  uint16_t card_err = 0U;                                                                                            // | || [C.1.1] VAR_ER  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  if (out_card == OMNI_NULL) { return omni_isa_dar_t4_meet(final_st, OMNI_ISA_DAR_ROLLBACK); }                       // | || [C.1.1] NUL_IF  ||
  if (up_ok && (final_st >= OMNI_ISA_DAR_AWAIT)) {                                                                   // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_ISA_DAR_CUMULATIVE_MASK;                                                              // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  if (!up_ok) { card_err = (uint16_t)OMNI_ISA_DAR_ERR_DOUBLE_HALT; }                                                 // | || [C.1.1] ER_UP   ||
  else if (final_st == OMNI_ISA_DAR_PROCEED) { card_err = 0U; }                                                      // | || [C.1.1] ER_OK   ||
  else if (triad_err != 0U) { card_err = triad_err; }                                                                // | || [C.1.1] ER_TD   ||
  else if (final_st == OMNI_ISA_DAR_AWAIT) { card_err = (uint16_t)OMNI_ISA_DAR_ERR_AWAIT_HOLD; }                     // | || [C.1.1] ER_AW   ||
  else { card_err = (uint16_t)OMNI_ISA_DAR_ERR_DOUBLE_HALT; }                                                        // | || [C.1.1] ER_EL   ||
  out_card->interface_rev = (uint32_t)OMNI_ISA_DAR_INTERFACE_REV;                                                    // | || [C.1.1] ST_REV  ||
  out_card->grace_limit = (uint16_t)res_cfg.grace_limit;                                                             // | || [C.1.1] ST_GRC  ||
  out_card->last_err = card_err;                                                                                     // | || [C.1.1] ST_ERR  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->upstream_mask = (uint8_t)OMNI_ISA_DAR_UPSTREAM_MASK;                                                     // | || [C.1.1] ST_UPM  ||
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
/** @brief Populate Leaf 2 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0x07 baton. */                    // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_isa_dar_status omni_isa_dar_flight_card_from(                             // | || [C.1.1] FN_FC1  ||
    const omnicode_isa_dar_cfg_t *cfg, omnicode_isa_dar_source_t caller_src,                                         // | || [C.1.1] FN_FC2  ||
    omnicode_isa_dar_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                          // | || [C.1.1] FN_FC3  ||
  return omni_isa_dar_flight_card_resolved_(                                                                         // | || [C.1.1] FCF_D0  ||
      cfg, caller_src, (omnicode_isa_dar_cfg_t *)OMNI_NULL,                                                          // | || [C.1.1] FCF_D1  ||
      (omnicode_isa_dar_source_t *)OMNI_NULL, out_card);                                                           // ==| || [C.1.1] FCF_D2  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Populate Leaf 2 20B Flight Card using default SRC_DATA provenance. */                                     // | || [C.1.1] DOC_FC2 ||
OMNI_NODISCARD static inline enum omnicode_isa_dar_status omni_isa_dar_flight_card(                                  // | || [C.1.1] FN_FCW1 ||
    const omnicode_isa_dar_cfg_t *cfg,                                                                               // | || [C.1.1] FN_FCW2 ||
    omnicode_isa_dar_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                          // | || [C.1.1] FN_FCW3 ||
  return omni_isa_dar_flight_card_from(cfg, OMNI_ISA_DAR_SRC_DATA, out_card);                                      // ==| || [C.1.1] FCW_RET ||
}                                                                                                                    // | || [C.1.1] END_FCW ||
/** @brief Sandwich-Effect closing gate with explicit 2-bit provenance & Null-Sink Dominance. */                     // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_isa_dar_status omni_isa_dar_execute_from(                                 // | || [C.1.1] FN_EXF1 ||
    const omnicode_isa_dar_cfg_t *cfg, omnicode_isa_dar_source_t caller_src,                                         // | || [C.1.1] FN_EXF2 ||
    omnicode_isa_dar_cfg_t *OMNI_RESTRICT out_cfg,                                                                   // | || [C.1.1] FN_EXF3 ||
    omnicode_isa_dar_source_t *OMNI_RESTRICT out_src,                                                                // | || [C.1.1] FN_EXF4 ||
    omnicode_isa_dar_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                          // | || [C.1.1] FN_EXF5 ||
  omnicode_isa_dar_flight_card_t card = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0, 0, 0, 0, 0, 0, 0, 0U};                       // | || [C.1.1] EX_CRD  ||
  omnicode_isa_dar_cfg_t res_cfg = omni_isa_dar_default_cfg();                                                       // | || [C.1.1] EX_RCF  ||
  omnicode_isa_dar_source_t res_src = OMNI_ISA_DAR_SRC_FALLBACK;                                                     // | || [C.1.1] EX_RSR  ||
  const enum omnicode_isa_dar_status card_st =                                                                       // | || [C.1.1] EX_BL1  ||
      omni_isa_dar_flight_card_resolved_(cfg, caller_src, &res_cfg, &res_src, &card);                                // | || [C.1.1] EX_BL2  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.final_t4 == (int8_t)OMNI_ISA_DAR_HALT);                                              // | || [C.1.1] EX_WHL  ||
    const enum omnicode_isa_dar_status final_st =                                                                    // | || [C.1.1] EX_NR1A ||
        omni_isa_dar_t4_meet(card_st, OMNI_ISA_DAR_ROLLBACK);                                                        // | || [C.1.1] EX_NR1B ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_ISA_DAR_HALT, OMNI_ISA_DAR_ROLLBACK);                       // | || [C.1.1] EX_NM1  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    if (!was_halt) { card.last_err = (uint16_t)OMNI_ISA_DAR_ERR_CFG_CORRIDOR; }                                      // | || [C.1.1] EX_NER  ||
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
OMNI_NODISCARD static inline enum omnicode_isa_dar_status omni_isa_dar_execute(                                      // | || [C.1.1] FN_EX1  ||
    const omnicode_isa_dar_cfg_t *cfg, omnicode_isa_dar_cfg_t *OMNI_RESTRICT out_cfg,                                // | || [C.1.1] FN_EX2  ||
    omnicode_isa_dar_source_t *OMNI_RESTRICT out_src,                                                                // | || [C.1.1] FN_EX3  ||
    omnicode_isa_dar_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                          // | || [C.1.1] FN_EX4  ||
  return omni_isa_dar_execute_from(cfg, OMNI_ISA_DAR_SRC_DATA, out_cfg, out_src, out_card);                        // ==| || [C.1.1] EX_DL   ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 2 Flight Card commits baton 0x07 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_isa_dar_is_ready(void) OMNI_NOEXCEPT {                                        // | || [C.1.1] FN_RDY  ||
  const omnicode_isa_dar_cfg_t act_cfg = omni_isa_dar_default_cfg();                                                 // | || [C.1.1] RDY_CF  ||
  omnicode_isa_dar_flight_card_t card = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0, 0, 0, 0, 0, 0, 0, 0U};                       // | || [C.1.1] RDY_CD  ||
  const enum omnicode_isa_dar_status st = omni_isa_dar_flight_card(&act_cfg, &card);                                 // | || [C.1.1] RDY_G1  ||
  return (st >= OMNI_ISA_DAR_AWAIT) && (card.commit_ok != 0U)                                                        // | || [C.1.1] RDY_OK1 ||
      && (card.baton_mask == (uint8_t)OMNI_ISA_DAR_CUMULATIVE_MASK);                                               // ==| || [C.1.1] RDY_OK2 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 2 ABI) ]--------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 24B DAR ticket & 3-grace ok; baton 0x07 )              | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback/injected config or narrow mode 0352 )  | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> bad ring, grace, parity or cfg 034F..51 )  | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> Double-Lock escalation, void rev or lock disarm 4D..4E )   | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 2 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives frame.h, isa.h & ASM TUs verifiable Floor 3B Leaf 2 identity & clean C++ extern closure.      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[frame.h, isa.h, track_1]                            | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 3B Leaf 2 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_ISA_DAR_HEADER_ID "omnicode.track0.bedrock.isa.dar.h"                                                   // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 3B Leaf 2 Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_ISA_DAR_SEALED OMNI_U_CONST(1)                                                                        // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x07 strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving passive DAR tickets honor the 3-attempt grace law  : || [C.5] HUMAN     ||
// ||   :   and Operator Double-Lock before passing baton 0x07 upward to frame.h.                                       : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating over O(1) Floor 0/2A + Leaf 0/1     : || [C.5] ENGINE    ||
// ||   :   sealed joints, exporting OMNI_ISA_DAR_HEADER_ID/SEALED and closing extern "C" cleanly ahead of isa/frame.h. : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 24B DAR ticket & 3-grace law ok, baton 0x07 out.             : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback/injected config rests cleanly (0352).  : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; bad ring, grace, parity or cfg fault (034F..51).      : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; Double-Lock escalation, void rev or lock disarm (034D..4E).      : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Psalms 72:18 (open:WEB) [C61.199[+00-0]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "Praise be to Yahweh God, the God of Israel, who alone does marvelous deeds."                               : || [C.5] THIRD_TXT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_ISA_DAR_H */
