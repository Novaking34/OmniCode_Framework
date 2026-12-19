// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 2C Leaf 2 Trit Arith      | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, stratum, T4 ALU/SWAR/walls, seams & laws.| || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Floor 2C Leaf 2 brief.  | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/trit/arith.h                       | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.trit.arith.h                                                             | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 2C Leaf 2 (Fail-Closed T4 Connectives, Adders, Mul & 4 Wall Policies)    | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_trit_leaf_2                                                              | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-27                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-16                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Balanced Ternary Silicon Substrate                                              | || [M.4] SYSTEM    ||
// || | @role          Strict T4 Gates, 64-Trit SWAR Logic, 1-Trit ALU, 4 Overflow Walls, Multi-Rung Math & 20B Cards   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 2C Leaf 2 Trit Arith Foundation)        | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | c99..c23 + c++11..23 | asm_safe                     | || [M.5] PROFILE   ||
// || | @scale         O(1) T4 logic, 64-lane SWAR & 1-trit ALU + O(K) overflow-safe wall math across DualRail/Word27   | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_t4_alu | asm_safe                                                   | || [EXT] FORMAT    ||
// || | @width_ladder  1-trit T4 ALU + 8/64-trit SWAR gates + DualRail{2,4,8,16} & Word27 (1..27T) 4-wall arithmetic    | || [EXT] LADDER    ||
// || | @envelope      11=NULL poisons strictly | 4 explicit walls (Trap/Hold/Wrap/Carry) | MODE=0x08..0x0F | B=0x04/07 | || [EXT] ENVELOPE  ||
// || | @tags          domain:trit subsystem:arith subsystems:4 class:c_header floor:2 leaf:2                           | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude.h (0xFF), codes.h (0x01), trit/{types,codec}.h (0x03) | out: cube.h, trit.h, arith.rs| || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Strict T4 fail-closed propagation: OMNI_T4_NULL in any operand returns OMNI_T4_NULL.          | || [M.6] INVAR 2   ||
// || |                3. Overflow wall policy is NEVER implicit; Trap/Hold/Wrap/Carry stay UB-free over full int64_t.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Isaiah 40:15                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "Behold, the nations are as a drop of a bucket, and are counted as the small dust of the balance: behold,"  : || [Z:-1] ANCHOR   ||
// ||   :   "he taketh up the isles as a very little thing."                                                            : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web 1 John 2:8                                                                                     : || [Z:-1] WEB (+1) ||
// ||   :   "Again, I write a new commandment to you, which is true in him and in you; because the darkness is passing" : || [Z:-1] LIGHT    ||
// ||   :   "away, and the true light already shines."                                                                  : || [Z:-1] LIGHT+   ||
// ||   :   Coordinates: [C75.210[+0+0-]] (Isaiah 40:15) | [C125.183[+-+0-]] (1 John 2:8) dual-witness anchor           : || [Z:-1] COORD    ||
// ||   : @principle     Enforce strict fail-closed T4 logic and explicit overflow wall policies on every ternary gate  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:1948051756bb38f63e061cd0:f5302916bec826ad290fbcb0d6822163b5247a45024a76df      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Provides safe ternary logic (AND/OR/XOR/NAND/NOR/ANDN), adders, and 4 clear rules    : || [M.8] HUMAN     ||
// ||   :     for when math hits the ceiling (trap error, clamp at edge, wrap around, or pass carry forward).           : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2C Leaf 2 owning pure inline strict T4 connectives,      : || [M.8] ENGINE    ||
// ||   :     64-lane SWAR bitplane logic, balanced ALU, UB-free 4-wall DualRail/Word27 math & 8B/20B Flight Cards.     : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 7 T4 connectives, 64-trit SWAR gates, 4 wall policies & V2 seal locked; yielding X -> Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | T4 ALU, SWAR & 4-Wall Intake    | [Z:+1] THRESHOLD || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 2C Leaf 2 Trit Arith Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]-----+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 2C Leaf 2 arith leaf.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Floor 0/2A/2C Intake & C++   : Includes prelude (0xFF), codes (0x01), types (0x01), codec (0x03).    | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, 7 gates, 3^27 span, modes, 0x04/0x07 baton & fault probes.     | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 3 clamped valves & 8B/20B Twin-Rail Flight Card PODs.    | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience ALU/wall model + verified class=c_header posture.       | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 2C Leaf 2 once-guard matched at EOF in Block 5.    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents re-entry loops across trit.h/registers while giving clangd one clean ALU doc root.         | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_TRIT_ARITH_H outside !__ASSEMBLER__ for GAS .S assembly parity.       | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 2C Leaf 2 strict T4 gates, SWAR bitplanes, adders & 4 walls. */                       // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_TRIT_ARITH_H                                                                         // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_TRIT_ARITH_H                                                                       // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0 Prelude, Floor 2A Codes, Leaf 0/1 Trit Intake & Extern-C | Z=0 FIREWALL ]----------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls prelude (0xFF), codes (0x01), trit/types (0x01), trit/codec (0x03) & opens extern "C".        | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (Floor 2C Leaf 2 -> Floor 0 + Floor 2A + Leaf 0..1) keeping .S pure.   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes all 4 upstream headers before !__ASSEMBLER__ so ASM inherits OMNI_U_CONST & 0x03 batons.   | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
#include "bedrock/trit/types.h"                                                                                      // | || [O.2] TYPES     ||
#include "bedrock/trit/codec.h"                                                                                      // | || [O.2] CODEC     ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, T4 ALU, 3^27 Span, Mode & Baton Axioms | Z=0 AXIOMS ]----------------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, 7 connectives, 27-trit window ceiling, 3^27 span, 0x04/0x07 baton & fault probes.      | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps strict T4 logic and explicit overflow wall math free of bare literals across ASM/C/C++.       | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe ALU/mode/baton axioms; O.3.2 mirrors axioms as hoverable enums & probe pins.    | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, T4 Connective, Window, Mode & Baton Pins ]---------------------------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 2C Leaf 2 Trit Arith ABI interface revision pin (Rev 5). */                               // | || [O.3.1] DOC_REV ||
#define OMNI_TRIT_ARITH_INTERFACE_REV OMNI_U_CONST(5)                                                              // ==| || [PIN] REV=5     ||
#if (OMNI_TRIT_INTERFACE_REV != OMNI_TRIT_ARITH_INTERFACE_REV)                                                       // | || [O.3.1] CLM_TRV ||
#error "O.3 OMNI_TRIT_INTERFACE_REV diverged from OMNI_TRIT_ARITH_INTERFACE_REV (5)"                                 // | || [O.3.1] ERR_TRV ||
#endif                                                                                                               // | || [O.3.1] END_CTV ||
/** @brief Exact count of strict fail-closed 1-trit T4 connectives (!,&,|,&!,!&,|!,!|). */                           // | || [O.3.1] DOC_CNC ||
#define OMNI_TRIT_ARITH_CONNECTIVE_COUNT OMNI_U_CONST(7)                                                           // ==| || [PIN] GATES=7   ||
/** @brief Exact count of ternary consensus/quorum connectives (CONSENSUS, ANY). */                                  // | || [O.3.1] DOC_QRM ||
#define OMNI_TRIT_ARITH_QUORUM_OP_COUNT OMNI_U_CONST(2)                                                            // ==| || [PIN] QUORUM=2  ||
/** @brief Total T4 logic operator family pinned to data/abi/trit/trit.toml (7 + 2 == 9). */                         // | || [O.3.1] DOC_T4O ||
#define OMNI_TRIT_ARITH_T4_OP_COUNT OMNI_U_CONST(9)                                                                // ==| || [PIN] T4_OPS=9  ||
/** @brief Maximum balanced trit window width accepted by omni_wall_apply_i64 (27 = Word27). */                      // | || [O.3.1] DOC_MXW ||
#define OMNI_TRIT_ARITH_MAX_WINDOW_TRITS OMNI_U_CONST(27)                                                          // ==| || [PIN] WIN=27    ||
/** @brief Mode lane bit 0: strict T4 scalar & SWAR bitplane connectives active (0x01). */                           // | || [O.3.1] DOC_M0  ||
#define OMNI_TRIT_ARITH_MODE_GATES OMNI_U_CONST(0x01)                                                                // | || [PIN] MODE_GT   ||
/** @brief Mode lane bit 1: 1-trit half/full adder, subtractor & mul active (0x02). */                               // | || [O.3.1] DOC_M1  ||
#define OMNI_TRIT_ARITH_MODE_ADD_MUL OMNI_U_CONST(0x02)                                                              // | || [PIN] MODE_ALU  ||
/** @brief Mode lane bit 2: 4-wall overflow enforcement & multi-rung add/sub active (0x04). */                       // | || [O.3.1] DOC_M2  ||
#define OMNI_TRIT_ARITH_MODE_WALLS OMNI_U_CONST(0x04)                                                                // | || [PIN] MODE_WLL  ||
/** @brief Mode lane bit 3: mandatory strict 11=NULL poison propagation lock (0x08). */                              // | || [O.3.1] DOC_M3  ||
#define OMNI_TRIT_ARITH_MODE_NULL_LOCK OMNI_U_CONST(0x08)                                                          // ==| || [PIN] NULL_LCK  ||
/** @brief Full 4-lane Leaf 2 Trit Arith mode mask (0x0F). */                                                        // | || [O.3.1] DOC_MAL ||
#define OMNI_TRIT_ARITH_MODE_ALL OMNI_U_CONST(0x0F)                                                                  // | || [PIN] MODE_0F   ||
/** @brief Total operational lanes governed by OMNI_TRIT_ARITH_MODE_ALL (4). */                                      // | || [O.3.1] DOC_MCT ||
#define OMNI_TRIT_ARITH_MODE_COUNT OMNI_U_CONST(4)                                                                   // | || [PIN] MODES=4   ||
/** @brief Required upstream Floor 0 prelude.h full Twin-Wing active mask (0xFF). */                                 // | || [O.3.1] DOC_UP0 ||
#define OMNI_TRIT_ARITH_UPSTREAM_PRELUDE_MASK OMNI_U_CONST(0xFF)                                                     // | || [PIN] UP_PRE_FF ||
/** @brief Required upstream Floor 2A Leaf 0 sentinels/codes.h baton bit (0x01). */                                  // | || [O.3.1] DOC_UP2 ||
#define OMNI_TRIT_ARITH_UPSTREAM_CODES_BIT OMNI_U_CONST(0x01)                                                        // | || [PIN] UP_CDS_01 ||
/** @brief Required upstream Floor 2C Leaf 0 trit/types.h baton mask (0x01). */                                      // | || [O.3.1] DOC_UPT ||
#define OMNI_TRIT_ARITH_UPSTREAM_TYPES_MASK OMNI_U_CONST(0x01)                                                       // | || [PIN] UP_TYP_01 ||
/** @brief Required upstream Floor 2C Leaf 1 trit/codec.h cumulative mask (0x03). */                                 // | || [O.3.1] DOC_UPC ||
#define OMNI_TRIT_ARITH_UPSTREAM_CODEC_MASK OMNI_U_CONST(0x03)                                                       // | || [PIN] UP_CDC_03 ||
/** @brief Floor 2C Leaf 2 own DAG bit (0x04 = arith.h). */                                                          // | || [O.3.1] DOC_LBT ||
#define OMNI_TRIT_ARITH_LEAF_BIT OMNI_U_CONST(0x04)                                                                  // | || [PIN] LEAF_04   ||
/** @brief Floor 2C Leaf 2 baton bit handed forward to trit.h & registers/ (0x04). */                                // | || [O.3.1] DOC_BTB ||
#define OMNI_TRIT_ARITH_BATON_BIT OMNI_TRIT_ARITH_LEAF_BIT                                                         // ==| || [PIN] BATON_04  ||
/** @brief Cumulative Floor 2C mask through Leaf 2 (types 0x01 | codec 0x02 | arith 0x04 = 0x07). */                 // | || [O.3.1] DOC_CMK ||
#define OMNI_TRIT_ARITH_CUMULATIVE_MASK OMNI_U_CONST(0x07)                                                         // ==| || [PIN] CUMUL_07  ||
/** @brief Uniform 4-macro baton alias matching cumulative mask (0x07). */                                           // | || [O.3.1] DOC_BMK ||
#define OMNI_TRIT_ARITH_BATON_MASK OMNI_TRIT_ARITH_CUMULATIVE_MASK                                                   // | || [PIN] BMASK_07  ||
/** @brief Exact ABI byte size of Leaf 2 omnicode_trit_arith_cfg_t POD (8 B). */                                     // | || [O.3.1] DOC_CFB ||
#define OMNI_TRIT_ARITH_CFG_BYTES OMNI_U_CONST(8)                                                                    // | || [PIN] CFG_8B    ||
/** @brief Exact ABI byte size of Leaf 2 omnicode_trit_arith_flight_card_t POD (20 B). */                            // | || [O.3.1] DOC_FCB ||
#define OMNI_TRIT_ARITH_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                           // | || [PIN] FC_20B    ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors, 3^27 Span & Named Fault/Edge Probes (!__ASSEMBLER__) ]-------------------  | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirroring immutable Floor 2C Leaf 2 axioms for IDE tooling. */                             // | || [O.3.2] DOC_AX  ||
enum omnicode_trit_arith_axioms {                                                                                    // | || [O.3.2] EN_AX   ||
  OMNI_TRIT_ARITH_AXIOM_REV = 5,         /**< Immutable Rev 5 Leaf 2 ABI version pin. */                             // | || [AX] REV=5      ||
  OMNI_TRIT_ARITH_AXIOM_GATES = 7,       /**< Seven strict fail-closed T4 connectives. */                            // | || [AX] GATES=7    ||
  OMNI_TRIT_ARITH_AXIOM_WALLS = 4,       /**< Four explicit overflow wall policies. */                               // | || [AX] WALLS=4    ||
  OMNI_TRIT_ARITH_AXIOM_MAX_TRITS = 27,  /**< Maximum balanced Word27 window width (27). */                          // | || [AX] MAX_T=27   ||
  OMNI_TRIT_ARITH_AXIOM_CFG_BYTES = 8,   /**< Fixed 8-byte Leaf 2 policy POD size. */                                // | || [AX] CFG=8      ||
  OMNI_TRIT_ARITH_AXIOM_FC_BYTES = 20,   /**< Fixed 20-byte Leaf 2 Flight Card size. */                              // | || [AX] FC=20      ||
  OMNI_TRIT_ARITH_AXIOM_BATON = 0x04,    /**< Floor 2C Leaf 2 own baton bit (0x04). */                               // | || [AX] BATON=0X04 ||
  OMNI_TRIT_ARITH_AXIOM_CUMUL = 0x07     /**< Cumulative Floor 2C mask (0x07). */                                    // | || [AX] CUMUL=0X07 ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Exact balanced state span 3^27 (7,625,597,484,987) for full Word27 wall math. */                          // | || [O.3.2] DOC_P27 ||
#define OMNI_TRIT_POW3_27_SPAN 7625597484987LL                                                                       // | || [PIN] POW3_27   ||
/** @brief Balanced single-trit ceiling magnitude (+1) used in full-adder carry split. */                            // | || [O.3.2] DOC_FAL ||
#define OMNI_TRIT_ARITH_FULL_ADD_LIM 1                                                                               // | || [PIN] FA_LIM=1  ||
/** @brief Balanced ternary carry step magnitude (3) subtracted/added on trit carry. */                              // | || [O.3.2] DOC_RST ||
#define OMNI_TRIT_ARITH_RADIX_STEP 3                                                                                 // | || [PIN] FA_STP=3  ||
/** @brief Positive overflow carry trit (+1) emitted by OMNI_WALL_CARRY. */                                          // | || [O.3.2] DOC_CP1 ||
#define OMNI_TRIT_ARITH_CARRY_POS1 1                                                                                 // | || [PIN] CRY_P1    ||
/** @brief Negative underflow borrow trit (-1) emitted by OMNI_WALL_CARRY. */                                        // | || [O.3.2] DOC_CN1 ||
#define OMNI_TRIT_ARITH_CARRY_NEG1 (-1)                                                                              // | || [PIN] CRY_N1    ||
/** @brief Symmetric window half-divisor (2) computing max_abs = (span - 1) / 2. */                                  // | || [O.3.2] DOC_HDV ||
#define OMNI_TRIT_ARITH_HALF_DIVISOR 2LL                                                                             // | || [PIN] HALF_2    ||
/** @brief Exact 2-bit T4 state alphabet size (4: 00=0, 01=+1, 10=-1, 11=NULL). */                                   // | || [O.3.2] DOC_T4C ||
#define OMNI_TRIT_ARITH_T4_STATE_COUNT OMNI_U_CONST(4)                                                               // | || [PIN] T4_CNT=4  ||
/** @brief Void 8-bit poison sentinel (0xFF) tripping NULL:HALT in validation probes. */                             // | || [O.3.2] DOC_V8  ||
#define OMNI_TRIT_ARITH_VOID_U8 ((uint8_t)OMNI_U_CONST(0xFF))                                                        // | || [PIN] VOID_U8   ||
/** @brief Void 32-bit revision poison sentinel (0xFFFFFFFF) tripping NULL:HALT. */                                  // | || [O.3.2] DOC_V32 ||
#define OMNI_TRIT_ARITH_VOID_REV32 ((uint32_t)0xFFFFFFFFUL)                                                          // | || [PIN] VOID_U32  ||
/** @brief Stale Rev 4 version probe verifying -1:ROLLBACK on revision skew. */                                      // | || [O.3.2] DOC_ST4 ||
#define OMNI_TRIT_ARITH_STALE_REV4 ((uint32_t)OMNI_U_CONST(4))                                                       // | || [PIN] STALE_R4  ||
/** @brief Disarmed NULL_LOCK mode mask (0x07) proving fail-closed -2:HALT. */                                       // | || [O.3.2] DOC_BNL ||
#define OMNI_TRIT_ARITH_POISON_NO_NULL_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                            // | || [PIN] NO_NL_07  ||
/** @brief Out-of-ceiling mode mask (0x1F) proving -1:ROLLBACK on high bits. */                                      // | || [O.3.2] DOC_BMH ||
#define OMNI_TRIT_ARITH_POISON_HIGH_MODE ((uint8_t)OMNI_U_CONST(0x1F))                                               // | || [PIN] HI_MD_1F  ||
/** @brief Narrowed valid mode mask (0x0B = GATES|ADD_MUL|NULL_LOCK) -> 0:AWAIT. */                                  // | || [O.3.2] DOC_NRW ||
#define OMNI_TRIT_ARITH_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                  // | || [PIN] NRW_0B    ||
/** @brief Invalid boolean flag probe (2) proving -1:ROLLBACK on non-binary flags. */                                // | || [O.3.2] DOC_BFL ||
#define OMNI_TRIT_ARITH_BAD_BOOL_FLAG ((uint8_t)OMNI_U_CONST(2))                                                     // | || [PIN] BAD_BL2   ||
/** @brief Invalid wall policy probe (4 >= OMNI_TRIT_WALL_POLICY_COUNT) -> ERR_PARITY. */                            // | || [O.3.2] DOC_BWL ||
#define OMNI_TRIT_ARITH_BAD_WALL_POLICY ((uint8_t)OMNI_U_CONST(4))                                                   // | || [PIN] BAD_WL4   ||
/** @brief Mismatched wall_policy_pin probe (3 != 4) proving -1:ROLLBACK. */                                         // | || [O.3.2] DOC_BWP ||
#define OMNI_TRIT_ARITH_BAD_WALL_PIN ((uint8_t)OMNI_U_CONST(3))                                                      // | || [PIN] BAD_WP3   ||
/** @brief Out-of-range trit window probe (28 > 27) proving ERR_OVERFLOW. */                                         // | || [O.3.2] DOC_BWH ||
#define OMNI_TRIT_ARITH_BAD_WINDOW_HI ((uint8_t)OMNI_U_CONST(28))                                                    // | || [PIN] BAD_W28   ||
/** @brief Canary sentinel tag (0xA4174C0DUL) proving zero mutation on faulted sinks. */                             // | || [O.3.2] DOC_CNY ||
#define OMNI_TRIT_ARITH_CANARY_TAG ((uint32_t)0xA4174C0DUL)                                                          // | || [PIN] CANARY    ||
/** @brief Sample Tribble3 overflow probe (+14 > +13) for Trap/Hold/Wrap/Carry audits. */                            // | || [O.3.2] DOC_P14 ||
#define OMNI_TRIT_ARITH_PROBE_TRIB_OVF 14LL                                                                          // | || [PIN] OVF_14    ||
/** @brief Sample DualRail8 positive summand (2000) for wrap/carry boundary tests. */                                // | || [O.3.2] DOC_D8A ||
#define OMNI_TRIT_ARITH_PROBE_DR8_HI 2000                                                                            // | || [PIN] DR8_2000  ||
/** @brief Sample DualRail8 second summand (1500; 2000+1500=3500 > 3280 -> -3061). */                                // | || [O.3.2] DOC_D8B ||
#define OMNI_TRIT_ARITH_PROBE_DR8_ADD 1500                                                                           // | || [PIN] DR8_1500  ||
/** @brief Expected wrapped DualRail8 result (-3061 = 3500 - 3^8) on positive overflow. */                           // | || [O.3.2] DOC_D8W ||
#define OMNI_TRIT_ARITH_PROBE_DR8_WRAP (-3061)                                                                       // | || [PIN] DR8_N3061 ||
/** @brief Sample Word27 carry step (+100) for full 27-trit carry/sub verification. */                               // | || [O.3.2] DOC_W2S ||
#define OMNI_TRIT_ARITH_PROBE_W27_STEP 100LL                                                                         // | || [PIN] W27_100   ||
/** @brief Sample DualRail16 step (+1000) for 16-trit bounded carry verification. */                                 // | || [O.3.2] DOC_16S ||
#define OMNI_TRIT_ARITH_PROBE_DR16_STEP 1000L                                                                        // | || [PIN] DR16_1000 ||
/** @brief Exact signed 64-bit ceiling (INT64_MAX) proving UB-free centered modulo wrap. */                          // | || [O.3.2] DOC_IMX ||
#define OMNI_TRIT_ARITH_PROBE_I64_MAX 9223372036854775807LL                                                          // | || [PIN] I64_MAX   ||
/** @brief Exact signed 64-bit floor (INT64_MIN) proving UB-free centered modulo wrap. */                            // | || [O.3.2] DOC_IMN ||
#define OMNI_TRIT_ARITH_PROBE_I64_MIN (-9223372036854775807LL - 1LL)                                                 // | || [PIN] I64_MIN   ||
/** @brief Exact 27-bit lane mask (0x07FFFFFFU) keeping Word27 pad lanes [31:27] zero on shl. */                     // | || [O.3.2] DOC_WLM ||
#define OMNI_WORD27_LANE_MASK ((uint32_t)0x07FFFFFFUL)                                                               // | || [PIN] W27_MSK   ||
/** @brief Limb shift width (14 bits) for UB-free 3-chunk Word27 modular multiplication. */                          // | || [O.3.2] DOC_MCB ||
#define OMNI_TRIT_ARITH_MUL_CHUNK_BITS OMNI_U_CONST(14)                                                              // | || [PIN] MUL_B14   ||
/** @brief High limb shift width (28 bits = 2*14) for UB-free Word27 modular multiply. */                            // | || [O.3.2] DOC_MCH ||
#define OMNI_TRIT_ARITH_MUL_HI_SHIFT OMNI_U_CONST(28)                                                                // | || [PIN] MUL_B28   ||
/** @brief 14-bit limb mask (0x3FFFULL) for portable C99 128-bit mod-3^27 reduction. */                              // | || [O.3.2] DOC_MCM ||
#define OMNI_TRIT_ARITH_MUL_CHUNK_MASK 0x3FFFULL                                                                     // | || [PIN] MUL_M14   ||
/** @brief Sample DualRail16 multiplier factor (5000: 5000*5000 = 25M > 21.5M) for mul tests. */                     // | || [O.3.2] DOC_M16 ||
#define OMNI_TRIT_ARITH_PROBE_DR16_FAC 5000L                                                                         // | || [PIN] D16_F5000 ||
/** @brief Sample shift count (2 trits) verifying Tryte5/DualRail16/Word27 shift symmetry. */                        // | || [O.3.2] DOC_SH2 ||
#define OMNI_TRIT_ARITH_PROBE_SHIFT2 ((uint8_t)OMNI_U_CONST(2))                                                      // | || [PIN] SHF_2     ||
/** @brief Sample Tryte5 input (+4 -> biased 125) whose shl(2) yields +36 cleanly. */                                // | || [O.3.2] DOC_T54 ||
#define OMNI_TRIT_ARITH_PROBE_T5_VAL4 ((int16_t)4)                                                                   // | || [PIN] T5_V4     ||
/** @brief Expected Tryte5 shl(2) product (+36 = 4 * 3^2) verifying shift-left parity. */                            // | || [O.3.2] DOC_T36 ||
#define OMNI_TRIT_ARITH_PROBE_T5_SHL36 ((int16_t)36)                                                                 // | || [PIN] T5_S36    ||
/** @brief Exact modular square max*max mod 3^27 == +1,906,399,371,247 ((3^27 + 1) / 4). */                          // | || [O.3.2] DOC_MSQ ||
#define OMNI_TRIT_ARITH_PROBE_W27_MAXSQ 1906399371247LL                                                              // | || [PIN] W27_MSQ   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Trit Arith Policy Clamps & 8B/20B Twin-Rail PODs | Z=0 FALLBACK ]-------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 3 Leaf 2 valves & defines 8B/20B Twin-Rail Trit Arith PODs.     | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps default wall & strict NULL poison tunable inside O.3 walls with 100% C/Rust arith ABI parity. | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps mode/wall/poison; O.4.3 emits Twin-Rail enums & 8B/20B PODs.      | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 2 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_TRIT_ARITH_HAS_GEN_CONFIG 1                                                                             // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_TRIT_ARITH_HAS_GEN_CONFIG                                                                               // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_TRIT_ARITH_HAS_GEN_CONFIG 0                                                                             // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 2C Leaf 2 O.4.1 intake seam. */                             // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_TRIT_ARITH_HAS_GEN_CONFIG                                                   // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if (OMNI_TRIT_ARITH_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                        // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_TRIT_ARITH_CFG_INJECTED 1                                                                               // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_TRIT_ARITH_DEF_MODE_MASK) || defined(OMNI_TRIT_ARITH_DEFAULT_WALL)                                // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or DEFAULT_WALL override set. */                         // | || [O.4.1] DOC_IN2 ||
#define OMNI_TRIT_ARITH_CFG_INJECTED 1                                                                               // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_TRIT_ARITH_STRICT_NULL_POISON)                                                                    // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D STRICT_NULL_POISON override was applied. */                            // | || [O.4.1] DOC_IN3 ||
#define OMNI_TRIT_ARITH_CFG_INJECTED 1                                                                               // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 trit arith fallback defaults apply. */                 // | || [O.4.1] DOC_IN0 ||
#define OMNI_TRIT_ARITH_CFG_INJECTED 0                                                                               // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Trit Arith Policy Valves & Immutable O.3 Axiom Clamps ]-------------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_TRIT_ARITH_DEF_MODE_MASK                                                                                // | || [O.4.2] IF_MOD  ||
/** @brief Quarantined default Leaf 2 mode mask (default 0x0F; bit 3 NULL_LOCK mandatory). */                        // | || [O.4.2] DOC_MOD ||
#define OMNI_TRIT_ARITH_DEF_MODE_MASK OMNI_TRIT_ARITH_MODE_ALL                                                       // | || [DFLT] MOD=0X0F ||
#endif /* OMNI_TRIT_ARITH_DEF_MODE_MASK */                                                                           // | || [O.4.2] END_MOD ||
#ifndef OMNI_TRIT_ARITH_DEFAULT_WALL                                                                                 // | || [O.4.2] IF_WAL  ||
/** @brief Default arithmetic overflow wall valve (0=TRAP, 1=HOLD, 2=WRAP, 3=CARRY). */                              // | || [O.4.2] DOC_WAL ||
#define OMNI_TRIT_ARITH_DEFAULT_WALL OMNI_U_CONST(0)                                                                 // | || [DFLT] WALL=0   ||
#endif /* OMNI_TRIT_ARITH_DEFAULT_WALL */                                                                            // | || [O.4.2] END_WAL ||
#ifndef OMNI_TRIT_ARITH_STRICT_NULL_POISON                                                                           // | || [O.4.2] IF_SNP  ||
/** @brief Strict fail-closed 11=NULL poison enforcement valve (default 1, clamped [0..1]). */                       // | || [O.4.2] DOC_SNP ||
#define OMNI_TRIT_ARITH_STRICT_NULL_POISON OMNI_U_CONST(1)                                                           // | || [DFLT] SNP=1    ||
#endif /* OMNI_TRIT_ARITH_STRICT_NULL_POISON */                                                                      // | || [O.4.2] END_SNP ||
#if (((OMNI_TRIT_ARITH_DEF_MODE_MASK) & OMNI_TRIT_ARITH_MODE_NULL_LOCK) == OMNI_U_CONST(0))                          // | || [O.4.2] CLM_NL  ||
#error "O.4 OMNI_TRIT_ARITH_DEF_MODE_MASK must keep bit 3 (0x08 NULL_LOCK) armed"                                    // | || [O.4.2] ERR_NL  ||
#endif                                                                                                               // | || [O.4.2] END_CNL ||
#if ((OMNI_TRIT_ARITH_DEF_MODE_MASK) > OMNI_TRIT_ARITH_MODE_ALL)                                                     // | || [O.4.2] CLM_MMX ||
#error "O.4 OMNI_TRIT_ARITH_DEF_MODE_MASK exceeded O.3 4-bit ceiling (0x0F)"                                         // | || [O.4.2] ERR_MMX ||
#endif                                                                                                               // | || [O.4.2] END_CMX ||
#if ((OMNI_TRIT_ARITH_DEFAULT_WALL) >= OMNI_TRIT_WALL_POLICY_COUNT)                                                  // | || [O.4.2] CLM_WAL ||
#error "O.4 OMNI_TRIT_ARITH_DEFAULT_WALL must lie in [0..3] (Trap/Hold/Wrap/Carry)"                                  // | || [O.4.2] ERR_WAL ||
#endif                                                                                                               // | || [O.4.2] END_CWL ||
#if ((OMNI_TRIT_ARITH_STRICT_NULL_POISON) > OMNI_U_CONST(1))                                                         // | || [O.4.2] CLM_SNP ||
#error "O.4 OMNI_TRIT_ARITH_STRICT_NULL_POISON must lie in [0..1]"                                                   // | || [O.4.2] ERR_SNP ||
#endif                                                                                                               // | || [O.4.2] END_CSN ||
// || | ---[ O.4.3: Twin-Rail Arith Enums & 8B/20B Flight Card POD Ontology (!__ASSEMBLER__) ]------------------------- | || [O.4.3] ONTOLOGY||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Orthogonal 2-bit provenance bitmask (FALLBACK=0, CONFIG=1, DATA=2, CONFIG_DATA=3). */                     // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_trit_arith_source {                                                                            // | || [O.4.3] SRC_ENM ||
  OMNI_TRIT_ARITH_SRC_FALLBACK = 0,    /**< Pure O.4.2 survival fallback (0:AWAIT). */                               // | || [O.4.3] SRC_FLB ||
  OMNI_TRIT_ARITH_SRC_CONFIG = 1,      /**< Config bit: header/-D or config/ (0:AWAIT). */                           // | || [O.4.3] SRC_CFG ||
  OMNI_TRIT_ARITH_SRC_DATA = 2,        /**< Data bit: caller or data/abi/ payload. */                                // | || [O.4.3] SRC_DAT ||
  OMNI_TRIT_ARITH_SRC_CONFIG_DATA = 3  /**< Combined CONFIG|DATA overlay (0:AWAIT). */                               // | || [O.4.3] SRC_CFD ||
} omnicode_trit_arith_source_t;                                                                                      // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI control status for Leaf 2 Trit Arith resolution & gates (+1/0/-1/-2). */                   // | || [O.4.3] DOC_T4S ||
typedef enum omnicode_trit_arith_status {                                                                            // | || [O.4.3] ST_ENUM ||
  OMNI_TRIT_ARITH_PROCEED = 1,   /**< Nominal +1:PROCEED: 0x0F mode, NULL poison & 4 walls. */                       // | || [+1] PROCEED    ||
  OMNI_TRIT_ARITH_AWAIT = 0,     /**< Balanced 0:AWAIT: fallback, narrowed mode or non-TRAP wall. */                 // | || [0] AWAIT       ||
  OMNI_TRIT_ARITH_ROLLBACK = -1, /**< Reject -1:ROLLBACK: stale rev, corridor, wall or null sink. */                 // | || [-1] ROLLBACK   ||
  OMNI_TRIT_ARITH_HALT = -2      /**< Fail-closed NULL:HALT (-2): NULL_LOCK off, void or 0xF3. */                    // | || [NULL] HALT     ||
} omnicode_trit_arith_status_t;                                                                                      // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                           // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_trit_arith_cpi_signal {                                                                        // | || [O.4.3] CPI_ENM ||
  OMNI_TRIT_ARITH_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed Leaf 1 (0x03) ground & 4-wall ALU. */                  // | || [+1] CPI_CLEAR  ||
  OMNI_TRIT_ARITH_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on injected override or narrow. */                    // | || [0] CPI_CATCH   ||
  OMNI_TRIT_ARITH_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary signal on corridor/wall drift. */                  // | || [-1] CPI_THROW  ||
  OMNI_TRIT_ARITH_CPI_TRIP = -2   /**< NULL:TRIP (-2): Mandatory breaker on void or lock off. */                     // | || [NULL] CPI_TRIP ||
} omnicode_trit_arith_cpi_signal_t;                                                                                  // | || [O.4.3] CPI_END ||
/** @brief Stack-only 8B POD Leaf 2 Trit Arith policy card (4B align, 0 pad, #[repr(C)] ABI). */                     // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_trit_arith_cfg {                                                                             // | || [O.4.3] CFG_STR ||
  uint32_t version_tag;       /**< Interface rev matching ARITH_INTERFACE_REV (bytes 0..3). */                       // | || [POD] VERSION   ||
  uint8_t mode_mask;          /**< Active Leaf 2 mode mask in [0x08..0x0F] (byte 4). */                              // | || [POD] MODE_MSK  ||
  uint8_t default_wall;       /**< Default overflow wall policy in [0..3] (byte 5). */                               // | || [POD] DEF_WALL  ||
  uint8_t strict_null_poison; /**< Strict fail-closed NULL poison valve [0..1] (byte 6). */                          // | || [POD] NULL_PSN  ||
  uint8_t wall_policy_pin;    /**< Exact wall policy count pin == 4 (byte 7). */                                     // | || [POD] WALL_PIN  ||
} omnicode_trit_arith_cfg_t;                                                                                       // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 2 arith pins, T4 & 0x07 baton. */                            // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_trit_arith_flight_card {                                                                     // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev;    /**< Interface rev matching OMNI_TRIT_ARITH_INTERFACE_REV (0..3). */                    // | || [FC] INTF_REV   ||
  uint16_t max_window_trits; /**< Maximum balanced window width == 27 (bytes 4..5). */                               // | || [FC] MAX_W27    ||
  uint8_t connectives;       /**< Strict fail-closed T4 connective count == 7 (byte 6). */                           // | || [FC] GATES_7    ||
  uint8_t mode_mask;         /**< Resolved Leaf 2 mode mask in [0x08..0x0F] (byte 7). */                             // | || [FC] MODE_MSK   ||
  uint8_t default_wall;      /**< Resolved default overflow wall policy in [0..3] (byte 8). */                       // | || [FC] DEF_WALL   ||
  uint8_t upstream_mask;     /**< Active upstream Floor 2C Leaf 1 baton 0x03 (byte 9). */                            // | || [FC] UP_MASK    ||
  uint8_t source;            /**< Provenance omnicode_trit_arith_source_t (0..3, byte 10). */                        // | || [FC] SOURCE     ||
  uint8_t commit_ok;         /**< Closing commit latch (1=pass_on/rest, 0=locked, byte 11). */                       // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;        /**< Block 4 A.1 static/geometry caliber verdict (byte 12). */                          // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;      /**< Block 4 A.2 fault-inversion & sink-guard verdict (byte 13). */                     // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;         /**< Block 4 A.3 live 4-Signal Quad triad_gate verdict (byte 14). */                    // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;        /**< Block 4 A.4 SWAR/De Morgan/INT64 wall emergence (byte 15). */                      // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;          /**< Macro CPI- perceptual ground clarity (+1/0/-1/-2, byte 16). */                     // | || [FC] MACRO_CPI  ||
  int8_t micro_si;           /**< Micro -SI execution control state (+1/0/-1/-2, byte 17). */                        // | || [FC] MICRO_SI   ||
  int8_t final_t4;           /**< Twin-rail composite gate meet(macro_cpi, micro_si) (byte 18). */                   // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;        /**< Cumulative Floor 2C baton (0x07 if commit_ok, else 0, byte 19). */                 // | || [FC] BATON_MSK  ||
} omnicode_trit_arith_flight_card_t;                                                                               // ==| || [FC] END_FC     ||
/** @brief Internal short alias for Rev 5 axiom inside single-line default POD initializer. */                       // | || [O.4.3] DOC_SR1 ||
#define OMNI_TA_R OMNI_TRIT_ARITH_AXIOM_REV                                                                          // | || [O.4.3] SH_REV  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_TRIT_ARITH_DEF_MODE_MASK. */                                    // | || [O.4.3] DOC_SR2 ||
#define OMNI_TA_M ((uint8_t)OMNI_TRIT_ARITH_DEF_MODE_MASK)                                                           // | || [O.4.3] SH_MOD  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_TRIT_ARITH_DEFAULT_WALL. */                                     // | || [O.4.3] DOC_SR3 ||
#define OMNI_TA_W ((uint8_t)OMNI_TRIT_ARITH_DEFAULT_WALL)                                                            // | || [O.4.3] SH_WAL  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_TRIT_ARITH_STRICT_NULL_POISON. */                               // | || [O.4.3] DOC_SR4 ||
#define OMNI_TA_N ((uint8_t)OMNI_TRIT_ARITH_STRICT_NULL_POISON)                                                      // | || [O.4.3] SH_SNP  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_TRIT_WALL_POLICY_COUNT (4). */                                  // | || [O.4.3] DOC_SR5 ||
#define OMNI_TA_P ((uint8_t)OMNI_TRIT_WALL_POLICY_COUNT)                                                             // | || [O.4.3] SH_WPN  ||
/** @brief Compiled active POD initializer built from O.3 rev & O.4 trit arith policy valves. */                     // | || [O.4.3] DOC_INI ||
#define OMNI_TRIT_ARITH_DEFAULT_CFG {OMNI_TA_R, OMNI_TA_M, OMNI_TA_W, OMNI_TA_N, OMNI_TA_P}                          // | || [O.4.3] DFLT_CF ||
/** @brief Internal baseline u8 aliases for un-overridden survival fallback policy card. */                          // | || [O.4.3] DOC_FB  ||
#define OMNI_TA_FM ((uint8_t)OMNI_TRIT_ARITH_MODE_ALL)                                                               // | || [O.4.3] FB_MOD  ||
#define OMNI_TA_FW ((uint8_t)OMNI_WALL_TRAP)                                                                         // | || [O.4.3] FB_WAL  ||
#define OMNI_TA_FN ((uint8_t)OMNI_U_CONST(1))                                                                        // | || [O.4.3] FB_SNP  ||
/** @brief Pure baseline survival fallback POD initializer pinned directly to O.3 ideal rails. */                    // | || [O.4.3] DOC_FBC ||
#define OMNI_TRIT_ARITH_FALLBACK_CFG {OMNI_TA_R, OMNI_TA_FM, OMNI_TA_FW, OMNI_TA_FN, OMNI_TA_P}                      // | || [O.4.3] FLBK_CF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Confirms every ternary logic gate, adder, and overflow wall treats NULL as poison and  : || [O.5] HUMAN     ||
// ||   :   enforces explicit boundary rules (Trap, Hold, Wrap, or Carry) without silent truncation or heap memory.     : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Completes Static Hemisphere X for Floor 2C Leaf 2 over prelude (0xFF),  : || [O.5] ENGINE    ||
// ||   :   codes (0x01), types (0x01) & codec (0x03): 3^27 span, clamped valves & 8B/20B Twin-Rail Flight Cards.       : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : 7 T4 gates, 3^27 span, 4 wall policies & 3 clamped valves verified; yielding across OPENING --> BODY.         : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | T4 Gates, SWAR, ALU, 4 Walls & Policy     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] T4+SWAR | [B.2] 1-Trit ALU | [B.3] 4 Walls+Multi-Rung | [B.4] Policy | [B.5] WHY    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart & Operational Leaf 2 Cogs (B.0 -> B.1..B.5 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-+ || [B.0] ORG_CHART ||
// || | - [B.1] [Square]   T4 Logic & SWAR      : 7 strict connectives (!,&,|,&!,!&,|!,!|) + 8/32/64-trit O(1) SWAR.    | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> 1-Trit Balanced ALU  : omni_t4_{full_add,half_add,sub,mul} propagating 11=NULL strictly.     | || [B.0] COG_2     ||
// || | - [B.3] {Circle}   4-Wall Bounded Math  : UB-free omni_wall_apply_i64 + DualRail{2,4,8,16} & Word27 add/sub.    | || [B.0] COG_3     ||
// || | - [B.4] {Circle}   Policy & Lattice     : t4_meet, validate_cfg, Null-Sink resolve_cfg & protocol_status().     | || [B.0] COG_4     ||
// || | - [B.5] {Circle}   Dual WHY & Contract  : Z=-1 stewardship summary & 6-key @body_contract (subsystems=4).       | || [B.0] COG_5     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Strict T4 Fail-Closed Connectives & O(1) SWAR Parallel Bitplane Gates | Z=0 COGS ]------------+ || [B.1] T4_LOGIC  ||
// || | DOC: WHAT - Implements all 7 scalar T4 connectives plus 5-instruction O(1) SWAR DualRail8/DualRail64 gates.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees strict 11=NULL poison propagation while proving ternary word logic runs fast on binary.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 defines scalar connectives; B.1.2 evaluates parallel (pos,neg) bitplanes in O(1) bitwise ops. | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Seven Strict Fail-Closed 1-Trit T4 Connectives (!, &, |, &!, !&, |!, !|) ]------------------------- | || [B.1.1] SCALAR  ||
/** @brief Strict T4 NEGATE (`!`): swaps `+1<->-1`, preserves `0` and `11=NULL`. */                                  // | || [B.1.1] DOC_NEG ||
OMNI_NODISCARD static inline enum omnicode_t4_trit omni_t4_negate(uint8_t a) OMNI_NOEXCEPT {                         // | || [B.1.1] FN_NEG  ||
  return omni_t4_flip_rail((uint8_t)omni_t4_clamp(a));                                                             // ==| || [B.1.1] NEG_RET ||
}                                                                                                                    // | || [B.1.1] END_NEG ||
/** @brief Strict T4 WITH (`&`): `min(a,b)`, poisoning strictly on `11=NULL`. */                                     // | || [B.1.1] DOC_WTH ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [B.1.1] RET_WTH ||
omni_t4_with(uint8_t a, uint8_t b) OMNI_NOEXCEPT {                                                                   // | || [B.1.1] FN_WTH  ||
  bool ok_a = false;                                                                                                 // | || [B.1.1] WTH_OA  ||
  bool ok_b = false;                                                                                                 // | || [B.1.1] WTH_OB  ||
  const int va = (int)omni_t4_to_i8(a, &ok_a);                                                                       // | || [B.1.1] WTH_VA  ||
  const int vb = (int)omni_t4_to_i8(b, &ok_b);                                                                       // | || [B.1.1] WTH_VB  ||
  if (!ok_a || !ok_b) { return OMNI_T4_NULL; }                                                                       // | || [B.1.1] WTH_NUL ||
  return omni_t4_from_i8((va < vb) ? va : vb);                                                                     // ==| || [B.1.1] WTH_MIN ||
}                                                                                                                    // | || [B.1.1] END_WTH ||
/** @brief Strict T4 OR (`|`): `max(a,b)`, poisoning strictly on `11=NULL`. */                                       // | || [B.1.1] DOC_OR  ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [B.1.1] RET_OR  ||
omni_t4_or(uint8_t a, uint8_t b) OMNI_NOEXCEPT {                                                                     // | || [B.1.1] FN_OR   ||
  bool ok_a = false;                                                                                                 // | || [B.1.1] OR_OA   ||
  bool ok_b = false;                                                                                                 // | || [B.1.1] OR_OB   ||
  const int va = (int)omni_t4_to_i8(a, &ok_a);                                                                       // | || [B.1.1] OR_VA   ||
  const int vb = (int)omni_t4_to_i8(b, &ok_b);                                                                       // | || [B.1.1] OR_VB   ||
  if (!ok_a || !ok_b) { return OMNI_T4_NULL; }                                                                       // | || [B.1.1] OR_NUL  ||
  return omni_t4_from_i8((va > vb) ? va : vb);                                                                     // ==| || [B.1.1] OR_MAX  ||
}                                                                                                                    // | || [B.1.1] END_OR  ||
/** @brief Strict T4 WITHOUT (`&!`): `a & (!b)`, poisoning strictly on `11=NULL`. */                                 // | || [B.1.1] DOC_WTO ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [B.1.1] RET_WTO ||
omni_t4_without(uint8_t a, uint8_t b) OMNI_NOEXCEPT {                                                                // | || [B.1.1] FN_WTO  ||
  return omni_t4_with(a, (uint8_t)omni_t4_negate(b));                                                              // ==| || [B.1.1] WTO_RET ||
}                                                                                                                    // | || [B.1.1] END_WTO ||
/** @brief Strict T4 NOT_BOTH (`!&`): `!(a & b)`, poisoning strictly on `11=NULL`. */                                // | || [B.1.1] DOC_NB  ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [B.1.1] RET_NB  ||
omni_t4_not_both(uint8_t a, uint8_t b) OMNI_NOEXCEPT {                                                               // | || [B.1.1] FN_NB   ||
  return omni_t4_negate((uint8_t)omni_t4_with(a, b));                                                              // ==| || [B.1.1] NB_RET  ||
}                                                                                                                    // | || [B.1.1] END_NB  ||
/** @brief Strict T4 EITHER (`|!`): balanced opposition XOR `(a | b) & !(a & b)`. */                                 // | || [B.1.1] DOC_EIT ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [B.1.1] RET_EIT ||
omni_t4_either(uint8_t a, uint8_t b) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_EIT  ||
  return omni_t4_with((uint8_t)omni_t4_or(a, b), (uint8_t)omni_t4_not_both(a, b));                                 // ==| || [B.1.1] EIT_RET ||
}                                                                                                                    // | || [B.1.1] END_EIT ||
/** @brief Strict T4 NEITHER (`!|`): `!(a | b)`, poisoning strictly on `11=NULL`. */                                 // | || [B.1.1] DOC_NEI ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [B.1.1] RET_NEI ||
omni_t4_neither(uint8_t a, uint8_t b) OMNI_NOEXCEPT {                                                                // | || [B.1.1] FN_NEI  ||
  return omni_t4_negate((uint8_t)omni_t4_or(a, b));                                                                // ==| || [B.1.1] NEI_RET ||
}                                                                                                                    // | || [B.1.1] END_NEI ||
/** @brief Strict T4 CONSENSUS: +1 if both +1, -1 if both -1, NULL on NULL, else 0. */                               // | || [B.1.1] DOC_CNS ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [B.1.1] RET_CNS ||
omni_t4_consensus(uint8_t a, uint8_t b) OMNI_NOEXCEPT {                                                              // | || [B.1.1] FN_CNS  ||
  bool ok_a = false;                                                                                                 // | || [B.1.1] CNS_OA  ||
  bool ok_b = false;                                                                                                 // | || [B.1.1] CNS_OB  ||
  const int va = (int)omni_t4_to_i8(a, &ok_a);                                                                       // | || [B.1.1] CNS_VA  ||
  const int vb = (int)omni_t4_to_i8(b, &ok_b);                                                                       // | || [B.1.1] CNS_VB  ||
  if (!ok_a || !ok_b) { return OMNI_T4_NULL; }                                                                       // | || [B.1.1] CNS_NUL ||
  if (va == vb) { return omni_t4_from_i8(va); }                                                                      // | || [B.1.1] CNS_EQ  ||
  return OMNI_T4_ZERO;                                                                                             // ==| || [B.1.1] CNS_RET ||
}                                                                                                                    // | || [B.1.1] END_CNS ||
/** @brief Strict T4 ACCEPT: returns a if a != 0, else b; poisons strictly on 11=NULL. */                            // | || [B.1.1] DOC_ACC ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [B.1.1] RET_ACC ||
omni_t4_accept(uint8_t a, uint8_t b) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_ACC  ||
  bool ok_a = false;                                                                                                 // | || [B.1.1] ACC_OA  ||
  bool ok_b = false;                                                                                                 // | || [B.1.1] ACC_OB  ||
  const int va = (int)omni_t4_to_i8(a, &ok_a);                                                                       // | || [B.1.1] ACC_VA  ||
  const int vb = (int)omni_t4_to_i8(b, &ok_b);                                                                       // | || [B.1.1] ACC_VB  ||
  if (!ok_a || !ok_b) { return OMNI_T4_NULL; }                                                                       // | || [B.1.1] ACC_NUL ||
  return omni_t4_from_i8((va != 0) ? va : vb);                                                                     // ==| || [B.1.1] ACC_RET ||
}                                                                                                                    // | || [B.1.1] END_ACC ||
// || | ---[ B.1.2: O(1) SWAR Parallel Strict T4 Bitplane Gates (DualRail8, DualRail32 & DualRail64) ]----------------  | || [B.1.2] SWAR    ||
/** @brief O(1) parallel strict T4 WITH (`min`) across 8 dual-rail lanes (lane NULL poison). */                      // | || [B.1.2] DOC_8W  ||
OMNI_NODISCARD static inline omnicode_dual_rail8_t                                                                   // | || [B.1.2] RET_8W  ||
omni_dual_rail8_with(omnicode_dual_rail8_t a, omnicode_dual_rail8_t b) OMNI_NOEXCEPT {                               // | || [B.1.2] FN_8W   ||
  const uint8_t nm = (uint8_t)((a.pos & a.neg) | (b.pos & b.neg));                                                   // | || [B.1.2] W8_NM   ||
  const uint8_t op = (uint8_t)((a.pos & b.pos) | nm);                                                                // | || [B.1.2] W8_OP   ||
  const uint8_t on = (uint8_t)((a.neg | b.neg) | nm);                                                                // | || [B.1.2] W8_ON   ||
  return omni_dual_rail8_make(op, on);                                                                             // ==| || [B.1.2] W8_RET  ||
}                                                                                                                    // | || [B.1.2] END_8W  ||
/** @brief O(1) parallel strict T4 OR (`max`) across 8 dual-rail lanes (lane NULL poison). */                        // | || [B.1.2] DOC_8O  ||
OMNI_NODISCARD static inline omnicode_dual_rail8_t                                                                   // | || [B.1.2] RET_8O  ||
omni_dual_rail8_or(omnicode_dual_rail8_t a, omnicode_dual_rail8_t b) OMNI_NOEXCEPT {                                 // | || [B.1.2] FN_8O   ||
  const uint8_t nm = (uint8_t)((a.pos & a.neg) | (b.pos & b.neg));                                                   // | || [B.1.2] O8_NM   ||
  const uint8_t op = (uint8_t)((a.pos | b.pos) | nm);                                                                // | || [B.1.2] O8_OP   ||
  const uint8_t on = (uint8_t)((a.neg & b.neg) | nm);                                                                // | || [B.1.2] O8_ON   ||
  return omni_dual_rail8_make(op, on);                                                                             // ==| || [B.1.2] O8_RET  ||
}                                                                                                                    // | || [B.1.2] END_8O  ||
/** @brief O(1) parallel strict T4 CONSENSUS across 8 dual-rail lanes (lane NULL poison). */                         // | || [B.1.2] DOC_8C  ||
OMNI_NODISCARD static inline omnicode_dual_rail8_t                                                                   // | || [B.1.2] RET_8C  ||
omni_dual_rail8_consensus(omnicode_dual_rail8_t a, omnicode_dual_rail8_t b) OMNI_NOEXCEPT {                          // | || [B.1.2] FN_8C   ||
  const uint8_t nm = (uint8_t)((a.pos & a.neg) | (b.pos & b.neg));                                                   // | || [B.1.2] C8_NM   ||
  const uint8_t op = (uint8_t)((a.pos & b.pos) | nm);                                                                // | || [B.1.2] C8_OP   ||
  const uint8_t on = (uint8_t)((a.neg & b.neg) | nm);                                                                // | || [B.1.2] C8_ON   ||
  return omni_dual_rail8_make(op, on);                                                                             // ==| || [B.1.2] C8_RET  ||
}                                                                                                                    // | || [B.1.2] END_8C  ||
/** @brief O(1) parallel strict T4 ACCEPT across 8 dual-rail lanes (lane NULL poison). */                            // | || [B.1.2] DOC_8A  ||
OMNI_NODISCARD static inline omnicode_dual_rail8_t                                                                   // | || [B.1.2] RET_8A  ||
omni_dual_rail8_accept(omnicode_dual_rail8_t a, omnicode_dual_rail8_t b) OMNI_NOEXCEPT {                             // | || [B.1.2] FN_8A   ||
  const uint8_t nm = (uint8_t)((a.pos & a.neg) | (b.pos & b.neg));                                                   // | || [B.1.2] A8_NM   ||
  const uint8_t az = (uint8_t)(~(uint8_t)(a.pos | a.neg));                                                           // | || [B.1.2] A8_AZ   ||
  const uint8_t op = (uint8_t)(a.pos | (uint8_t)(az & b.pos) | nm);                                                  // | || [B.1.2] A8_OP   ||
  const uint8_t on = (uint8_t)(a.neg | (uint8_t)(az & b.neg) | nm);                                                  // | || [B.1.2] A8_ON   ||
  return omni_dual_rail8_make(op, on);                                                                             // ==| || [B.1.2] A8_RET  ||
}                                                                                                                    // | || [B.1.2] END_8A  ||
/** @brief O(1) SWAR strict T4 WITH (`min`) across 32 dual-rail lanes (64-bit word). */                              // | || [B.1.2] DOC_32W ||
OMNI_NODISCARD static inline omnicode_dual_rail32_t                                                                  // | || [B.1.2] RET_32W ||
omni_dual_rail32_with(omnicode_dual_rail32_t a, omnicode_dual_rail32_t b) OMNI_NOEXCEPT {                            // | || [B.1.2] FN_32W  ||
  const uint32_t nm = (a.pos & a.neg) | (b.pos & b.neg);                                                             // | || [B.1.2] W32_NM  ||
  return omni_dual_rail32_make((a.pos & b.pos) | nm, (a.neg | b.neg) | nm);                                        // ==| || [B.1.2] W32_RET ||
}                                                                                                                    // | || [B.1.2] END_32W ||
/** @brief O(1) SWAR strict T4 OR (`max`) across 32 dual-rail lanes (64-bit word). */                                // | || [B.1.2] DOC_32O ||
OMNI_NODISCARD static inline omnicode_dual_rail32_t                                                                  // | || [B.1.2] RET_32O ||
omni_dual_rail32_or(omnicode_dual_rail32_t a, omnicode_dual_rail32_t b) OMNI_NOEXCEPT {                              // | || [B.1.2] FN_32O  ||
  const uint32_t nm = (a.pos & a.neg) | (b.pos & b.neg);                                                             // | || [B.1.2] O32_NM  ||
  return omni_dual_rail32_make((a.pos | b.pos) | nm, (a.neg & b.neg) | nm);                                        // ==| || [B.1.2] O32_RET ||
}                                                                                                                    // | || [B.1.2] END_32O ||
/** @brief O(1) SWAR strict T4 CONSENSUS across 32 dual-rail lanes (64-bit word). */                                 // | || [B.1.2] DOC_32C ||
OMNI_NODISCARD static inline omnicode_dual_rail32_t                                                                  // | || [B.1.2] RET_32C ||
omni_dual_rail32_consensus(omnicode_dual_rail32_t a, omnicode_dual_rail32_t b) OMNI_NOEXCEPT {                       // | || [B.1.2] FN_32C  ||
  const uint32_t nm = (a.pos & a.neg) | (b.pos & b.neg);                                                             // | || [B.1.2] C32_NM  ||
  return omni_dual_rail32_make((a.pos & b.pos) | nm, (a.neg & b.neg) | nm);                                        // ==| || [B.1.2] C32_RET ||
}                                                                                                                    // | || [B.1.2] END_32C ||
/** @brief O(1) SWAR strict T4 ACCEPT across 32 dual-rail lanes (64-bit word). */                                    // | || [B.1.2] DOC_32A ||
OMNI_NODISCARD static inline omnicode_dual_rail32_t                                                                  // | || [B.1.2] RET_32A ||
omni_dual_rail32_accept(omnicode_dual_rail32_t a, omnicode_dual_rail32_t b) OMNI_NOEXCEPT {                          // | || [B.1.2] FN_32A  ||
  const uint32_t nm = (a.pos & a.neg) | (b.pos & b.neg);                                                             // | || [B.1.2] A32_NM  ||
  const uint32_t az = ~(a.pos | a.neg);                                                                              // | || [B.1.2] A32_AZ  ||
  return omni_dual_rail32_make(a.pos | (az & b.pos) | nm, a.neg | (az & b.neg) | nm);                              // ==| || [B.1.2] A32_RET ||
}                                                                                                                    // | || [B.1.2] END_32A ||
/** @brief O(1) 5-op SWAR strict T4 WITH (`min`) across 64 dual-rail lanes (128-bit vector). */                      // | || [B.1.2] DOC_64W ||
OMNI_NODISCARD static inline omnicode_dual_rail64_t                                                                  // | || [B.1.2] RET_64W ||
omni_dual_rail64_with(omnicode_dual_rail64_t a, omnicode_dual_rail64_t b) OMNI_NOEXCEPT {                            // | || [B.1.2] FN_64W  ||
  const uint64_t nm = (a.pos & a.neg) | (b.pos & b.neg);                                                             // | || [B.1.2] W64_NM  ||
  return omni_dual_rail64_make((a.pos & b.pos) | nm, (a.neg | b.neg) | nm);                                        // ==| || [B.1.2] W64_RET ||
}                                                                                                                    // | || [B.1.2] END_64W ||
/** @brief O(1) 5-op SWAR strict T4 OR (`max`) across 64 dual-rail lanes (128-bit vector). */                        // | || [B.1.2] DOC_64O ||
OMNI_NODISCARD static inline omnicode_dual_rail64_t                                                                  // | || [B.1.2] RET_64O ||
omni_dual_rail64_or(omnicode_dual_rail64_t a, omnicode_dual_rail64_t b) OMNI_NOEXCEPT {                              // | || [B.1.2] FN_64O  ||
  const uint64_t nm = (a.pos & a.neg) | (b.pos & b.neg);                                                             // | || [B.1.2] O64_NM  ||
  return omni_dual_rail64_make((a.pos | b.pos) | nm, (a.neg & b.neg) | nm);                                        // ==| || [B.1.2] O64_RET ||
}                                                                                                                    // | || [B.1.2] END_64O ||
/** @brief O(1) SWAR strict T4 CONSENSUS across 64 dual-rail lanes (128-bit vector). */                              // | || [B.1.2] DOC_64C ||
OMNI_NODISCARD static inline omnicode_dual_rail64_t                                                                  // | || [B.1.2] RET_64C ||
omni_dual_rail64_consensus(omnicode_dual_rail64_t a, omnicode_dual_rail64_t b) OMNI_NOEXCEPT {                       // | || [B.1.2] FN_64C  ||
  const uint64_t nm = (a.pos & a.neg) | (b.pos & b.neg);                                                             // | || [B.1.2] C64_NM  ||
  return omni_dual_rail64_make((a.pos & b.pos) | nm, (a.neg & b.neg) | nm);                                        // ==| || [B.1.2] C64_RET ||
}                                                                                                                    // | || [B.1.2] END_64C ||
/** @brief O(1) SWAR strict T4 ACCEPT across 64 dual-rail lanes (128-bit vector). */                                 // | || [B.1.2] DOC_64A ||
OMNI_NODISCARD static inline omnicode_dual_rail64_t                                                                  // | || [B.1.2] RET_64A ||
omni_dual_rail64_accept(omnicode_dual_rail64_t a, omnicode_dual_rail64_t b) OMNI_NOEXCEPT {                          // | || [B.1.2] FN_64A  ||
  const uint64_t nm = (a.pos & a.neg) | (b.pos & b.neg);                                                             // | || [B.1.2] A64_NM  ||
  const uint64_t az = ~(a.pos | a.neg);                                                                              // | || [B.1.2] A64_AZ  ||
  return omni_dual_rail64_make(a.pos | (az & b.pos) | nm, a.neg | (az & b.neg) | nm);                              // ==| || [B.1.2] A64_RET ||
}                                                                                                                    // | || [B.1.2] END_64A ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Fail-Closed 1-Trit Full-Adder, Half-Adder, Subtractor & Multiplier | Z=0 COGS ]-------------+ || [B.2] ALU       ||
// || | DOC: WHAT - Exposes balanced 1-trit full-adder, half-adder, balanced subtractor & strict 1-trit multiplier.     | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures even 0 * NULL poisons strictly to NULL and balanced carries split cleanly in {-1, 0, +1}.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 decodes wires via omni_t4_to_i8, traps !ok immediately & normalizes sum/carry by radix step 3.| || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Balanced 1-Trit Full-Adder, Half-Adder, Full-Subtractor & Strict Multiplier ]---------------------- | || [B.2.1] ALU_1T  ||
/** @brief Balanced 1-trit full adder `(a, b, cin)`; poisons both outputs strictly on `NULL`. */                     // | || [B.2.1] DOC_FA  ||
static inline void omni_t4_full_add(                                                                                 // | || [B.2.1] FN_FA   ||
    uint8_t a, uint8_t b, uint8_t cin, uint8_t *out_sum, uint8_t *out_cout                                           // | || [B.2.1] FA_ARGS ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FA_BODY ||
  bool ok_a = false;                                                                                                 // | || [B.2.1] FA_OA   ||
  bool ok_b = false;                                                                                                 // | || [B.2.1] FA_OB   ||
  bool ok_c = false;                                                                                                 // | || [B.2.1] FA_OC   ||
  const int va = (int)omni_t4_to_i8(a, &ok_a);                                                                       // | || [B.2.1] FA_VA   ||
  const int vb = (int)omni_t4_to_i8(b, &ok_b);                                                                       // | || [B.2.1] FA_VB   ||
  const int vc = (int)omni_t4_to_i8(cin, &ok_c);                                                                     // | || [B.2.1] FA_VC   ||
  int carry = 0;                                                                                                     // | || [B.2.1] FA_CRY  ||
  int rem = va + vb + vc;                                                                                            // | || [B.2.1] FA_REM  ||
  if (!ok_a || !ok_b || !ok_c) {                                                                                     // | || [B.2.1] FA_CHK  ||
    if (out_sum != OMNI_NULL) { *out_sum = (uint8_t)OMNI_T4_NULL; }                                                  // | || [B.2.1] FA_NS   ||
    if (out_cout != OMNI_NULL) { *out_cout = (uint8_t)OMNI_T4_NULL; }                                                // | || [B.2.1] FA_NC   ||
    return;                                                                                                          // | || [B.2.1] FA_NRET ||
  }                                                                                                                  // | || [B.2.1] FA_ECHK ||
  if (rem > OMNI_TRIT_ARITH_FULL_ADD_LIM) {                                                                          // | || [B.2.1] FA_POSC ||
    carry = OMNI_TRIT_ARITH_CARRY_POS1;                                                                              // | || [B.2.1] FA_CP1  ||
    rem -= OMNI_TRIT_ARITH_RADIX_STEP;                                                                               // | || [B.2.1] FA_RM1  ||
  } else if (rem < -OMNI_TRIT_ARITH_FULL_ADD_LIM) {                                                                  // | || [B.2.1] FA_NEGC ||
    carry = OMNI_TRIT_ARITH_CARRY_NEG1;                                                                              // | || [B.2.1] FA_CN1  ||
    rem += OMNI_TRIT_ARITH_RADIX_STEP;                                                                               // | || [B.2.1] FA_RP1  ||
  }                                                                                                                  // | || [B.2.1] FA_ENDC ||
  if (out_sum != OMNI_NULL) { *out_sum = (uint8_t)omni_t4_from_i8(rem); }                                            // | || [B.2.1] FA_OUTS ||
  if (out_cout != OMNI_NULL) { *out_cout = (uint8_t)omni_t4_from_i8(carry); }                                        // | || [B.2.1] FA_OUTC ||
}                                                                                                                    // | || [B.2.1] END_FA  ||
/** @brief Balanced 1-trit half adder (`cin = ZERO`), propagating `NULL` strictly. */                                // | || [B.2.1] DOC_HA  ||
static inline void omni_t4_half_add(                                                                                 // | || [B.2.1] FN_HA   ||
    uint8_t a, uint8_t b, uint8_t *out_sum, uint8_t *out_carry                                                       // | || [B.2.1] HA_ARGS ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] HA_BODY ||
  omni_t4_full_add(a, b, (uint8_t)OMNI_T4_ZERO, out_sum, out_carry);                                                 // | || [B.2.1] HA_FWD  ||
}                                                                                                                    // | || [B.2.1] END_HA  ||
/** @brief Balanced 1-trit full subtractor `a - b - bin` via negation + full-adder. */                               // | || [B.2.1] DOC_SB  ||
static inline void omni_t4_sub(                                                                                      // | || [B.2.1] FN_SB   ||
    uint8_t a, uint8_t b, uint8_t bin, uint8_t *out_diff, uint8_t *out_bout                                          // | || [B.2.1] SB_ARGS ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] SB_BODY ||
  omni_t4_full_add(a, (uint8_t)omni_t4_negate(b), (uint8_t)omni_t4_negate(bin), out_diff, out_bout);                 // | || [B.2.1] SB_FWD  ||
}                                                                                                                    // | || [B.2.1] END_SB  ||
/** @brief Strict 1-trit multiply (`a * b`), never absorbing `NULL` silently even on `0 * NULL`. */                  // | || [B.2.1] DOC_MUL ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [B.2.1] RET_MUL ||
omni_t4_mul(uint8_t a, uint8_t b) OMNI_NOEXCEPT {                                                                    // | || [B.2.1] FN_MUL  ||
  bool ok_a = false;                                                                                                 // | || [B.2.1] MUL_OA  ||
  bool ok_b = false;                                                                                                 // | || [B.2.1] MUL_OB  ||
  const int va = (int)omni_t4_to_i8(a, &ok_a);                                                                       // | || [B.2.1] MUL_VA  ||
  const int vb = (int)omni_t4_to_i8(b, &ok_b);                                                                       // | || [B.2.1] MUL_VB  ||
  if (!ok_a || !ok_b) { return OMNI_T4_NULL; }                                                                       // | || [B.2.1] MUL_NUL ||
  return omni_t4_from_i8(va * vb);                                                                                 // ==| || [B.2.1] MUL_RET ||
}                                                                                                                    // | || [B.2.1] END_MUL ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Overflow-Safe 4-Wall Enforcement & Multi-Rung DualRail/Word27 Arithmetic | Z=0 COGS ]---------+ || [B.3] WALLS     ||
// || | DOC: WHAT - Enforces Trap/Hold/Wrap/Carry across 1..27 trits and DualRail{2,4,8,16} + Word27 add/sub helpers.   | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates signed int64_t wrap UB across [INT64_MIN..INT64_MAX] and traps corrupted wall enums.     | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 centers val % span cleanly without adding max_abs; B.3.2 layers 2/4/8/16/27-trit adders.      | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: UB-Free 4-Wall Overflow Policy Engine over 1..=27 Balanced Trits ]--------------------------------- | || [B.3.1] WALL_EN ||
/** @brief Apply raw wall byte (0..3) over 1..=27 trits cleanly (UB-free in C & C++). */                             // | || [B.3.1] DOC_WLR ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_wall_apply_raw_i64(                                      // | || [B.3.1] FN_WLR  ||
    int64_t val, uint8_t trits, uint8_t raw_policy,                                                                  // | || [B.3.1] WLR_A1  ||
    int64_t *out_val, int8_t *out_carry                                                                              // | || [B.3.1] WLR_A2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] WLL_BDY ||
  bool ok_p = true;                                                                                                  // | || [B.3.1] WLL_OKP ||
  int64_t span = 0;                                                                                                  // | || [B.3.1] WLL_SPN ||
  int64_t max_abs = 0;                                                                                               // | || [B.3.1] WLL_MAX ||
  int64_t wrapped = 0;                                                                                               // | || [B.3.1] WLL_WRP ||
  if (out_val == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                           // | || [B.3.1] WLL_NUL ||
  if (out_carry != OMNI_NULL) { *out_carry = 0; }                                                                    // | || [B.3.1] WLL_ZCR ||
  if (!omni_wall_policy_is_valid(raw_policy)) {                                                                      // | || [B.3.1] WLL_PV1 ||
    *out_val = 0;                                                                                                    // | || [B.3.1] WLL_PV2 ||
    return OMNI_TRIT_ERR_PARITY;                                                                                     // | || [B.3.1] WLL_PV3 ||
  }                                                                                                                  // | || [B.3.1] WLL_PVE ||
  if ((trits == 0U) || (trits > (uint8_t)OMNI_TRIT_ARITH_MAX_WINDOW_TRITS)) {                                        // | || [B.3.1] WLL_TRB ||
    *out_val = 0;                                                                                                    // | || [B.3.1] WLL_TRZ ||
    return OMNI_TRIT_ERR_OVERFLOW;                                                                                   // | || [B.3.1] WLL_TRE ||
  }                                                                                                                  // | || [B.3.1] WLL_ETB ||
  if (trits < (uint8_t)OMNI_TRIT_ARITH_MAX_WINDOW_TRITS) {                                                           // | || [B.3.1] WLL_SP1 ||
    span = (int64_t)omni_pow3(trits, &ok_p);                                                                         // | || [B.3.1] WLL_SP2 ||
    if (!ok_p) { *out_val = 0; return OMNI_TRIT_ERR_OVERFLOW; }                                                      // | || [B.3.1] WLL_SP3 ||
  } else {                                                                                                           // | || [B.3.1] WLL_SP4 ||
    span = OMNI_TRIT_POW3_27_SPAN;                                                                                   // | || [B.3.1] WLL_SP5 ||
  }                                                                                                                  // | || [B.3.1] WLL_SPE ||
  max_abs = (span - 1LL) / OMNI_TRIT_ARITH_HALF_DIVISOR;                                                             // | || [B.3.1] WLL_MAB ||
  if ((val >= -max_abs) && (val <= max_abs)) {                                                                       // | || [B.3.1] WLL_FIT ||
    *out_val = val;                                                                                                  // | || [B.3.1] WLL_FOK ||
    return OMNI_TRIT_OK;                                                                                             // | || [B.3.1] WLL_FRT ||
  }                                                                                                                  // | || [B.3.1] WLL_EFT ||
  if (raw_policy == (uint8_t)OMNI_WALL_TRAP) { *out_val = 0; return OMNI_TRIT_ERR_OVERFLOW; }                        // | || [B.3.1] WLL_TRP ||
  if (raw_policy == (uint8_t)OMNI_WALL_HOLD) {                                                                       // | || [B.3.1] WLL_HLD ||
    *out_val = (val > max_abs) ? max_abs : -max_abs;                                                                 // | || [B.3.1] WLL_HC  ||
    return OMNI_TRIT_OK;                                                                                             // | || [B.3.1] WLL_HOK ||
  }                                                                                                                  // | || [B.3.1] WLL_EHL ||
  wrapped = val % span;                                                                                              // | || [B.3.1] WLL_MOD ||
  if (wrapped > max_abs) { wrapped -= span; }                                                                        // | || [B.3.1] WLL_MP  ||
  else if (wrapped < -max_abs) { wrapped += span; }                                                                  // | || [B.3.1] WLL_MN  ||
  *out_val = wrapped;                                                                                                // | || [B.3.1] WLL_OUT ||
  if ((raw_policy == (uint8_t)OMNI_WALL_CARRY) && (out_carry != OMNI_NULL)) {                                        // | || [B.3.1] WLL_CRY ||
    *out_carry = (val > max_abs)                                                                                     // | || [B.3.1] WLL_CO1 ||
        ? (int8_t)OMNI_TRIT_ARITH_CARRY_POS1                                                                         // | || [B.3.1] WLL_CO2 ||
        : (int8_t)OMNI_TRIT_ARITH_CARRY_NEG1;                                                                        // | || [B.3.1] WLL_CO3 ||
  }                                                                                                                  // | || [B.3.1] WLL_ECR ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.3.1] WLL_OK  ||
}                                                                                                                    // | || [B.3.1] END_WLR ||
/** @brief Apply explicit wall policy (Trap/Hold/Wrap/Carry) over 1..=27 trits cleanly (UB-free). */                 // | || [B.3.1] DOC_WLL ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_wall_apply_i64(                                          // | || [B.3.1] FN_WLL  ||
    int64_t val, uint8_t trits, enum omnicode_wall_policy policy,                                                    // | || [B.3.1] WLL_A1  ||
    int64_t *out_val, int8_t *out_carry                                                                              // | || [B.3.1] WLL_A2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] WLL_FBD ||
  return omni_wall_apply_raw_i64(val, trits, (uint8_t)policy, out_val, out_carry);                                 // ==| || [B.3.1] WLL_FWD ||
}                                                                                                                    // | || [B.3.1] END_WLL ||
// || | ---[ B.3.2: Multi-Rung DualRail{2,4,8,16} & Word27 Bounded Add/Sub Under 4 Wall Policies ]--------------------- | || [B.3.2] MULTI   ||
/** @brief Add two 2-trit DualRail2 nibble words (-4..+4) under an explicit wall policy. */                          // | || [B.3.2] DOC_D2A ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_dual_rail2_add(                                          // | || [B.3.2] FN_D2A  ||
    omnicode_dual_rail2_t a, omnicode_dual_rail2_t b, enum omnicode_wall_policy policy,                              // | || [B.3.2] D2A_A1  ||
    omnicode_dual_rail2_t *out, int8_t *out_carry                                                                    // | || [B.3.2] D2A_A2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] D2A_BDY ||
  int8_t va = 0;                                                                                                     // | || [B.3.2] D2A_VA  ||
  int8_t vb = 0;                                                                                                     // | || [B.3.2] D2A_VB  ||
  int64_t adj = 0;                                                                                                   // | || [B.3.2] D2A_ADJ ||
  enum omnicode_trit_status st;                                                                                      // | || [B.3.2] D2A_ST  ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.3.2] D2A_NUL ||
  if ((omni_dual_rail2_decode_i8(a, &va) != OMNI_TRIT_OK)                                                            // | || [B.3.2] D2A_D1  ||
      || (omni_dual_rail2_decode_i8(b, &vb) != OMNI_TRIT_OK)) {                                                      // | || [B.3.2] D2A_D2  ||
    *out = omni_dual_rail2_null();                                                                                   // | || [B.3.2] D2A_TRP ||
    if (out_carry != OMNI_NULL) { *out_carry = 0; }                                                                  // | || [B.3.2] D2A_CZ  ||
    return OMNI_TRIT_ERR_NULL;                                                                                       // | || [B.3.2] D2A_RN  ||
  }                                                                                                                  // | || [B.3.2] D2A_ED  ||
  st = omni_wall_apply_i64(                                                                                          // | || [B.3.2] D2A_W1  ||
      (int64_t)va + (int64_t)vb, (uint8_t)OMNI_DUAL_RAIL2_TRITS, policy, &adj, out_carry);                           // | || [B.3.2] D2A_W2  ||
  if (st != OMNI_TRIT_OK) { *out = omni_dual_rail2_null(); return st; }                                              // | || [B.3.2] D2A_WE  ||
  return omni_dual_rail2_encode_i8((int8_t)adj, out);                                                              // ==| || [B.3.2] D2A_ENC ||
}                                                                                                                    // | || [B.3.2] END_D2A ||
/** @brief Subtract two 2-trit DualRail2 nibble words `a - b` cleanly via plane negation. */                         // | || [B.3.2] DOC_D2S ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_dual_rail2_sub(                                          // | || [B.3.2] FN_D2S  ||
    omnicode_dual_rail2_t a, omnicode_dual_rail2_t b, enum omnicode_wall_policy policy,                              // | || [B.3.2] D2S_A1  ||
    omnicode_dual_rail2_t *out, int8_t *out_carry                                                                    // | || [B.3.2] D2S_A2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] D2S_BDY ||
  return omni_dual_rail2_add(a, omni_dual_rail2_negate(b), policy, out, out_carry);                                // ==| || [B.3.2] D2S_FWD ||
}                                                                                                                    // | || [B.3.2] END_D2S ||
/** @brief Add two 4-trit DualRail4 byte words (-40..+40) under an explicit wall policy. */                          // | || [B.3.2] DOC_D4A ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_dual_rail4_add(                                          // | || [B.3.2] FN_D4A  ||
    omnicode_dual_rail4_t a, omnicode_dual_rail4_t b, enum omnicode_wall_policy policy,                              // | || [B.3.2] D4A_A1  ||
    omnicode_dual_rail4_t *out, int8_t *out_carry                                                                    // | || [B.3.2] D4A_A2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] D4A_BDY ||
  int8_t va = 0;                                                                                                     // | || [B.3.2] D4A_VA  ||
  int8_t vb = 0;                                                                                                     // | || [B.3.2] D4A_VB  ||
  int64_t adj = 0;                                                                                                   // | || [B.3.2] D4A_ADJ ||
  enum omnicode_trit_status st;                                                                                      // | || [B.3.2] D4A_ST  ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.3.2] D4A_NUL ||
  if ((omni_dual_rail4_decode_i8(a, &va) != OMNI_TRIT_OK)                                                            // | || [B.3.2] D4A_D1  ||
      || (omni_dual_rail4_decode_i8(b, &vb) != OMNI_TRIT_OK)) {                                                      // | || [B.3.2] D4A_D2  ||
    *out = omni_dual_rail4_null();                                                                                   // | || [B.3.2] D4A_TRP ||
    if (out_carry != OMNI_NULL) { *out_carry = 0; }                                                                  // | || [B.3.2] D4A_CZ  ||
    return OMNI_TRIT_ERR_NULL;                                                                                       // | || [B.3.2] D4A_RN  ||
  }                                                                                                                  // | || [B.3.2] D4A_ED  ||
  st = omni_wall_apply_i64(                                                                                          // | || [B.3.2] D4A_W1  ||
      (int64_t)va + (int64_t)vb, (uint8_t)OMNI_DUAL_RAIL4_TRITS, policy, &adj, out_carry);                           // | || [B.3.2] D4A_W2  ||
  if (st != OMNI_TRIT_OK) { *out = omni_dual_rail4_null(); return st; }                                              // | || [B.3.2] D4A_WE  ||
  return omni_dual_rail4_encode_i8((int8_t)adj, out);                                                              // ==| || [B.3.2] D4A_ENC ||
}                                                                                                                    // | || [B.3.2] END_D4A ||
/** @brief Subtract two 4-trit DualRail4 byte words `a - b` cleanly via plane negation. */                           // | || [B.3.2] DOC_D4S ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_dual_rail4_sub(                                          // | || [B.3.2] FN_D4S  ||
    omnicode_dual_rail4_t a, omnicode_dual_rail4_t b, enum omnicode_wall_policy policy,                              // | || [B.3.2] D4S_A1  ||
    omnicode_dual_rail4_t *out, int8_t *out_carry                                                                    // | || [B.3.2] D4S_A2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] D4S_BDY ||
  return omni_dual_rail4_add(a, omni_dual_rail4_negate(b), policy, out, out_carry);                                // ==| || [B.3.2] D4S_FWD ||
}                                                                                                                    // | || [B.3.2] END_D4S ||
/** @brief Add two 8-trit DualRail8 words (-3280..+3280) under an explicit wall policy. */                           // | || [B.3.2] DOC_D8A ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_dual_rail8_add(                                          // | || [B.3.2] FN_D8A  ||
    omnicode_dual_rail8_t a, omnicode_dual_rail8_t b, enum omnicode_wall_policy policy,                              // | || [B.3.2] D8A_A1  ||
    omnicode_dual_rail8_t *out, int8_t *out_carry                                                                    // | || [B.3.2] D8A_A2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] D8A_BDY ||
  int16_t va = 0;                                                                                                    // | || [B.3.2] D8A_VA  ||
  int16_t vb = 0;                                                                                                    // | || [B.3.2] D8A_VB  ||
  int64_t adj = 0;                                                                                                   // | || [B.3.2] D8A_ADJ ||
  enum omnicode_trit_status st;                                                                                      // | || [B.3.2] D8A_ST  ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.3.2] D8A_NUL ||
  if ((omni_dual_rail8_decode_i16(a, &va) != OMNI_TRIT_OK)                                                           // | || [B.3.2] D8A_D1  ||
      || (omni_dual_rail8_decode_i16(b, &vb) != OMNI_TRIT_OK)) {                                                     // | || [B.3.2] D8A_D2  ||
    *out = omni_dual_rail8_null();                                                                                   // | || [B.3.2] D8A_TRP ||
    if (out_carry != OMNI_NULL) { *out_carry = 0; }                                                                  // | || [B.3.2] D8A_CZ  ||
    return OMNI_TRIT_ERR_NULL;                                                                                       // | || [B.3.2] D8A_RN  ||
  }                                                                                                                  // | || [B.3.2] D8A_ED  ||
  st = omni_wall_apply_i64(                                                                                          // | || [B.3.2] D8A_W1  ||
      (int64_t)va + (int64_t)vb, (uint8_t)OMNI_DUAL_RAIL8_TRITS, policy, &adj, out_carry);                           // | || [B.3.2] D8A_W2  ||
  if (st != OMNI_TRIT_OK) { *out = omni_dual_rail8_null(); return st; }                                              // | || [B.3.2] D8A_WE  ||
  return omni_dual_rail8_encode_i16((int16_t)adj, out);                                                            // ==| || [B.3.2] D8A_ENC ||
}                                                                                                                    // | || [B.3.2] END_D8A ||
/** @brief Subtract two 8-trit DualRail8 words `a - b` cleanly via branchless plane negation. */                     // | || [B.3.2] DOC_D8S ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_dual_rail8_sub(                                          // | || [B.3.2] FN_D8S  ||
    omnicode_dual_rail8_t a, omnicode_dual_rail8_t b, enum omnicode_wall_policy policy,                              // | || [B.3.2] D8S_A1  ||
    omnicode_dual_rail8_t *out, int8_t *out_carry                                                                    // | || [B.3.2] D8S_A2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] D8S_BDY ||
  return omni_dual_rail8_add(a, omni_dual_rail8_negate(b), policy, out, out_carry);                                // ==| || [B.3.2] D8S_FWD ||
}                                                                                                                    // | || [B.3.2] END_D8S ||
/** @brief Add two 16-trit DualRail16 words (-21.5M..+21.5M) under an explicit wall policy. */                       // | || [B.3.2] DOC_16A ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_dual_rail16_add(                                         // | || [B.3.2] FN_16A  ||
    omnicode_dual_rail16_t a, omnicode_dual_rail16_t b, enum omnicode_wall_policy policy,                            // | || [B.3.2] D16_A1  ||
    omnicode_dual_rail16_t *out, int8_t *out_carry                                                                   // | || [B.3.2] D16_A2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] D16_BDY ||
  int32_t va = 0;                                                                                                    // | || [B.3.2] D16_VA  ||
  int32_t vb = 0;                                                                                                    // | || [B.3.2] D16_VB  ||
  int64_t adj = 0;                                                                                                   // | || [B.3.2] D16_ADJ ||
  enum omnicode_trit_status st;                                                                                      // | || [B.3.2] D16_ST  ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.3.2] D16_NUL ||
  if ((omni_dual_rail16_decode_i32(a, &va) != OMNI_TRIT_OK)                                                          // | || [B.3.2] D16_D1  ||
      || (omni_dual_rail16_decode_i32(b, &vb) != OMNI_TRIT_OK)) {                                                    // | || [B.3.2] D16_D2  ||
    *out = omni_dual_rail16_null();                                                                                  // | || [B.3.2] D16_TRP ||
    if (out_carry != OMNI_NULL) { *out_carry = 0; }                                                                  // | || [B.3.2] D16_CZ  ||
    return OMNI_TRIT_ERR_NULL;                                                                                       // | || [B.3.2] D16_RN  ||
  }                                                                                                                  // | || [B.3.2] D16_ED  ||
  st = omni_wall_apply_i64(                                                                                          // | || [B.3.2] D16_W1  ||
      (int64_t)va + (int64_t)vb, (uint8_t)OMNI_DUAL_RAIL16_TRITS, policy, &adj, out_carry);                          // | || [B.3.2] D16_W2  ||
  if (st != OMNI_TRIT_OK) { *out = omni_dual_rail16_null(); return st; }                                             // | || [B.3.2] D16_WE  ||
  return omni_dual_rail16_encode_i32((int32_t)adj, out);                                                           // ==| || [B.3.2] D16_ENC ||
}                                                                                                                    // | || [B.3.2] END_16A ||
/** @brief Subtract two 16-trit DualRail16 words `a - b` cleanly via plane negation. */                              // | || [B.3.2] DOC_16S ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_dual_rail16_sub(                                         // | || [B.3.2] FN_16S  ||
    omnicode_dual_rail16_t a, omnicode_dual_rail16_t b, enum omnicode_wall_policy policy,                            // | || [B.3.2] D16_S1  ||
    omnicode_dual_rail16_t *out, int8_t *out_carry                                                                   // | || [B.3.2] D16_S2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] D16_SBD ||
  return omni_dual_rail16_add(a, omni_dual_rail16_negate(b), policy, out, out_carry);                              // ==| || [B.3.2] D16_SFW ||
}                                                                                                                    // | || [B.3.2] END_16S ||
/** @brief Checked 16-trit DualRail16 div/mod trapping b==0 (0xF8) & 11=NULL poison (0xF3). */                       // | || [B.3.2] DOC_16D ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_dual_rail16_div_mod(                                     // | || [B.3.2] FN_16D  ||
    omnicode_dual_rail16_t a, omnicode_dual_rail16_t b,                                                              // | || [B.3.2] D16_D1P ||
    omnicode_dual_rail16_t *out_q, omnicode_dual_rail16_t *out_r                                                     // | || [B.3.2] D16_D2P ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] D16_DBD ||
  int32_t va = 0;                                                                                                    // | || [B.3.2] D16_DVA ||
  int32_t vb = 0;                                                                                                    // | || [B.3.2] D16_DVB ||
  enum omnicode_trit_status st = OMNI_TRIT_OK;                                                                       // | || [B.3.2] D16_DST ||
  if ((omni_dual_rail16_decode_i32(a, &va) != OMNI_TRIT_OK)                                                          // | || [B.3.2] D16_DD1 ||
      || (omni_dual_rail16_decode_i32(b, &vb) != OMNI_TRIT_OK)) {                                                    // | || [B.3.2] D16_DD2 ||
    if (out_q != OMNI_NULL) { *out_q = omni_dual_rail16_null(); }                                                    // | || [B.3.2] D16_DNQ ||
    if (out_r != OMNI_NULL) { *out_r = omni_dual_rail16_null(); }                                                    // | || [B.3.2] D16_DNR ||
    return OMNI_TRIT_ERR_NULL;                                                                                       // | || [B.3.2] D16_DRN ||
  }                                                                                                                  // | || [B.3.2] D16_EDN ||
  if (vb == 0) {                                                                                                     // | || [B.3.2] D16_DZ0 ||
    if (out_q != OMNI_NULL) { *out_q = omni_dual_rail16_null(); }                                                    // | || [B.3.2] D16_DZQ ||
    if (out_r != OMNI_NULL) { *out_r = omni_dual_rail16_null(); }                                                    // | || [B.3.2] D16_DZR ||
    return OMNI_TRIT_ERR_DIV_ZERO;                                                                                   // | || [B.3.2] D16_DRZ ||
  }                                                                                                                  // | || [B.3.2] D16_EDZ ||
  if ((out_q == OMNI_NULL) && (out_r == OMNI_NULL)) { return OMNI_TRIT_ERR_NULL; }                                   // | || [B.3.2] D16_DNL ||
  if (out_q != OMNI_NULL) { st = omni_dual_rail16_encode_i32(va / vb, out_q); }                                      // | || [B.3.2] D16_DEQ ||
  if ((st == OMNI_TRIT_OK) && (out_r != OMNI_NULL)) {                                                                // | || [B.3.2] D16_DE1 ||
    st = omni_dual_rail16_encode_i32(va % vb, out_r);                                                                // | || [B.3.2] D16_DER ||
  }                                                                                                                  // | || [B.3.2] D16_DE2 ||
  return st;                                                                                                       // ==| || [B.3.2] D16_DOK ||
}                                                                                                                    // | || [B.3.2] END_16D ||
/** @brief Add two 27-trit architectural Word27 values (-3.81T..+3.81T) under an explicit wall. */                   // | || [B.3.2] DOC_27A ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_word27_add(                                              // | || [B.3.2] FN_27A  ||
    omnicode_dual_rail32_t a, omnicode_dual_rail32_t b, enum omnicode_wall_policy policy,                            // | || [B.3.2] W27_A1  ||
    omnicode_dual_rail32_t *out, int8_t *out_carry                                                                   // | || [B.3.2] W27_A2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] W27_BDY ||
  int64_t va = 0;                                                                                                    // | || [B.3.2] W27_VA  ||
  int64_t vb = 0;                                                                                                    // | || [B.3.2] W27_VB  ||
  int64_t adj = 0;                                                                                                   // | || [B.3.2] W27_ADJ ||
  enum omnicode_trit_status st;                                                                                      // | || [B.3.2] W27_ST  ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.3.2] W27_NUL ||
  if ((omni_word27_decode_i64(a, &va) != OMNI_TRIT_OK)                                                               // | || [B.3.2] W27_D1  ||
      || (omni_word27_decode_i64(b, &vb) != OMNI_TRIT_OK)) {                                                         // | || [B.3.2] W27_D2  ||
    *out = omni_dual_rail32_null();                                                                                  // | || [B.3.2] W27_TRP ||
    if (out_carry != OMNI_NULL) { *out_carry = 0; }                                                                  // | || [B.3.2] W27_CZ  ||
    return OMNI_TRIT_ERR_NULL;                                                                                       // | || [B.3.2] W27_RN  ||
  }                                                                                                                  // | || [B.3.2] W27_ED  ||
  st = omni_wall_apply_i64(                                                                                          // | || [B.3.2] W27_W1  ||
      va + vb, (uint8_t)OMNI_WORD27_TRITS, policy, &adj, out_carry);                                                 // | || [B.3.2] W27_W2  ||
  if (st != OMNI_TRIT_OK) { *out = omni_dual_rail32_null(); return st; }                                             // | || [B.3.2] W27_WE  ||
  return omni_word27_encode_i64(adj, out);                                                                         // ==| || [B.3.2] W27_ENC ||
}                                                                                                                    // | || [B.3.2] END_27A ||
/** @brief Subtract two 27-trit Word27 values `a - b` cleanly via branchless plane negation. */                      // | || [B.3.2] DOC_27S ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_word27_sub(                                              // | || [B.3.2] FN_27S  ||
    omnicode_dual_rail32_t a, omnicode_dual_rail32_t b, enum omnicode_wall_policy policy,                            // | || [B.3.2] W2S_A1  ||
    omnicode_dual_rail32_t *out, int8_t *out_carry                                                                   // | || [B.3.2] W2S_A2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] W2S_BDY ||
  return omni_word27_add(a, omni_dual_rail32_negate(b), policy, out, out_carry);                                   // ==| || [B.3.2] W2S_FWD ||
}                                                                                                                    // | || [B.3.2] END_27S ||
/** @brief Checked 27-trit Word27 div/mod trapping b==0 (0xF8 / 0x028F) & 11=NULL (0xF3). */                         // | || [B.3.2] DOC_27D ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_word27_div_mod(                                          // | || [B.3.2] FN_27D  ||
    omnicode_dual_rail32_t a, omnicode_dual_rail32_t b,                                                              // | || [B.3.2] W2D_A1  ||
    omnicode_dual_rail32_t *out_q, omnicode_dual_rail32_t *out_r                                                     // | || [B.3.2] W2D_A2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] W2D_BDY ||
  int64_t va = 0;                                                                                                    // | || [B.3.2] W2D_VA  ||
  int64_t vb = 0;                                                                                                    // | || [B.3.2] W2D_VB  ||
  enum omnicode_trit_status st = OMNI_TRIT_OK;                                                                       // | || [B.3.2] W2D_ST  ||
  if ((omni_word27_decode_i64(a, &va) != OMNI_TRIT_OK)                                                               // | || [B.3.2] W2D_D1  ||
      || (omni_word27_decode_i64(b, &vb) != OMNI_TRIT_OK)) {                                                         // | || [B.3.2] W2D_D2  ||
    if (out_q != OMNI_NULL) { *out_q = omni_dual_rail32_null(); }                                                    // | || [B.3.2] W2D_NQ  ||
    if (out_r != OMNI_NULL) { *out_r = omni_dual_rail32_null(); }                                                    // | || [B.3.2] W2D_NR  ||
    return OMNI_TRIT_ERR_NULL;                                                                                       // | || [B.3.2] W2D_RN  ||
  }                                                                                                                  // | || [B.3.2] W2D_EDN ||
  if (vb == 0) {                                                                                                     // | || [B.3.2] W2D_Z0  ||
    if (out_q != OMNI_NULL) { *out_q = omni_dual_rail32_null(); }                                                    // | || [B.3.2] W2D_ZQ  ||
    if (out_r != OMNI_NULL) { *out_r = omni_dual_rail32_null(); }                                                    // | || [B.3.2] W2D_ZR  ||
    return OMNI_TRIT_ERR_DIV_ZERO;                                                                                   // | || [B.3.2] W2D_RZ  ||
  }                                                                                                                  // | || [B.3.2] W2D_EDZ ||
  if ((out_q == OMNI_NULL) && (out_r == OMNI_NULL)) { return OMNI_TRIT_ERR_NULL; }                                   // | || [B.3.2] W2D_NL  ||
  if (out_q != OMNI_NULL) { st = omni_word27_encode_i64(va / vb, out_q); }                                           // | || [B.3.2] W2D_EQ  ||
  if ((st == OMNI_TRIT_OK) && (out_r != OMNI_NULL)) { st = omni_word27_encode_i64(va % vb, out_r); }                 // | || [B.3.2] W2D_ER  ||
  return st;                                                                                                       // ==| || [B.3.2] W2D_OK  ||
}                                                                                                                    // | || [B.3.2] END_27D ||
/** @brief Direct 32-trit bitplane add under all 4 walls (TRAP/HOLD/WRAP/CARRY; zero int64 UB). */                   // | || [B.3.2] DOC_32A ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_dual_rail32_add(                                         // | || [B.3.2] FN_32A  ||
    omnicode_dual_rail32_t a, omnicode_dual_rail32_t b, enum omnicode_wall_policy policy,                            // | || [B.3.2] D32_A1  ||
    omnicode_dual_rail32_t *out, int8_t *out_carry                                                                   // | || [B.3.2] D32_A2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] D32_BDY ||
  uint32_t rp = 0U;                                                                                                  // | || [B.3.2] D32_RP  ||
  uint32_t rn = 0U;                                                                                                  // | || [B.3.2] D32_RN  ||
  int carry = 0;                                                                                                     // | || [B.3.2] D32_CR  ||
  unsigned int i = 0U;                                                                                               // | || [B.3.2] D32_I   ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.3.2] D32_NL  ||
  if (out_carry != OMNI_NULL) { *out_carry = 0; }                                                                    // | || [B.3.2] D32_CZ  ||
  if (!omni_dual_rail32_is_clean(a) || !omni_dual_rail32_is_clean(b)) {                                              // | || [B.3.2] D32_CL  ||
    *out = omni_dual_rail32_null();                                                                                  // | || [B.3.2] D32_CN  ||
    return OMNI_TRIT_ERR_NULL;                                                                                       // | || [B.3.2] D32_CRN ||
  }                                                                                                                  // | || [B.3.2] D32_EC  ||
  if (!omni_wall_policy_is_valid((uint8_t)policy)) {                                                                 // | || [B.3.2] D32_PV  ||
    *out = omni_dual_rail32_null();                                                                                  // | || [B.3.2] D32_PN  ||
    return OMNI_TRIT_ERR_PARITY;                                                                                     // | || [B.3.2] D32_PR  ||
  }                                                                                                                  // | || [B.3.2] D32_EP  ||
  for (i = 0U; i < (unsigned int)OMNI_DUAL_RAIL32_TRITS; ++i) {                                                      // | || [B.3.2] D32_LP  ||
    const uint32_t bit = ((uint32_t)1U) << i;                                                                        // | || [B.3.2] D32_BT  ||
    const int ta = ((a.pos & bit) != 0U) ? 1 : (((a.neg & bit) != 0U) ? -1 : 0);                                     // | || [B.3.2] D32_TA  ||
    const int tb = ((b.pos & bit) != 0U) ? 1 : (((b.neg & bit) != 0U) ? -1 : 0);                                     // | || [B.3.2] D32_TB  ||
    int rem = ta + tb + carry;                                                                                       // | || [B.3.2] D32_RM  ||
    carry = 0;                                                                                                       // | || [B.3.2] D32_RC  ||
    if (rem > OMNI_TRIT_ARITH_FULL_ADD_LIM) {                                                                        // | || [B.3.2] D32_CP  ||
      carry = OMNI_TRIT_ARITH_CARRY_POS1;                                                                            // | || [B.3.2] D32_CP1 ||
      rem -= OMNI_TRIT_ARITH_RADIX_STEP;                                                                             // | || [B.3.2] D32_CP2 ||
    } else if (rem < -OMNI_TRIT_ARITH_FULL_ADD_LIM) {                                                                // | || [B.3.2] D32_CM  ||
      carry = OMNI_TRIT_ARITH_CARRY_NEG1;                                                                            // | || [B.3.2] D32_CM1 ||
      rem += OMNI_TRIT_ARITH_RADIX_STEP;                                                                             // | || [B.3.2] D32_CM2 ||
    }                                                                                                                // | || [B.3.2] D32_EMC ||
    if (rem > 0) { rp |= bit; }                                                                                      // | || [B.3.2] D32_SP  ||
    else if (rem < 0) { rn |= bit; }                                                                                 // | || [B.3.2] D32_SN  ||
  }                                                                                                                  // | || [B.3.2] D32_ELP ||
  if (carry != 0) {                                                                                                  // | || [B.3.2] D32_OV  ||
    if (policy == OMNI_WALL_TRAP) {                                                                                  // | || [B.3.2] D32_TP  ||
      *out = omni_dual_rail32_null();                                                                                // | || [B.3.2] D32_TPN ||
      return OMNI_TRIT_ERR_OVERFLOW;                                                                                 // | || [B.3.2] D32_TPR ||
    }                                                                                                                // | || [B.3.2] D32_ETP ||
    if (policy == OMNI_WALL_HOLD) {                                                                                  // | || [B.3.2] D32_HD  ||
      *out = (carry > 0)                                                                                             // | || [B.3.2] D32_HD1 ||
          ? omni_dual_rail32_make(OMNI_TRIT_TYPES_VOID_REV32, 0U)                                                    // | || [B.3.2] D32_HD2 ||
          : omni_dual_rail32_make(0U, OMNI_TRIT_TYPES_VOID_REV32);                                                   // | || [B.3.2] D32_HD3 ||
      return OMNI_TRIT_OK;                                                                                           // | || [B.3.2] D32_HDR ||
    }                                                                                                                // | || [B.3.2] D32_EHD ||
    if ((policy == OMNI_WALL_CARRY) && (out_carry != OMNI_NULL)) {                                                   // | || [B.3.2] D32_CY  ||
      *out_carry = (int8_t)carry;                                                                                    // | || [B.3.2] D32_CYW ||
    }                                                                                                                // | || [B.3.2] D32_ECY ||
  }                                                                                                                  // | || [B.3.2] D32_EOV ||
  *out = omni_dual_rail32_make(rp, rn);                                                                              // | || [B.3.2] D32_OUT ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.3.2] D32_OK  ||
}                                                                                                                    // | || [B.3.2] END_32A ||
/** @brief Direct 32-trit bitplane subtract `a - b` cleanly via branchless plane negation. */                        // | || [B.3.2] DOC_32S ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_dual_rail32_sub(                                         // | || [B.3.2] FN_32S  ||
    omnicode_dual_rail32_t a, omnicode_dual_rail32_t b, enum omnicode_wall_policy policy,                            // | || [B.3.2] D3S_A1  ||
    omnicode_dual_rail32_t *out, int8_t *out_carry                                                                   // | || [B.3.2] D3S_A2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] D3S_BDY ||
  return omni_dual_rail32_add(a, omni_dual_rail32_negate(b), policy, out, out_carry);                              // ==| || [B.3.2] D3S_FWD ||
}                                                                                                                    // | || [B.3.2] END_32S ||
/** @brief Direct 64-trit bitplane add under all 4 walls (TRAP/HOLD/WRAP/CARRY; full 3^64 range). */                 // | || [B.3.2] DOC_64A ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_dual_rail64_add(                                         // | || [B.3.2] FN_64A  ||
    omnicode_dual_rail64_t a, omnicode_dual_rail64_t b, enum omnicode_wall_policy policy,                            // | || [B.3.2] D64_A1  ||
    omnicode_dual_rail64_t *out, int8_t *out_carry                                                                   // | || [B.3.2] D64_A2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] D64_BDY ||
  uint64_t rp = 0ULL;                                                                                                // | || [B.3.2] D64_RP  ||
  uint64_t rn = 0ULL;                                                                                                // | || [B.3.2] D64_RN  ||
  int carry = 0;                                                                                                     // | || [B.3.2] D64_CR  ||
  unsigned int i = 0U;                                                                                               // | || [B.3.2] D64_I   ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.3.2] D64_NL  ||
  if (out_carry != OMNI_NULL) { *out_carry = 0; }                                                                    // | || [B.3.2] D64_CZ  ||
  if (!omni_dual_rail64_is_clean(a) || !omni_dual_rail64_is_clean(b)) {                                              // | || [B.3.2] D64_CL  ||
    *out = omni_dual_rail64_null();                                                                                  // | || [B.3.2] D64_CN  ||
    return OMNI_TRIT_ERR_NULL;                                                                                       // | || [B.3.2] D64_CRN ||
  }                                                                                                                  // | || [B.3.2] D64_EC  ||
  if (!omni_wall_policy_is_valid((uint8_t)policy)) {                                                                 // | || [B.3.2] D64_PV  ||
    *out = omni_dual_rail64_null();                                                                                  // | || [B.3.2] D64_PN  ||
    return OMNI_TRIT_ERR_PARITY;                                                                                     // | || [B.3.2] D64_PR  ||
  }                                                                                                                  // | || [B.3.2] D64_EP  ||
  for (i = 0U; i < (unsigned int)OMNI_DUAL_RAIL64_TRITS; ++i) {                                                      // | || [B.3.2] D64_LP  ||
    const uint64_t bit = ((uint64_t)1U) << i;                                                                        // | || [B.3.2] D64_BT  ||
    const int ta = ((a.pos & bit) != 0ULL) ? 1 : (((a.neg & bit) != 0ULL) ? -1 : 0);                                 // | || [B.3.2] D64_TA  ||
    const int tb = ((b.pos & bit) != 0ULL) ? 1 : (((b.neg & bit) != 0ULL) ? -1 : 0);                                 // | || [B.3.2] D64_TB  ||
    int rem = ta + tb + carry;                                                                                       // | || [B.3.2] D64_RM  ||
    carry = 0;                                                                                                       // | || [B.3.2] D64_RC  ||
    if (rem > OMNI_TRIT_ARITH_FULL_ADD_LIM) {                                                                        // | || [B.3.2] D64_CP  ||
      carry = OMNI_TRIT_ARITH_CARRY_POS1;                                                                            // | || [B.3.2] D64_CP1 ||
      rem -= OMNI_TRIT_ARITH_RADIX_STEP;                                                                             // | || [B.3.2] D64_CP2 ||
    } else if (rem < -OMNI_TRIT_ARITH_FULL_ADD_LIM) {                                                                // | || [B.3.2] D64_CM  ||
      carry = OMNI_TRIT_ARITH_CARRY_NEG1;                                                                            // | || [B.3.2] D64_CM1 ||
      rem += OMNI_TRIT_ARITH_RADIX_STEP;                                                                             // | || [B.3.2] D64_CM2 ||
    }                                                                                                                // | || [B.3.2] D64_EMC ||
    if (rem > 0) { rp |= bit; }                                                                                      // | || [B.3.2] D64_SP  ||
    else if (rem < 0) { rn |= bit; }                                                                                 // | || [B.3.2] D64_SN  ||
  }                                                                                                                  // | || [B.3.2] D64_ELP ||
  if (carry != 0) {                                                                                                  // | || [B.3.2] D64_OV  ||
    if (policy == OMNI_WALL_TRAP) {                                                                                  // | || [B.3.2] D64_TP  ||
      *out = omni_dual_rail64_null();                                                                                // | || [B.3.2] D64_TPN ||
      return OMNI_TRIT_ERR_OVERFLOW;                                                                                 // | || [B.3.2] D64_TPR ||
    }                                                                                                                // | || [B.3.2] D64_ETP ||
    if (policy == OMNI_WALL_HOLD) {                                                                                  // | || [B.3.2] D64_HD  ||
      *out = (carry > 0)                                                                                             // | || [B.3.2] D64_HD1 ||
          ? omni_dual_rail64_make(OMNI_TRIT_TYPES_VOID_U64, 0ULL)                                                    // | || [B.3.2] D64_HD2 ||
          : omni_dual_rail64_make(0ULL, OMNI_TRIT_TYPES_VOID_U64);                                                   // | || [B.3.2] D64_HD3 ||
      return OMNI_TRIT_OK;                                                                                           // | || [B.3.2] D64_HDR ||
    }                                                                                                                // | || [B.3.2] D64_EHD ||
    if ((policy == OMNI_WALL_CARRY) && (out_carry != OMNI_NULL)) {                                                   // | || [B.3.2] D64_CY  ||
      *out_carry = (int8_t)carry;                                                                                    // | || [B.3.2] D64_CYW ||
    }                                                                                                                // | || [B.3.2] D64_ECY ||
  }                                                                                                                  // | || [B.3.2] D64_EOV ||
  *out = omni_dual_rail64_make(rp, rn);                                                                              // | || [B.3.2] D64_OUT ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.3.2] D64_OK  ||
}                                                                                                                    // | || [B.3.2] END_64A ||
/** @brief Direct 64-trit bitplane subtract `a - b` cleanly via branchless plane negation. */                        // | || [B.3.2] DOC_64S ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_dual_rail64_sub(                                         // | || [B.3.2] FN_64S  ||
    omnicode_dual_rail64_t a, omnicode_dual_rail64_t b, enum omnicode_wall_policy policy,                            // | || [B.3.2] D6S_A1  ||
    omnicode_dual_rail64_t *out, int8_t *out_carry                                                                   // | || [B.3.2] D6S_A2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] D6S_BDY ||
  return omni_dual_rail64_add(a, omni_dual_rail64_negate(b), policy, out, out_carry);                              // ==| || [B.3.2] D6S_FWD ||
}                                                                                                                    // | || [B.3.2] END_64S ||
// || | ---[ B.3.3: Tritwise Shifts (Tryte5/DualRail16/Word27) & UB-Free Checked Multiply (DualRail16/Word27) ]-------  | || [B.3.3] SHF_MUL ||
/** @brief Balanced tritwise left shift on Tryte5 byte [0..242] (shift >= 5 yields balanced 0). */                   // | || [B.3.3] DOC_T5L ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_tryte5_shl(                                              // | || [B.3.3] FN_T5L  ||
    uint8_t byte_val, uint8_t shift, uint8_t *out_byte                                                               // | || [B.3.3] T5L_ARG ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.3] T5L_BDY ||
  int16_t v = 0;                                                                                                     // | || [B.3.3] T5L_V   ||
  bool ok_p = false;                                                                                                 // | || [B.3.3] T5L_OKP ||
  int64_t adj = 0;                                                                                                   // | || [B.3.3] T5L_ADJ ||
  enum omnicode_trit_status st;                                                                                      // | || [B.3.3] T5L_ST  ||
  if (out_byte == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                          // | || [B.3.3] T5L_NL  ||
  if (omni_tryte5_decode_i16(byte_val, &v) != OMNI_TRIT_OK) {                                                        // | || [B.3.3] T5L_DEC ||
    *out_byte = (uint8_t)OMNI_SENTINEL_NULL;                                                                         // | || [B.3.3] T5L_SNT ||
    return OMNI_TRIT_ERR_PARITY;                                                                                     // | || [B.3.3] T5L_ERR ||
  }                                                                                                                  // | || [B.3.3] T5L_ED  ||
  if (shift >= (uint8_t)OMNI_TRYTE5_TRITS) {                                                                         // | || [B.3.3] T5L_OV  ||
    *out_byte = (uint8_t)OMNI_TRYTE5_SIGNED_MAX;                                                                     // | || [B.3.3] T5L_Z0  ||
    return OMNI_TRIT_OK;                                                                                             // | || [B.3.3] T5L_RZ  ||
  }                                                                                                                  // | || [B.3.3] T5L_EOV ||
  if (shift == 0U) { *out_byte = byte_val; return OMNI_TRIT_OK; }                                                    // | || [B.3.3] T5L_S0  ||
  st = omni_wall_apply_i64((int64_t)v * (int64_t)omni_pow3(shift, &ok_p),                                            // | || [B.3.3] T5L_W1  ||
      (uint8_t)OMNI_TRYTE5_TRITS, OMNI_WALL_WRAP, &adj, (int8_t *)OMNI_NULL);                                        // | || [B.3.3] T5L_W2  ||
  if (!ok_p || (st != OMNI_TRIT_OK)) {                                                                               // | || [B.3.3] T5L_WE  ||
    *out_byte = (uint8_t)OMNI_SENTINEL_NULL;                                                                         // | || [B.3.3] T5L_WS  ||
    return OMNI_TRIT_ERR_OVERFLOW;                                                                                   // | || [B.3.3] T5L_WR  ||
  }                                                                                                                  // | || [B.3.3] T5L_EWE ||
  return omni_tryte5_encode_i16((int16_t)adj, out_byte);                                                           // ==| || [B.3.3] T5L_OK  ||
}                                                                                                                    // | || [B.3.3] END_T5L ||
/** @brief Balanced tritwise right shift on Tryte5 byte [0..242] (zero-fills top trits cleanly). */                  // | || [B.3.3] DOC_T5R ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_tryte5_shr(                                              // | || [B.3.3] FN_T5R  ||
    uint8_t byte_val, uint8_t shift, uint8_t *out_byte                                                               // | || [B.3.3] T5R_ARG ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.3] T5R_BDY ||
  const int r3 = (int)OMNI_TRIT_RADIX3;                                                                              // | || [B.3.3] T5R_R3  ||
  const int r2 = (int)OMNI_TRIT_RADIX3_NEG_REM;                                                                      // | || [B.3.3] T5R_R2  ||
  int16_t v = 0;                                                                                                     // | || [B.3.3] T5R_V   ||
  int rem = 0;                                                                                                       // | || [B.3.3] T5R_RM  ||
  int acc = 0;                                                                                                       // | || [B.3.3] T5R_ACC ||
  int weight = 1;                                                                                                    // | || [B.3.3] T5R_WGT ||
  uint8_t k;                                                                                                         // | || [B.3.3] T5R_K   ||
  if (out_byte == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                          // | || [B.3.3] T5R_NL  ||
  if (omni_tryte5_decode_i16(byte_val, &v) != OMNI_TRIT_OK) {                                                        // | || [B.3.3] T5R_DEC ||
    *out_byte = (uint8_t)OMNI_SENTINEL_NULL;                                                                         // | || [B.3.3] T5R_SNT ||
    return OMNI_TRIT_ERR_PARITY;                                                                                     // | || [B.3.3] T5R_ERR ||
  }                                                                                                                  // | || [B.3.3] T5R_ED  ||
  if (shift >= (uint8_t)OMNI_TRYTE5_TRITS) {                                                                         // | || [B.3.3] T5R_OV  ||
    *out_byte = (uint8_t)OMNI_TRYTE5_SIGNED_MAX;                                                                     // | || [B.3.3] T5R_Z0  ||
    return OMNI_TRIT_OK;                                                                                             // | || [B.3.3] T5R_RZ  ||
  }                                                                                                                  // | || [B.3.3] T5R_EOV ||
  if (shift == 0U) { *out_byte = byte_val; return OMNI_TRIT_OK; }                                                    // | || [B.3.3] T5R_S0  ||
  rem = (int)v;                                                                                                      // | || [B.3.3] T5R_SV  ||
  for (k = 0U; k < (uint8_t)OMNI_TRYTE5_TRITS; ++k) {                                                                // | || [B.3.3] T5R_LP  ||
    int d = rem % r3;                                                                                                // | || [B.3.3] T5R_MD  ||
    rem /= r3;                                                                                                       // | || [B.3.3] T5R_DV  ||
    if (d == r2) { d = -1; rem += 1; }                                                                               // | || [B.3.3] T5R_P2  ||
    else if (d == -r2) { d = 1; rem -= 1; }                                                                          // | || [B.3.3] T5R_N2  ||
    if (k >= shift) { acc += d * weight; weight *= r3; }                                                             // | || [B.3.3] T5R_AC  ||
  }                                                                                                                  // | || [B.3.3] T5R_ELP ||
  return omni_tryte5_encode_i16((int16_t)acc, out_byte);                                                           // ==| || [B.3.3] T5R_OK  ||
}                                                                                                                    // | || [B.3.3] END_T5R ||
/** @brief Tritwise left shift on 16-trit DualRail16 (traps 11=NULL; shift >= 16 yields zero). */                    // | || [B.3.3] DOC_16L ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_dual_rail16_shl(                                         // | || [B.3.3] FN_16L  ||
    omnicode_dual_rail16_t w, uint8_t shift, omnicode_dual_rail16_t *out                                             // | || [B.3.3] S16L_A  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.3] S16L_B  ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.3.3] S16L_NL ||
  if (!omni_dual_rail16_is_clean(w)) { *out = omni_dual_rail16_null(); return OMNI_TRIT_ERR_NULL; }                  // | || [B.3.3] S16L_CL ||
  if (shift >= (uint8_t)OMNI_DUAL_RAIL16_TRITS) {                                                                    // | || [B.3.3] S16L_OV ||
    *out = omni_dual_rail16_make(0U, 0U);                                                                            // | || [B.3.3] S16L_Z  ||
    return OMNI_TRIT_OK;                                                                                             // | || [B.3.3] S16L_RZ ||
  }                                                                                                                  // | || [B.3.3] S16L_EO ||
  *out = omni_dual_rail16_make(                                                                                      // | || [B.3.3] S16L_M1 ||
      (uint16_t)((unsigned int)w.pos << shift), (uint16_t)((unsigned int)w.neg << shift));                           // | || [B.3.3] S16L_M2 ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.3.3] S16L_OK ||
}                                                                                                                    // | || [B.3.3] END_16L ||
/** @brief Tritwise right shift on 16-trit DualRail16 (traps 11=NULL; shift >= 16 yields zero). */                   // | || [B.3.3] DOC_16R ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_dual_rail16_shr(                                         // | || [B.3.3] FN_16R  ||
    omnicode_dual_rail16_t w, uint8_t shift, omnicode_dual_rail16_t *out                                             // | || [B.3.3] S16R_A  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.3] S16R_B  ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.3.3] S16R_NL ||
  if (!omni_dual_rail16_is_clean(w)) { *out = omni_dual_rail16_null(); return OMNI_TRIT_ERR_NULL; }                  // | || [B.3.3] S16R_CL ||
  if (shift >= (uint8_t)OMNI_DUAL_RAIL16_TRITS) {                                                                    // | || [B.3.3] S16R_OV ||
    *out = omni_dual_rail16_make(0U, 0U);                                                                            // | || [B.3.3] S16R_Z  ||
    return OMNI_TRIT_OK;                                                                                             // | || [B.3.3] S16R_RZ ||
  }                                                                                                                  // | || [B.3.3] S16R_EO ||
  *out = omni_dual_rail16_make(                                                                                      // | || [B.3.3] S16R_M1 ||
      (uint16_t)((unsigned int)w.pos >> shift), (uint16_t)((unsigned int)w.neg >> shift));                           // | || [B.3.3] S16R_M2 ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.3.3] S16R_OK ||
}                                                                                                                    // | || [B.3.3] END_16R ||
/** @brief Tritwise left shift on 27-trit Word27 (keeps top 5 pad lanes zero; traps 11=NULL). */                     // | || [B.3.3] DOC_27L ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_word27_shl(                                              // | || [B.3.3] FN_27L  ||
    omnicode_dual_rail32_t w, uint8_t shift, omnicode_dual_rail32_t *out                                             // | || [B.3.3] S27L_A  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.3] S27L_B  ||
  const unsigned int psh = (unsigned int)OMNI_WORD27_PAD_SHIFT;                                                      // | || [B.3.3] S27L_PS ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.3.3] S27L_NL ||
  if (!omni_dual_rail32_is_clean(w) || (((w.pos | w.neg) >> psh) != 0U)) {                                           // | || [B.3.3] S27L_CL ||
    *out = omni_dual_rail32_null();                                                                                  // | || [B.3.3] S27L_CN ||
    return OMNI_TRIT_ERR_NULL;                                                                                       // | || [B.3.3] S27L_CR ||
  }                                                                                                                  // | || [B.3.3] S27L_EC ||
  if (shift >= (uint8_t)OMNI_WORD27_TRITS) {                                                                         // | || [B.3.3] S27L_OV ||
    *out = omni_dual_rail32_make(0U, 0U);                                                                            // | || [B.3.3] S27L_Z  ||
    return OMNI_TRIT_OK;                                                                                             // | || [B.3.3] S27L_RZ ||
  }                                                                                                                  // | || [B.3.3] S27L_EO ||
  *out = omni_dual_rail32_make(                                                                                      // | || [B.3.3] S27L_M1 ||
      (w.pos << shift) & OMNI_WORD27_LANE_MASK, (w.neg << shift) & OMNI_WORD27_LANE_MASK);                           // | || [B.3.3] S27L_M2 ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.3.3] S27L_OK ||
}                                                                                                                    // | || [B.3.3] END_27L ||
/** @brief Tritwise right shift on 27-trit Word27 (traps 11=NULL or dirty pad; >= 27 -> 0). */                       // | || [B.3.3] DOC_27R ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_word27_shr(                                              // | || [B.3.3] FN_27R  ||
    omnicode_dual_rail32_t w, uint8_t shift, omnicode_dual_rail32_t *out                                             // | || [B.3.3] S27R_A  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.3] S27R_B  ||
  const unsigned int psh = (unsigned int)OMNI_WORD27_PAD_SHIFT;                                                      // | || [B.3.3] S27R_PS ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.3.3] S27R_NL ||
  if (!omni_dual_rail32_is_clean(w) || (((w.pos | w.neg) >> psh) != 0U)) {                                           // | || [B.3.3] S27R_CL ||
    *out = omni_dual_rail32_null();                                                                                  // | || [B.3.3] S27R_CN ||
    return OMNI_TRIT_ERR_NULL;                                                                                       // | || [B.3.3] S27R_CR ||
  }                                                                                                                  // | || [B.3.3] S27R_EC ||
  if (shift >= (uint8_t)OMNI_WORD27_TRITS) {                                                                         // | || [B.3.3] S27R_OV ||
    *out = omni_dual_rail32_make(0U, 0U);                                                                            // | || [B.3.3] S27R_Z  ||
    return OMNI_TRIT_OK;                                                                                             // | || [B.3.3] S27R_RZ ||
  }                                                                                                                  // | || [B.3.3] S27R_EO ||
  *out = omni_dual_rail32_make(w.pos >> shift, w.neg >> shift);                                                      // | || [B.3.3] S27R_M1 ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.3.3] S27R_OK ||
}                                                                                                                    // | || [B.3.3] END_27R ||
/** @brief Checked 16-trit DualRail16 multiply `a * b` under all 4 walls (UB-free in int64). */                      // | || [B.3.3] DOC_16M ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_dual_rail16_mul(                                         // | || [B.3.3] FN_16M  ||
    omnicode_dual_rail16_t a, omnicode_dual_rail16_t b, enum omnicode_wall_policy policy,                            // | || [B.3.3] M16_A1  ||
    omnicode_dual_rail16_t *out, int8_t *out_carry                                                                   // | || [B.3.3] M16_A2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.3] M16_BDY ||
  int32_t va = 0;                                                                                                    // | || [B.3.3] M16_VA  ||
  int32_t vb = 0;                                                                                                    // | || [B.3.3] M16_VB  ||
  int64_t adj = 0;                                                                                                   // | || [B.3.3] M16_ADJ ||
  enum omnicode_trit_status st;                                                                                      // | || [B.3.3] M16_ST  ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.3.3] M16_NL  ||
  if ((omni_dual_rail16_decode_i32(a, &va) != OMNI_TRIT_OK)                                                          // | || [B.3.3] M16_D1  ||
      || (omni_dual_rail16_decode_i32(b, &vb) != OMNI_TRIT_OK)) {                                                    // | || [B.3.3] M16_D2  ||
    *out = omni_dual_rail16_null();                                                                                  // | || [B.3.3] M16_TN  ||
    if (out_carry != OMNI_NULL) { *out_carry = 0; }                                                                  // | || [B.3.3] M16_CZ  ||
    return OMNI_TRIT_ERR_NULL;                                                                                       // | || [B.3.3] M16_RN  ||
  }                                                                                                                  // | || [B.3.3] M16_ED  ||
  st = omni_wall_apply_i64(                                                                                          // | || [B.3.3] M16_W1  ||
      (int64_t)va * (int64_t)vb, (uint8_t)OMNI_DUAL_RAIL16_TRITS, policy, &adj, out_carry);                          // | || [B.3.3] M16_W2  ||
  if (st != OMNI_TRIT_OK) { *out = omni_dual_rail16_null(); return st; }                                             // | || [B.3.3] M16_WE  ||
  return omni_dual_rail16_encode_i32((int32_t)adj, out);                                                           // ==| || [B.3.3] M16_OK  ||
}                                                                                                                    // | || [B.3.3] END_16M ||
/** @brief Checked 27-trit Word27 multiply `a * b` under all 4 walls (100% portable, 0 UB). */                       // | || [B.3.3] DOC_27M ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_word27_mul(                                              // | || [B.3.3] FN_27M  ||
    omnicode_dual_rail32_t a, omnicode_dual_rail32_t b, enum omnicode_wall_policy policy,                            // | || [B.3.3] M27_A1  ||
    omnicode_dual_rail32_t *out, int8_t *out_carry                                                                   // | || [B.3.3] M27_A2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.3] M27_BDY ||
  const uint64_t lim = (uint64_t)OMNI_WORD27_SIGNED_MAX;                                                             // | || [B.3.3] M27_LIM ||
  const uint64_t span = (uint64_t)OMNI_TRIT_POW3_27_SPAN;                                                            // | || [B.3.3] M27_SPN ||
  int64_t va = 0;                                                                                                    // | || [B.3.3] M27_VA  ||
  int64_t vb = 0;                                                                                                    // | || [B.3.3] M27_VB  ||
  bool neg = false;                                                                                                  // | || [B.3.3] M27_NEG ||
  uint64_t ua = 0ULL;                                                                                                // | || [B.3.3] M27_UA  ||
  uint64_t ub = 0ULL;                                                                                                // | || [B.3.3] M27_UB  ||
  uint64_t c2 = 0ULL;                                                                                                // | || [B.3.3] M27_C2  ||
  uint64_t c1 = 0ULL;                                                                                                // | || [B.3.3] M27_C1  ||
  uint64_t c0 = 0ULL;                                                                                                // | || [B.3.3] M27_C0  ||
  uint64_t rem = 0ULL;                                                                                               // | || [B.3.3] M27_RM  ||
  int64_t wrapped = 0;                                                                                               // | || [B.3.3] M27_WRP ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.3.3] M27_NL  ||
  if (out_carry != OMNI_NULL) { *out_carry = 0; }                                                                    // | || [B.3.3] M27_CZ  ||
  if ((omni_word27_decode_i64(a, &va) != OMNI_TRIT_OK)                                                               // | || [B.3.3] M27_D1  ||
      || (omni_word27_decode_i64(b, &vb) != OMNI_TRIT_OK)) {                                                         // | || [B.3.3] M27_D2  ||
    *out = omni_dual_rail32_null();                                                                                  // | || [B.3.3] M27_TN  ||
    return OMNI_TRIT_ERR_NULL;                                                                                       // | || [B.3.3] M27_RN  ||
  }                                                                                                                  // | || [B.3.3] M27_ED  ||
  if (!omni_wall_policy_is_valid((uint8_t)policy)) {                                                                 // | || [B.3.3] M27_PV  ||
    *out = omni_dual_rail32_null();                                                                                  // | || [B.3.3] M27_PN  ||
    return OMNI_TRIT_ERR_PARITY;                                                                                     // | || [B.3.3] M27_PR  ||
  }                                                                                                                  // | || [B.3.3] M27_EP  ||
  neg = ((va < 0) != (vb < 0));                                                                                      // | || [B.3.3] M27_SN  ||
  ua = (uint64_t)((va < 0) ? -va : va);                                                                              // | || [B.3.3] M27_AU  ||
  ub = (uint64_t)((vb < 0) ? -vb : vb);                                                                              // | || [B.3.3] M27_BU  ||
  if ((ua == 0ULL) || (ub <= (lim / ua))) {                                                                          // | || [B.3.3] M27_FIT ||
    const int64_t prod = neg ? -(int64_t)(ua * ub) : (int64_t)(ua * ub);                                             // | || [B.3.3] M27_PRD ||
    return omni_word27_encode_i64(prod, out);                                                                        // | || [B.3.3] M27_FOK ||
  }                                                                                                                  // | || [B.3.3] M27_EFT ||
  if (policy == OMNI_WALL_TRAP) {                                                                                    // | || [B.3.3] M27_TP  ||
    *out = omni_dual_rail32_null();                                                                                  // | || [B.3.3] M27_TPN ||
    return OMNI_TRIT_ERR_OVERFLOW;                                                                                   // | || [B.3.3] M27_TPR ||
  }                                                                                                                  // | || [B.3.3] M27_ETP ||
  if (policy == OMNI_WALL_HOLD) {                                                                                    // | || [B.3.3] M27_HD  ||
    return omni_word27_encode_i64(neg ? -OMNI_WORD27_SIGNED_MAX : OMNI_WORD27_SIGNED_MAX, out);                      // | || [B.3.3] M27_HOK ||
  }                                                                                                                  // | || [B.3.3] M27_EHD ||
  c2 = ua >> (unsigned int)OMNI_TRIT_ARITH_MUL_HI_SHIFT;                                                             // | || [B.3.3] M27_SC2 ||
  c1 = (ua >> (unsigned int)OMNI_TRIT_ARITH_MUL_CHUNK_BITS) & OMNI_TRIT_ARITH_MUL_CHUNK_MASK;                        // | || [B.3.3] M27_SC1 ||
  c0 = ua & OMNI_TRIT_ARITH_MUL_CHUNK_MASK;                                                                          // | || [B.3.3] M27_SC0 ||
  rem = (c2 * ub) % span;                                                                                            // | || [B.3.3] M27_R2  ||
  rem = ((rem << (unsigned int)OMNI_TRIT_ARITH_MUL_CHUNK_BITS) + (c1 * ub)) % span;                                  // | || [B.3.3] M27_R1  ||
  rem = ((rem << (unsigned int)OMNI_TRIT_ARITH_MUL_CHUNK_BITS) + (c0 * ub)) % span;                                  // | || [B.3.3] M27_R0  ||
  if (neg && (rem != 0ULL)) { rem = span - rem; }                                                                    // | || [B.3.3] M27_SGN ||
  wrapped = (rem > lim) ? ((int64_t)rem - (int64_t)span) : (int64_t)rem;                                             // | || [B.3.3] M27_CNT ||
  if ((policy == OMNI_WALL_CARRY) && (out_carry != OMNI_NULL)) {                                                     // | || [B.3.3] M27_CY  ||
    *out_carry = neg ? (int8_t)OMNI_TRIT_ARITH_CARRY_NEG1 : (int8_t)OMNI_TRIT_ARITH_CARRY_POS1;                      // | || [B.3.3] M27_CYW ||
  }                                                                                                                  // | || [B.3.3] M27_ECY ||
  return omni_word27_encode_i64(wrapped, out);                                                                     // ==| || [B.3.3] M27_OK  ||
}                                                                                                                    // | || [B.3.3] END_27M ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// || +---[ B.4: {Circle} T4 Meet-Lattice, 8B Arith Policy Validation & Null-Sink Resolution | Z=0 COGS ]---------------+ || [B.4] POLICY    ||
// || | DOC: WHAT - Exposes t4_meet(), validate_cfg(), Null-Sink resolve_cfg(), default/fallback & protocol_status().   | || [B.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees faulted arith policies never mutate caller sinks and poison HALT dominates null sinks.   | || [B.4] DOC_WHY   ||
// || | DOC: HOW  - B.4.1 validates revision, NULL_LOCK, wall corridor & wall_policy_pin==4 before writing any output.  | || [B.4] DOC_HOW   ||
// || | ---[ B.4.1: T4 Meet-Lattice, 8B Arith Policy Validation & Null-Sink-Dominant Resolution ]---------------------- | || [B.4.1] GATE    ||
/** @brief Conservative T4 meet-lattice returning the more severe of two Leaf 2 statuses. */                         // | || [B.4.1] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_trit_arith_status omni_trit_arith_t4_meet(                                // | || [B.4.1] FN_MT1  ||
    enum omnicode_trit_arith_status a, enum omnicode_trit_arith_status b                                             // | || [B.4.1] FN_MT2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.4.1] FN_MT3  ||
  if ((a <= OMNI_TRIT_ARITH_HALT) || (b <= OMNI_TRIT_ARITH_HALT)) {                                                  // | || [B.4.1] MT_HLT  ||
    return OMNI_TRIT_ARITH_HALT;                                                                                     // | || [B.4.1] MT_HR   ||
  }                                                                                                                  // | || [B.4.1] MT_HE   ||
  if ((a <= OMNI_TRIT_ARITH_ROLLBACK) || (b <= OMNI_TRIT_ARITH_ROLLBACK)) {                                          // | || [B.4.1] MT_RBK  ||
    return OMNI_TRIT_ARITH_ROLLBACK;                                                                                 // | || [B.4.1] MT_RR   ||
  }                                                                                                                  // | || [B.4.1] MT_RE   ||
  if ((a <= OMNI_TRIT_ARITH_AWAIT) || (b <= OMNI_TRIT_ARITH_AWAIT)) {                                                // | || [B.4.1] MT_AWT  ||
    return OMNI_TRIT_ARITH_AWAIT;                                                                                    // | || [B.4.1] MT_AR   ||
  }                                                                                                                  // | || [B.4.1] MT_AE   ||
  return OMNI_TRIT_ARITH_PROCEED;                                                                                  // ==| || [B.4.1] MT_RET  ||
}                                                                                                                    // | || [B.4.1] END_MT  ||
/** @brief True iff provenance tag lies within the 2-bit bitmask corridor [0..3]. */                                 // | || [B.4.1] DOC_SV  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.4.1] RET_SV  ||
omni_trit_arith_source_is_valid(omnicode_trit_arith_source_t src) OMNI_NOEXCEPT {                                    // | || [B.4.1] FN_SV   ||
  return (unsigned int)src <= (unsigned int)OMNI_TRIT_ARITH_SRC_CONFIG_DATA;                                       // ==| || [B.4.1] SV_RET  ||
}                                                                                                                    // | || [B.4.1] END_SV  ||
/** @brief True iff provenance is pure Block 2 O.4.2 survival fallback (0). */                                       // | || [B.4.1] DOC_SF  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.4.1] RET_SF  ||
omni_trit_arith_source_is_fallback(omnicode_trit_arith_source_t src) OMNI_NOEXCEPT {                                 // | || [B.4.1] FN_SF   ||
  return src == OMNI_TRIT_ARITH_SRC_FALLBACK;                                                                      // ==| || [B.4.1] SF_RET  ||
}                                                                                                                    // | || [B.4.1] END_SF  ||
/** @brief True iff valid provenance carries the config bit (CONFIG=1 or CONFIG_DATA=3). */                          // | || [B.4.1] DOC_SC  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.4.1] RET_SC  ||
omni_trit_arith_source_has_config(omnicode_trit_arith_source_t src) OMNI_NOEXCEPT {                                  // | || [B.4.1] FN_SC   ||
  return omni_trit_arith_source_is_valid(src)                                                                        // | || [B.4.1] SC_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_TRIT_ARITH_SRC_CONFIG) != 0U);                                   // ==| || [B.4.1] SC_2    ||
}                                                                                                                    // | || [B.4.1] END_SC  ||
/** @brief True iff valid provenance carries the data bit (DATA=2 or CONFIG_DATA=3). */                              // | || [B.4.1] DOC_SD  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.4.1] RET_SD  ||
omni_trit_arith_source_has_data(omnicode_trit_arith_source_t src) OMNI_NOEXCEPT {                                    // | || [B.4.1] FN_SD   ||
  return omni_trit_arith_source_is_valid(src)                                                                        // | || [B.4.1] SD_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_TRIT_ARITH_SRC_DATA) != 0U);                                     // ==| || [B.4.1] SD_2    ||
}                                                                                                                    // | || [B.4.1] END_SD  ||
/** @brief Validate 8B Leaf 2 arith policy card (+1 PROCEED, 0 AWAIT, -1 ROLLBACK, -2 HALT). */                      // | || [B.4.1] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_trit_arith_status                                                         // | || [B.4.1] RET_VAL ||
omni_trit_arith_validate_cfg(const omnicode_trit_arith_cfg_t *cfg) OMNI_NOEXCEPT {                                   // | || [B.4.1] FN_VAL  ||
  bool healthy;                                                                                                      // | || [B.4.1] VAR_HL  ||
  bool nominal;                                                                                                      // | || [B.4.1] VAR_NM  ||
  OMNI_THROW_IF(cfg == OMNI_NULL, OMNI_TRIT_ARITH_ROLLBACK);                                                         // | || [B.4.1] NUL_THW ||
  healthy = (cfg->version_tag != 0U) && (cfg->version_tag != OMNI_TRIT_ARITH_VOID_REV32)                             // | || [B.4.1] HL_1    ||
      && (cfg->mode_mask != 0U) && (cfg->mode_mask != OMNI_TRIT_ARITH_VOID_U8)                                       // | || [B.4.1] HL_2    ||
      && ((cfg->mode_mask & (uint8_t)OMNI_TRIT_ARITH_MODE_NULL_LOCK) != 0U)                                          // | || [B.4.1] HL_3    ||
      && (cfg->default_wall != OMNI_TRIT_ARITH_VOID_U8)                                                              // | || [B.4.1] HL_4    ||
      && (cfg->strict_null_poison != OMNI_TRIT_ARITH_VOID_U8)                                                        // | || [B.4.1] HL_5    ||
      && (cfg->wall_policy_pin != 0U) && (cfg->wall_policy_pin != OMNI_TRIT_ARITH_VOID_U8);                          // | || [B.4.1] HL_6    ||
  OMNI_TRIPWIRE_GATE(healthy, OMNI_TRIT_ARITH_HALT);                                                                 // | || [B.4.1] HLT_GT  ||
  OMNI_THROW_IF(                                                                                                     // | || [B.4.1] BAD_OPN ||
      (cfg->version_tag != (uint32_t)OMNI_TRIT_ARITH_INTERFACE_REV)                                                  // | || [B.4.1] REV_CHK ||
          || (cfg->mode_mask > (uint8_t)OMNI_TRIT_ARITH_MODE_ALL)                                                    // | || [B.4.1] MOD_CHK ||
          || (!omni_wall_policy_is_valid(cfg->default_wall))                                                         // | || [B.4.1] WAL_CHK ||
          || (cfg->strict_null_poison > (uint8_t)OMNI_U_CONST(1))                                                    // | || [B.4.1] SNP_CHK ||
          || (cfg->wall_policy_pin != (uint8_t)OMNI_TRIT_WALL_POLICY_COUNT),                                         // | || [B.4.1] PIN_CHK ||
      OMNI_TRIT_ARITH_ROLLBACK);                                                                                     // | || [B.4.1] BAD_THW ||
  nominal = (cfg->mode_mask == (uint8_t)OMNI_TRIT_ARITH_MODE_ALL)                                                    // | || [B.4.1] NOM_1   ||
      && (cfg->default_wall == (uint8_t)OMNI_WALL_TRAP)                                                              // | || [B.4.1] NOM_2   ||
      && (cfg->strict_null_poison == (uint8_t)OMNI_U_CONST(1));                                                      // | || [B.4.1] NOM_3   ||
  OMNI_CLEAR_IF(nominal, OMNI_TRIT_ARITH_PROCEED);                                                                   // | || [B.4.1] CLR_RET ||
  return OMNI_TRIT_ARITH_AWAIT;                                                                                    // ==| || [B.4.1] AWT_RET ||
}                                                                                                                    // | || [B.4.1] END_VAL ||
/** @brief Resolve Leaf 2 arith policy with explicit 2-bit provenance & config AWAIT hold. */                        // | || [B.4.1] DOC_RSF ||
OMNI_NODISCARD static inline enum omnicode_trit_arith_status omni_trit_arith_resolve_cfg_from(                       // | || [B.4.1] FN_RSF1 ||
    const omnicode_trit_arith_cfg_t *raw_cfg,                                                                        // | || [B.4.1] P_RAW   ||
    omnicode_trit_arith_source_t caller_src,                                                                         // | || [B.4.1] P_CSRC  ||
    omnicode_trit_arith_cfg_t *OMNI_RESTRICT out_cfg,                                                                // | || [B.4.1] P_OUT   ||
    omnicode_trit_arith_source_t *OMNI_RESTRICT out_src                                                              // | || [B.4.1] P_SRC   ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.4.1] FN_BODY ||
  omnicode_trit_arith_cfg_t chosen = OMNI_TRIT_ARITH_DEFAULT_CFG;                                                    // | || [B.4.1] DEF_CFG ||
  omnicode_trit_arith_source_t src = OMNI_CATCH_OR(                                                                  // | || [B.4.1] INJ_S1  ||
      OMNI_TRIT_ARITH_CFG_INJECTED > 0, OMNI_TRIT_ARITH_SRC_CONFIG, OMNI_TRIT_ARITH_SRC_FALLBACK);                   // | || [B.4.1] INJ_S2  ||
  enum omnicode_trit_arith_status v_st;                                                                              // | || [B.4.1] VAR_VST ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.4.1] FLB_IF  ||
    v_st = omni_trit_arith_t4_meet(omni_trit_arith_validate_cfg(&chosen), OMNI_TRIT_ARITH_AWAIT);                    // | || [B.4.1] FLB_VAL ||
  } else {                                                                                                           // | || [B.4.1] DAT_ELS ||
    chosen = *raw_cfg;                                                                                               // | || [B.4.1] DAT_CPY ||
    v_st = omni_trit_arith_validate_cfg(&chosen);                                                                    // | || [B.4.1] DAT_VAL ||
  }                                                                                                                  // | || [B.4.1] FLB_END ||
  if ((out_cfg == OMNI_NULL) || !omni_trit_arith_source_is_valid(caller_src)) {                                      // | || [B.4.1] SINK_IF ||
    return omni_trit_arith_t4_meet(v_st, OMNI_TRIT_ARITH_ROLLBACK);                                                  // | || [B.4.1] SINK_RB ||
  }                                                                                                                  // | || [B.4.1] SINK_EN ||
  OMNI_TRIPWIRE_GATE(v_st != OMNI_TRIT_ARITH_HALT, OMNI_TRIT_ARITH_HALT);                                            // | || [B.4.1] DAT_HLT ||
  OMNI_THROW_IF(v_st == OMNI_TRIT_ARITH_ROLLBACK, OMNI_TRIT_ARITH_ROLLBACK);                                         // | || [B.4.1] DAT_RBK ||
  if (raw_cfg != OMNI_NULL) {                                                                                        // | || [B.4.1] DAT_US1 ||
    src = (caller_src == OMNI_TRIT_ARITH_SRC_FALLBACK) ? OMNI_TRIT_ARITH_SRC_DATA : caller_src;                      // | || [B.4.1] DAT_SDT ||
  }                                                                                                                  // | || [B.4.1] DAT_US2 ||
  if (omni_trit_arith_source_has_config(src)) {                                                                      // | || [B.4.1] DAT_CFG ||
    v_st = omni_trit_arith_t4_meet(v_st, OMNI_TRIT_ARITH_AWAIT);                                                     // | || [B.4.1] DAT_CAW ||
  }                                                                                                                  // | || [B.4.1] DAT_ECF ||
  *out_cfg = chosen;                                                                                                 // | || [B.4.1] DAT_WR  ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [B.4.1] DAT_SRC ||
  return v_st;                                                                                                     // ==| || [B.4.1] DAT_RET ||
}                                                                                                                    // | || [B.4.1] END_RSF ||
/** @brief Resolve Leaf 2 arith policy card atomically (legacy wrapper delegating SRC_DATA). */                      // | || [B.4.1] DOC_RES ||
OMNI_NODISCARD static inline enum omnicode_trit_arith_status omni_trit_arith_resolve_cfg(                            // | || [B.4.1] FN_RES1 ||
    const omnicode_trit_arith_cfg_t *raw_cfg,                                                                        // | || [B.4.1] R_RAW   ||
    omnicode_trit_arith_cfg_t *OMNI_RESTRICT out_cfg,                                                                // | || [B.4.1] R_OUT   ||
    omnicode_trit_arith_source_t *OMNI_RESTRICT out_src                                                              // | || [B.4.1] R_SRC   ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.4.1] R_BODY  ||
  return omni_trit_arith_resolve_cfg_from(                                                                           // | || [B.4.1] RES_DL1 ||
      raw_cfg, OMNI_TRIT_ARITH_SRC_DATA, out_cfg, out_src);                                                        // ==| || [B.4.1] RES_DL2 ||
}                                                                                                                    // | || [B.4.1] END_RES ||
/** @brief Return active compiled 8B Leaf 2 trit arith policy card (O.4.1/O.4.2). */                                 // | || [B.4.1] DOC_DEF ||
OMNI_NODISCARD static inline omnicode_trit_arith_cfg_t                                                               // | || [B.4.1] RET_DEF ||
omni_trit_arith_default_cfg(void) OMNI_NOEXCEPT {                                                                    // | || [B.4.1] FN_DEF  ||
  const omnicode_trit_arith_cfg_t c = OMNI_TRIT_ARITH_DEFAULT_CFG;                                                   // | || [B.4.1] DEF_C   ||
  return c;                                                                                                        // ==| || [B.4.1] DEF_RET ||
}                                                                                                                    // | || [B.4.1] END_DEF ||
/** @brief Return pure baseline 8B Leaf 2 survival fallback policy card (O.3 ideal rails). */                        // | || [B.4.1] DOC_FLB ||
OMNI_NODISCARD static inline omnicode_trit_arith_cfg_t                                                               // | || [B.4.1] RET_FLB ||
omni_trit_arith_fallback_cfg(void) OMNI_NOEXCEPT {                                                                   // | || [B.4.1] FN_FLB  ||
  const omnicode_trit_arith_cfg_t c = OMNI_TRIT_ARITH_FALLBACK_CFG;                                                  // | || [B.4.1] FLB_C   ||
  return c;                                                                                                        // ==| || [B.4.1] FLB_RET ||
}                                                                                                                    // | || [B.4.1] END_FLB ||
/** @brief Return live Leaf 2 protocol status without mutating caller memory (+1/0/-1/-2). */                        // | || [B.4.1] DOC_STS ||
OMNI_NODISCARD static inline enum omnicode_trit_arith_status                                                         // | || [B.4.1] RET_STS ||
omni_trit_arith_protocol_status(const omnicode_trit_arith_cfg_t *cfg) OMNI_NOEXCEPT {                                // | || [B.4.1] FN_STS  ||
  omnicode_trit_arith_cfg_t tmp = OMNI_TRIT_ARITH_DEFAULT_CFG;                                                       // | || [B.4.1] STS_TMP ||
  return omni_trit_arith_resolve_cfg(cfg, &tmp, (omnicode_trit_arith_source_t *)OMNI_NULL);                        // ==| || [B.4.1] STS_RET ||
}                                                                                                                    // | || [B.4.1] END_STS ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.4] END       ||
// ||   + - [ B.5: {Circle} Dual-Audience Body WHY & @body_contract Sanctuary (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - + || [B.5] CONTRACT  ||
// ||   : For Everyday Builders: Pairs safe 4-state ternary logic and fast parallel word gates with explicit overflow   : || [B.5] HUMAN     ||
// ||   :   rules (Trap, Hold, Wrap, or Carry) across every width from 2-trit nibbles up to 27-trit architectural words.: || [B.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure freestanding C99..C++23 T4 connectives, 8/32/64-lane SWAR, 1-trit  : || [B.5] ENGINE    ||
// ||   :   ALU, UB-free int64_t 4-wall engine, DualRail{2,4,8,16}/Word27 math & Null-Sink-Dominant 8B policy gating.   : || [B.5] ENGINE+   ||
// ||   : @body_contract class=c_header | domain=trit | subsystems=4 | zero_heap=true | omni_null=true | no_leak=true   : || [B.5] PROMISE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.5] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 2 Arith 4x4 Proofs  | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: Leaf 2 Arith 4x4 Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------+ || [A.0] QA_INDEX  ||
// || | - [class] c_header : Freestanding 4x4 state-machine bench (9 static asserts + 1 OMNI_TRIPWIRE = 10 pins).       | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass  : 9 static ABI/pod/baton pins + pure O(1) omni_trit_arith_sec1_always_pass(). | || [A.0] STEP_1    ||
// || | - [A.2]   [VALIDATE] Never Fail   : 1x sec2_core_() proving NULL poison, invalid wall, trap & sink-guard walls. | || [A.0] STEP_2    ||
// || | - [A.3]   [TRIAD]    Live Gates   : OMNI_TRIPWIRE, policy triad_gate_core_ & preserved status triad_gate().     | || [A.0] STEP_3    ||
// || | - [A.4]   [EMERGE]   1-Layer Up   : 16-state SWAR/De Morgan, INT64 wall & Word27 edge + DAR (0x028D..0x0293).   | || [A.0] STEP_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet  : Twin-rail transducers, pure macro_from_ground, upstreams & audit_verdict(). | || [A.0] STEP_5    ||
// || | - [A.6]   [WHY]      WHY/Contract : Z=-1 dual WHY & @audit_contract (subsystems=4, static_asserts=10).          | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time ABI, POD & Baton Calipers) | Z=0 ALWAYS_PASS ]----------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 9 compile-time ABI/POD/baton/wall pins and exposes pure O(1) sec1_always_pass().              | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Any broken POD size, baton bit, or 7-gate/4-wall/27-trit pin fails compile before runtime runs.     | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 runs 9 OMNI_STATIC_ASSERT pins; sec1_always_pass() returns O(1) without calling sec2.         | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (9 pins & O(1) sec1 ok) | 0=AWAIT (injected) | -1=ROLLBACK (corridor) | NULL=HALT (void)| || [A.1] T4_COND   ||
// || | ---[ A.1.1: Nine Compile-Time Arith ABI, POD Size, Window & Baton Calipers + O(1) Sec1 Gate ]------------------ | || [A.1.1] CALIPER ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA1_OPN ||
    OMNI_TRIT_ARITH_INTERFACE_REV == OMNI_U_CONST(5),                                                                // | || [A.1.1] SA1_CND ||
    trit_arith_rev5_pin,                                                                                             // | || [A.1.1] SA1_NAM ||
    "trit/arith.h ABI revision must remain pinned to Rev 5"                                                          // | || [A.1.1] SA1_MSG ||
);                                                                                                                 // ==| || [A.1.1] SA1_END ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA2_OPN ||
    sizeof(omnicode_trit_arith_cfg_t) == OMNI_TRIT_ARITH_CFG_BYTES,                                                  // | || [A.1.1] SA2_CND ||
    trit_arith_cfg_8b_pin,                                                                                           // | || [A.1.1] SA2_NAM ||
    "omnicode_trit_arith_cfg_t must remain exactly 8 bytes"                                                          // | || [A.1.1] SA2_MSG ||
);                                                                                                                 // ==| || [A.1.1] SA2_END ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA3_OPN ||
    sizeof(omnicode_trit_arith_flight_card_t) == OMNI_TRIT_ARITH_FLIGHT_CARD_BYTES,                                  // | || [A.1.1] SA3_CND ||
    trit_arith_fc_20b_pin,                                                                                           // | || [A.1.1] SA3_NAM ||
    "omnicode_trit_arith_flight_card_t must remain exactly 20 bytes"                                                 // | || [A.1.1] SA3_MSG ||
);                                                                                                                 // ==| || [A.1.1] SA3_END ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA4_OPN ||
    (OMNI_TRIT_ARITH_CONNECTIVE_COUNT == OMNI_U_CONST(7))                                                            // | || [A.1.1] SA4_CND ||
        && (OMNI_TRIT_ARITH_QUORUM_OP_COUNT == OMNI_U_CONST(2))                                                      // | || [A.1.1] SA4_QRM ||
        && ((OMNI_TRIT_ARITH_CONNECTIVE_COUNT + OMNI_TRIT_ARITH_QUORUM_OP_COUNT)                                     // | || [A.1.1] SA4_SM1 ||
            == OMNI_TRIT_ARITH_T4_OP_COUNT),                                                                         // | || [A.1.1] SA4_SM2 ||
    trit_arith_gates7_pin,                                                                                           // | || [A.1.1] SA4_NAM ||
    "Strict T4 connectives (7) + quorum ops (2) must equal OMNI_TRIT_ARITH_T4_OP_COUNT (9)"                          // | || [A.1.1] SA4_MSG ||
);                                                                                                                 // ==| || [A.1.1] SA4_END ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA5_OPN ||
    OMNI_TRIT_WALL_POLICY_COUNT == OMNI_U_CONST(4),                                                                  // | || [A.1.1] SA5_CND ||
    trit_arith_walls4_pin,                                                                                           // | || [A.1.1] SA5_NAM ||
    "Overflow wall policy count must remain exactly 4 (Trap/Hold/Wrap/Carry)"                                        // | || [A.1.1] SA5_MSG ||
);                                                                                                                 // ==| || [A.1.1] SA5_END ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA6_OPN ||
    OMNI_TRIT_ARITH_MAX_WINDOW_TRITS == OMNI_WORD27_TRITS,                                                           // | || [A.1.1] SA6_CND ||
    trit_arith_win27_pin,                                                                                            // | || [A.1.1] SA6_NAM ||
    "Max wall window width must match OMNI_WORD27_TRITS (27)"                                                        // | || [A.1.1] SA6_MSG ||
);                                                                                                                 // ==| || [A.1.1] SA6_END ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA7_OPN ||
    (OMNI_TRIT_ARITH_LEAF_BIT == OMNI_U_CONST(0x04))                                                                 // | || [A.1.1] SA7_C1  ||
        && (OMNI_TRIT_ARITH_BATON_BIT == OMNI_U_CONST(0x04)),                                                        // | || [A.1.1] SA7_C2  ||
    trit_arith_baton04_pin,                                                                                          // | || [A.1.1] SA7_NAM ||
    "Floor 2C Leaf 2 arith.h own baton bit must remain 0x04"                                                         // | || [A.1.1] SA7_MSG ||
);                                                                                                                 // ==| || [A.1.1] SA7_END ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA8_OPN ||
    (OMNI_TRIT_ARITH_CUMULATIVE_MASK == OMNI_U_CONST(0x07))                                                          // | || [A.1.1] SA8_C1  ||
        && (OMNI_TRIT_ARITH_BATON_MASK == OMNI_U_CONST(0x07)),                                                       // | || [A.1.1] SA8_C2  ||
    trit_arith_cumul07_pin,                                                                                          // | || [A.1.1] SA8_NAM ||
    "Cumulative Floor 2C mask through Leaf 2 must remain 0x07"                                                       // | || [A.1.1] SA8_MSG ||
);                                                                                                                 // ==| || [A.1.1] SA8_END ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA9_OPN ||
    (OMNI_TRIT_CODEC_CUMULATIVE_MASK == OMNI_TRIT_ARITH_UPSTREAM_CODEC_MASK)                                         // | || [A.1.1] SA9_C1  ||
        && (OMNI_TRIT_TYPES_BATON_MASK == OMNI_TRIT_ARITH_UPSTREAM_TYPES_MASK)                                       // | || [A.1.1] SA9_C2  ||
        && ((int)OMNI_TRIT_ARITH_SRC_FALLBACK == 0) && ((int)OMNI_TRIT_ARITH_SRC_CONFIG == 1)                        // | || [A.1.1] SA9_C3  ||
        && ((int)OMNI_TRIT_ARITH_SRC_DATA == 2) && ((int)OMNI_TRIT_ARITH_SRC_CONFIG_DATA == 3),                      // | || [A.1.1] SA9_C4  ||
    trit_arith_upstream03_pin,                                                                                       // | || [A.1.1] SA9_NAM ||
    "Leaf 2 arith.h requires types(0x01), codec(0x03) and 2-bit provenance 0..3"                                     // | || [A.1.1] SA9_MSG ||
);                                                                                                                 // ==| || [A.1.1] SA9_END ||
/** @brief Pure O(1) Section 1 caliber check verifying compiled Leaf 2 arith defaults & pins. */                     // | || [A.1.1] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_trit_arith_status                                                         // | || [A.1.1] RET_S1  ||
omni_trit_arith_sec1_always_pass(bool allow_injected_proceed) OMNI_NOEXCEPT {                                        // | || [A.1.1] FN_S1   ||
  const omnicode_trit_arith_cfg_t def_c = OMNI_TRIT_ARITH_DEFAULT_CFG;                                               // | || [A.1.1] S1_DEF  ||
  const bool up_seals_ok = ((uint32_t)OMNI_TRIT_TYPES_SEALED != 0U)                                                  // | || [A.1.1] S1_UP1  ||
      && ((uint32_t)OMNI_TRIT_CODEC_SEALED != 0U);                                                                   // | || [A.1.1] S1_UP2  ||
  const bool geom_ok = (sizeof(omnicode_trit_arith_cfg_t) == (size_t)OMNI_TRIT_ARITH_CFG_BYTES)                      // | || [A.1.1] S1_G1   ||
      && (sizeof(omnicode_trit_arith_flight_card_t) == (size_t)OMNI_TRIT_ARITH_FLIGHT_CARD_BYTES);                   // | || [A.1.1] S1_G2   ||
  const enum omnicode_trit_arith_status v = omni_trit_arith_validate_cfg(&def_c);                                    // | || [A.1.1] S1_VAL  ||
  const bool injected = (OMNI_TRIT_ARITH_CFG_INJECTED > 0);                                                          // | || [A.1.1] S1_INJ  ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [A.1.1] S1_TRP1 ||
      up_seals_ok && geom_ok && (v >= OMNI_TRIT_ARITH_AWAIT), OMNI_TRIT_ARITH_HALT);                                 // | || [A.1.1] S1_TRP2 ||
  if (injected && !allow_injected_proceed) { return OMNI_TRIT_ARITH_AWAIT; }                                         // | || [A.1.1] S1_AWT  ||
  return v;                                                                                                        // ==| || [A.1.1] S1_RET  ||
}                                                                                                                    // | || [A.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Fault Inversion, NULL Poison & Sink Guards) | Z=0 NEVER_FAIL ]------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Runs 1x sec2_core_() proving strict NULL poison, wall traps, dirty planes & canary non-mutation.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Any leaked NULL, bad wall pass-through, or mutated fault sink trips NULL:HALT immediately.          | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 exercises scalar/ALU/wall/DualRail/policy traps once and exposes preserved self_audit().      | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (sec2 core ok) | 0=AWAIT (idle) | -1=ROLLBACK (trap slip) | NULL=HALT (sink/NULL breach)| || [A.2] T4_COND   ||
// || | ---[ A.2.1: Single-Pass Fault-Inversion Core, Sec2 Gate & Preserved Leaf 2 Self-Audit ]------------------------ | || [A.2.1] AUDIT   ||
/** @brief Internal single-pass fault-inversion, NULL-poison & sink-protection verification core. */                 // | || [A.2.1] DOC_CR  ||
OMNI_NODISCARD static inline bool omni_trit_arith_sec2_core_(void) OMNI_NOEXCEPT {                                   // | || [A.2.1] FN_CR   ||
  const omnicode_trit_arith_cfg_t nom = OMNI_TRIT_ARITH_FALLBACK_CFG;                                                // | || [A.2.1] CR_NOM  ||
  omnicode_trit_arith_cfg_t stale = nom;                                                                             // | || [A.2.1] CR_STL  ||
  omnicode_trit_arith_cfg_t hi_mod = nom;                                                                            // | || [A.2.1] CR_HMD  ||
  omnicode_trit_arith_cfg_t bad_wl = nom;                                                                            // | || [A.2.1] CR_BWL  ||
  omnicode_trit_arith_cfg_t bad_bl = nom;                                                                            // | || [A.2.1] CR_BBL  ||
  omnicode_trit_arith_cfg_t bad_pn = nom;                                                                            // | || [A.2.1] CR_BPN  ||
  omnicode_trit_arith_cfg_t no_nl = nom;                                                                             // | || [A.2.1] CR_NNL  ||
  omnicode_trit_arith_cfg_t void_r = nom;                                                                            // | || [A.2.1] CR_VDR  ||
  omnicode_trit_arith_cfg_t canary = nom;                                                                            // | || [A.2.1] CR_CNY  ||
  omnicode_trit_arith_source_t src = OMNI_TRIT_ARITH_SRC_DATA;                                                       // | || [A.2.1] CR_SRC  ||
  const omnicode_dual_rail8_t hi8 = omni_dual_rail8_make(OMNI_TRIT_ARITH_VOID_U8, 0U);                               // | || [A.2.1] CR_HI8  ||
  const omnicode_dual_rail8_t dirty8 = omni_dual_rail8_null();                                                       // | || [A.2.1] CR_DR8  ||
  omnicode_dual_rail8_t out8 = omni_dual_rail8_make(0U, 0U);                                                         // | || [A.2.1] CR_OU8  ||
  omnicode_dual_rail32_t w27_hi;                                                                                     // | || [A.2.1] CR_W2H  ||
  omnicode_dual_rail32_t w27_out = omni_dual_rail32_make(0U, 0U);                                                    // | || [A.2.1] CR_W2O  ||
  uint8_t sum = 0U;                                                                                                  // | || [A.2.1] CR_SUM  ||
  uint8_t cry = 0U;                                                                                                  // | || [A.2.1] CR_CRY  ||
  int64_t adj = 0;                                                                                                   // | || [A.2.1] CR_ADJ  ||
  int8_t wcry = 0;                                                                                                   // | || [A.2.1] CR_WCR  ||
  bool alu_ok;                                                                                                       // | || [A.2.1] CR_AOK  ||
  bool wall_ok;                                                                                                      // | || [A.2.1] CR_WOK  ||
  bool cfg_ok;                                                                                                       // | || [A.2.1] CR_COK  ||
  stale.version_tag = OMNI_TRIT_ARITH_STALE_REV4;                                                                    // | || [A.2.1] MK_STL  ||
  hi_mod.mode_mask = OMNI_TRIT_ARITH_POISON_HIGH_MODE;                                                               // | || [A.2.1] MK_HMD  ||
  bad_wl.default_wall = OMNI_TRIT_ARITH_BAD_WALL_POLICY;                                                             // | || [A.2.1] MK_BWL  ||
  bad_bl.strict_null_poison = OMNI_TRIT_ARITH_BAD_BOOL_FLAG;                                                         // | || [A.2.1] MK_BBL  ||
  bad_pn.wall_policy_pin = OMNI_TRIT_ARITH_BAD_WALL_PIN;                                                             // | || [A.2.1] MK_BPN  ||
  no_nl.mode_mask = OMNI_TRIT_ARITH_POISON_NO_NULL_LOCK;                                                             // | || [A.2.1] MK_NNL  ||
  void_r.version_tag = OMNI_TRIT_ARITH_VOID_REV32;                                                                   // | || [A.2.1] MK_VDR  ||
  canary.version_tag = OMNI_TRIT_ARITH_CANARY_TAG;                                                                   // | || [A.2.1] MK_CNY  ||
  omni_t4_full_add((uint8_t)OMNI_T4_POS1, (uint8_t)OMNI_T4_NULL, (uint8_t)OMNI_T4_ZERO, &sum, &cry);                 // | || [A.2.1] FA_NUL  ||
  alu_ok = (omni_t4_without((uint8_t)OMNI_T4_POS1, (uint8_t)OMNI_T4_NEG1) == OMNI_T4_POS1)                           // | || [A.2.1] AL_1    ||
      && (omni_t4_not_both((uint8_t)OMNI_T4_POS1, (uint8_t)OMNI_T4_POS1) == OMNI_T4_NEG1)                            // | || [A.2.1] AL_2    ||
      && (omni_t4_either((uint8_t)OMNI_T4_POS1, (uint8_t)OMNI_T4_POS1) == OMNI_T4_NEG1)                              // | || [A.2.1] AL_3    ||
      && (omni_t4_either((uint8_t)OMNI_T4_POS1, (uint8_t)OMNI_T4_NEG1) == OMNI_T4_POS1)                              // | || [A.2.1] AL_4    ||
      && (omni_t4_neither((uint8_t)OMNI_T4_NEG1, (uint8_t)OMNI_T4_NEG1) == OMNI_T4_POS1)                             // | || [A.2.1] AL_5    ||
      && (omni_t4_with((uint8_t)OMNI_T4_POS1, (uint8_t)OMNI_T4_NULL) == OMNI_T4_NULL)                                // | || [A.2.1] AL_6    ||
      && (omni_t4_or((uint8_t)OMNI_T4_NEG1, (uint8_t)OMNI_T4_NULL) == OMNI_T4_NULL)                                  // | || [A.2.1] AL_7    ||
      && (omni_t4_mul((uint8_t)OMNI_T4_ZERO, (uint8_t)OMNI_T4_NULL) == OMNI_T4_NULL)                                 // | || [A.2.1] AL_8    ||
      && (omni_t4_consensus((uint8_t)OMNI_T4_POS1, (uint8_t)OMNI_T4_POS1) == OMNI_T4_POS1)                           // | || [A.2.1] AL_8C1  ||
      && (omni_t4_consensus((uint8_t)OMNI_T4_POS1, (uint8_t)OMNI_T4_NEG1) == OMNI_T4_ZERO)                           // | || [A.2.1] AL_8C2  ||
      && (omni_t4_consensus((uint8_t)OMNI_T4_POS1, (uint8_t)OMNI_T4_NULL) == OMNI_T4_NULL)                           // | || [A.2.1] AL_8C3  ||
      && (omni_t4_accept((uint8_t)OMNI_T4_ZERO, (uint8_t)OMNI_T4_NEG1) == OMNI_T4_NEG1)                              // | || [A.2.1] AL_8A1  ||
      && (omni_t4_accept((uint8_t)OMNI_T4_POS1, (uint8_t)OMNI_T4_NEG1) == OMNI_T4_POS1)                              // | || [A.2.1] AL_8A2  ||
      && (omni_t4_accept((uint8_t)OMNI_T4_POS1, (uint8_t)OMNI_T4_NULL) == OMNI_T4_NULL)                              // | || [A.2.1] AL_8A3  ||
      && (sum == (uint8_t)OMNI_T4_NULL) && (cry == (uint8_t)OMNI_T4_NULL);                                           // | || [A.2.1] AL_9    ||
  omni_t4_full_add((uint8_t)OMNI_T4_POS1, (uint8_t)OMNI_T4_POS1, (uint8_t)OMNI_T4_POS1, &sum, &cry);                 // | || [A.2.1] FA_P3   ||
  alu_ok = alu_ok && (sum == (uint8_t)OMNI_T4_ZERO) && (cry == (uint8_t)OMNI_T4_POS1);                               // | || [A.2.1] AL_10   ||
  wall_ok = (omni_wall_apply_i64(0, 0U, OMNI_WALL_TRAP, &adj, OMNI_NULL) == OMNI_TRIT_ERR_OVERFLOW)                  // | || [A.2.1] WL_1    ||
      && (omni_wall_apply_i64(                                                                                       // | || [A.2.1] WL_2A   ||
              0, OMNI_TRIT_ARITH_BAD_WINDOW_HI, OMNI_WALL_TRAP, &adj, OMNI_NULL)                                     // | || [A.2.1] WL_2B   ||
          == OMNI_TRIT_ERR_OVERFLOW)                                                                                 // | || [A.2.1] WL_2C   ||
      && (omni_wall_apply_raw_i64(                                                                                   // | || [A.2.1] WL_3A   ||
              0, (uint8_t)OMNI_TRIBBLE3_TRITS, OMNI_TRIT_ARITH_BAD_WALL_POLICY, &adj, OMNI_NULL)                     // | || [A.2.1] WL_3B   ||
          == OMNI_TRIT_ERR_PARITY)                                                                                   // | || [A.2.1] WL_3D   ||
      && (omni_wall_apply_i64(                                                                                       // | || [A.2.1] WL_4A   ||
              OMNI_TRIT_ARITH_PROBE_TRIB_OVF, (uint8_t)OMNI_TRIBBLE3_TRITS,                                          // | || [A.2.1] WL_4B   ||
              OMNI_WALL_TRAP, &adj, OMNI_NULL)                                                                       // | || [A.2.1] WL_4C   ||
          == OMNI_TRIT_ERR_OVERFLOW)                                                                                 // | || [A.2.1] WL_4D   ||
      && (omni_wall_apply_i64(                                                                                       // | || [A.2.1] WL_5A   ||
              OMNI_TRIT_ARITH_PROBE_TRIB_OVF, (uint8_t)OMNI_TRIBBLE3_TRITS,                                          // | || [A.2.1] WL_5B   ||
              OMNI_WALL_HOLD, &adj, OMNI_NULL)                                                                       // | || [A.2.1] WL_5C   ||
          == OMNI_TRIT_OK)                                                                                           // | || [A.2.1] WL_5D   ||
      && (adj == (int64_t)OMNI_TRIBBLE3_SIGNED_MAX)                                                                  // | || [A.2.1] WL_5E   ||
      && (omni_wall_apply_i64(                                                                                       // | || [A.2.1] WL_6A   ||
              OMNI_TRIT_ARITH_PROBE_TRIB_OVF, (uint8_t)OMNI_TRIBBLE3_TRITS,                                          // | || [A.2.1] WL_6B   ||
              OMNI_WALL_CARRY, &adj, &wcry)                                                                          // | || [A.2.1] WL_6C   ||
          == OMNI_TRIT_OK)                                                                                           // | || [A.2.1] WL_6D   ||
      && (adj == (int64_t)OMNI_TRIBBLE3_SIGNED_MIN) && (wcry == (int8_t)OMNI_TRIT_ARITH_CARRY_POS1)                  // | || [A.2.1] WL_6E   ||
      && (omni_dual_rail8_add(hi8, hi8, OMNI_WALL_TRAP, &out8, &wcry) == OMNI_TRIT_ERR_OVERFLOW)                     // | || [A.2.1] WL_7    ||
      && omni_dual_rail8_has_null(out8)                                                                              // | || [A.2.1] WL_8    ||
      && (omni_dual_rail8_add(dirty8, hi8, OMNI_WALL_WRAP, &out8, &wcry) == OMNI_TRIT_ERR_NULL)                      // | || [A.2.1] WL_9    ||
      && (wcry == 0)                                                                                                 // | || [A.2.1] WL_9Z   ||
      && (omni_word27_encode_i64(OMNI_WORD27_SIGNED_MAX, &w27_hi) == OMNI_TRIT_OK)                                   // | || [A.2.1] WL_10   ||
      && (omni_word27_add(w27_hi, w27_hi, OMNI_WALL_TRAP, &w27_out, &wcry)                                           // | || [A.2.1] WL_11A  ||
          == OMNI_TRIT_ERR_OVERFLOW)                                                                                 // | || [A.2.1] WL_11B  ||
      && omni_dual_rail32_has_null(w27_out)                                                                          // | || [A.2.1] WL_12   ||
      && (omni_word27_div_mod(w27_hi, omni_dual_rail32_make(0U, 0U), &w27_out, OMNI_NULL)                            // | || [A.2.1] WL_13A  ||
          == OMNI_TRIT_ERR_DIV_ZERO)                                                                                 // | || [A.2.1] WL_13B  ||
      && omni_dual_rail32_has_null(w27_out)                                                                          // | || [A.2.1] WL_13C  ||
      && (omni_word27_div_mod(omni_dual_rail32_null(), w27_hi, &w27_out, OMNI_NULL)                                  // | || [A.2.1] WL_14A  ||
          == OMNI_TRIT_ERR_NULL)                                                                                     // | || [A.2.1] WL_14   ||
      && (omni_dual_rail16_div_mod(                                                                                  // | || [A.2.1] WL_15A  ||
              omni_dual_rail16_make(1U, 0U), omni_dual_rail16_make(0U, 0U), OMNI_NULL, OMNI_NULL)                    // | || [A.2.1] WL_15B  ||
          == OMNI_TRIT_ERR_DIV_ZERO)                                                                                 // | || [A.2.1] WL_15C  ||
      && (omni_word27_mul(w27_hi, w27_hi, OMNI_WALL_TRAP, &w27_out, &wcry)                                           // | || [A.2.1] WL_16A1 ||
          == OMNI_TRIT_ERR_OVERFLOW)                                                                                 // | || [A.2.1] WL_16A2 ||
      && omni_dual_rail32_has_null(w27_out)                                                                          // | || [A.2.1] WL_16B  ||
      && (omni_word27_shl(omni_dual_rail32_null(), 1U, &w27_out) == OMNI_TRIT_ERR_NULL)                              // | || [A.2.1] WL_17A  ||
      && (omni_word27_shr(omni_dual_rail32_make(OMNI_TRIT_CODEC_PROBE_W27_DIRTY, 0U), 1U, &w27_out)                  // | || [A.2.1] WL_17B  ||
          == OMNI_TRIT_ERR_NULL);                                                                                    // | || [A.2.1] WL_17C  ||
  cfg_ok = (omni_trit_arith_validate_cfg((const omnicode_trit_arith_cfg_t *)OMNI_NULL)                               // | || [A.2.1] CF_N1   ||
          == OMNI_TRIT_ARITH_ROLLBACK)                                                                               // | || [A.2.1] CF_N2   ||
      && (omni_trit_arith_resolve_cfg(&stale, &canary, &src) == OMNI_TRIT_ARITH_ROLLBACK)                            // | || [A.2.1] CF_ST   ||
      && (omni_trit_arith_resolve_cfg(&hi_mod, &canary, &src) == OMNI_TRIT_ARITH_ROLLBACK)                           // | || [A.2.1] CF_HM   ||
      && (omni_trit_arith_resolve_cfg(&bad_wl, &canary, &src) == OMNI_TRIT_ARITH_ROLLBACK)                           // | || [A.2.1] CF_BW   ||
      && (omni_trit_arith_resolve_cfg(&bad_bl, &canary, &src) == OMNI_TRIT_ARITH_ROLLBACK)                           // | || [A.2.1] CF_BB   ||
      && (omni_trit_arith_resolve_cfg(&bad_pn, &canary, &src) == OMNI_TRIT_ARITH_ROLLBACK)                           // | || [A.2.1] CF_BP   ||
      && (omni_trit_arith_resolve_cfg(&no_nl, &canary, &src) == OMNI_TRIT_ARITH_HALT)                                // | || [A.2.1] CF_NN   ||
      && (omni_trit_arith_resolve_cfg(&void_r, &canary, &src) == OMNI_TRIT_ARITH_HALT)                               // | || [A.2.1] CF_VD   ||
      && (omni_trit_arith_resolve_cfg(&no_nl, (omnicode_trit_arith_cfg_t *)OMNI_NULL, &src)                          // | || [A.2.1] CF_D1   ||
          == OMNI_TRIT_ARITH_HALT)                                                                                   // | || [A.2.1] CF_D2   ||
      && (omni_trit_arith_resolve_cfg(&nom, (omnicode_trit_arith_cfg_t *)OMNI_NULL, &src)                            // | || [A.2.1] CF_D3   ||
          == OMNI_TRIT_ARITH_ROLLBACK)                                                                               // | || [A.2.1] CF_D4   ||
      && (canary.version_tag == OMNI_TRIT_ARITH_CANARY_TAG) && (src == OMNI_TRIT_ARITH_SRC_DATA);                    // | || [A.2.1] CF_CNY  ||
  return alu_ok && wall_ok && cfg_ok;                                                                              // ==| || [A.2.1] CR_RET  ||
}                                                                                                                    // | || [A.2.1] END_CR  ||
/** @brief Section 2 Never-Fail gate: executes fault-inversion core once (+1 PROCEED or -2 HALT). */                 // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_trit_arith_status                                                         // | || [A.2.1] RET_S2  ||
omni_trit_arith_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                // | || [A.2.1] FN_S2   ||
  OMNI_TRIPWIRE_GATE(omni_trit_arith_sec2_core_(), OMNI_TRIT_ARITH_HALT);                                            // | || [A.2.1] S2_TRP  ||
  return OMNI_TRIT_ARITH_PROCEED;                                                                                  // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Preserved Leaf 2 boolean self-audit for trit.h & unit drivers (1x sec2 core). */                          // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_trit_arith_self_audit(void) OMNI_NOEXCEPT {                                   // | || [A.2.1] FN_SA   ||
  return omni_trit_arith_sec2_core_();                                                                             // ==| || [A.2.1] SA_RET  ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Catch/Throw/Tripwire Gates & Preserved Status Triad | Z=0 TRIAD ]-------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks OMNI_TRIPWIRE pin & evaluates policy/status triad gates through 1x sec2 core.                 | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps status_gate (+1/-1/-2) & policy triad_gate (+1/0/-1/-2) deterministic without double-audits.  | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 runs OMNI_TRIPWIRE, triad_gate_core_, cfg_triad_gate & preserved omni_trit_arith_triad_gate.  | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (triad ok) | 0=AWAIT (fallback/narrow) | -1=ROLLBACK (stale/ovf) | NULL=HALT (poison)   | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Compile-Time Tripwire, Single-Pass Policy Triad Gate & Preserved Status Triad Gate ]--------------- | || [A.3.1] GATES   ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WR_OPN  ||
    OMNI_TRIT_ARITH_INTERFACE_REV == OMNI_U_CONST(5),                                                                // | || [A.3.1] WR_CND  ||
    trit_arith_rev5_wire,                                                                                            // | || [A.3.1] WR_NAM  ||
    "Tripwire: Floor 2C trit/arith.h must pin Rev 5 cleanly"                                                         // | || [A.3.1] WR_MSG  ||
);                                                                                                                 // ==| || [A.3.1] WR_END  ||
/** @brief Internal single-pass Leaf 2 policy triad gate reusing precomputed sec2_ok cleanly. */                     // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_trit_arith_status omni_trit_arith_triad_gate_core_(                       // | || [A.3.1] FN_TGC1 ||
    const omnicode_trit_arith_cfg_t *cfg,                                                                            // | || [A.3.1] FN_TGC2 ||
    omnicode_trit_arith_source_t caller_src,                                                                         // | || [A.3.1] FN_TGC2S||
    bool sec2_ok,                                                                                                    // | || [A.3.1] FN_TGC3 ||
    omnicode_trit_arith_cfg_t *OMNI_RESTRICT out_cfg,                                                                // | || [A.3.1] FN_TGC4 ||
    omnicode_trit_arith_source_t *OMNI_RESTRICT out_src                                                              // | || [A.3.1] FN_TGC5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGC6 ||
  omnicode_trit_arith_cfg_t tmp = OMNI_TRIT_ARITH_DEFAULT_CFG;                                                       // | || [A.3.1] TGC_TMP ||
  omnicode_trit_arith_source_t src = OMNI_TRIT_ARITH_SRC_FALLBACK;                                                   // | || [A.3.1] TGC_SRC ||
  enum omnicode_trit_arith_status st;                                                                                // | || [A.3.1] TGC_ST  ||
  OMNI_TRIPWIRE_GATE(sec2_ok, OMNI_TRIT_ARITH_HALT);                                                                 // | || [A.3.1] TGC_WR  ||
  st = omni_trit_arith_resolve_cfg_from(cfg, caller_src, &tmp, &src);                                                // | || [A.3.1] TGC_RES ||
  OMNI_TRIPWIRE_GATE(st != OMNI_TRIT_ARITH_HALT, OMNI_TRIT_ARITH_HALT);                                              // | || [A.3.1] TGC_HLT ||
  OMNI_THROW_IF(st == OMNI_TRIT_ARITH_ROLLBACK, OMNI_TRIT_ARITH_ROLLBACK);                                           // | || [A.3.1] TGC_THW ||
  if (out_cfg != OMNI_NULL) { *out_cfg = tmp; }                                                                      // | || [A.3.1] TGC_OCF ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [A.3.1] TGC_OSR ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.3.1] TGC_RT1 ||
      st == OMNI_TRIT_ARITH_PROCEED, OMNI_TRIT_ARITH_PROCEED, OMNI_TRIT_ARITH_AWAIT);                              // ==| || [A.3.1] TGC_RT2 ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Live 4-Signal Quad policy triad gate for omnicode_trit_arith_cfg_t (+1/0/-1/-2). */                       // | || [A.3.1] DOC_CFG ||
OMNI_NODISCARD static inline enum omnicode_trit_arith_status                                                         // | || [A.3.1] RET_CFG ||
omni_trit_arith_cfg_triad_gate(const omnicode_trit_arith_cfg_t *cfg) OMNI_NOEXCEPT {                                 // | || [A.3.1] FN_CFG  ||
  return omni_trit_arith_triad_gate_core_(                                                                           // | || [A.3.1] CFG_DL1 ||
      cfg, OMNI_TRIT_ARITH_SRC_DATA, omni_trit_arith_sec2_core_(),                                                   // | || [A.3.1] CFG_DL2 ||
      (omnicode_trit_arith_cfg_t *)OMNI_NULL, (omnicode_trit_arith_source_t *)OMNI_NULL);                          // ==| || [A.3.1] CFG_DL3 ||
}                                                                                                                    // | || [A.3.1] END_CFG ||
/** @brief Internal status triad core mapping omnicode_trit_status to +1 / -1 / -2 cleanly. */                       // | || [A.3.1] DOC_SGC ||
OMNI_NODISCARD static inline int omni_trit_arith_status_gate_core_(                                                  // | || [A.3.1] FN_SGC1 ||
    enum omnicode_trit_status st, bool sec2_ok                                                                       // | || [A.3.1] FN_SGC2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_SGC3 ||
  OMNI_TRIPWIRE_GATE(sec2_ok, (int)OMNI_TRIT_ARITH_HALT);                                                            // | || [A.3.1] SGC_WR  ||
  OMNI_THROW_IF(st == OMNI_TRIT_ERR_NULL, (int)OMNI_TRIT_ARITH_HALT);                                                // | || [A.3.1] SGC_HLT ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.3.1] SGC_CT1 ||
      st == OMNI_TRIT_OK, (int)OMNI_TRIT_ARITH_PROCEED, (int)OMNI_TRIT_ARITH_ROLLBACK);                            // ==| || [A.3.1] SGC_CT2 ||
}                                                                                                                    // | || [A.3.1] END_SGC ||
/** @brief Preserved status triad gate: +1 (OK), -1 (OVF/PARITY/DIV0), or -2 (NULL/audit). */                        // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline int                                                                                     // | || [A.3.1] RET_TG  ||
omni_trit_arith_triad_gate(enum omnicode_trit_status st) OMNI_NOEXCEPT {                                             // | || [A.3.1] FN_TG   ||
  return omni_trit_arith_status_gate_core_(st, omni_trit_arith_sec2_core_());                                      // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up SWAR, INT64 Wall & Word27 Emergence + DAR_MAP | Z=0 EMERGENCE ]--------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Verifies 16-state De Morgan & SWAR parity, INT64_MAX/MIN walls, DualRail2..16/Word27 & DAR_MAP.     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves 64-lane SWAR equals scalar T4 on all 16 pairs and wall wrap never hits signed-overflow UB.   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 runs exhaustive 4x4 SWAR/INT64/Word27 edge_probe(); A.4.2 maps DAR to trit.toml 0x028D..93.   | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (SWAR/INT64/W27 ok) | 0=AWAIT (hold) | -1=ROLLBACK (0xF9 diff) | NULL=HALT (0xF3 trip)  | || [A.4] T4_COND   ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF9/0xF4 RBK) | NULL:TRIPWIRE (0xF3 HALT)  | || [A.4] SIG_QUD   ||
// || | ---[ A.4.1: Exhaustive 16-Pair SWAR/De Morgan, INT64 Wall & Multi-Rung Emergence Probe ]----------------------- | || [A.4.1] PROBE   ||
/** @brief Section 4 emergence probe across 16 T4 pairs, SWAR, INT64 walls & Word27 math. */                         // | || [A.4.1] DOC_EP  ||
OMNI_NODISCARD static inline enum omnicode_trit_arith_status                                                         // | || [A.4.1] RET_EP  ||
omni_trit_arith_edge_probe(void) OMNI_NOEXCEPT {                                                                     // | || [A.4.1] FN_EP   ||
  const omnicode_trit_arith_cfg_t def_c = OMNI_TRIT_ARITH_DEFAULT_CFG;                                               // | || [A.4.1] EP_DEF  ||
  const omnicode_trit_arith_cfg_t flb_c = OMNI_TRIT_ARITH_FALLBACK_CFG;                                              // | || [A.4.1] EP_FLB  ||
  omnicode_trit_arith_cfg_t nrw_c = flb_c;                                                                           // | || [A.4.1] EP_NRW  ||
  omnicode_trit_arith_cfg_t bad_c = flb_c;                                                                           // | || [A.4.1] EP_BAD  ||
  omnicode_trit_arith_cfg_t psn_c = flb_c;                                                                           // | || [A.4.1] EP_PSN  ||
  uint64_t a64_p = 0ULL;                                                                                             // | || [A.4.1] EP_A64P ||
  uint64_t a64_n = 0ULL;                                                                                             // | || [A.4.1] EP_A64N ||
  uint64_t b64_p = 0ULL;                                                                                             // | || [A.4.1] EP_B64P ||
  uint64_t b64_n = 0ULL;                                                                                             // | || [A.4.1] EP_B64N ||
  omnicode_dual_rail64_t w64;                                                                                        // | || [A.4.1] EP_W64  ||
  omnicode_dual_rail64_t o64;                                                                                        // | || [A.4.1] EP_O64  ||
  omnicode_dual_rail64_t c64;                                                                                        // | || [A.4.1] EP_C64  ||
  omnicode_dual_rail64_t a64_ac;                                                                                     // | || [A.4.1] EP_A64  ||
  omnicode_dual_rail32_t w32;                                                                                        // | || [A.4.1] EP_W32  ||
  omnicode_dual_rail32_t o32;                                                                                        // | || [A.4.1] EP_O32  ||
  omnicode_dual_rail32_t c32;                                                                                        // | || [A.4.1] EP_C32  ||
  omnicode_dual_rail32_t a32_ac;                                                                                     // | || [A.4.1] EP_A32  ||
  omnicode_dual_rail8_t w8;                                                                                          // | || [A.4.1] EP_W8   ||
  omnicode_dual_rail8_t o8;                                                                                          // | || [A.4.1] EP_O8   ||
  omnicode_dual_rail8_t c8;                                                                                          // | || [A.4.1] EP_C8   ||
  omnicode_dual_rail8_t a8_ac;                                                                                       // | || [A.4.1] EP_A8   ||
  omnicode_dual_rail2_t d2_a;                                                                                        // | || [A.4.1] EP_D2A  ||
  omnicode_dual_rail2_t d2_b;                                                                                        // | || [A.4.1] EP_D2B  ||
  omnicode_dual_rail2_t d2_r;                                                                                        // | || [A.4.1] EP_D2R  ||
  omnicode_dual_rail4_t d4_a;                                                                                        // | || [A.4.1] EP_D4A  ||
  omnicode_dual_rail4_t d4_r;                                                                                        // | || [A.4.1] EP_D4R  ||
  omnicode_dual_rail8_t d8_a;                                                                                        // | || [A.4.1] EP_D8A  ||
  omnicode_dual_rail8_t d8_b;                                                                                        // | || [A.4.1] EP_D8B  ||
  omnicode_dual_rail8_t d8_r;                                                                                        // | || [A.4.1] EP_D8R  ||
  omnicode_dual_rail16_t d16_a;                                                                                      // | || [A.4.1] EP_16A  ||
  omnicode_dual_rail16_t d16_b;                                                                                      // | || [A.4.1] EP_16B  ||
  omnicode_dual_rail16_t d16_r;                                                                                      // | || [A.4.1] EP_16R  ||
  omnicode_dual_rail32_t w27_a;                                                                                      // | || [A.4.1] EP_27A  ||
  omnicode_dual_rail32_t w27_b;                                                                                      // | || [A.4.1] EP_27B  ||
  omnicode_dual_rail32_t w27_r;                                                                                      // | || [A.4.1] EP_27R  ||
  int8_t s8 = 0;                                                                                                     // | || [A.4.1] EP_S8   ||
  int16_t s16 = 0;                                                                                                   // | || [A.4.1] EP_S16  ||
  int32_t s32 = 0;                                                                                                   // | || [A.4.1] EP_S32  ||
  int64_t s64 = 0;                                                                                                   // | || [A.4.1] EP_S64  ||
  int8_t cr = 0;                                                                                                     // | || [A.4.1] EP_CR   ||
  uint8_t sb_d = 0U;                                                                                                 // | || [A.4.1] EP_SBD  ||
  uint8_t sb_b = 0U;                                                                                                 // | || [A.4.1] EP_SBB  ||
  unsigned int ia;                                                                                                   // | || [A.4.1] EP_IA   ||
  unsigned int ib;                                                                                                   // | || [A.4.1] EP_IB   ||
  bool swar_ok = true;                                                                                               // | || [A.4.1] EP_SOK  ||
  bool wall_ok;                                                                                                      // | || [A.4.1] EP_WOK  ||
  bool multi_ok;                                                                                                     // | || [A.4.1] EP_MOK  ||
  bool gate_ok;                                                                                                      // | || [A.4.1] EP_GOK  ||
  nrw_c.mode_mask = OMNI_TRIT_ARITH_NARROWED_MODE;                                                                   // | || [A.4.1] MK_NRW  ||
  bad_c.version_tag = OMNI_TRIT_ARITH_STALE_REV4;                                                                    // | || [A.4.1] MK_BAD  ||
  psn_c.mode_mask = OMNI_TRIT_ARITH_POISON_NO_NULL_LOCK;                                                             // | || [A.4.1] MK_PSN  ||
  for (ia = 0U; ia < (unsigned int)OMNI_TRIT_ARITH_T4_STATE_COUNT; ++ia) {                                           // | || [A.4.1] LP_A    ||
    for (ib = 0U; ib < (unsigned int)OMNI_TRIT_ARITH_T4_STATE_COUNT; ++ib) {                                         // | || [A.4.1] LP_B    ||
      const unsigned int lane = (ia * (unsigned int)OMNI_TRIT_ARITH_T4_STATE_COUNT) + ib;                            // | || [A.4.1] LP_LN   ||
      const uint8_t na = (uint8_t)omni_t4_negate((uint8_t)ia);                                                       // | || [A.4.1] LP_NA   ||
      const uint8_t nb = (uint8_t)omni_t4_negate((uint8_t)ib);                                                       // | || [A.4.1] LP_NB   ||
      if ((omni_t4_neither((uint8_t)ia, (uint8_t)ib) != omni_t4_with(na, nb))                                        // | || [A.4.1] LP_DM1  ||
          || (omni_t4_not_both((uint8_t)ia, (uint8_t)ib) != omni_t4_or(na, nb))) {                                   // | || [A.4.1] LP_DM2  ||
        swar_ok = false;                                                                                             // | || [A.4.1] LP_DMNO ||
      }                                                                                                              // | || [A.4.1] LP_EDM  ||
      a64_p |= ((uint64_t)(ia & (unsigned int)OMNI_TRIT_TYPES_BIT_MASK1)) << lane;                                   // | || [A.4.1] LP_AP   ||
      a64_n |= ((uint64_t)((ia >> (unsigned int)OMNI_TRIT_TYPES_RAIL_SHIFT)                                          // | || [A.4.1] LP_AN1  ||
                           & (unsigned int)OMNI_TRIT_TYPES_BIT_MASK1))                                               // | || [A.4.1] LP_AN2  ||
          << lane;                                                                                                   // | || [A.4.1] LP_AN3  ||
      b64_p |= ((uint64_t)(ib & (unsigned int)OMNI_TRIT_TYPES_BIT_MASK1)) << lane;                                   // | || [A.4.1] LP_BP   ||
      b64_n |= ((uint64_t)((ib >> (unsigned int)OMNI_TRIT_TYPES_RAIL_SHIFT)                                          // | || [A.4.1] LP_BN1  ||
                           & (unsigned int)OMNI_TRIT_TYPES_BIT_MASK1))                                               // | || [A.4.1] LP_BN2  ||
          << lane;                                                                                                   // | || [A.4.1] LP_BN3  ||
    }                                                                                                                // | || [A.4.1] ELP_B   ||
  }                                                                                                                  // | || [A.4.1] ELP_A   ||
  w64 = omni_dual_rail64_with(                                                                                       // | || [A.4.1] SW_64W1 ||
      omni_dual_rail64_make(a64_p, a64_n), omni_dual_rail64_make(b64_p, b64_n));                                     // | || [A.4.1] SW_64W2 ||
  o64 = omni_dual_rail64_or(                                                                                         // | || [A.4.1] SW_64O1 ||
      omni_dual_rail64_make(a64_p, a64_n), omni_dual_rail64_make(b64_p, b64_n));                                     // | || [A.4.1] SW_64O2 ||
  c64 = omni_dual_rail64_consensus(                                                                                  // | || [A.4.1] SW_64C1 ||
      omni_dual_rail64_make(a64_p, a64_n), omni_dual_rail64_make(b64_p, b64_n));                                     // | || [A.4.1] SW_64C2 ||
  a64_ac = omni_dual_rail64_accept(                                                                                  // | || [A.4.1] SW_64A1 ||
      omni_dual_rail64_make(a64_p, a64_n), omni_dual_rail64_make(b64_p, b64_n));                                     // | || [A.4.1] SW_64A2 ||
  w32 = omni_dual_rail32_with(                                                                                       // | || [A.4.1] SW_32W1 ||
      omni_dual_rail32_make((uint32_t)a64_p, (uint32_t)a64_n),                                                       // | || [A.4.1] SW_32W2 ||
      omni_dual_rail32_make((uint32_t)b64_p, (uint32_t)b64_n));                                                      // | || [A.4.1] SW_32W3 ||
  o32 = omni_dual_rail32_or(                                                                                         // | || [A.4.1] SW_32O1 ||
      omni_dual_rail32_make((uint32_t)a64_p, (uint32_t)a64_n),                                                       // | || [A.4.1] SW_32O2 ||
      omni_dual_rail32_make((uint32_t)b64_p, (uint32_t)b64_n));                                                      // | || [A.4.1] SW_32O3 ||
  c32 = omni_dual_rail32_consensus(                                                                                  // | || [A.4.1] SW_32C1 ||
      omni_dual_rail32_make((uint32_t)a64_p, (uint32_t)a64_n),                                                       // | || [A.4.1] SW_32C2 ||
      omni_dual_rail32_make((uint32_t)b64_p, (uint32_t)b64_n));                                                      // | || [A.4.1] SW_32C3 ||
  a32_ac = omni_dual_rail32_accept(                                                                                  // | || [A.4.1] SW_32A1 ||
      omni_dual_rail32_make((uint32_t)a64_p, (uint32_t)a64_n),                                                       // | || [A.4.1] SW_32A2 ||
      omni_dual_rail32_make((uint32_t)b64_p, (uint32_t)b64_n));                                                      // | || [A.4.1] SW_32A3 ||
  w8 = omni_dual_rail8_with(                                                                                         // | || [A.4.1] SW_8W1  ||
      omni_dual_rail8_make((uint8_t)a64_p, (uint8_t)a64_n),                                                          // | || [A.4.1] SW_8W2  ||
      omni_dual_rail8_make((uint8_t)b64_p, (uint8_t)b64_n));                                                         // | || [A.4.1] SW_8W3  ||
  o8 = omni_dual_rail8_or(                                                                                           // | || [A.4.1] SW_8O1  ||
      omni_dual_rail8_make((uint8_t)a64_p, (uint8_t)a64_n),                                                          // | || [A.4.1] SW_8O2  ||
      omni_dual_rail8_make((uint8_t)b64_p, (uint8_t)b64_n));                                                         // | || [A.4.1] SW_8O3  ||
  c8 = omni_dual_rail8_consensus(                                                                                    // | || [A.4.1] SW_8C1  ||
      omni_dual_rail8_make((uint8_t)a64_p, (uint8_t)a64_n),                                                          // | || [A.4.1] SW_8C2  ||
      omni_dual_rail8_make((uint8_t)b64_p, (uint8_t)b64_n));                                                         // | || [A.4.1] SW_8C3  ||
  a8_ac = omni_dual_rail8_accept(                                                                                    // | || [A.4.1] SW_8A1  ||
      omni_dual_rail8_make((uint8_t)a64_p, (uint8_t)a64_n),                                                          // | || [A.4.1] SW_8A2  ||
      omni_dual_rail8_make((uint8_t)b64_p, (uint8_t)b64_n));                                                         // | || [A.4.1] SW_8A3  ||
  for (ia = 0U; ia < (unsigned int)OMNI_TRIT_ARITH_T4_STATE_COUNT; ++ia) {                                           // | || [A.4.1] VLP_A   ||
    for (ib = 0U; ib < (unsigned int)OMNI_TRIT_ARITH_T4_STATE_COUNT; ++ib) {                                         // | || [A.4.1] VLP_B   ||
      const uint8_t ln = (uint8_t)((ia * (unsigned int)OMNI_TRIT_ARITH_T4_STATE_COUNT) + ib);                        // | || [A.4.1] VLP_LN  ||
      const enum omnicode_t4_trit ew = omni_t4_with((uint8_t)ia, (uint8_t)ib);                                       // | || [A.4.1] VLP_EW  ||
      const enum omnicode_t4_trit eo = omni_t4_or((uint8_t)ia, (uint8_t)ib);                                         // | || [A.4.1] VLP_EO  ||
      const enum omnicode_t4_trit ec = omni_t4_consensus((uint8_t)ia, (uint8_t)ib);                                  // | || [A.4.1] VLP_EC  ||
      const enum omnicode_t4_trit ea = omni_t4_accept((uint8_t)ia, (uint8_t)ib);                                     // | || [A.4.1] VLP_EA  ||
      if ((omni_dual_rail64_get(w64, ln) != ew) || (omni_dual_rail64_get(o64, ln) != eo)                             // | || [A.4.1] VLP_64  ||
          || (omni_dual_rail64_get(c64, ln) != ec) || (omni_dual_rail64_get(a64_ac, ln) != ea)                       // | || [A.4.1] VLP_64B ||
          || (omni_dual_rail32_get(w32, ln) != ew) || (omni_dual_rail32_get(o32, ln) != eo)                          // | || [A.4.1] VLP_32  ||
          || (omni_dual_rail32_get(c32, ln) != ec) || (omni_dual_rail32_get(a32_ac, ln) != ea)) {                    // | || [A.4.1] VLP_32B ||
        swar_ok = false;                                                                                             // | || [A.4.1] VLP_64N ||
      }                                                                                                              // | || [A.4.1] VLP_E64 ||
      if ((ln < (uint8_t)OMNI_DUAL_RAIL8_TRITS)                                                                      // | || [A.4.1] VLP_8A  ||
          && ((omni_dual_rail8_get(w8, ln) != ew) || (omni_dual_rail8_get(o8, ln) != eo)                             // | || [A.4.1] VLP_8B  ||
              || (omni_dual_rail8_get(c8, ln) != ec) || (omni_dual_rail8_get(a8_ac, ln) != ea))) {                   // | || [A.4.1] VLP_8C  ||
        swar_ok = false;                                                                                             // | || [A.4.1] VLP_8N  ||
      }                                                                                                              // | || [A.4.1] VLP_E8  ||
    }                                                                                                                // | || [A.4.1] EVLP_B  ||
  }                                                                                                                  // | || [A.4.1] EVLP_A  ||
  omni_t4_sub((uint8_t)OMNI_T4_NEG1, (uint8_t)OMNI_T4_POS1, (uint8_t)OMNI_T4_POS1, &sb_d, &sb_b);                    // | || [A.4.1] SB_RUN  ||
  swar_ok = swar_ok && (sb_d == (uint8_t)OMNI_T4_ZERO) && (sb_b == (uint8_t)OMNI_T4_NEG1);                           // | || [A.4.1] SB_CHK  ||
  wall_ok = (omni_wall_apply_i64(                                                                                    // | || [A.4.1] I64_MX1 ||
                 OMNI_TRIT_ARITH_PROBE_I64_MAX, (uint8_t)OMNI_WORD27_TRITS,                                          // | || [A.4.1] I64_M2A ||
                 OMNI_WALL_CARRY, &s64, &cr)                                                                         // | || [A.4.1] I64_M2B ||
             == OMNI_TRIT_OK)                                                                                        // | || [A.4.1] I64_MX3 ||
      && (s64 >= -OMNI_WORD27_SIGNED_MAX) && (s64 <= OMNI_WORD27_SIGNED_MAX)                                         // | || [A.4.1] I64_MX4 ||
      && (cr == (int8_t)OMNI_TRIT_ARITH_CARRY_POS1)                                                                  // | || [A.4.1] I64_MX5 ||
      && (omni_wall_apply_i64(                                                                                       // | || [A.4.1] I64_MN1 ||
              OMNI_TRIT_ARITH_PROBE_I64_MIN, (uint8_t)OMNI_WORD27_TRITS, OMNI_WALL_CARRY, &s64, &cr)                 // | || [A.4.1] I64_MN2 ||
          == OMNI_TRIT_OK)                                                                                           // | || [A.4.1] I64_MN3 ||
      && (s64 >= -OMNI_WORD27_SIGNED_MAX) && (s64 <= OMNI_WORD27_SIGNED_MAX)                                         // | || [A.4.1] I64_MN4 ||
      && (cr == (int8_t)OMNI_TRIT_ARITH_CARRY_NEG1)                                                                  // | || [A.4.1] I64_MN5 ||
      && (omni_wall_apply_i64(                                                                                       // | || [A.4.1] I64_HD1 ||
              OMNI_TRIT_ARITH_PROBE_I64_MIN, (uint8_t)OMNI_WORD27_TRITS, OMNI_WALL_HOLD, &s64, &cr)                  // | || [A.4.1] I64_HD2 ||
          == OMNI_TRIT_OK)                                                                                           // | || [A.4.1] I64_HD3 ||
      && (s64 == -OMNI_WORD27_SIGNED_MAX) && (cr == 0);                                                              // | || [A.4.1] I64_HD4 ||
  multi_ok = (omni_dual_rail2_encode_i8((int8_t)OMNI_DUAL_RAIL2_SIGNED_MAX, &d2_a) == OMNI_TRIT_OK)                  // | || [A.4.1] MR_2E1  ||
      && (omni_dual_rail2_encode_i8(1, &d2_b) == OMNI_TRIT_OK)                                                       // | || [A.4.1] MR_2E2  ||
      && (omni_dual_rail2_add(d2_a, d2_b, OMNI_WALL_CARRY, &d2_r, &cr) == OMNI_TRIT_OK)                              // | || [A.4.1] MR_2A   ||
      && (omni_dual_rail2_decode_i8(d2_r, &s8) == OMNI_TRIT_OK)                                                      // | || [A.4.1] MR_2D   ||
      && (s8 == -(int8_t)OMNI_DUAL_RAIL2_SIGNED_MAX) && (cr == (int8_t)OMNI_TRIT_ARITH_CARRY_POS1)                   // | || [A.4.1] MR_2C   ||
      && (omni_dual_rail2_sub(d2_a, d2_a, OMNI_WALL_TRAP, &d2_r, &cr) == OMNI_TRIT_OK)                               // | || [A.4.1] MR_2S   ||
      && (omni_dual_rail2_decode_i8(d2_r, &s8) == OMNI_TRIT_OK) && (s8 == 0)                                         // | || [A.4.1] MR_2SZ  ||
      && (omni_dual_rail4_encode_i8((int8_t)OMNI_DUAL_RAIL4_SIGNED_MAX, &d4_a) == OMNI_TRIT_OK)                      // | || [A.4.1] MR_4E   ||
      && (omni_dual_rail4_add(d4_a, d4_a, OMNI_WALL_HOLD, &d4_r, &cr) == OMNI_TRIT_OK)                               // | || [A.4.1] MR_4A   ||
      && (omni_dual_rail4_decode_i8(d4_r, &s8) == OMNI_TRIT_OK)                                                      // | || [A.4.1] MR_4D   ||
      && (s8 == (int8_t)OMNI_DUAL_RAIL4_SIGNED_MAX)                                                                  // | || [A.4.1] MR_4C   ||
      && (omni_dual_rail4_sub(d4_a, d4_a, OMNI_WALL_TRAP, &d4_r, &cr) == OMNI_TRIT_OK)                               // | || [A.4.1] MR_4S   ||
      && (omni_dual_rail4_decode_i8(d4_r, &s8) == OMNI_TRIT_OK) && (s8 == 0)                                         // | || [A.4.1] MR_4SZ  ||
      && (omni_dual_rail8_encode_i16((int16_t)OMNI_TRIT_ARITH_PROBE_DR8_HI, &d8_a) == OMNI_TRIT_OK)                  // | || [A.4.1] MR_8E1  ||
      && (omni_dual_rail8_encode_i16((int16_t)OMNI_TRIT_ARITH_PROBE_DR8_ADD, &d8_b) == OMNI_TRIT_OK)                 // | || [A.4.1] MR_8E2  ||
      && (omni_dual_rail8_add(d8_a, d8_b, OMNI_WALL_CARRY, &d8_r, &cr) == OMNI_TRIT_OK)                              // | || [A.4.1] MR_8A   ||
      && (omni_dual_rail8_decode_i16(d8_r, &s16) == OMNI_TRIT_OK)                                                    // | || [A.4.1] MR_8D   ||
      && (s16 == (int16_t)OMNI_TRIT_ARITH_PROBE_DR8_WRAP)                                                            // | || [A.4.1] MR_8C1  ||
      && (cr == (int8_t)OMNI_TRIT_ARITH_CARRY_POS1)                                                                  // | || [A.4.1] MR_8C2  ||
      && (omni_dual_rail8_sub(d8_a, d8_a, OMNI_WALL_TRAP, &d8_r, &cr) == OMNI_TRIT_OK)                               // | || [A.4.1] MR_8S   ||
      && (omni_dual_rail8_decode_i16(d8_r, &s16) == OMNI_TRIT_OK) && (s16 == 0)                                      // | || [A.4.1] MR_8SZ  ||
      && (omni_dual_rail16_encode_i32((int32_t)OMNI_DUAL_RAIL16_SIGNED_MAX, &d16_a) == OMNI_TRIT_OK)                 // | || [A.4.1] MR_16E1 ||
      && (omni_dual_rail16_encode_i32((int32_t)OMNI_TRIT_ARITH_PROBE_DR16_STEP, &d16_b)                              // | || [A.4.1] MR_162A ||
          == OMNI_TRIT_OK)                                                                                           // | || [A.4.1] MR_162B ||
      && (omni_dual_rail16_add(d16_a, d16_b, OMNI_WALL_HOLD, &d16_r, &cr) == OMNI_TRIT_OK)                           // | || [A.4.1] MR_16A  ||
      && (omni_dual_rail16_decode_i32(d16_r, &s32) == OMNI_TRIT_OK)                                                  // | || [A.4.1] MR_16D  ||
      && (s32 == (int32_t)OMNI_DUAL_RAIL16_SIGNED_MAX)                                                               // | || [A.4.1] MR_16C  ||
      && (omni_dual_rail16_sub(d16_a, d16_a, OMNI_WALL_TRAP, &d16_r, &cr) == OMNI_TRIT_OK)                           // | || [A.4.1] MR_16S  ||
      && (omni_dual_rail16_decode_i32(d16_r, &s32) == OMNI_TRIT_OK) && (s32 == 0)                                    // | || [A.4.1] MR_16SZ ||
      && (omni_word27_encode_i64(OMNI_WORD27_SIGNED_MAX, &w27_a) == OMNI_TRIT_OK)                                    // | || [A.4.1] MR_27E1 ||
      && (omni_word27_encode_i64(OMNI_TRIT_ARITH_PROBE_W27_STEP, &w27_b) == OMNI_TRIT_OK)                            // | || [A.4.1] MR_27E2 ||
      && (omni_word27_add(w27_a, w27_b, OMNI_WALL_CARRY, &w27_r, &cr) == OMNI_TRIT_OK)                               // | || [A.4.1] MR_27A  ||
      && (omni_word27_decode_i64(w27_r, &s64) == OMNI_TRIT_OK)                                                       // | || [A.4.1] MR_27D  ||
      && (s64 == (-OMNI_WORD27_SIGNED_MAX + OMNI_TRIT_ARITH_PROBE_W27_STEP - 1LL))                                   // | || [A.4.1] MR_27C1 ||
      && (cr == (int8_t)OMNI_TRIT_ARITH_CARRY_POS1)                                                                  // | || [A.4.1] MR_27C2 ||
      && (omni_word27_sub(w27_a, w27_b, OMNI_WALL_TRAP, &w27_r, &cr) == OMNI_TRIT_OK)                                // | || [A.4.1] MR_27S  ||
      && (omni_word27_decode_i64(w27_r, &s64) == OMNI_TRIT_OK)                                                       // | || [A.4.1] MR_27SD ||
      && (s64 == (OMNI_WORD27_SIGNED_MAX - OMNI_TRIT_ARITH_PROBE_W27_STEP));                                         // | || [A.4.1] MR_27SC ||
  {                                                                                                                  // | || [A.4.1] DRW_OPN ||
    const omnicode_dual_rail32_t m32 = omni_dual_rail32_make(OMNI_TRIT_TYPES_VOID_REV32, 0U);                        // | || [A.4.1] DRW_M32 ||
    const omnicode_dual_rail32_t u32 = omni_dual_rail32_make(1U, 0U);                                                // | || [A.4.1] DRW_U32 ||
    omnicode_dual_rail32_t r32 = omni_dual_rail32_make(0U, 0U);                                                      // | || [A.4.1] DRW_R32 ||
    const omnicode_dual_rail64_t m64 = omni_dual_rail64_make(OMNI_TRIT_TYPES_VOID_U64, 0ULL);                        // | || [A.4.1] DRW_M64 ||
    const omnicode_dual_rail64_t u64 = omni_dual_rail64_make(1ULL, 0ULL);                                            // | || [A.4.1] DRW_U64 ||
    omnicode_dual_rail64_t r64 = omni_dual_rail64_make(0ULL, 0ULL);                                                  // | || [A.4.1] DRW_R64 ||
    multi_ok = multi_ok                                                                                              // | || [A.4.1] DRW_C0  ||
        && (omni_dual_rail32_add(m32, u32, OMNI_WALL_TRAP, &r32, &cr) == OMNI_TRIT_ERR_OVERFLOW)                     // | || [A.4.1] DRW_32T ||
        && omni_dual_rail32_has_null(r32)                                                                            // | || [A.4.1] DRW_32N ||
        && (omni_dual_rail32_add(m32, u32, OMNI_WALL_HOLD, &r32, &cr) == OMNI_TRIT_OK)                               // | || [A.4.1] DRW_32H ||
        && (r32.pos == OMNI_TRIT_TYPES_VOID_REV32) && (r32.neg == 0U) && (cr == 0)                                   // | || [A.4.1] DRW_32V ||
        && (omni_dual_rail32_add(m32, u32, OMNI_WALL_WRAP, &r32, &cr) == OMNI_TRIT_OK)                               // | || [A.4.1] DRW_32W ||
        && (r32.pos == 0U) && (r32.neg == OMNI_TRIT_TYPES_VOID_REV32) && (cr == 0)                                   // | || [A.4.1] DRW_32X ||
        && (omni_dual_rail32_add(m32, u32, OMNI_WALL_CARRY, &r32, &cr) == OMNI_TRIT_OK)                              // | || [A.4.1] DRW_32C ||
        && (r32.neg == OMNI_TRIT_TYPES_VOID_REV32) && (cr == (int8_t)OMNI_TRIT_ARITH_CARRY_POS1)                     // | || [A.4.1] DRW_32Y ||
        && (omni_dual_rail32_sub(m32, m32, OMNI_WALL_TRAP, &r32, &cr) == OMNI_TRIT_OK)                               // | || [A.4.1] DRW_32S ||
        && (r32.pos == 0U) && (r32.neg == 0U)                                                                        // | || [A.4.1] DRW_32Z ||
        && (omni_dual_rail64_add(m64, u64, OMNI_WALL_TRAP, &r64, &cr) == OMNI_TRIT_ERR_OVERFLOW)                     // | || [A.4.1] DRW_64T ||
        && omni_dual_rail64_has_null(r64)                                                                            // | || [A.4.1] DRW_64N ||
        && (omni_dual_rail64_add(m64, u64, OMNI_WALL_HOLD, &r64, &cr) == OMNI_TRIT_OK)                               // | || [A.4.1] DRW_64H ||
        && (r64.pos == OMNI_TRIT_TYPES_VOID_U64) && (r64.neg == 0ULL) && (cr == 0)                                   // | || [A.4.1] DRW_64V ||
        && (omni_dual_rail64_add(m64, u64, OMNI_WALL_WRAP, &r64, &cr) == OMNI_TRIT_OK)                               // | || [A.4.1] DRW_64W ||
        && (r64.pos == 0ULL) && (r64.neg == OMNI_TRIT_TYPES_VOID_U64) && (cr == 0)                                   // | || [A.4.1] DRW_64X ||
        && (omni_dual_rail64_add(m64, u64, OMNI_WALL_CARRY, &r64, &cr) == OMNI_TRIT_OK)                              // | || [A.4.1] DRW_64C ||
        && (r64.pos == 0ULL) && (r64.neg == OMNI_TRIT_TYPES_VOID_U64)                                                // | || [A.4.1] DRW_64Y ||
        && (cr == (int8_t)OMNI_TRIT_ARITH_CARRY_POS1)                                                                // | || [A.4.1] DRW_64K ||
        && (omni_dual_rail64_sub(m64, m64, OMNI_WALL_TRAP, &r64, &cr) == OMNI_TRIT_OK)                               // | || [A.4.1] DRW_64S ||
        && (r64.pos == 0ULL) && (r64.neg == 0ULL);                                                                   // | || [A.4.1] DRW_64Z ||
  }                                                                                                                  // | || [A.4.1] DRW_CLS ||
  {                                                                                                                  // | || [A.4.1] SM_OPN  ||
    uint8_t t5_in = 0U;                                                                                              // | || [A.4.1] SM_T5I  ||
    uint8_t t5_sh = 0U;                                                                                              // | || [A.4.1] SM_T5S  ||
    int16_t t5_v = 0;                                                                                                // | || [A.4.1] SM_T5V  ||
    omnicode_dual_rail16_t m16_f;                                                                                    // | || [A.4.1] SM_M16F ||
    omnicode_dual_rail16_t m16_r;                                                                                    // | || [A.4.1] SM_M16R ||
    omnicode_dual_rail32_t m27_r;                                                                                    // | || [A.4.1] SM_M27R ||
    multi_ok = multi_ok                                                                                              // | || [A.4.1] SM_CK0  ||
        && (omni_tryte5_encode_i16(OMNI_TRIT_ARITH_PROBE_T5_VAL4, &t5_in) == OMNI_TRIT_OK)                           // | || [A.4.1] SM_CK1  ||
        && (omni_tryte5_shl(t5_in, OMNI_TRIT_ARITH_PROBE_SHIFT2, &t5_sh) == OMNI_TRIT_OK)                            // | || [A.4.1] SM_CK2  ||
        && (omni_tryte5_decode_i16(t5_sh, &t5_v) == OMNI_TRIT_OK)                                                    // | || [A.4.1] SM_CK3  ||
        && (t5_v == OMNI_TRIT_ARITH_PROBE_T5_SHL36)                                                                  // | || [A.4.1] SM_CK4  ||
        && (omni_tryte5_shr(t5_sh, OMNI_TRIT_ARITH_PROBE_SHIFT2, &t5_sh) == OMNI_TRIT_OK)                            // | || [A.4.1] SM_CK5  ||
        && (omni_tryte5_decode_i16(t5_sh, &t5_v) == OMNI_TRIT_OK)                                                    // | || [A.4.1] SM_CK6  ||
        && (t5_v == OMNI_TRIT_ARITH_PROBE_T5_VAL4)                                                                   // | || [A.4.1] SM_CK7  ||
        && (omni_dual_rail16_encode_i32(OMNI_TRIT_ARITH_PROBE_DR16_FAC, &m16_f) == OMNI_TRIT_OK)                     // | || [A.4.1] SM_CK8  ||
        && (omni_dual_rail16_mul(m16_f, m16_f, OMNI_WALL_TRAP, &m16_r, &cr)                                          // | || [A.4.1] SM_CK9A ||
            == OMNI_TRIT_ERR_OVERFLOW)                                                                               // | || [A.4.1] SM_CK9B ||
        && (omni_dual_rail16_mul(m16_f, m16_f, OMNI_WALL_HOLD, &m16_r, &cr) == OMNI_TRIT_OK)                         // | || [A.4.1] SM_CK10 ||
        && (omni_dual_rail16_decode_i32(m16_r, &s32) == OMNI_TRIT_OK)                                                // | || [A.4.1] SM_CK11 ||
        && (s32 == (int32_t)OMNI_DUAL_RAIL16_SIGNED_MAX)                                                             // | || [A.4.1] SM_CK12 ||
        && (omni_word27_mul(w27_a, w27_a, OMNI_WALL_CARRY, &m27_r, &cr) == OMNI_TRIT_OK)                             // | || [A.4.1] SM_CK13 ||
        && (omni_word27_decode_i64(m27_r, &s64) == OMNI_TRIT_OK)                                                     // | || [A.4.1] SM_CK14 ||
        && (s64 == OMNI_TRIT_ARITH_PROBE_W27_MAXSQ)                                                                  // | || [A.4.1] SM_CK15 ||
        && (cr == (int8_t)OMNI_TRIT_ARITH_CARRY_POS1)                                                                // | || [A.4.1] SM_CK16 ||
        && (omni_word27_shl(w27_b, OMNI_TRIT_ARITH_PROBE_SHIFT2, &m27_r) == OMNI_TRIT_OK)                            // | || [A.4.1] SM_CK17 ||
        && (omni_word27_shr(m27_r, OMNI_TRIT_ARITH_PROBE_SHIFT2, &m27_r) == OMNI_TRIT_OK)                            // | || [A.4.1] SM_CK18 ||
        && (omni_word27_decode_i64(m27_r, &s64) == OMNI_TRIT_OK)                                                     // | || [A.4.1] SM_CK19 ||
        && (s64 == OMNI_TRIT_ARITH_PROBE_W27_STEP);                                                                  // | || [A.4.1] SM_CK20 ||
  }                                                                                                                  // | || [A.4.1] SM_CLS  ||
  {                                                                                                                  // | || [A.4.1] GT_BLK  ||
    omnicode_trit_arith_cfg_t *const n_cfg = (omnicode_trit_arith_cfg_t *)OMNI_NULL;                                 // | || [A.4.1] N_CFG   ||
    omnicode_trit_arith_source_t *const n_src = (omnicode_trit_arith_source_t *)OMNI_NULL;                           // | || [A.4.1] N_SRC   ||
    const enum omnicode_trit_arith_status s_nom =                                                                    // | || [A.4.1] RUN_NM1 ||
        omni_trit_arith_triad_gate_core_(&flb_c, OMNI_TRIT_ARITH_SRC_DATA, true, n_cfg, n_src);                      // | || [A.4.1] RUN_NM2 ||
    const enum omnicode_trit_arith_status s_nrw =                                                                    // | || [A.4.1] RUN_NW1 ||
        omni_trit_arith_triad_gate_core_(&nrw_c, OMNI_TRIT_ARITH_SRC_DATA, true, n_cfg, n_src);                      // | || [A.4.1] RUN_NW2 ||
    const enum omnicode_trit_arith_status s_bad =                                                                    // | || [A.4.1] RUN_BD1 ||
        omni_trit_arith_triad_gate_core_(&bad_c, OMNI_TRIT_ARITH_SRC_DATA, true, n_cfg, n_src);                      // | || [A.4.1] RUN_BD2 ||
    const enum omnicode_trit_arith_status s_psn =                                                                    // | || [A.4.1] RUN_PS1 ||
        omni_trit_arith_triad_gate_core_(&psn_c, OMNI_TRIT_ARITH_SRC_DATA, true, n_cfg, n_src);                      // | || [A.4.1] RUN_PS2 ||
    gate_ok = (s_nom == OMNI_TRIT_ARITH_PROCEED) && (s_nrw == OMNI_TRIT_ARITH_AWAIT)                                 // | || [A.4.1] GT_OK1  ||
        && (s_bad == OMNI_TRIT_ARITH_ROLLBACK) && (s_psn == OMNI_TRIT_ARITH_HALT)                                    // | || [A.4.1] GT_OK2  ||
        && (omni_trit_arith_t4_meet(OMNI_TRIT_ARITH_PROCEED, OMNI_TRIT_ARITH_HALT)                                   // | || [A.4.1] GT_MT1A ||
            == OMNI_TRIT_ARITH_HALT)                                                                                 // | || [A.4.1] GT_MT1B ||
        && (omni_trit_arith_protocol_status(&def_c) >= OMNI_TRIT_ARITH_AWAIT)                                        // | || [A.4.1] GT_PS1  ||
        && (omni_trit_arith_protocol_status((const omnicode_trit_arith_cfg_t *)OMNI_NULL)                            // | || [A.4.1] GT_PS2A ||
            == OMNI_TRIT_ARITH_AWAIT)                                                                                // | || [A.4.1] GT_PS2B ||
        && (omni_trit_arith_status_gate_core_(OMNI_TRIT_OK, true) == (int)OMNI_TRIT_ARITH_PROCEED)                   // | || [A.4.1] GT_OK3  ||
        && (omni_trit_arith_status_gate_core_(OMNI_TRIT_ERR_OVERFLOW, true)                                          // | || [A.4.1] GT_OK4A ||
            == (int)OMNI_TRIT_ARITH_ROLLBACK)                                                                        // | || [A.4.1] GT_OK4B ||
        && (omni_trit_arith_status_gate_core_(OMNI_TRIT_ERR_NULL, true)                                              // | || [A.4.1] GT_OK5A ||
            == (int)OMNI_TRIT_ARITH_HALT);                                                                           // | || [A.4.1] GT_OK5B ||
  }                                                                                                                  // | || [A.4.1] GT_END  ||
  OMNI_TRIPWIRE_GATE(swar_ok && wall_ok && multi_ok && gate_ok, OMNI_TRIT_ARITH_HALT);                               // | || [A.4.1] EP_TRP  ||
  return OMNI_TRIT_ARITH_PROCEED;                                                                                  // ==| || [A.4.1] EP_RET  ||
}                                                                                                                    // | || [A.4.1] END_EP  ||
// || | ---[ A.4.2: DAR Fault-Localization Map (data/abi/error_codes/trit.toml 0x028D..0x0293) ]------------------------| || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 | target=arith.h:O.3..O.4  | res=R20 | code=T0.F2C.ARITH.ERR_DISARMED_NULL_LOCK | 0xF3       | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=arith.h:B.1..B.4  | res=R10 | code=T0.F2C.ARITH.ERR_DIV_OR_MOD_BY_ZERO | 0xF8       | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=arith.h:resolve   | res=R15 | code=T0.F2C.ARITH.ERR_WALL_TRAP_OR_WINDOW | 0xF9      | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=trit+registers    | res=R5  | code=T0.F2C.ARITH.ERR_WALL_ENUM_OR_REV | 0xFB         | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis, Twin-Rail Clarity & Composite Arbiter (AUDIT --> CLOSING) | Z=0 PROOF ]-+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes sec1..sec4 via t4_meet(), CPI- Macro clarity (Leaf 1 0x03) & live VALID/SOUND sheet.    | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Macro CPI- ground clarity (CLEAR/CATCH/THROW/TRIP) decoupled from Micro -SI request control.  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 exposes si<->cpi transducers, pure macro_from_ground, upstreams_ready_ & audit_verdict().     | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Twin-Rail Transducers, Macro CPI- Clarity Evaluator & Composite Four-Section T4 Arbiter ]---------- | || [A.5.1] ARBITER ||
/** @brief Translate a -SI trit arith control state into its corresponding CPI- clarity signal. */                   // | || [A.5.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_trit_arith_cpi_signal                                                     // | || [A.5.1] RET_S2C ||
omni_trit_arith_si_to_cpi(enum omnicode_trit_arith_status st) OMNI_NOEXCEPT {                                        // | || [A.5.1] FN_S2C  ||
  OMNI_CLEAR_IF(st == OMNI_TRIT_ARITH_PROCEED, OMNI_TRIT_ARITH_CPI_CLEAR);                                           // | || [A.5.1] S2C_CLR ||
  if (st == OMNI_TRIT_ARITH_AWAIT) {                                                                                 // | || [A.5.1] S2C_A   ||
    return OMNI_TRIT_ARITH_CPI_CATCH;                                                                                // | || [A.5.1] S2C_CAT ||
  }                                                                                                                  // | || [A.5.1] S2C_EA  ||
  OMNI_THROW_IF(st == OMNI_TRIT_ARITH_ROLLBACK, OMNI_TRIT_ARITH_CPI_THROW);                                          // | || [A.5.1] S2C_THW ||
  return OMNI_TRIT_ARITH_CPI_TRIP;                                                                                 // ==| || [A.5.1] S2C_TRP ||
}                                                                                                                    // | || [A.5.1] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI trit arith control value. */                        // | || [A.5.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_trit_arith_status                                                         // | || [A.5.1] RET_C2S ||
omni_trit_arith_cpi_to_si(enum omnicode_trit_arith_cpi_signal sig) OMNI_NOEXCEPT {                                   // | || [A.5.1] FN_C2S  ||
  OMNI_CLEAR_IF(sig == OMNI_TRIT_ARITH_CPI_CLEAR, OMNI_TRIT_ARITH_PROCEED);                                          // | || [A.5.1] C2S_PRD ||
  if (sig == OMNI_TRIT_ARITH_CPI_CATCH) {                                                                            // | || [A.5.1] C2S_K   ||
    return OMNI_TRIT_ARITH_AWAIT;                                                                                    // | || [A.5.1] C2S_AWT ||
  }                                                                                                                  // | || [A.5.1] C2S_EK  ||
  OMNI_THROW_IF(sig == OMNI_TRIT_ARITH_CPI_THROW, OMNI_TRIT_ARITH_ROLLBACK);                                         // | || [A.5.1] C2S_RBK ||
  return OMNI_TRIT_ARITH_HALT;                                                                                     // ==| || [A.5.1] C2S_HLT ||
}                                                                                                                    // | || [A.5.1] END_C2S ||
/** @brief Project precomputed ground meet (s1 & s2 & s4) onto Macro CPI- clarity rail cleanly. */                   // | || [A.5.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_trit_arith_cpi_signal                                                     // | || [A.5.1] RET_MFG ||
omni_trit_arith_macro_from_ground(enum omnicode_trit_arith_status s_ground) OMNI_NOEXCEPT {                          // | || [A.5.1] FN_MFG  ||
  const bool injected = (OMNI_TRIT_ARITH_CFG_INJECTED > 0);                                                          // | || [A.5.1] MFG_INJ ||
  if ((s_ground == OMNI_TRIT_ARITH_PROCEED) && injected) {                                                           // | || [A.5.1] MFG_IF  ||
    return OMNI_TRIT_ARITH_CPI_CATCH;                                                                                // | || [A.5.1] MFG_CAT ||
  }                                                                                                                  // | || [A.5.1] MFG_EIF ||
  return omni_trit_arith_si_to_cpi(s_ground);                                                                      // ==| || [A.5.1] MFG_RET ||
}                                                                                                                    // | || [A.5.1] END_MFG ||
/** @brief Internal live upstream gate checking prelude (0xFF), codes (0x01) & codec.h (0x03) 1x. */                 // | || [A.5.1] DOC_UPR ||
OMNI_NODISCARD static inline bool omni_trit_arith_upstreams_ready_(void) OMNI_NOEXCEPT {                             // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                                       // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_PRELUDE_ACTIVE_MASK == (uint32_t)OMNI_TRIT_ARITH_UPSTREAM_PRELUDE_MASK)                     // | || [A.5.1] UPR_2   ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.5.1] UPR_3   ||
      && ((uint32_t)OMNI_CODES_BATON_BIT == (uint32_t)OMNI_TRIT_ARITH_UPSTREAM_CODES_BIT)                            // | || [A.5.1] UPR_4   ||
      && ((uint32_t)OMNI_TRIT_TYPES_SEALED != 0U)                                                                    // | || [A.5.1] UPR_5   ||
      && ((uint32_t)OMNI_TRIT_TYPES_BATON_MASK == (uint32_t)OMNI_TRIT_ARITH_UPSTREAM_TYPES_MASK)                     // | || [A.5.1] UPR_6   ||
      && ((uint32_t)OMNI_TRIT_CODEC_SEALED != 0U)                                                                    // | || [A.5.1] UPR_7   ||
      && ((uint32_t)OMNI_TRIT_CODEC_BATON_MASK == (uint32_t)OMNI_TRIT_ARITH_UPSTREAM_CODEC_MASK)                     // | || [A.5.1] UPR_8   ||
      && omni_trit_codec_is_ready();                                                                               // ==| || [A.5.1] UPR_9   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/sec4 & Leaf 1 trit/codec.h (0x03). */                        // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_trit_arith_cpi_signal                                                     // | || [A.5.1] RET_MAC ||
omni_trit_arith_macro_clarity(void) OMNI_NOEXCEPT {                                                                  // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_trit_arith_upstreams_ready_();                                                             // | || [A.5.1] MAC_UP  ||
  enum omnicode_trit_arith_status s24;                                                                               // | || [A.5.1] MAC_24  ||
  enum omnicode_trit_arith_status s_ground;                                                                          // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_TRIT_ARITH_CPI_TRIP);                                                               // | || [A.5.1] MAC_TRP ||
  s24 = omni_trit_arith_t4_meet(                                                                                     // | || [A.5.1] MAC_C1  ||
      omni_trit_arith_sec2_never_fail(), omni_trit_arith_edge_probe());                                              // | || [A.5.1] MAC_C2  ||
  s_ground = omni_trit_arith_t4_meet(omni_trit_arith_sec1_always_pass(true), s24);                                   // | || [A.5.1] MAC_CGN ||
  return omni_trit_arith_macro_from_ground(s_ground);                                                              // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 trit arith proof sections & Twin-Rail ground via T4 meet-lattice. */                        // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_trit_arith_status                                                         // | || [A.5.1] RET_VRD ||
omni_trit_arith_audit_verdict(const omnicode_trit_arith_cfg_t *cfg) OMNI_NOEXCEPT {                                  // | || [A.5.1] FN_VRD  ||
  const bool up_ok = omni_trit_arith_upstreams_ready_();                                                             // | || [A.5.1] VRD_UP  ||
  const enum omnicode_trit_arith_status s1 = OMNI_CATCH_OR(                                                          // | || [A.5.1] RUN_S1A ||
      up_ok, omni_trit_arith_sec1_always_pass(true), OMNI_TRIT_ARITH_HALT);                                          // | || [A.5.1] RUN_S1B ||
  const enum omnicode_trit_arith_status s2 = omni_trit_arith_sec2_never_fail();                                      // | || [A.5.1] RUN_S2  ||
  const enum omnicode_trit_arith_status s3 = omni_trit_arith_triad_gate_core_(                                       // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_TRIT_ARITH_SRC_DATA, s2 == OMNI_TRIT_ARITH_PROCEED,                                                  // | || [A.5.1] RUN_S3B ||
      (omnicode_trit_arith_cfg_t *)OMNI_NULL, (omnicode_trit_arith_source_t *)OMNI_NULL);                            // | || [A.5.1] RUN_S3C ||
  const enum omnicode_trit_arith_status s4 = omni_trit_arith_edge_probe();                                           // | || [A.5.1] RUN_S4  ||
  const enum omnicode_trit_arith_cpi_signal macro_cpi = OMNI_CATCH_OR(                                               // | || [A.5.1] VRD_M1  ||
      up_ok,                                                                                                         // | || [A.5.1] VRD_M2  ||
      omni_trit_arith_macro_from_ground(                                                                             // | || [A.5.1] VRD_M3  ||
          omni_trit_arith_t4_meet(s1, omni_trit_arith_t4_meet(s2, s4))),                                             // | || [A.5.1] VRD_M4  ||
      OMNI_TRIT_ARITH_CPI_TRIP);                                                                                     // | || [A.5.1] VRD_M5  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] MEET_1  ||
      up_ok, omni_trit_arith_t4_meet(omni_trit_arith_cpi_to_si(macro_cpi), s3),                                      // | || [A.5.1] MEET_2  ||
      OMNI_TRIT_ARITH_HALT);                                                                                       // ==| || [A.5.1] MEET_3  ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms every ternary gate, fast 64-lane word op, adder & overflow wall passes full   : || [A.6] HUMAN     ||
// ||   :   boundary and NULL-poison checks cleanly before registers or higher tracks rely on them.                     : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 2 [TRIT] 4x4 bench pinning 9 static asserts, 1 OMNI_TRIPWIRE, : || [A.6] ENGINE    ||
// ||   :   1x sec2 core, 16-state SWAR & INT64 wall proofs, Macro CPI- over Leaf 1 (0x03) & DAR (0x028D..0x0293).      : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=trit | subsystems=4 | archetype=c_header_abi                          : || [A.6] CONTRACT  ||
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
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 2 closing port (0x04 baton -> 0x07 trit.h).  | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Trit Arith Execution & 20B Flight Card | Z=0 EXECUTION ]-----------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes the 20B Flight Card, gates execute() through Block 4, and proves readiness via is_ready.| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures cumulative baton 0x07 passes only after T4 ALU, SWAR, 4 walls & Leaf 1 (0x03) clear.        | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 checks Leaf 1 live (covering 0xFF/0x01/0x03), runs sec1..sec4 1x & projects pure Macro CPI-.  | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 2 Flight Card synthesizer returning resolved cfg/src (1x resolve). */                    // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_trit_arith_status omni_trit_arith_flight_card_resolved_(                  // | || [C.1.1] FN_FCR1 ||
    const omnicode_trit_arith_cfg_t *cfg,                                                                            // | || [C.1.1] FN_FCR2 ||
    omnicode_trit_arith_source_t caller_src,                                                                         // | || [C.1.1] FN_FCR2S||
    omnicode_trit_arith_flight_card_t *OMNI_RESTRICT out_card,                                                       // | || [C.1.1] FN_FCR3 ||
    omnicode_trit_arith_cfg_t *OMNI_RESTRICT out_res,                                                                // | || [C.1.1] FN_FCR4 ||
    omnicode_trit_arith_source_t *OMNI_RESTRICT out_src                                                              // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_trit_arith_cfg_t res_cfg = OMNI_TRIT_ARITH_DEFAULT_CFG;                                                   // | || [C.1.1] RES_CF  ||
  omnicode_trit_arith_source_t res_src = OMNI_TRIT_ARITH_SRC_FALLBACK;                                               // | || [C.1.1] RES_SR  ||
  const bool up_ok = omni_trit_arith_upstreams_ready_();                                                             // | || [C.1.1] UP_OK   ||
  enum omnicode_trit_arith_status s1;                                                                                // | || [C.1.1] VAR_S1  ||
  enum omnicode_trit_arith_status s2;                                                                                // | || [C.1.1] VAR_S2  ||
  enum omnicode_trit_arith_status s3;                                                                                // | || [C.1.1] VAR_S3  ||
  enum omnicode_trit_arith_status s4;                                                                                // | || [C.1.1] VAR_S4  ||
  enum omnicode_trit_arith_cpi_signal macro_cpi;                                                                     // | || [C.1.1] VAR_MC  ||
  enum omnicode_trit_arith_status macro_st;                                                                          // | || [C.1.1] VAR_MS  ||
  enum omnicode_trit_arith_status final_st;                                                                          // | || [C.1.1] VAR_FN  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  s1 = OMNI_CATCH_OR(up_ok, omni_trit_arith_sec1_always_pass(true), OMNI_TRIT_ARITH_HALT);                           // | || [C.1.1] RUN_S1  ||
  s2 = omni_trit_arith_sec2_never_fail();                                                                            // | || [C.1.1] RUN_S2  ||
  s3 = omni_trit_arith_triad_gate_core_(                                                                             // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_TRIT_ARITH_PROCEED, &res_cfg, &res_src);                                           // | || [C.1.1] RUN_S3B ||
  s4 = omni_trit_arith_edge_probe();                                                                                 // | || [C.1.1] RUN_S4  ||
  macro_cpi = OMNI_CATCH_OR(                                                                                         // | || [C.1.1] RUN_MC1 ||
      up_ok,                                                                                                         // | || [C.1.1] RUN_MC2 ||
      omni_trit_arith_macro_from_ground(                                                                             // | || [C.1.1] RUN_MC3 ||
          omni_trit_arith_t4_meet(s1, omni_trit_arith_t4_meet(s2, s4))),                                             // | || [C.1.1] RUN_MC4 ||
      OMNI_TRIT_ARITH_CPI_TRIP);                                                                                     // | || [C.1.1] RUN_MC5 ||
  macro_st = omni_trit_arith_cpi_to_si(macro_cpi);                                                                   // | || [C.1.1] C2S_MC  ||
  final_st = OMNI_CATCH_OR(                                                                                          // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_trit_arith_t4_meet(macro_st, s3), OMNI_TRIT_ARITH_HALT);                                           // | || [C.1.1] TWIN_M2 ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_trit_arith_t4_meet(final_st, OMNI_TRIT_ARITH_ROLLBACK);                                              // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_TRIT_ARITH_AWAIT)) {                                                                // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_TRIT_ARITH_CUMULATIVE_MASK;                                                           // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_TRIT_ARITH_INTERFACE_REV;                                                 // | || [C.1.1] ST_REV  ||
  out_card->max_window_trits = (uint16_t)OMNI_TRIT_ARITH_MAX_WINDOW_TRITS;                                           // | || [C.1.1] ST_W27  ||
  out_card->connectives = (uint8_t)OMNI_TRIT_ARITH_CONNECTIVE_COUNT;                                                 // | || [C.1.1] ST_G7   ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->default_wall = res_cfg.default_wall;                                                                     // | || [C.1.1] ST_WAL  ||
  out_card->upstream_mask = (uint8_t)OMNI_TRIT_CODEC_CUMULATIVE_MASK;                                                // | || [C.1.1] ST_UPM  ||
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
/** @brief Populate Leaf 2 20B Flight Card with explicit 2-bit caller provenance. */                                 // | || [C.1.1] DOC_FCF ||
OMNI_NODISCARD static inline enum omnicode_trit_arith_status omni_trit_arith_flight_card_from(                       // | || [C.1.1] FN_FCF1 ||
    const omnicode_trit_arith_cfg_t *cfg,                                                                            // | || [C.1.1] FN_FCF2 ||
    omnicode_trit_arith_source_t caller_src,                                                                         // | || [C.1.1] FN_FCF3 ||
    omnicode_trit_arith_flight_card_t *OMNI_RESTRICT out_card                                                        // | || [C.1.1] FN_FCF4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCF5 ||
  return omni_trit_arith_flight_card_resolved_(cfg, caller_src, out_card,                                            // | || [C.1.1] FCF_DL1 ||
      (omnicode_trit_arith_cfg_t *)OMNI_NULL, (omnicode_trit_arith_source_t *)OMNI_NULL);                          // ==| || [C.1.1] FCF_DL2 ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
/** @brief Populate Leaf 2 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0x03 upstream. */                 // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_trit_arith_status omni_trit_arith_flight_card(                            // | || [C.1.1] FN_FC1  ||
    const omnicode_trit_arith_cfg_t *cfg,                                                                            // | || [C.1.1] FN_FC2  ||
    omnicode_trit_arith_flight_card_t *OMNI_RESTRICT out_card                                                        // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_trit_arith_flight_card_from(cfg, OMNI_TRIT_ARITH_SRC_DATA, out_card);                                // ==| || [C.1.1] FC_DL1  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect closing gate with explicit 2-bit caller provenance. */                                    // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_trit_arith_status omni_trit_arith_execute_from(                           // | || [C.1.1] FN_EF1  ||
    const omnicode_trit_arith_cfg_t *cfg,                                                                            // | || [C.1.1] FN_EF2  ||
    omnicode_trit_arith_source_t caller_src,                                                                         // | || [C.1.1] FN_EF2S ||
    omnicode_trit_arith_cfg_t *OMNI_RESTRICT out_cfg,                                                                // | || [C.1.1] FN_EF3  ||
    omnicode_trit_arith_source_t *OMNI_RESTRICT out_src,                                                             // | || [C.1.1] FN_EF4  ||
    omnicode_trit_arith_flight_card_t *OMNI_RESTRICT out_card                                                        // | || [C.1.1] FN_EF5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EF6  ||
  omnicode_trit_arith_flight_card_t card;                                                                            // | || [C.1.1] EX_CRD  ||
  omnicode_trit_arith_cfg_t res_cfg = OMNI_TRIT_ARITH_DEFAULT_CFG;                                                   // | || [C.1.1] EX_RCF  ||
  omnicode_trit_arith_source_t res_src = OMNI_TRIT_ARITH_SRC_FALLBACK;                                               // | || [C.1.1] EX_RSR  ||
  const enum omnicode_trit_arith_status card_st =                                                                    // | || [C.1.1] EX_BL1  ||
      omni_trit_arith_flight_card_resolved_(cfg, caller_src, &card, &res_cfg, &res_src);                             // | || [C.1.1] EX_BL2  ||
  enum omnicode_trit_arith_status final_st;                                                                          // | || [C.1.1] EX_FST  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_TRIT_ARITH_HALT);                                           // | || [C.1.1] EX_WHL  ||
    final_st = omni_trit_arith_t4_meet(card_st, OMNI_TRIT_ARITH_ROLLBACK);                                           // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(                                                                           // | || [C.1.1] EX_NM1  ||
        was_halt, OMNI_TRIT_ARITH_HALT, OMNI_TRIT_ARITH_ROLLBACK);                                                   // | || [C.1.1] EX_NM2  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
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
/** @brief Sandwich-Effect closing gate: routes through Block 4 Flight Card before Body commit. */                   // | || [C.1.1] DOC_EX  ||
OMNI_NODISCARD static inline enum omnicode_trit_arith_status omni_trit_arith_execute(                                // | || [C.1.1] FN_EX1  ||
    const omnicode_trit_arith_cfg_t *cfg,                                                                            // | || [C.1.1] FN_EX2  ||
    omnicode_trit_arith_cfg_t *OMNI_RESTRICT out_cfg,                                                                // | || [C.1.1] FN_EX3  ||
    omnicode_trit_arith_source_t *OMNI_RESTRICT out_src,                                                             // | || [C.1.1] FN_EX4  ||
    omnicode_trit_arith_flight_card_t *OMNI_RESTRICT out_card                                                        // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_trit_arith_execute_from(                                                                               // | || [C.1.1] EX_DL1  ||
      cfg, OMNI_TRIT_ARITH_SRC_DATA, out_cfg, out_src, out_card);                                                  // ==| || [C.1.1] EX_DL2  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 2 Flight Card commits baton 0x07 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_trit_arith_is_ready(void) OMNI_NOEXCEPT {                                     // | || [C.1.1] FN_RDY  ||
  const omnicode_trit_arith_cfg_t act_cfg = OMNI_TRIT_ARITH_DEFAULT_CFG;                                             // | || [C.1.1] RDY_CF  ||
  omnicode_trit_arith_flight_card_t card;                                                                            // | || [C.1.1] RDY_CD  ||
  const enum omnicode_trit_arith_status st = omni_trit_arith_flight_card(&act_cfg, &card);                           // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_TRIT_ARITH_AWAIT)                                                                               // | || [C.1.1] RDY_OK1 ||
      && (card.max_window_trits == (uint16_t)OMNI_TRIT_ARITH_MAX_WINDOW_TRITS)                                       // | || [C.1.1] RDY_OK2 ||
      && (card.connectives == (uint8_t)OMNI_TRIT_ARITH_CONNECTIVE_COUNT)                                             // | || [C.1.1] RDY_OK3 ||
      && (card.commit_ok != 0U)                                                                                      // | || [C.1.1] RDY_OK4 ||
      && (card.baton_mask == (uint8_t)OMNI_TRIT_ARITH_CUMULATIVE_MASK);                                            // ==| || [C.1.1] RDY_OK5 ||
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
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 0x0F mode, 7 gates, 4 walls & 0x03 ok; baton 0x07 )    | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback, narrowed or non-TRAP wall; b=0x07 )   | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> stale rev, bad wall/window or TRAP; b=0 )  | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> NULL_LOCK off, 11=NULL poison or Leaf 1 0x03 breach )      | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 2 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives trit.h hub, registers/ & ASM TUs verifiable arith identity and clean C++ linkage closure.     | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3, B.4] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                         | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[trit.h, registers/, bedrock.h, trit/arith.rs]       | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 2C Leaf 2 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_TRIT_ARITH_HEADER_ID "omnicode.track0.bedrock.trit.arith.h"                                             // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 2C Leaf 2 Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_TRIT_ARITH_SEALED OMNI_U_CONST(1)                                                                     // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits baton 0x07 strictly on pass_on (+1:PROCEED) or rest (0:AWAIT); locks 0 on -1/NULL.        : || [C.4] LAW_1     ||
// ||   :   Note: Policy/execute sinks stay zero-mutated on fault; ALU bitplane ops propagate 11=NULL lane poison.      : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=c_header_closing | role=atomic_trit_leaf_2 | seal_macro=true     : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ guard_close=true | extern_c_close=true | readiness_probe=true | t4_state=+1:PROCEED        : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_positions=4 | double_rail=true | triple_rail=true | proof_bound=true                    : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ lifecycle=header_epilogue | commit_mode=pass_on | witness_states=4 | third_key=true        : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ zero_heap=true | no_leak=true | flight_card=true                                           : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Confirms ternary logic, parallel bitplane ops & 4 overflow walls seal cleanly for      : || [C.5] HUMAN     ||
// ||   :   Floor 2C trit.h and Floor 3 register banks without silent wrap bugs or heap allocation.                     : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Consumers: Exposes 20B Flight Card, omni_trit_arith_execute(), is_ready(),          : || [C.5] ENGINE    ||
// ||   :   OMNI_TRIT_ARITH_HEADER_ID & OMNI_TRIT_ARITH_SEALED over Leaf 1 (0x03), closing extern "C" & EOF guard.      : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x0F mode, 7 gates, 4 walls & Leaf 1 (0x03) pass -> 0x07.    : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR/CATCH:AWAIT; fallback, narrowed or non-TRAP wall holds -> baton 0x07. : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- THROW:ROLLBACK; stale rev, corridor, TRAP overflow or bad window -> 0x00.   : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; NULL_LOCK off, void, 11=NULL poison or Leaf 1 0x03 breach -> 0.  : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Leviticus 7:26 (open:WEB) [C11.232[++0+0]]                                               : || [Z:-1] 3RD KEY  ||
// ||   :   "You shall not eat any blood, whether it is of bird or of animal, in any of your dwellings."                : || [Z:-1] VERSE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_TRIT_ARITH_H */
