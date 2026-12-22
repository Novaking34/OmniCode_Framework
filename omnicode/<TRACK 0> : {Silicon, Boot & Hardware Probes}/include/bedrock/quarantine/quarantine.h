// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 4F Quarantine Sub-Hub     | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 2-leaf DAG (0x03), Limb 0x8000 & QRN5.   | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Floor 4F quarantine.h.  | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/quarantine/quarantine.h            | || [M.1] FILE      ||
// || | @id            omnicode.track0.bedrock.quarantine.quarantine.h                                                  | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 4F Quarantine Re-Entrant 2-Leaf MSB Sub-Hub (Limb 0x8000, 0x00..0x03)    | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | c_sub_orchestrator | facade_umbrella                                            | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_sub_orchestrator ] | Option A 143+1 LF = 144 B                  | || [M.2] ONTOLOGY  ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-21                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Floor 4F Quarantine MSB Sub-Hub (Limb 0x8000, 2-Leaf Split-Guard Router)        | || [M.4] SYSTEM    ||
// || | @role          Stage & Audit catch_all (0x01) -> choice (0x02) -> 128B QRN5 Spec Table & 20B Hub Flight Card    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 4F Hub, 3/4 Coherent Linear DAG)                        | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | zero_float | c99..c23 + c++11..23 | asm_safe        | || [M.5] PROFILE   ||
// || | @scale         O(1) re-entrant 2-leaf stage dispatch; 3/4 coherent masks; 8B cfg + 20B card + 128B QRN5 table   | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_sub_orchestrator | split_guard_reentrant_hub | asm_safe                                        | || [EXT] FORMAT    ||
// || | @width_ladder  catch_all(01)->choice(03) | 3/4 Coherent DAG | 128B QRN5 Spec Table | 0x04DD..0x04E2             | || [EXT] LADDER    ||
// || | @envelope      SPLIT_GUARD | Limb 0x8000 MSB | QRN5 0x51524E35 | MASK=0x03 | 0x04DD..0x04E2                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:quarantine subsystems:3 class:c_sub_orchestrator floor:4 hub:true       | || [EXT] CUSTOM    ||
// || | @seams         in: prelude.h, sentinels/codes.h, quarantine/{catch_all,choice}.h | out: Wave D bedrock.h & T1..6| || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Split-Guard re-entrant Blocks 3..5; OMNICODE_TRACK0_BEDROCK_QUARANTINE_H set only at 0x03.    | || [M.6] INVAR 2   ||
// || |                3. Enforces 3/4 coherent DAG (0x00, 0x01, 0x03), single frontier tip 0x02 & 128B QRN5 parity.    | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Deuteronomy 30:15                                                                              : || [Z:-1] KJV (0)  ||
// ||   :   "See, I have set before thee this day life and good, and death and evil;"                                   : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Deuteronomy 16:3                                                                               : || [Z:-1] WEB (+1) ||
// ||   :   "You shall eat no leavened bread with it; seven days shall you eat unleavened bread therewith, even the     : || [Z:-1] LIGHT    ||
// ||   :    bread of affliction; for you came forth out of the land of Egypt in haste: that you may remember the day   : || [Z:-1] LIGHT+   ||
// ||   :    when you came forth out of the land of Egypt all the days of your life."                                   : || [Z:-1] LIGHT++  ||
// ||   : @principle     Guard the outer MSB safety wall with read-only containment & freely chosen Covenant return     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:da5a0c70e75f9ee83c05344c:18a212bebd05495f81b90e4e546fa7383c4a38c3a39973cb      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: One clean MSB wall doorway combining non-executable containment & uncoerced choice.  : || [M.8] HUMAN     ||
// ||   :   For Systems Programmers & Architects: Re-entrant Floor 4F Split-Guard sub-hub (Limb 0x8000, 0x00..0x03)     : || [M.8] ENGINE    ||
// ||   :     binding catch_all -> choice, 128B QRN5 spec table, 20B Hub Flight Card & 0x04DD..0x04E2 error routing.    : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_sub_orchestrator | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true: || [M.9] CONTRACT  ||
// ||   : Identity, Split-Guard Floor 4F MSB hub posture & V2 seal locked; yielding Static X cleanly to Block 2.        : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Quarantine Hub Core Axioms & PODs | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Guard | [O.2] Firewall | [O.3] Axioms | [O.4] Policy+PODs | [O.5..O.6] Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 4F Hub Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------------+ || [REQ] O.0 INDEX ||
// || | - [O.1..O.6] Split core guard, prelude/codes intake, Limb 0x8000 axioms, 128B QRN5 PODs & @intake_posture.      | || [O.0] MAP       ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Split-Guard Core Protection & File Documentation | Z=0 GUARD ]-----------------------------------------+ || [O.1] GUARD     ||
// || | DOC: WHAT - Binds a real @file docstring and OMNICODE_TRACK0_BEDROCK_QUARANTINE_CORE_H once-guard.              | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Guards static Floor 4F axioms and Hub PODs once while leaving Blocks 3..5 free to re-enter cleanly. | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Defines CORE_H before prelude.h & codes.h so C99..C++23 and GAS/NASM share all 2-bit DAG axioms.    | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 4F Quarantine Re-Entrant 2-Leaf MSB Hub (Limb 0x8000, 0x00..0x03). */                 // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_QUARANTINE_CORE_H                                                                    // | || [O.1] CORE_IF   ||
#define OMNICODE_TRACK0_BEDROCK_QUARANTINE_CORE_H 1                                                                // ==| || [PIN] CORE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Upstream Floor 0/2A Freestanding Intake | Z=0 FIREWALL ]-----------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Mounts Floor 0 bedrock/prelude.h and Floor 2A sentinels/codes.h before !__ASSEMBLER__ for ASM too.  | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Supplies OMNI_U_CONST, OMNI_STATIC_ASSERT, OMNI_TRIPWIRE & Tryte5 codes even at NEED_NONE (0x00).   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes prelude.h and codes.h inside CORE_H once-guard so re-entrant passes never re-walk bases.   | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Floor 4F Quarantine Hub Axioms & Limb 0x8000 Pins | Z=0 AXIOMS ]-----------------------------+ || [O.3] AXIOMS    ||
// || | DOC: WHAT - Locks Rev 5, Limb 0x8000 MSB, flag/mask primitives, 2 leaf bits, 0x01 upstream, 3/4 DAG & QRN5.     | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates magic literals across re-entrant Block 3..5 routing, single frontier tip & fault benches.| || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe Hub constants; O.3.2 mirrors axioms as hoverable enums and fault-probe tokens.  | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Limb 0x8000, Flag, 2-Leaf Bit & POD Geometry Pins ]------------------- | || [O.3.1] AXIOMS  ||
#ifndef OMNI_QUARANTINE_INTERFACE_REV                                                                                // | || [O.3.1] IF_RV   ||
#define OMNI_QUARANTINE_INTERFACE_REV OMNI_U_CONST(5)                                                              // ==| || [PIN] REV=5     ||
#endif                                                                                                               // | || [O.3.1] END_RV  ||
#define OMNI_QUARANTINE_HUB_INTERFACE_REV OMNI_U_CONST(5)                                                          // ==| || [PIN] HREV=5    ||
#ifndef OMNI_QUARANTINE_BEDROCK_LIMB_BIT                                                                             // | || [O.3.1] IF_LMB  ||
#define OMNI_QUARANTINE_BEDROCK_LIMB_BIT OMNI_U_CONST(0x8000)                                                      // ==| || [PIN] LIMB_8000 ||
#endif                                                                                                               // | || [O.3.1] END_LMB ||
/** @brief Floor 4F prerequisite limb mask in bedrock.h 16-bit DAG (0x0FDF). */                                      // | || [O.3.1] DOC_RLM ||
#define OMNI_QUARANTINE_REQ_LIMB_MASK OMNI_U_CONST(0x0FDF)                                                           // | || [PIN] REQ_0FDF  ||
#define OMNI_QUARANTINE_LEAF_COUNT OMNI_U_CONST(2)                                                                   // | || [PIN] LVS=2     ||
#define OMNI_QUARANTINE_COHERENT_STATES OMNI_U_CONST(3)                                                            // ==| || [PIN] COH=3     ||
#define OMNI_QUARANTINE_MASK_SPACE OMNI_U_CONST(4)                                                                   // | || [PIN] SPACE=4   ||
#define OMNI_QUARANTINE_MASK_NONE OMNI_U_CONST(0x00)                                                                 // | || [PIN] M_00      ||
#define OMNI_QUARANTINE_BIT_CATCH_ALL OMNI_U_CONST(0x01)                                                             // | || [PIN] BIT_01    ||
#define OMNI_QUARANTINE_BIT_CHOICE OMNI_U_CONST(0x02)                                                                // | || [PIN] BIT_02    ||
#define OMNI_QUARANTINE_MASK_CATCH_ALL OMNI_U_CONST(0x01)                                                            // | || [PIN] M_01      ||
#define OMNI_QUARANTINE_UPSTREAM_LEAVES_MASK OMNI_U_CONST(0x01)                                                      // | || [PIN] UP_01     ||
#define OMNI_QUARANTINE_MASK_ALL OMNI_U_CONST(0x03)                                                                // ==| || [PIN] M_03      ||
#define OMNI_QUARANTINE_FLAG_OFF OMNI_U_CONST(0)                                                                     // | || [PIN] FLG_0     ||
#define OMNI_QUARANTINE_FLAG_ON OMNI_U_CONST(1)                                                                      // | || [PIN] FLG_1     ||
#define OMNI_QUARANTINE_POD_CFG_BYTES OMNI_U_CONST(8)                                                                // | || [PIN] CFG_8B    ||
#define OMNI_QUARANTINE_POD_FC_BYTES OMNI_U_CONST(20)                                                                // | || [PIN] FC_20B    ||
#define OMNI_QUARANTINE_SPEC_TABLE_BYTES OMNI_U_CONST(128)                                                         // ==| || [PIN] SPEC_128B ||
#define OMNI_QUARANTINE_SPEC_TABLE_MAGIC OMNI_U_CONST(0x51524E35)                                                  // ==| || [PIN] QRN5_MAG  ||
#define OMNI_QUARANTINE_HUB_ERR_VOID_REV OMNI_U_CONST(0x04DD)                                                        // | || [ERR] 0x04DD    ||
#define OMNI_QUARANTINE_HUB_ERR_UPSTREAM_OR_FRONTIER OMNI_U_CONST(0x04DE)                                            // | || [ERR] 0x04DE    ||
#define OMNI_QUARANTINE_HUB_ERR_INCOHERENT_MASK OMNI_U_CONST(0x04DF)                                                 // | || [ERR] 0x04DF    ||
#define OMNI_QUARANTINE_HUB_ERR_SPEC_TABLE_PARITY OMNI_U_CONST(0x04E0)                                               // | || [ERR] 0x04E0    ||
#define OMNI_QUARANTINE_HUB_ERR_CFG_CORRIDOR OMNI_U_CONST(0x04E1)                                                    // | || [ERR] 0x04E1    ||
#define OMNI_QUARANTINE_HUB_ERR_PARTIAL_AWAIT OMNI_U_CONST(0x04E2)                                                   // | || [ERR] 0x04E2    ||
// || | ---[ O.3.2: Hoverable Hub Axiom Enumeration & Fault-Probe Constants (!__ASSEMBLER__) ]------------------------- | || [O.3.2] AX_ENUM ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C++] OPN_AX    ||
extern "C" {                                                                                                         // | || [C++] EXT_AX    ||
#endif                                                                                                               // | || [C++] E_OPN_AX  ||
enum omnicode_quarantine_hub_axioms {                                                                                // | || [O.3.2] AX_OPN  ||
  OMNI_QUARANTINE_AXIOM_REV = 5,          /**< Floor 4F Hub Rev 5 ABI pin. */                                        // | || [O.3.2] AX_REV  ||
  OMNI_QUARANTINE_AXIOM_LEAVES = 2,       /**< Total Floor 4F atomic leaves (2). */                                  // | || [O.3.2] AX_LVS  ||
  OMNI_QUARANTINE_AXIOM_COH_ST = 3,       /**< Coherent DAG subsets out of 4 (3). */                                 // | || [O.3.2] AX_COH  ||
  OMNI_QUARANTINE_AXIOM_SPACE = 4,        /**< Full 2-bit mask sweep cardinality (4). */                             // | || [O.3.2] AX_SPC  ||
  OMNI_QUARANTINE_AXIOM_UPSTREAM = 1,     /**< Upstream leaf mask catch_all (0x01). */                               // | || [O.3.2] AX_UPS  ||
  OMNI_QUARANTINE_AXIOM_MASK_ALL = 3,     /**< Full 2-leaf Floor 4F mask (0x03). */                                  // | || [O.3.2] AX_ALL  ||
  OMNI_QUARANTINE_AXIOM_CFG_B = 8,        /**< Stack-only Hub cfg POD size (8B). */                                  // | || [O.3.2] AX_CFG8 ||
  OMNI_QUARANTINE_AXIOM_FC_B = 20,        /**< Stack-only Hub Flight Card size (20B). */                             // | || [O.3.2] AX_FC20 ||
  OMNI_QUARANTINE_AXIOM_SPEC_B = 128,     /**< Stack-only 128B QRN5 spec table POD. */                               // | || [O.3.2] AX_SP12 ||
  OMNI_QUARANTINE_AXIOM_ERR_LO = 0x04D1,  /**< Floor 4F error band lower bound. */                                   // | || [O.3.2] AX_ELO  ||
  OMNI_QUARANTINE_AXIOM_ERR_HI = 0x04E2,  /**< Floor 4F error band upper bound. */                                   // | || [O.3.2] AX_EHI  ||
  OMNI_QUARANTINE_VOID_REV = 0,           /**< Void zero revision probe -> NULL:HALT. */                             // | || [O.3.2] AX_VRV  ||
  OMNI_QUARANTINE_BAD_CHC_ONLY = 2        /**< Incoherent mask: CHOICE without CATCH_ALL (0x02). */                  // | || [O.3.2] AX_B02  ||
};                                                                                                                   // | || [O.3.2] AX_END  ||
#define OMNI_QUARANTINE_POISON_REV ((uint16_t)OMNI_U_CONST(0xFFFF))                                                  // | || [PIN] POIS16    ||
#define OMNI_QUARANTINE_POISON_U8 ((uint8_t)OMNI_U_CONST(0xFF))                                                      // | || [PIN] POIS8     ||
#define OMNI_QUARANTINE_VEC_QRN5_U64 ((uint64_t)0x0000000051524E35ULL)                                               // | || [PIN] V_QRN5    ||
#define OMNI_QUARANTINE_VEC_CAT5_U64 ((uint64_t)0x0000000043415435ULL)                                               // | || [PIN] V_CAT5    ||
#define OMNI_QUARANTINE_VEC_CHC5_U64 ((uint64_t)0x0000000043484335ULL)                                               // | || [PIN] V_CHC5    ||
#ifdef __cplusplus                                                                                                   // | || [C++] CLS_AX    ||
}                                                                                                                    // | || [C++] E_EXT_AX  ||
#endif                                                                                                               // | || [C++] E_CLS_AX  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Policy Injection, Survival Defaults & 128B QRN5 POD Surface | Z=0 SURFACE ]----------------------------+ || [O.4] SURFACE   ||
// || | DOC: WHAT - Probes config, clamps DEF_MASK inside 3 coherent DAG states, defines 8/20/128B PODs & closes CORE.  | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Hub defaults & pure C99 coherence check once while letting Blocks 3..5 re-enter per stage.  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps linear DAG; O.4.3 emits PODs, coherence fn & closes CORE_H.       | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Hub Override Latch) ]--------------------------------- | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
#define OMNI_QUARANTINE_HAS_GEN_CONFIG 1                                                                             // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_QUARANTINE_HAS_GEN_CONFIG                                                                               // | || [O.4.1] CHK_GEN ||
#define OMNI_QUARANTINE_HAS_GEN_CONFIG 0                                                                             // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_QUARANTINE_HAS_GEN_CONFIG                                                   // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if !defined(OMNI_QUARANTINE_DEF_MASK) && defined(OMNI_QUARANTINE_DEF_MASK_HEX)                                      // | || [O.4.1] BR_DMK  ||
#define OMNI_QUARANTINE_DEF_MASK OMNI_QUARANTINE_DEF_MASK_HEX                                                        // | || [O.4.1] SET_BDM ||
#endif                                                                                                               // | || [O.4.1] END_BDM ||
#if !defined(OMNI_QUARANTINE_STAGE_EXPLICIT_DEFAULT) && defined(OMNI_QUARANTINE_STAGE_EXPLICIT)                      // | || [O.4.1] BR_EXP  ||
#define OMNI_QUARANTINE_STAGE_EXPLICIT_DEFAULT OMNI_QUARANTINE_STAGE_EXPLICIT                                        // | || [O.4.1] SET_BEX ||
#endif                                                                                                               // | || [O.4.1] END_BEX ||
#if !defined(OMNI_QUARANTINE_REQUIRE_ALL_DEFAULT) && defined(OMNI_QUARANTINE_REQUIRE_ALL)                            // | || [O.4.1] BR_REQ  ||
#define OMNI_QUARANTINE_REQUIRE_ALL_DEFAULT OMNI_QUARANTINE_REQUIRE_ALL                                              // | || [O.4.1] SET_BRQ ||
#endif                                                                                                               // | || [O.4.1] END_BRQ ||
#if (OMNI_QUARANTINE_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                        // | || [O.4.1] CHK_IN1 ||
#define OMNI_QUARANTINE_CFG_INJECTED 1                                                                               // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_QUARANTINE_DEF_MASK) || defined(OMNI_QUARANTINE_STAGE_EXPLICIT_DEFAULT)                           // | || [O.4.1] CHK_IN2 ||
#define OMNI_QUARANTINE_CFG_INJECTED 1                                                                               // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_QUARANTINE_REQUIRE_ALL_DEFAULT) || defined(OMNI_QUARANTINE_REQUIRE_ALL)                           // | || [O.4.1] CHK_IN3 ||
#define OMNI_QUARANTINE_CFG_INJECTED 1                                                                               // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
#define OMNI_QUARANTINE_CFG_INJECTED 0                                                                               // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Hub Stage Corridor Rungs & Compile-Time Linear-Chain Clamps ]-------------------------- | || [O.4.2] RUNGS   ||
#ifndef OMNI_QUARANTINE_DEF_MASK                                                                                     // | || [O.4.2] IF_DMK  ||
#define OMNI_QUARANTINE_DEF_MASK OMNI_QUARANTINE_MASK_ALL                                                            // | || [DFLT] DEF_0X03 ||
#endif                                                                                                               // | || [O.4.2] END_DMK ||
#ifndef OMNI_QUARANTINE_STAGE_EXPLICIT_DEFAULT                                                                       // | || [O.4.2] IF_EXP  ||
#define OMNI_QUARANTINE_STAGE_EXPLICIT_DEFAULT OMNI_QUARANTINE_FLAG_OFF                                              // | || [DFLT] EXP=0    ||
#endif                                                                                                               // | || [O.4.2] END_EXP ||
#ifndef OMNI_QUARANTINE_REQUIRE_ALL_DEFAULT                                                                          // | || [O.4.2] IF_REQ  ||
#define OMNI_QUARANTINE_REQUIRE_ALL_DEFAULT OMNI_QUARANTINE_FLAG_ON                                                  // | || [DFLT] REQ=1    ||
#endif                                                                                                               // | || [O.4.2] END_REQ ||
#if (OMNI_QUARANTINE_DEF_MASK > OMNI_QUARANTINE_MASK_ALL)                                                            // | || [O.4.2] CLM_MAX ||
#error "O.4 OMNI_QUARANTINE_DEF_MASK breached O.3 2-bit ceiling (0x03)"                                              // | || [O.4.2] ERR_MAX ||
#endif                                                                                                               // | || [O.4.2] END_CMX ||
#if (OMNI_QUARANTINE_STAGE_EXPLICIT_DEFAULT > OMNI_QUARANTINE_FLAG_ON)                                               // | || [O.4.2] CLM_EX1 ||
#error "O.4 OMNI_QUARANTINE_STAGE_EXPLICIT_DEFAULT must be 0 or 1"                                                   // | || [O.4.2] ERR_EX1 ||
#endif                                                                                                               // | || [O.4.2] END_CE1 ||
#if (OMNI_QUARANTINE_REQUIRE_ALL_DEFAULT > OMNI_QUARANTINE_FLAG_ON)                                                  // | || [O.4.2] CLM_RQ1 ||
#error "O.4 OMNI_QUARANTINE_REQUIRE_ALL_DEFAULT must be 0 or 1"                                                      // | || [O.4.2] ERR_RQ1 ||
#endif                                                                                                               // | || [O.4.2] END_CR1 ||
#if (((OMNI_QUARANTINE_DEF_MASK) & OMNI_QUARANTINE_BIT_CHOICE) != OMNI_QUARANTINE_MASK_NONE)                         // | || [O.4.2] DAG_CHC ||
#if (((OMNI_QUARANTINE_DEF_MASK) & OMNI_QUARANTINE_MASK_CATCH_ALL) == 0U)                                            // | || [O.4.2] DAG_C1  ||
#error "O.4 incoherent OMNI_QUARANTINE_DEF_MASK: CHOICE (0x02) requires CATCH_ALL (0x01)"                            // | || [O.4.2] ERR_CHC ||
#endif                                                                                                               // | || [O.4.2] E_DC1   ||
#endif                                                                                                               // | || [O.4.2] E_DCHC  ||
// || | ---[ O.4.3: Hub Twin-Rail Enums, 8B/20B/128B POD Ontology, DAG Coherence Helper & CORE_H Closure ]------------- | || [O.4.3] ONTOLOGY||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
typedef enum omnicode_quarantine_hub_source OMNI_ENUM_U32 {                                                          // | || [O.4.3] SRC_ENM ||
  OMNI_QUARANTINE_SRC_FALLBACK = 0,                                                                                  // | || [O.4.3] SRC_FLB ||
  OMNI_QUARANTINE_SRC_CONFIG = 1,                                                                                    // | || [O.4.3] SRC_CFG ||
  OMNI_QUARANTINE_SRC_DATA = 2,                                                                                      // | || [O.4.3] SRC_DAT ||
  OMNI_QUARANTINE_SRC_CONFIG_DATA = 3                                                                                // | || [O.4.3] SRC_CFD ||
} omnicode_quarantine_hub_source_t;                                                                                  // | || [O.4.3] SRC_END ||
typedef enum omnicode_quarantine_hub_status {                                                                        // | || [O.4.3] ST_ENUM ||
  OMNI_QUARANTINE_HUB_PROCEED = 1,                                                                                   // | || [+1] PROCEED    ||
  OMNI_QUARANTINE_HUB_AWAIT = 0,                                                                                     // | || [0] AWAIT       ||
  OMNI_QUARANTINE_HUB_ROLLBACK = -1,                                                                                 // | || [-1] ROLLBACK   ||
  OMNI_QUARANTINE_HUB_HALT = -2                                                                                      // | || [NULL] HALT     ||
} omnicode_quarantine_hub_status_t;                                                                                  // | || [O.4.3] ST_END  ||
typedef enum omnicode_quarantine_hub_cpi_signal {                                                                    // | || [O.4.3] CPI_ENM ||
  OMNI_QUARANTINE_CPI_CLEAR = 1,                                                                                     // | || [+1] CPI_CLEAR  ||
  OMNI_QUARANTINE_CPI_CATCH = 0,                                                                                     // | || [0] CPI_CATCH   ||
  OMNI_QUARANTINE_CPI_THROW = -1,                                                                                    // | || [-1] CPI_THROW  ||
  OMNI_QUARANTINE_CPI_TRIP = -2                                                                                      // | || [NULL] CPI_TRIP ||
} omnicode_quarantine_hub_cpi_signal_t;                                                                              // | || [O.4.3] CPI_END ||
typedef struct omnicode_quarantine_cfg {                                                                             // | || [O.4.3] CFG_STR ||
  uint16_t interface_rev;                                                                                            // | || [POD] REV       ||
  uint8_t def_mask;                                                                                                  // | || [POD] DEF_MSK   ||
  uint8_t stage_explicit;                                                                                            // | || [POD] STG_EXP   ||
  uint8_t upstream_leaves_mask;                                                                                      // | || [POD] UP_MSK    ||
  uint8_t coherent_states;                                                                                           // | || [POD] COH_ST    ||
  uint8_t require_all;                                                                                               // | || [POD] REQ_ALL   ||
  uint8_t reserved_pad;                                                                                              // | || [POD] PAD_ZERO  ||
} omnicode_quarantine_cfg_t;                                                                                       // ==| || [POD] END_CFG   ||
typedef struct omnicode_quarantine_flight_card {                                                                     // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev;                                                                                            // | || [FC] INTF_REV   ||
  uint16_t coherent_states;                                                                                          // | || [FC] COH_ST     ||
  uint8_t active_mask;                                                                                               // | || [FC] ACT_MSK    ||
  uint8_t leaf_count;                                                                                                // | || [FC] LEAF_CNT   ||
  uint8_t tip_mask;                                                                                                  // | || [FC] TIP_MSK    ||
  uint8_t require_all;                                                                                               // | || [FC] REQ_ALL    ||
  uint8_t source;                                                                                                    // | || [FC] SOURCE     ||
  uint8_t commit_ok;                                                                                                 // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;                                                                                                // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;                                                                                              // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;                                                                                                 // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;                                                                                                // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;                                                                                                  // | || [FC] MACRO_CPI  ||
  int8_t micro_si;                                                                                                   // | || [FC] MICRO_SI   ||
  int8_t final_t4;                                                                                                   // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;                                                                                                // | || [FC] BATON_MSK  ||
} omnicode_quarantine_flight_card_t;                                                                               // ==| || [FC] END_FC     ||
typedef struct omnicode_quarantine_spec_table {                                                                      // | || [O.4.3] TBL_STR ||
  uint64_t vec_qrn5_magic_u64;                                                                                       // | || [TBL] V_QRN5    ||
  uint64_t vec_cat5_magic_u64;                                                                                       // | || [TBL] V_CAT5    ||
  uint64_t vec_chc5_magic_u64;                                                                                       // | || [TBL] V_CHC5    ||
  uint64_t vec_capsule_bytes_u64;                                                                                    // | || [TBL] V_CP96    ||
  uint64_t vec_capture_bytes_u64;                                                                                    // | || [TBL] V_BF64    ||
  uint64_t vec_choice_bytes_u64;                                                                                     // | || [TBL] V_CH64    ||
  uint64_t vec_postures_u64;                                                                                         // | || [TBL] V_PS4     ||
  uint64_t vec_limb_bit_u64;                                                                                         // | || [TBL] V_LMB     ||
  uint32_t table_magic;                                                                                              // | || [TBL] MAG       ||
  uint32_t cat_magic;                                                                                                // | || [TBL] CAT_MG    ||
  uint32_t chc_magic;                                                                                                // | || [TBL] CHC_MG    ||
  uint32_t spec_table_bytes;                                                                                         // | || [TBL] BYTES     ||
  uint32_t reserved_u32_a;                                                                                           // | || [TBL] R32A      ||
  uint32_t reserved_u32_b;                                                                                           // | || [TBL] R32B      ||
  uint32_t reserved_u32_c;                                                                                           // | || [TBL] R32C      ||
  uint32_t reserved_u32_d;                                                                                           // | || [TBL] R32D      ||
  uint16_t interface_rev;                                                                                            // | || [TBL] REV       ||
  uint16_t bedrock_limb_bit;                                                                                         // | || [TBL] LIMB      ||
  uint16_t error_band_lo;                                                                                            // | || [TBL] ELO       ||
  uint16_t error_band_hi;                                                                                            // | || [TBL] EHI       ||
  uint16_t capsule_bytes;                                                                                            // | || [TBL] CPS96     ||
  uint16_t capture_bytes;                                                                                            // | || [TBL] CAP64     ||
  uint16_t choice_card_bytes;                                                                                        // | || [TBL] CHC64     ||
  uint16_t reserved_u16_a;                                                                                           // | || [TBL] R16A      ||
  uint8_t leaf_count;                                                                                                // | || [TBL] LV2       ||
  uint8_t mask_all;                                                                                                  // | || [TBL] M03       ||
  uint8_t coherent_states;                                                                                           // | || [TBL] CH3       ||
  uint8_t mask_space;                                                                                                // | || [TBL] SP4       ||
  uint8_t upstream_leaves_mask;                                                                                      // | || [TBL] U01       ||
  uint8_t choice_posture_count;                                                                                      // | || [TBL] PS4       ||
  uint8_t cfg_pod_bytes;                                                                                             // | || [TBL] CF8       ||
  uint8_t flight_card_bytes;                                                                                         // | || [TBL] FC20      ||
  uint8_t reserved_u8_a;                                                                                             // | || [TBL] R8A       ||
  uint8_t reserved_u8_b;                                                                                             // | || [TBL] R8B       ||
  uint8_t reserved_u8_c;                                                                                             // | || [TBL] R8C       ||
  uint8_t reserved_u8_d;                                                                                             // | || [TBL] R8D       ||
  uint8_t reserved_u8_e;                                                                                             // | || [TBL] R8E       ||
  uint8_t reserved_u8_f;                                                                                             // | || [TBL] R8F       ||
  uint8_t reserved_u8_g;                                                                                             // | || [TBL] R8G       ||
  uint8_t reserved_u8_h;                                                                                             // | || [TBL] R8H       ||
} omnicode_quarantine_spec_table_t;                                                                                // ==| || [TBL] END_TBL   ||
#define OMNI_QRN_RV_ ((uint16_t)OMNI_QUARANTINE_HUB_INTERFACE_REV)                                                   // | || [O.4.3] Q_RV    ||
#define OMNI_QRN_DM_ ((uint8_t)OMNI_QUARANTINE_DEF_MASK)                                                             // | || [O.4.3] Q_DM    ||
#define OMNI_QRN_SE_ ((uint8_t)OMNI_QUARANTINE_STAGE_EXPLICIT_DEFAULT)                                               // | || [O.4.3] Q_SE    ||
#define OMNI_QRN_UP_ ((uint8_t)OMNI_QUARANTINE_UPSTREAM_LEAVES_MASK)                                                 // | || [O.4.3] Q_UP    ||
#define OMNI_QRN_CS_ ((uint8_t)OMNI_QUARANTINE_COHERENT_STATES)                                                      // | || [O.4.3] Q_CS    ||
#define OMNI_QRN_RA_ ((uint8_t)OMNI_QUARANTINE_REQUIRE_ALL_DEFAULT)                                                  // | || [O.4.3] Q_RA    ||
#define OMNI_QRN_MA_ ((uint8_t)OMNI_QUARANTINE_MASK_ALL)                                                             // | || [O.4.3] Q_MA    ||
#define OMNI_QRN_OF_ ((uint8_t)OMNI_QUARANTINE_FLAG_OFF)                                                             // | || [O.4.3] Q_OF    ||
#define OMNI_QRN_ON_ ((uint8_t)OMNI_QUARANTINE_FLAG_ON)                                                              // | || [O.4.3] Q_ON    ||
#define OMNI_QUARANTINE_DFLT_HI OMNI_QRN_RV_, OMNI_QRN_DM_, OMNI_QRN_SE_, OMNI_QRN_UP_                               // | || [O.4.3] D_HI    ||
#define OMNI_QUARANTINE_DFLT_LO OMNI_QRN_CS_, OMNI_QRN_RA_, ((uint8_t)0U)                                            // | || [O.4.3] D_LO    ||
#define OMNI_QUARANTINE_DEFAULT_CFG {OMNI_QUARANTINE_DFLT_HI, OMNI_QUARANTINE_DFLT_LO}                               // | || [O.4.3] DFLT_CF ||
#define OMNI_QUARANTINE_FB_HI OMNI_QRN_RV_, OMNI_QRN_MA_, OMNI_QRN_OF_, OMNI_QRN_UP_                                 // | || [O.4.3] F_HI    ||
#define OMNI_QUARANTINE_FB_LO OMNI_QRN_CS_, OMNI_QRN_ON_, ((uint8_t)0U)                                              // | || [O.4.3] F_LO    ||
#define OMNI_QUARANTINE_FALLBACK_CFG {OMNI_QUARANTINE_FB_HI, OMNI_QUARANTINE_FB_LO}                                  // | || [O.4.3] FLBK_CF ||
OMNI_NODISCARD static inline omnicode_quarantine_cfg_t                                                               // | || [O.4.3] FN_DCF0 ||
omni_quarantine_default_cfg(void) OMNI_NOEXCEPT {                                                                    // | || [O.4.3] FN_DCF  ||
  const omnicode_quarantine_cfg_t c = OMNI_QUARANTINE_DEFAULT_CFG;                                                   // | || [O.4.3] DCF_C   ||
  return c;                                                                                                        // ==| || [O.4.3] DCF_RET ||
}                                                                                                                    // | || [O.4.3] END_DCF ||
OMNI_NODISCARD static inline omnicode_quarantine_cfg_t                                                               // | || [O.4.3] FN_FCF0 ||
omni_quarantine_fallback_cfg(void) OMNI_NOEXCEPT {                                                                   // | || [O.4.3] FN_FCF  ||
  const omnicode_quarantine_cfg_t c = OMNI_QUARANTINE_FALLBACK_CFG;                                                  // | || [O.4.3] FCF_C   ||
  return c;                                                                                                        // ==| || [O.4.3] FCF_RET ||
}                                                                                                                    // | || [O.4.3] END_FCF ||
OMNI_NODISCARD static inline bool omni_quarantine_source_is_valid(                                                   // | || [O.4.3] FN_SV   ||
    omnicode_quarantine_hub_source_t src) OMNI_NOEXCEPT {                                                            // | || [O.4.3] ARG_SV  ||
  return (unsigned int)src <= (unsigned int)OMNI_QUARANTINE_SRC_CONFIG_DATA;                                       // ==| || [O.4.3] SV_RET  ||
}                                                                                                                    // | || [O.4.3] END_SV  ||
OMNI_NODISCARD static inline bool omni_quarantine_source_has_config(                                                 // | || [O.4.3] FN_SC   ||
    omnicode_quarantine_hub_source_t src) OMNI_NOEXCEPT {                                                            // | || [O.4.3] ARG_SC  ||
  return omni_quarantine_source_is_valid(src)                                                                        // | || [O.4.3] SC_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_QUARANTINE_SRC_CONFIG) != 0U);                                   // ==| || [O.4.3] SC_2    ||
}                                                                                                                    // | || [O.4.3] END_SC  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.4.3] COH_FN0 ||
omni_quarantine_mask_is_coherent(unsigned int mask) OMNI_NOEXCEPT {                                                  // | || [O.4.3] COH_FN  ||
  const unsigned int zero = (unsigned int)OMNI_QUARANTINE_MASK_NONE;                                                 // | || [O.4.3] COH_ZRO ||
  const unsigned int bad = mask & ~(unsigned int)OMNI_QUARANTINE_MASK_ALL;                                           // | || [O.4.3] BAD_BIT ||
  if (bad != zero) { return false; }                                                                                 // | || [O.4.3] CHK_RNG ||
  return (((mask + 1U) & mask) == zero);                                                                           // ==| || [O.4.3] COH_OK  ||
}                                                                                                                    // | || [O.4.3] COH_END ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_CLS ||
}                                                                                                                    // | || [C++] END_EXT   ||
#endif                                                                                                               // | || [C++] END_CPP   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
#endif /* OMNICODE_TRACK0_BEDROCK_QUARANTINE_CORE_H */                                                             // ==| || [PIN] CORE_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Routes W^X containment and uncoerced Covenant choice under one MSB wall doorway.       : || [O.5] HUMAN     ||
// ||   : For Systems Programmers & Architects: Closes QUARANTINE_CORE_H before re-entrant Blocks 3..5 (Limb 0x8000).   : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_sub_orchestrator | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Core once-guard settled (Floor 4F MSB Hub); yielding across OPENING --> BODY to re-entrant 2-leaf router.     : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Re-Entrant 2-Leaf DAG Router 0x00..0x03   | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Stage Selector | [B.2] Bottom-Up Includes | [B.3] Mask & Tips | [B.4] Contract  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Routing Cog Map (class=c_sub_orchestrator | B.0 -> B.1..B.3 -> B.4) | Z=0 MAP ]-------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Stage & DAG Closure : Resolves NEED_* / DEF_MASK into transient downward-closed INC_* flags. | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Bottom-Up Inclusion : Includes catch_all -> choice in order & wipes transient NEED_* flags.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Mask & Frontier Tips: Computes OMNI_QUARANTINE_ACTIVE_MASK (0x00..0x03) & single TIP_* flag. | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Re-Entrant Stage Selector & Transient Downward DAG Closure | Z=0 ROUTER ]---------------------+ || [B.1] SELECTOR  ||
// || | DOC: WHAT - Resolves caller NEED_* / DEF_MASK into transient downward-closed INC_CTA / INC_CHC flags.           | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Enforces monotonic 3/4 DAG expansion without leaking transient stage macros after include.          | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 inspects explicit NEED_* selectors first, then falls back cleanly to DEF_MASK.                | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Explicit NEED_* Selector & Downward DAG Closure ]-------------------------------------------------- | || [B.1.1] ROUTER  ||
#if defined(OMNI_QUARANTINE_NEED_NONE)                                                                               // | || [B.1.1] CK_NON  ||
#define OMNI_QUARANTINE_STAGE_EXPLICIT_ OMNI_QUARANTINE_FLAG_ON                                                      // | || [B.1.1] HIT_NON ||
#endif                                                                                                               // | || [B.1.1] END_NON ||
#if defined(OMNI_QUARANTINE_NEED_CATCH_ALL)                                                                          // | || [B.1.1] CK_CTA  ||
#ifndef OMNI_QUARANTINE_STAGE_EXPLICIT_                                                                              // | || [B.1.1] NDF_EX0 ||
#define OMNI_QUARANTINE_STAGE_EXPLICIT_ OMNI_QUARANTINE_FLAG_ON                                                      // | || [B.1.1] HIT_CTA ||
#endif                                                                                                               // | || [B.1.1] END_EX0 ||
#endif                                                                                                               // | || [B.1.1] END_CTA ||
#if defined(OMNI_QUARANTINE_NEED_CHOICE)                                                                             // | || [B.1.1] CK_CHC  ||
#ifndef OMNI_QUARANTINE_STAGE_EXPLICIT_                                                                              // | || [B.1.1] NDF_EX1 ||
#define OMNI_QUARANTINE_STAGE_EXPLICIT_ OMNI_QUARANTINE_FLAG_ON                                                      // | || [B.1.1] HIT_CHC ||
#endif                                                                                                               // | || [B.1.1] END_EX1 ||
#endif                                                                                                               // | || [B.1.1] END_CHC ||
#if (OMNI_QUARANTINE_STAGE_EXPLICIT_DEFAULT != OMNI_QUARANTINE_FLAG_OFF)                                             // | || [B.1.1] IF_DFEX ||
#ifndef OMNI_QUARANTINE_STAGE_EXPLICIT_                                                                              // | || [B.1.1] NDF_DFX ||
#define OMNI_QUARANTINE_STAGE_EXPLICIT_ OMNI_QUARANTINE_FLAG_ON                                                      // | || [B.1.1] HIT_DFX ||
#endif                                                                                                               // | || [B.1.1] END_DX  ||
#endif                                                                                                               // | || [B.1.1] END_DFX ||
#ifndef OMNI_QUARANTINE_STAGE_EXPLICIT_                                                                              // | || [B.1.1] NDF_AUT ||
#define OMNI_QUARANTINE_AUTO_ALL_ OMNI_QUARANTINE_FLAG_ON                                                            // | || [B.1.1] SET_AUT ||
#endif                                                                                                               // | || [B.1.1] END_NAU ||
#if defined(OMNI_QUARANTINE_NEED_ALL)                                                                                // | || [B.1.2] BR_ALL  ||
#define OMNI_QUARANTINE_INC_CTA OMNI_QUARANTINE_FLAG_ON                                                              // | || [B.1.2] ALL_CTA ||
#define OMNI_QUARANTINE_INC_CHC OMNI_QUARANTINE_FLAG_ON                                                              // | || [B.1.2] ALL_CHC ||
#elif defined(OMNI_QUARANTINE_AUTO_ALL_)                                                                             // | || [B.1.2] BR_AUTO ||
#if ((OMNI_QUARANTINE_DEF_MASK & OMNI_QUARANTINE_BIT_CATCH_ALL) != OMNI_QUARANTINE_MASK_NONE)                        // | || [B.1.2] DM_CTA  ||
#define OMNI_QUARANTINE_INC_CTA OMNI_QUARANTINE_FLAG_ON                                                              // | || [B.1.2] AD_CTA  ||
#endif                                                                                                               // | || [B.1.2] E_DMCTA ||
#if ((OMNI_QUARANTINE_DEF_MASK & OMNI_QUARANTINE_BIT_CHOICE) != OMNI_QUARANTINE_MASK_NONE)                           // | || [B.1.2] DM_CHC  ||
#define OMNI_QUARANTINE_INC_CHC OMNI_QUARANTINE_FLAG_ON                                                              // | || [B.1.2] AD_CHC  ||
#endif                                                                                                               // | || [B.1.2] E_DMCHC ||
#else                                                                                                                // | || [B.1.2] BR_EXP  ||
#if defined(OMNI_QUARANTINE_NEED_CHOICE)                                                                             // | || [B.1.2] CL_CHC  ||
#define OMNI_QUARANTINE_INC_CHC OMNI_QUARANTINE_FLAG_ON                                                              // | || [B.1.2] SET_CHC ||
#endif                                                                                                               // | || [B.1.2] E_CCHC  ||
#if defined(OMNI_QUARANTINE_NEED_CATCH_ALL) || defined(OMNI_QUARANTINE_INC_CHC)                                      // | || [B.1.2] CL_CTA  ||
#define OMNI_QUARANTINE_INC_CTA OMNI_QUARANTINE_FLAG_ON                                                              // | || [B.1.2] SET_CTA ||
#endif                                                                                                               // | || [B.1.2] E_CCTA  ||
#endif                                                                                                               // | || [B.1.2] END_BR  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Topological Leaf Inclusion & Macro Hygiene (catch_all -> choice) | Z=0 INCLUDE ]------------+ || [B.2] INCLUDE   ||
// || | DOC: WHAT - Includes Floor 4F leaves strictly in topological order (catch_all.h -> choice.h).                   | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees Leaf 0 baton 0x01 seals before Leaf 1 mounts and scrubs all transient NEED_*/INC_* defs. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 gates each leaf include on INC_* and undefs every transient selector immediately after.       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Ordered Leaf Inclusion & Transient Macro Scrub ]--------------------------------------------------- | || [B.2.1] INCLUDE ||
#ifdef OMNI_QUARANTINE_INC_CTA                                                                                       // | || [B.2.1] SW_CTA  ||
#include "bedrock/quarantine/catch_all.h"                                                                            // | || [B.2.1] INC_CTA ||
#endif                                                                                                               // | || [B.2.1] END_CTA ||
#ifdef OMNI_QUARANTINE_INC_CHC                                                                                       // | || [B.2.1] SW_CHC  ||
#include "bedrock/quarantine/choice.h"                                                                               // | || [B.2.1] INC_CHC ||
#endif                                                                                                               // | || [B.2.1] END_CHC ||
#ifdef OMNI_QUARANTINE_INC_CTA                                                                                       // | || [B.2.2] CL_CTA  ||
#undef OMNI_QUARANTINE_INC_CTA                                                                                       // | || [B.2.2] UN_CTA  ||
#endif                                                                                                               // | || [B.2.2] E_CCTA  ||
#ifdef OMNI_QUARANTINE_INC_CHC                                                                                       // | || [B.2.2] CL_CHC  ||
#undef OMNI_QUARANTINE_INC_CHC                                                                                       // | || [B.2.2] UN_CHC  ||
#endif                                                                                                               // | || [B.2.2] E_CCHC  ||
#ifdef OMNI_QUARANTINE_STAGE_EXPLICIT_                                                                               // | || [B.2.2] CL_EXP  ||
#undef OMNI_QUARANTINE_STAGE_EXPLICIT_                                                                               // | || [B.2.2] UN_EXP  ||
#endif                                                                                                               // | || [B.2.2] E_CEXP  ||
#ifdef OMNI_QUARANTINE_AUTO_ALL_                                                                                     // | || [B.2.2] CL_AUT  ||
#undef OMNI_QUARANTINE_AUTO_ALL_                                                                                     // | || [B.2.2] UN_AUT  ||
#endif                                                                                                               // | || [B.2.2] E_CAUT  ||
#ifdef OMNI_QUARANTINE_NEED_NONE                                                                                     // | || [B.2.2] CL_NON  ||
#undef OMNI_QUARANTINE_NEED_NONE                                                                                     // | || [B.2.2] UN_NON  ||
#endif                                                                                                               // | || [B.2.2] E_CNON  ||
#ifdef OMNI_QUARANTINE_NEED_ALL                                                                                      // | || [B.2.2] CL_ALL  ||
#undef OMNI_QUARANTINE_NEED_ALL                                                                                      // | || [B.2.2] UN_ALL  ||
#endif                                                                                                               // | || [B.2.2] E_CALL  ||
#ifdef OMNI_QUARANTINE_NEED_CATCH_ALL                                                                                // | || [B.2.2] CL_NCT  ||
#undef OMNI_QUARANTINE_NEED_CATCH_ALL                                                                                // | || [B.2.2] UN_NCT  ||
#endif                                                                                                               // | || [B.2.2] E_CNCT  ||
#ifdef OMNI_QUARANTINE_NEED_CHOICE                                                                                   // | || [B.2.2] CL_NCH  ||
#undef OMNI_QUARANTINE_NEED_CHOICE                                                                                   // | || [B.2.2] UN_NCH  ||
#endif                                                                                                               // | || [B.2.2] E_CNCH  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Re-Entrant 2-Bit Active Mask & Single Frontier-Tip Audit Telemetry | Z=0 TELEMETRY ]----------+ || [B.3] MASK_COMP ||
// || | DOC: WHAT - Recomputes OMNI_QUARANTINE_ACTIVE_MASK (0x00..0x03) and single frontier OMNI_QUARANTINE_TIP_MASK.   | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps staged re-entry strictly monotonic and lets Block 4 probe only the single active tip leaf.    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 folds HAS_* guards into 2-bit bitmasks on every re-entrant pass cleanly.                      | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Re-Entrant Active Mask & Single-Tip Computation ]-------------------------------------------------- | || [B.3.1] TELEM   ||
#ifdef OMNI_QUARANTINE_HAS_CATCH_ALL                                                                                 // | || [B.3.1] IF_H0   ||
#undef OMNI_QUARANTINE_HAS_CATCH_ALL                                                                                 // | || [B.3.1] CL_H0   ||
#endif                                                                                                               // | || [B.3.1] EN_H0   ||
#ifdef OMNICODE_TRACK0_BEDROCK_QUARANTINE_CATCH_ALL_H                                                                // | || [B.3.1] CK_H0   ||
#define OMNI_QUARANTINE_HAS_CATCH_ALL OMNI_QUARANTINE_BIT_CATCH_ALL                                                  // | || [B.3.1] ON_H0   ||
#else                                                                                                                // | || [B.3.1] EL_H0   ||
#define OMNI_QUARANTINE_HAS_CATCH_ALL OMNI_QUARANTINE_MASK_NONE                                                      // | || [B.3.1] OF_H0   ||
#endif                                                                                                               // | || [B.3.1] ED_H0   ||
#ifdef OMNI_QUARANTINE_HAS_CHOICE                                                                                    // | || [B.3.1] IF_H1   ||
#undef OMNI_QUARANTINE_HAS_CHOICE                                                                                    // | || [B.3.1] CL_H1   ||
#endif                                                                                                               // | || [B.3.1] EN_H1   ||
#ifdef OMNICODE_TRACK0_BEDROCK_QUARANTINE_CHOICE_H                                                                   // | || [B.3.1] CK_H1   ||
#define OMNI_QUARANTINE_HAS_CHOICE OMNI_QUARANTINE_BIT_CHOICE                                                        // | || [B.3.1] ON_H1   ||
#else                                                                                                                // | || [B.3.1] EL_H1   ||
#define OMNI_QUARANTINE_HAS_CHOICE OMNI_QUARANTINE_MASK_NONE                                                         // | || [B.3.1] OF_H1   ||
#endif                                                                                                               // | || [B.3.1] ED_H1   ||
#ifdef OMNI_QUARANTINE_ACTIVE_MASK                                                                                   // | || [B.3.1] IF_ACT  ||
#undef OMNI_QUARANTINE_ACTIVE_MASK                                                                                   // | || [B.3.1] CL_ACT  ||
#endif                                                                                                               // | || [B.3.1] EN_ACT  ||
#define OMNI_QUARANTINE_ACTIVE_MASK (OMNI_QUARANTINE_HAS_CATCH_ALL | OMNI_QUARANTINE_HAS_CHOICE)                   // ==| || [B.3.1] DEF_MSK ||
#ifdef OMNI_QUARANTINE_TIP_CATCH_ALL                                                                                 // | || [B.3.2] IF_T0   ||
#undef OMNI_QUARANTINE_TIP_CATCH_ALL                                                                                 // | || [B.3.2] CL_T0   ||
#endif                                                                                                               // | || [B.3.2] EN_T0   ||
#if (OMNI_QUARANTINE_ACTIVE_MASK == OMNI_QUARANTINE_MASK_CATCH_ALL)                                                  // | || [B.3.2] SW_T0   ||
#define OMNI_QUARANTINE_TIP_CATCH_ALL OMNI_QUARANTINE_FLAG_ON                                                        // | || [B.3.2] ON_T0   ||
#else                                                                                                                // | || [B.3.2] EL_T0   ||
#define OMNI_QUARANTINE_TIP_CATCH_ALL OMNI_QUARANTINE_FLAG_OFF                                                       // | || [B.3.2] OF_T0   ||
#endif                                                                                                               // | || [B.3.2] ED_T0   ||
#ifdef OMNI_QUARANTINE_TIP_CHOICE                                                                                    // | || [B.3.2] IF_T1   ||
#undef OMNI_QUARANTINE_TIP_CHOICE                                                                                    // | || [B.3.2] CL_T1   ||
#endif                                                                                                               // | || [B.3.2] EN_T1   ||
#if (OMNI_QUARANTINE_ACTIVE_MASK == OMNI_QUARANTINE_MASK_ALL)                                                        // | || [B.3.2] SW_T1   ||
#define OMNI_QUARANTINE_TIP_CHOICE OMNI_QUARANTINE_FLAG_ON                                                           // | || [B.3.2] ON_T1   ||
#else                                                                                                                // | || [B.3.2] EL_T1   ||
#define OMNI_QUARANTINE_TIP_CHOICE OMNI_QUARANTINE_FLAG_OFF                                                          // | || [B.3.2] OF_T1   ||
#endif                                                                                                               // | || [B.3.2] ED_T1   ||
#ifdef OMNI_QUARANTINE_TIP_MASK                                                                                      // | || [B.3.2] IF_TM   ||
#undef OMNI_QUARANTINE_TIP_MASK                                                                                      // | || [B.3.2] CL_TM   ||
#endif                                                                                                               // | || [B.3.2] EN_TM   ||
#if (OMNI_QUARANTINE_TIP_CHOICE != OMNI_QUARANTINE_FLAG_OFF)                                                         // | || [B.3.2] TM_1    ||
#define OMNI_QUARANTINE_TIP_MASK OMNI_QUARANTINE_BIT_CHOICE                                                        // ==| || [B.3.2] TM_02   ||
#elif (OMNI_QUARANTINE_TIP_CATCH_ALL != OMNI_QUARANTINE_FLAG_OFF)                                                    // | || [B.3.2] TM_0    ||
#define OMNI_QUARANTINE_TIP_MASK OMNI_QUARANTINE_BIT_CATCH_ALL                                                       // | || [B.3.2] TM_01   ||
#else                                                                                                                // | || [B.3.2] TM_EL   ||
#define OMNI_QUARANTINE_TIP_MASK OMNI_QUARANTINE_MASK_NONE                                                           // | || [B.3.2] TM_00   ||
#endif                                                                                                               // | || [B.3.2] TM_END  ||
#define OMNI_QUARANTINE_HAS_MASK(m) (((OMNI_QUARANTINE_ACTIVE_MASK) & (m)) == (m))                                   // | || [B.3.2] HAS_MK  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & @body_contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Climbs cleanly from W^X quarantine to Vision-of-Choice cards without overlap.          : || [B.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Pure preprocessor 2-leaf router computing ACTIVE_MASK & TIP_MASK <= 1.  : || [B.4] ENGINE    ||
// ||   : @body_contract class=c_sub_orchestrator | domain=bedrock | archetype=operational | subsystems=3 | no_leak=true: || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Floor 4F Hub 4x4 Bench  | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Assert | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: Quarantine Hub 4x4 Proof Bench (class=c_sub_orchestrator | A.0 -> A.1..A.6) | Z=0 BENCH ]--------------+ || [A.0] QA_INDEX  ||
// || | - [A.1..A.6] 9 static pins, single-tip dispatch & 128B QRN5, triad gate, 3-state DAG, DAR & Proof Sheet.        | || [A.0] MAP       ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Once-Guarded Static Pins & O(1) Seal Probe) | Z=0 VERIFY ]-----------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 9 compile-time Floor 4F Hub calipers and O(1) sealed-joint readiness across Floor 0/2A.       | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents POD size, Limb 0x8000, or upstream seal drift from passing compilation silently.           | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 guards 9 static asserts once and runs sec1_always_pass() over O(1) sealed latches.            | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (9 pins & seals ok) | 0=AWAIT (held) | -1=ROLLBACK (n/a) | NULL=HALT (seal breach)      | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Once-Guarded Static Calipers & O(1) Seal Verification ]-------------------------------------------- | || [A.1.1] VERIFY  ||
#ifndef OMNICODE_TRACK0_BEDROCK_QUARANTINE_HUB_S1_DONE                                                               // | || [A.1.1] ONCE_S1 ||
#define OMNICODE_TRACK0_BEDROCK_QUARANTINE_HUB_S1_DONE 1                                                             // | || [A.1.1] SET_S1  ||
OMNI_STATIC_ASSERT(OMNI_QUARANTINE_INTERFACE_REV == 5U, qrn_rev5, "rev5");                                           // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(OMNI_QUARANTINE_BEDROCK_LIMB_BIT == 0x8000U, qrn_limb8000, "0x8000");                             // | || [A.1.1] SA_02   ||
OMNI_STATIC_ASSERT(OMNI_QUARANTINE_LEAF_COUNT == 2U, qrn_lvs2, "2 leaves");                                          // | || [A.1.1] SA_03   ||
OMNI_STATIC_ASSERT(OMNI_QUARANTINE_COHERENT_STATES == 3U, qrn_coh3, "3 coherent");                                   // | || [A.1.1] SA_04   ||
OMNI_STATIC_ASSERT(OMNI_QUARANTINE_MASK_ALL == 0x03U, qrn_m03, "0x03");                                              // | || [A.1.1] SA_05   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_quarantine_cfg_t) == 8U, qrn_cfg8, "8B");                                         // | || [A.1.1] SA_06   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_quarantine_flight_card_t) == 20U, qrn_fc20, "20B");                               // | || [A.1.1] SA_07   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_quarantine_spec_table_t) == 128U, qrn_tbl128, "128B");                            // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(OMNI_QUARANTINE_SPEC_TABLE_MAGIC == 0x51524E35U, qrn_mag, "QRN5");                                // | || [A.1.1] SA_09   ||
#ifdef __cplusplus                                                                                                   // | || [C++] OPN_S1    ||
extern "C" {                                                                                                         // | || [C++] EXT_S1    ||
#endif                                                                                                               // | || [C++] E_OPN_S1  ||
OMNI_NODISCARD static inline enum omnicode_quarantine_hub_status                                                     // | || [A.1.1] FN_S1R  ||
omni_quarantine_hub_sec1_always_pass(bool require_proceed) OMNI_NOEXCEPT {                                           // | || [A.1.1] FN_S1   ||
  const bool ok = (OMNI_QUARANTINE_INTERFACE_REV == OMNI_U_CONST(5))                                                 // | || [A.1.1] S1_OK1  ||
      && (OMNI_QUARANTINE_MASK_ALL == OMNI_U_CONST(0x03)) && ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                   // | || [A.1.1] S1_OK2  ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U);                                                              // | || [A.1.1] S1_OK3  ||
  OMNI_TRIPWIRE_GATE(ok, OMNI_QUARANTINE_HUB_HALT);                                                                  // | || [A.1.1] S1_TRP  ||
  return require_proceed ? OMNI_QUARANTINE_HUB_PROCEED : OMNI_QUARANTINE_HUB_AWAIT;                                // ==| || [A.1.1] S1_RET  ||
}                                                                                                                    // | || [A.1.1] END_S1  ||
#ifdef __cplusplus                                                                                                   // | || [C++] CLS_S1    ||
}                                                                                                                    // | || [C++] E_EXT_S1  ||
#endif                                                                                                               // | || [C++] E_CLS_S1  ||
#endif /* OMNICODE_TRACK0_BEDROCK_QUARANTINE_HUB_S1_DONE */                                                          // | || [A.1.1] END_S1D ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Single-Tip Dispatch, 4-Mask Sweep & 128B QRN5) | Z=0 BENCH ]--------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Dispatches single-tip audit, sweeps all 4 masks (3 coherent), and verifies 128B QRN5 table parity.  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Catches incoherent 0x02 stage masks, void/poison revisions & spec-table drift before release.       | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 routes single-tip audit macros; A.2.2 validates cfg, QRN5 table & fault-inversion probes.     | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (3/4 coh & QRN5 ok) | 0=AWAIT (fallback) | -1=ROLLBACK (drift) | NULL=HALT (void/pois)  | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Single-Frontier Audit Dispatch & Leaf 1 Self-Audit ]----------------------------------------------- | || [A.2.1] DISPTCH ||
#ifdef OMNI_QUARANTINE_MASK_OK                                                                                       // | || [A.2.1] CLR_MK  ||
#undef OMNI_QUARANTINE_MASK_OK                                                                                       // | || [A.2.1] UN_MK   ||
#endif                                                                                                               // | || [A.2.1] E_MK    ||
#define OMNI_QRN_ACT_U_ ((unsigned int)OMNI_QUARANTINE_ACTIVE_MASK)                                                  // | || [A.2.1] DEF_M0  ||
#define OMNI_QUARANTINE_MASK_OK() omni_quarantine_mask_is_coherent(OMNI_QRN_ACT_U_)                                  // | || [A.2.1] DEF_MK  ||
#ifdef OMNI_QUARANTINE_AUDIT_ACTIVE                                                                                  // | || [A.2.1] CLR_AA  ||
#undef OMNI_QUARANTINE_AUDIT_ACTIVE                                                                                  // | || [A.2.1] UN_AA   ||
#endif                                                                                                               // | || [A.2.1] E_AA    ||
#if (OMNI_QUARANTINE_TIP_CHOICE != OMNI_QUARANTINE_FLAG_OFF)                                                         // | || [A.2.1] AA_1    ||
#define OMNI_QUARANTINE_AUDIT_ACTIVE() (OMNI_QUARANTINE_MASK_OK() && omni_choice_is_ready())                         // | || [A.2.1] AA_CHC  ||
#elif (OMNI_QUARANTINE_TIP_CATCH_ALL != OMNI_QUARANTINE_FLAG_OFF)                                                    // | || [A.2.1] AA_0    ||
#define OMNI_QUARANTINE_AUDIT_ACTIVE() (OMNI_QUARANTINE_MASK_OK() && omni_catch_all_is_ready())                      // | || [A.2.1] AA_CTA  ||
#else                                                                                                                // | || [A.2.1] AA_EL   ||
#define OMNI_QUARANTINE_AUDIT_ACTIVE() OMNI_QUARANTINE_MASK_OK()                                                     // | || [A.2.1] AA_NON  ||
#endif                                                                                                               // | || [A.2.1] AA_END  ||
#ifdef OMNICODE_TRACK0_BEDROCK_QUARANTINE_CHOICE_H                                                                   // | || [A.2.1] IF_CHC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_QUARANTINE_SELF_AUDIT_DONE                                                           // | || [A.2.1] ONCE_SA ||
#define OMNICODE_TRACK0_BEDROCK_QUARANTINE_SELF_AUDIT_DONE 1                                                         // | || [A.2.1] SET_SA  ||
#ifdef __cplusplus                                                                                                   // | || [C++] OPN_LS    ||
extern "C" {                                                                                                         // | || [C++] EXT_LS    ||
#endif                                                                                                               // | || [C++] E_OPN_LS  ||
OMNI_NODISCARD static inline bool omni_quarantine_self_audit(void) OMNI_NOEXCEPT {                                   // | || [A.2.1] FN_LSA  ||
  return OMNI_QUARANTINE_MASK_OK()                                                                                   // | || [A.2.1] LSA_1   ||
      && ((unsigned int)OMNI_QUARANTINE_ACTIVE_MASK == (unsigned int)OMNI_QUARANTINE_MASK_ALL)                       // | || [A.2.1] LSA_2   ||
      && omni_choice_is_ready();                                                                                   // ==| || [A.2.1] LSA_3   ||
}                                                                                                                    // | || [A.2.1] END_LSA ||
#ifdef __cplusplus                                                                                                   // | || [C++] CLS_LS    ||
}                                                                                                                    // | || [C++] E_EXT_LS  ||
#endif                                                                                                               // | || [C++] E_CLS_LS  ||
#endif /* OMNICODE_TRACK0_BEDROCK_QUARANTINE_SELF_AUDIT_DONE */                                                      // | || [A.2.1] END_LSD ||
#ifndef OMNICODE_TRACK0_BEDROCK_QUARANTINE_HUB_S2_DONE                                                               // | || [A.2.2] ONCE_S2 ||
#define OMNICODE_TRACK0_BEDROCK_QUARANTINE_HUB_S2_DONE 1                                                             // | || [A.2.2] SET_S2  ||
#ifdef __cplusplus                                                                                                   // | || [C++] OPN_S2    ||
extern "C" {                                                                                                         // | || [C++] EXT_S2    ||
#endif                                                                                                               // | || [C++] E_OPN_S2  ||
OMNI_NODISCARD static inline enum omnicode_quarantine_hub_status omni_quarantine_hub_t4_meet(                        // | || [A.2.2] FN_MT1  ||
    enum omnicode_quarantine_hub_status a, enum omnicode_quarantine_hub_status b) OMNI_NOEXCEPT {                    // | || [A.2.2] FN_MT2  ||
  if ((a == OMNI_QUARANTINE_HUB_HALT) || (b == OMNI_QUARANTINE_HUB_HALT)                                             // | || [A.2.2] MT_H1   ||
      || ((int)a < (int)OMNI_QUARANTINE_HUB_ROLLBACK)                                                                // | || [A.2.2] MT_H2A  ||
      || ((int)b < (int)OMNI_QUARANTINE_HUB_ROLLBACK)) {                                                             // | || [A.2.2] MT_H2   ||
    return OMNI_QUARANTINE_HUB_HALT;                                                                                 // | || [A.2.2] MT_HR   ||
  }                                                                                                                  // | || [A.2.2] MT_HE   ||
  if ((a == OMNI_QUARANTINE_HUB_ROLLBACK) || (b == OMNI_QUARANTINE_HUB_ROLLBACK)) {                                  // | || [A.2.2] MT_RB   ||
    return OMNI_QUARANTINE_HUB_ROLLBACK;                                                                             // | || [A.2.2] MT_RBR  ||
  }                                                                                                                  // | || [A.2.2] MT_RBE  ||
  if ((a == OMNI_QUARANTINE_HUB_AWAIT) || (b == OMNI_QUARANTINE_HUB_AWAIT)) {                                        // | || [A.2.2] MT_AW   ||
    return OMNI_QUARANTINE_HUB_AWAIT;                                                                                // | || [A.2.2] MT_AW2  ||
  }                                                                                                                  // | || [A.2.2] MT_AW3  ||
  return OMNI_QUARANTINE_HUB_PROCEED;                                                                              // ==| || [A.2.2] MT_OK   ||
}                                                                                                                    // | || [A.2.2] END_MT  ||
OMNI_NODISCARD static inline enum omnicode_quarantine_hub_status omni_quarantine_validate_cfg(                       // | || [A.2.2] FN_VL   ||
    const omnicode_quarantine_cfg_t *cfg) OMNI_NOEXCEPT {                                                            // | || [A.2.2] ARG_VL  ||
  bool poison;                                                                                                       // | || [A.2.2] VL_PS   ||
  bool bad_rev;                                                                                                      // | || [A.2.2] VL_RV   ||
  bool bad_flg;                                                                                                      // | || [A.2.2] VL_FL   ||
  bool bad_dag;                                                                                                      // | || [A.2.2] VL_DG   ||
  bool full_auto;                                                                                                    // | || [A.2.2] VL_FA   ||
  OMNI_THROW_IF(cfg == OMNI_NULL, OMNI_QUARANTINE_HUB_ROLLBACK);                                                     // | || [A.2.2] VL_NUL  ||
  poison = (cfg->interface_rev == (uint16_t)OMNI_QUARANTINE_VOID_REV)                                                // | || [A.2.2] VL_P0   ||
      || (cfg->interface_rev == OMNI_QUARANTINE_POISON_REV)                                                          // | || [A.2.2] VL_P1   ||
      || (cfg->def_mask == OMNI_QUARANTINE_POISON_U8)                                                                // | || [A.2.2] VL_P1B  ||
      || (cfg->stage_explicit == OMNI_QUARANTINE_POISON_U8)                                                          // | || [A.2.2] VL_P2   ||
      || (cfg->require_all == OMNI_QUARANTINE_POISON_U8)                                                             // | || [A.2.2] VL_P2B  ||
      || (cfg->reserved_pad == OMNI_QUARANTINE_POISON_U8);                                                           // | || [A.2.2] VL_P3   ||
  OMNI_TRIPWIRE_GATE(!poison, OMNI_QUARANTINE_HUB_HALT);                                                             // | || [A.2.2] VL_HLT  ||
  bad_rev = (cfg->interface_rev != (uint16_t)OMNI_QUARANTINE_AXIOM_REV);                                             // | || [A.2.2] VL_BRV  ||
  bad_flg = (cfg->stage_explicit > 1U) || (cfg->require_all > 1U) || (cfg->reserved_pad != 0U);                      // | || [A.2.2] VL_BF   ||
  bad_dag = !omni_quarantine_mask_is_coherent((unsigned int)cfg->def_mask)                                           // | || [A.2.2] VL_BD1  ||
      || (cfg->upstream_leaves_mask != (uint8_t)OMNI_QUARANTINE_UPSTREAM_LEAVES_MASK)                                // | || [A.2.2] VL_BD2  ||
      || (cfg->coherent_states != (uint8_t)OMNI_QUARANTINE_COHERENT_STATES);                                         // | || [A.2.2] VL_BD3  ||
  OMNI_THROW_IF(bad_rev || bad_flg || bad_dag, OMNI_QUARANTINE_HUB_ROLLBACK);                                        // | || [A.2.2] VL_RBK  ||
  full_auto = (cfg->def_mask == (uint8_t)OMNI_QUARANTINE_MASK_ALL)                                                   // | || [A.2.2] VL_FA1  ||
      && (cfg->stage_explicit == 0U) && (cfg->require_all == 1U);                                                    // | || [A.2.2] VL_FA2  ||
  OMNI_CLEAR_IF(full_auto, OMNI_QUARANTINE_HUB_PROCEED);                                                             // | || [A.2.2] VL_CLR  ||
  return OMNI_QUARANTINE_HUB_AWAIT;                                                                                // ==| || [A.2.2] VL_RET  ||
}                                                                                                                    // | || [A.2.2] END_VL  ||
OMNI_NODISCARD static inline enum omnicode_quarantine_hub_status omni_quarantine_resolve_cfg_from(                   // | || [A.2.2] FN_RSF1 ||
    const omnicode_quarantine_cfg_t *cfg, omnicode_quarantine_hub_source_t caller_src,                               // | || [A.2.2] FN_RSF2 ||
    omnicode_quarantine_cfg_t *OMNI_RESTRICT out_cfg,                                                                // | || [A.2.2] FN_RSF3 ||
    omnicode_quarantine_hub_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                         // | || [A.2.2] FN_RSF4 ||
  const omnicode_quarantine_cfg_t def_cfg = OMNI_QUARANTINE_DEFAULT_CFG;                                             // | || [A.2.2] RS_DEF  ||
  const omnicode_quarantine_cfg_t *const chosen = (cfg != OMNI_NULL) ? cfg : &def_cfg;                               // | || [A.2.2] RS_CHS  ||
  const omnicode_quarantine_hub_source_t flb_src = OMNI_CATCH_OR(                                                    // | || [A.2.2] RS_FS1  ||
      OMNI_QUARANTINE_CFG_INJECTED > 0, OMNI_QUARANTINE_SRC_CONFIG, OMNI_QUARANTINE_SRC_FALLBACK);                   // | || [A.2.2] RS_FS2  ||
  omnicode_quarantine_hub_source_t eff_src = flb_src;                                                                // | || [A.2.2] RS_ES1  ||
  enum omnicode_quarantine_hub_status st = omni_quarantine_validate_cfg(chosen);                                     // | || [A.2.2] RS_VAL  ||
  OMNI_TRIPWIRE_GATE(st != OMNI_QUARANTINE_HUB_HALT, OMNI_QUARANTINE_HUB_HALT);                                      // | || [A.2.2] RS_HLT  ||
  OMNI_THROW_IF(st == OMNI_QUARANTINE_HUB_ROLLBACK, OMNI_QUARANTINE_HUB_ROLLBACK);                                   // | || [A.2.2] RS_RBK  ||
  OMNI_THROW_IF((out_cfg == OMNI_NULL) || !omni_quarantine_source_is_valid(caller_src),                              // | || [A.2.2] RS_NUL1 ||
                OMNI_QUARANTINE_HUB_ROLLBACK);                                                                       // | || [A.2.2] RS_NUL2 ||
  if (cfg != OMNI_NULL) {                                                                                            // | || [A.2.2] RS_ES2  ||
    eff_src = (caller_src == OMNI_QUARANTINE_SRC_FALLBACK) ? OMNI_QUARANTINE_SRC_DATA : caller_src;                  // | || [A.2.2] RS_ES3  ||
  }                                                                                                                  // | || [A.2.2] RS_ES4  ||
  if ((cfg == OMNI_NULL) || omni_quarantine_source_has_config(eff_src)) {                                            // | || [A.2.2] RS_CFG  ||
    st = omni_quarantine_hub_t4_meet(st, OMNI_QUARANTINE_HUB_AWAIT);                                                 // | || [A.2.2] RS_CAW  ||
  }                                                                                                                  // | || [A.2.2] RS_ECF  ||
  *out_cfg = *chosen;                                                                                                // | || [A.2.2] RS_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = eff_src; }                                                                  // | || [A.2.2] RS_WS2  ||
  return st;                                                                                                       // ==| || [A.2.2] RS_RET  ||
}                                                                                                                    // | || [A.2.2] END_RSF ||
OMNI_NODISCARD static inline enum omnicode_quarantine_hub_status omni_quarantine_resolve_cfg(                        // | || [A.2.2] FN_RS1  ||
    const omnicode_quarantine_cfg_t *cfg, omnicode_quarantine_cfg_t *OMNI_RESTRICT out_cfg,                          // | || [A.2.2] FN_RS2  ||
    omnicode_quarantine_hub_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                         // | || [A.2.2] FN_RS3  ||
  return omni_quarantine_resolve_cfg_from(cfg, OMNI_QUARANTINE_SRC_DATA, out_cfg, out_src);                        // ==| || [A.2.2] RS_DL   ||
}                                                                                                                    // | || [A.2.2] END_RS  ||
OMNI_NODISCARD static inline enum omnicode_quarantine_hub_status omni_quarantine_table_fallback(                     // | || [A.2.2] FN_TFB  ||
    omnicode_quarantine_spec_table_t *out_tbl) OMNI_NOEXCEPT {                                                       // | || [A.2.2] ARG_TFB ||
  if (out_tbl == OMNI_NULL) { return OMNI_QUARANTINE_HUB_ROLLBACK; }                                                 // | || [A.2.2] TFB_NUL ||
  omni_memzero_fixed((void *)out_tbl, sizeof(*out_tbl));                                                             // | || [A.2.2] TFB_ZRO ||
  out_tbl->vec_qrn5_magic_u64 = OMNI_QUARANTINE_VEC_QRN5_U64;                                                        // | || [A.2.2] TFB_V1  ||
  out_tbl->vec_cat5_magic_u64 = OMNI_QUARANTINE_VEC_CAT5_U64;                                                        // | || [A.2.2] TFB_V2  ||
  out_tbl->vec_chc5_magic_u64 = OMNI_QUARANTINE_VEC_CHC5_U64;                                                        // | || [A.2.2] TFB_V3  ||
  out_tbl->vec_capsule_bytes_u64 = (uint64_t)OMNI_CATCH_ALL_CAPSULE_BYTES;                                           // | || [A.2.2] TFB_V4  ||
  out_tbl->vec_capture_bytes_u64 = (uint64_t)OMNI_CATCH_ALL_CAPTURE_BYTES;                                           // | || [A.2.2] TFB_V5  ||
  out_tbl->vec_choice_bytes_u64 = (uint64_t)OMNI_CHOICE_CARD_BYTES;                                                  // | || [A.2.2] TFB_V6  ||
  out_tbl->vec_postures_u64 = (uint64_t)OMNI_CHOICE_POSTURE_COUNT;                                                   // | || [A.2.2] TFB_V7  ||
  out_tbl->vec_limb_bit_u64 = (uint64_t)OMNI_QUARANTINE_BEDROCK_LIMB_BIT;                                            // | || [A.2.2] TFB_V8  ||
  out_tbl->table_magic = (uint32_t)OMNI_QUARANTINE_SPEC_TABLE_MAGIC;                                                 // | || [A.2.2] TFB_M1  ||
  out_tbl->cat_magic = (uint32_t)OMNI_CATCH_ALL_MAGIC;                                                               // | || [A.2.2] TFB_M2  ||
  out_tbl->chc_magic = (uint32_t)OMNI_CHOICE_MAGIC;                                                                  // | || [A.2.2] TFB_M3  ||
  out_tbl->spec_table_bytes = (uint32_t)OMNI_QUARANTINE_SPEC_TABLE_BYTES;                                            // | || [A.2.2] TFB_SZ  ||
  out_tbl->interface_rev = (uint16_t)OMNI_QUARANTINE_AXIOM_REV;                                                      // | || [A.2.2] TFB_RV  ||
  out_tbl->bedrock_limb_bit = (uint16_t)OMNI_QUARANTINE_BEDROCK_LIMB_BIT;                                            // | || [A.2.2] TFB_LB  ||
  out_tbl->error_band_lo = (uint16_t)OMNI_QUARANTINE_AXIOM_ERR_LO;                                                   // | || [A.2.2] TFB_EL  ||
  out_tbl->error_band_hi = (uint16_t)OMNI_QUARANTINE_AXIOM_ERR_HI;                                                   // | || [A.2.2] TFB_EH  ||
  out_tbl->capsule_bytes = (uint16_t)OMNI_CATCH_ALL_CAPSULE_BYTES;                                                   // | || [A.2.2] TFB_CP  ||
  out_tbl->capture_bytes = (uint16_t)OMNI_CATCH_ALL_CAPTURE_BYTES;                                                   // | || [A.2.2] TFB_BF  ||
  out_tbl->choice_card_bytes = (uint16_t)OMNI_CHOICE_CARD_BYTES;                                                     // | || [A.2.2] TFB_CH  ||
  out_tbl->leaf_count = (uint8_t)OMNI_QUARANTINE_LEAF_COUNT;                                                         // | || [A.2.2] TFB_LV  ||
  out_tbl->mask_all = (uint8_t)OMNI_QUARANTINE_MASK_ALL;                                                             // | || [A.2.2] TFB_MA  ||
  out_tbl->coherent_states = (uint8_t)OMNI_QUARANTINE_COHERENT_STATES;                                               // | || [A.2.2] TFB_CO  ||
  out_tbl->mask_space = (uint8_t)OMNI_QUARANTINE_MASK_SPACE;                                                         // | || [A.2.2] TFB_SP  ||
  out_tbl->upstream_leaves_mask = (uint8_t)OMNI_QUARANTINE_UPSTREAM_LEAVES_MASK;                                     // | || [A.2.2] TFB_UP  ||
  out_tbl->choice_posture_count = (uint8_t)OMNI_CHOICE_POSTURE_COUNT;                                                // | || [A.2.2] TFB_PS  ||
  out_tbl->cfg_pod_bytes = (uint8_t)OMNI_QUARANTINE_POD_CFG_BYTES;                                                   // | || [A.2.2] TFB_C8  ||
  out_tbl->flight_card_bytes = (uint8_t)OMNI_QUARANTINE_POD_FC_BYTES;                                                // | || [A.2.2] TFB_F20 ||
  return OMNI_QUARANTINE_HUB_PROCEED;                                                                              // ==| || [A.2.2] TFB_OK  ||
}                                                                                                                    // | || [A.2.2] END_TFB ||
OMNI_NODISCARD static inline enum omnicode_quarantine_hub_status omni_quarantine_table_validate(                     // | || [A.2.2] FN_TVL  ||
    const omnicode_quarantine_spec_table_t *tbl) OMNI_NOEXCEPT {                                                     // | || [A.2.2] ARG_TVL ||
  omnicode_quarantine_spec_table_t ref;                                                                              // | || [A.2.2] TVL_REF ||
  OMNI_THROW_IF(tbl == OMNI_NULL, OMNI_QUARANTINE_HUB_ROLLBACK);                                                     // | || [A.2.2] TVL_NL  ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [A.2.2] TVL_H1  ||
      (tbl->interface_rev != (uint16_t)OMNI_QUARANTINE_VOID_REV)                                                     // | || [A.2.2] TVL_H2  ||
          && (tbl->interface_rev != OMNI_QUARANTINE_POISON_REV) && (tbl->table_magic != 0U),                         // | || [A.2.2] TVL_H3  ||
      OMNI_QUARANTINE_HUB_HALT);                                                                                     // | || [A.2.2] TVL_H4  ||
  if (omni_quarantine_table_fallback(&ref) != OMNI_QUARANTINE_HUB_PROCEED) {                                         // | || [A.2.2] TVL_FB  ||
    return OMNI_QUARANTINE_HUB_HALT;                                                                                 // | || [A.2.2] TVL_FB2 ||
  }                                                                                                                  // | || [A.2.2] TVL_FB3 ||
  OMNI_THROW_IF(                                                                                                     // | || [A.2.2] TVL_CT1 ||
      !omni_ct_bytes_eq((const uint8_t *)(const void *)tbl,                                                          // | || [A.2.2] TVL_CT2 ||
                        (const uint8_t *)(const void *)&ref, sizeof(ref)),                                           // | || [A.2.2] TVL_CT3 ||
      OMNI_QUARANTINE_HUB_ROLLBACK);                                                                                 // | || [A.2.2] TVL_CT4 ||
  return OMNI_QUARANTINE_HUB_PROCEED;                                                                              // ==| || [A.2.2] TVL_OK  ||
}                                                                                                                    // | || [A.2.2] END_TVL ||
OMNI_NODISCARD static inline enum omnicode_quarantine_hub_status omni_quarantine_table_eval_from(                    // | || [A.2.2] FN_TEV1 ||
    const omnicode_quarantine_spec_table_t *tbl, omnicode_quarantine_hub_source_t tbl_src,                           // | || [A.2.2] FN_TEV2 ||
    const omnicode_quarantine_cfg_t *cfg, omnicode_quarantine_hub_source_t cfg_src,                                  // | || [A.2.2] FN_TEV3 ||
    omnicode_quarantine_cfg_t *OMNI_RESTRICT out_cfg,                                                                // | || [A.2.2] FN_TEV4 ||
    omnicode_quarantine_hub_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                         // | || [A.2.2] FN_TEV5 ||
  omnicode_quarantine_hub_source_t rsrc = OMNI_QUARANTINE_SRC_FALLBACK;                                              // | || [A.2.2] TEV_SR  ||
  enum omnicode_quarantine_hub_status ts;                                                                            // | || [A.2.2] TEV_TS  ||
  enum omnicode_quarantine_hub_status cs;                                                                            // | || [A.2.2] TEV_CS  ||
  OMNI_THROW_IF(!omni_quarantine_source_is_valid(tbl_src)                                                            // | || [A.2.2] TEV_SV0 ||
                    || !omni_quarantine_source_is_valid(cfg_src),                                                    // | || [A.2.2] TEV_SV  ||
                OMNI_QUARANTINE_HUB_ROLLBACK);                                                                       // | || [A.2.2] TEV_SV2 ||
  ts = omni_quarantine_table_validate(tbl);                                                                          // | || [A.2.2] TEV_TV  ||
  OMNI_TRIPWIRE_GATE(ts != OMNI_QUARANTINE_HUB_HALT, OMNI_QUARANTINE_HUB_HALT);                                      // | || [A.2.2] TEV_TH  ||
  OMNI_THROW_IF(ts == OMNI_QUARANTINE_HUB_ROLLBACK, OMNI_QUARANTINE_HUB_ROLLBACK);                                   // | || [A.2.2] TEV_TR  ||
  cs = omni_quarantine_resolve_cfg_from(cfg, cfg_src, out_cfg, &rsrc);                                               // | || [A.2.2] TEV_CR  ||
  OMNI_TRIPWIRE_GATE(cs != OMNI_QUARANTINE_HUB_HALT, OMNI_QUARANTINE_HUB_HALT);                                      // | || [A.2.2] TEV_CH  ||
  OMNI_THROW_IF(cs == OMNI_QUARANTINE_HUB_ROLLBACK, OMNI_QUARANTINE_HUB_ROLLBACK);                                   // | || [A.2.2] TEV_CRB ||
  {                                                                                                                  // | || [A.2.2] TEV_M   ||
    const unsigned int merged = (unsigned int)tbl_src | (unsigned int)rsrc;                                          // | || [A.2.2] TEV_MG  ||
    const omnicode_quarantine_hub_source_t eff = (omnicode_quarantine_hub_source_t)merged;                           // | || [A.2.2] TEV_EF  ||
    if (out_src != OMNI_NULL) { *out_src = eff; }                                                                    // | || [A.2.2] TEV_WS  ||
    if (omni_quarantine_source_has_config(eff)) {                                                                    // | || [A.2.2] TEV_CF  ||
      return omni_quarantine_hub_t4_meet(cs, OMNI_QUARANTINE_HUB_AWAIT);                                             // | || [A.2.2] TEV_CF2 ||
    }                                                                                                                // | || [A.2.2] TEV_CF3 ||
  }                                                                                                                  // | || [A.2.2] TEV_EM  ||
  return cs;                                                                                                       // ==| || [A.2.2] TEV_OK  ||
}                                                                                                                    // | || [A.2.2] END_TEV ||
OMNI_NODISCARD static inline enum omnicode_quarantine_hub_status                                                     // | || [A.2.2] FN_S2R  ||
omni_quarantine_hub_sec2_never_fail(void) OMNI_NOEXCEPT {                                                            // | || [A.2.2] FN_S2   ||
  const omnicode_quarantine_cfg_t nom_cfg = OMNI_QUARANTINE_FALLBACK_CFG;                                            // | || [A.2.2] NOM_CF  ||
  omnicode_quarantine_cfg_t bad_cfg = OMNI_QUARANTINE_FALLBACK_CFG;                                                  // | || [A.2.2] BAD_CF  ||
  omnicode_quarantine_cfg_t sink = OMNI_QUARANTINE_FALLBACK_CFG;                                                     // | || [A.2.2] SNK_CF  ||
  omnicode_quarantine_hub_source_t src = OMNI_QUARANTINE_SRC_FALLBACK;                                               // | || [A.2.2] SRC_VR  ||
  unsigned int m = 0U;                                                                                               // | || [A.2.2] M_VR    ||
  unsigned int coh_cnt = 0U;                                                                                         // | || [A.2.2] COH_C   ||
  bool halt_ok = true;                                                                                               // | || [A.2.2] HL_OK   ||
  bool rbk_ok = true;                                                                                                // | || [A.2.2] RB_OK   ||
  bool nom_ok = true;                                                                                                // | || [A.2.2] NM_OK   ||
  for (m = 0U; m < (unsigned int)OMNI_QUARANTINE_MASK_SPACE; ++m) {                                                  // | || [A.2.2] SWP_LP  ||
    if (omni_quarantine_mask_is_coherent(m)) { ++coh_cnt; }                                                          // | || [A.2.2] SWP_IN  ||
  }                                                                                                                  // | || [A.2.2] SWP_EN  ||
  bad_cfg.interface_rev = (uint16_t)OMNI_QUARANTINE_VOID_REV;                                                        // | || [A.2.2] VD_SET  ||
  halt_ok = halt_ok && (omni_quarantine_validate_cfg(&bad_cfg) == OMNI_QUARANTINE_HUB_HALT);                         // | || [A.2.2] VD_CHK  ||
  bad_cfg = omni_quarantine_fallback_cfg();                                                                          // | || [A.2.2] RS_BAD  ||
  bad_cfg.def_mask = (uint8_t)OMNI_QUARANTINE_BAD_CHC_ONLY;                                                          // | || [A.2.2] BM_SET  ||
  rbk_ok = rbk_ok && (omni_quarantine_validate_cfg(&bad_cfg) == OMNI_QUARANTINE_HUB_ROLLBACK);                       // | || [A.2.2] BM_CHK  ||
  nom_ok = nom_ok && (omni_quarantine_resolve_cfg(                                                                   // | || [A.2.2] NM_1A0  ||
                          (const omnicode_quarantine_cfg_t *)OMNI_NULL, &sink, &src)                                 // | || [A.2.2] NM_1A   ||
                      == OMNI_QUARANTINE_HUB_AWAIT)                                                                  // | || [A.2.2] NM_1B   ||
      && (omni_quarantine_resolve_cfg(&nom_cfg, &sink, &src) >= OMNI_QUARANTINE_HUB_AWAIT);                          // | || [A.2.2] NM_2    ||
  {                                                                                                                  // | || [A.2.2] TBL_O   ||
    omnicode_quarantine_spec_table_t stbl;                                                                           // | || [A.2.2] TBL_V   ||
    omnicode_quarantine_cfg_t t_cfg = OMNI_QUARANTINE_FALLBACK_CFG;                                                  // | || [A.2.2] TBL_C   ||
    omnicode_quarantine_hub_source_t t_src = OMNI_QUARANTINE_SRC_FALLBACK;                                           // | || [A.2.2] TBL_S   ||
    nom_ok = nom_ok && (omni_quarantine_table_fallback(&stbl) == OMNI_QUARANTINE_HUB_PROCEED)                        // | || [A.2.2] TBL_FB  ||
        && (omni_quarantine_table_validate(&stbl) == OMNI_QUARANTINE_HUB_PROCEED)                                    // | || [A.2.2] TBL_VL  ||
        && (omni_quarantine_table_eval_from(&stbl, OMNI_QUARANTINE_SRC_DATA, &nom_cfg,                               // | || [A.2.2] TBL_E1  ||
                                            OMNI_QUARANTINE_SRC_CONFIG, &t_cfg, &t_src)                              // | || [A.2.2] TBL_E2  ||
            == OMNI_QUARANTINE_HUB_AWAIT)                                                                            // | || [A.2.2] TBL_E3  ||
        && (t_src == OMNI_QUARANTINE_SRC_CONFIG_DATA);                                                               // | || [A.2.2] TBL_E4  ||
    stbl.interface_rev = (uint16_t)OMNI_QUARANTINE_VOID_REV;                                                         // | || [A.2.2] TBL_VD  ||
    halt_ok = halt_ok && (omni_quarantine_table_validate(&stbl) == OMNI_QUARANTINE_HUB_HALT);                        // | || [A.2.2] TBL_VH  ||
  }                                                                                                                  // | || [A.2.2] TBL_E   ||
  OMNI_TRIPWIRE_GATE(halt_ok, OMNI_QUARANTINE_HUB_HALT);                                                             // | || [A.2.2] S2_HLT  ||
  OMNI_THROW_IF((coh_cnt != (unsigned int)OMNI_QUARANTINE_AXIOM_COH_ST) || !rbk_ok || !nom_ok,                       // | || [A.2.2] S2_RBK  ||
                OMNI_QUARANTINE_HUB_ROLLBACK);                                                                       // | || [A.2.2] S2_RB2  ||
  return OMNI_QUARANTINE_HUB_PROCEED;                                                                              // ==| || [A.2.2] S2_OK   ||
}                                                                                                                    // | || [A.2.2] END_S2  ||
OMNI_NODISCARD static inline enum omnicode_quarantine_hub_status                                                     // | || [A.2.2] FN_HSA0 ||
omni_quarantine_hub_self_audit(void) OMNI_NOEXCEPT {                                                                 // | || [A.2.2] FN_HSA  ||
  return omni_quarantine_hub_t4_meet(omni_quarantine_hub_sec1_always_pass(true),                                     // | || [A.2.2] HSA_1   ||
                                     omni_quarantine_hub_sec2_never_fail());                                       // ==| || [A.2.2] HSA_2   ||
}                                                                                                                    // | || [A.2.2] END_HSA ||
#ifdef __cplusplus                                                                                                   // | || [C++] CLS_S2    ||
}                                                                                                                    // | || [C++] E_EXT_S2  ||
#endif                                                                                                               // | || [C++] E_CLS_S2  ||
#endif /* OMNICODE_TRACK0_BEDROCK_QUARANTINE_HUB_S2_DONE */                                                          // | || [A.2.2] END_S2D ||
#endif /* OMNICODE_TRACK0_BEDROCK_QUARANTINE_CHOICE_H */                                                             // | || [A.2.2] END_CHC ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Relational Assertions & 4-Signal Quad Hub Gate | AUDIT --> CLOSING ]---------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Resolves caller hub policy card with 2-bit provenance and Null-Sink Dominance over 0x04DD..0x04E2.  | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Ensures invalid/void hub cards fail closed with zero mutation of caller output buffers.             | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 runs orch_triad_gate() & hub_triad_gate_core_() enforcing HALT > ROLLBACK > AWAIT > PROCEED.  | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (valid cfg) | 0=AWAIT (fallback/partial) | -1=ROLLBACK (OOB) | NULL=HALT (void/poison)  | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Live 4-Signal Quad Hub Triad Gate & Policy Resolver ]---------------------------------------------- | || [A.3.1] TRIAD   ||
#ifndef OMNICODE_TRACK0_BEDROCK_QUARANTINE_ORCH_TRIAD_DONE                                                           // | || [A.3.1] ONCE_WR ||
#define OMNICODE_TRACK0_BEDROCK_QUARANTINE_ORCH_TRIAD_DONE 1                                                         // | || [A.3.1] SET_WR  ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (OMNI_QUARANTINE_MASK_ALL == OMNI_U_CONST(0x03))                                                                 // | || [A.3.1] WIRE_2A ||
        && (OMNI_QUARANTINE_COHERENT_STATES == OMNI_U_CONST(3)),                                                     // | || [A.3.1] WIRE_2  ||
    quarantine_orchestrator_mask_wire,                                                                               // | || [A.3.1] WIRE_4  ||
    "Tripwire: Floor 4F orchestrator mask 0x03 & 3 coherent states must stay locked"                                 // | || [A.3.1] WIRE_5  ||
);                                                                                                                 // ==| || [A.3.1] WIRE_6  ||
#ifdef __cplusplus                                                                                                   // | || [C++] OPN_TG    ||
extern "C" {                                                                                                         // | || [C++] EXT_TG    ||
#endif                                                                                                               // | || [C++] E_OPN_TG  ||
OMNI_NODISCARD static inline int omni_quarantine_orch_triad_gate(unsigned int mask) OMNI_NOEXCEPT {                  // | || [A.3.1] FN_TG   ||
  OMNI_TRIPWIRE_GATE(OMNI_QUARANTINE_INTERFACE_REV == OMNI_QUARANTINE_HUB_INTERFACE_REV, -2);                        // | || [A.3.1] TG_WIRE ||
  OMNI_THROW_IF(!omni_quarantine_mask_is_coherent(mask), -1);                                                        // | || [A.3.1] TG_THW  ||
  return OMNI_CATCH_OR(mask == (unsigned int)OMNI_QUARANTINE_MASK_ALL, 1, 0);                                      // ==| || [A.3.1] TG_CAT  ||
}                                                                                                                    // | || [A.3.1] TG_END  ||
#ifdef __cplusplus                                                                                                   // | || [C++] CLS_TG    ||
}                                                                                                                    // | || [C++] E_EXT_TG  ||
#endif                                                                                                               // | || [C++] E_CLS_TG  ||
#endif /* OMNICODE_TRACK0_BEDROCK_QUARANTINE_ORCH_TRIAD_DONE */                                                      // | || [A.3.1] END_WR  ||
#ifdef omni_quarantine_all_stages_ready                                                                              // | || [A.3.1] CLR_ASR ||
#undef omni_quarantine_all_stages_ready                                                                              // | || [A.3.1] UN_ASR  ||
#endif                                                                                                               // | || [A.3.1] E_ASR   ||
#define OMNI_QRN_ALL_OK_ OMNI_QUARANTINE_HAS_MASK(OMNI_QUARANTINE_MASK_ALL)                                          // | || [A.3.1] ASR_A   ||
#define omni_quarantine_all_stages_ready() (OMNI_QRN_ALL_OK_ && OMNI_QUARANTINE_AUDIT_ACTIVE())                      // | || [A.3.1] ASR     ||
#ifdef OMNICODE_TRACK0_BEDROCK_QUARANTINE_CHOICE_H                                                                   // | || [A.3.2] IF_CHC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_QUARANTINE_HUB_S3_DONE                                                               // | || [A.3.2] ONCE_S3 ||
#define OMNICODE_TRACK0_BEDROCK_QUARANTINE_HUB_S3_DONE 1                                                             // | || [A.3.2] SET_S3  ||
#ifdef __cplusplus                                                                                                   // | || [C++] OPN_S3    ||
extern "C" {                                                                                                         // | || [C++] EXT_S3    ||
#endif                                                                                                               // | || [C++] E_OPN_S3  ||
OMNI_NODISCARD static inline enum omnicode_quarantine_hub_status                                                     // | || [A.3.2] FN_HTC0 ||
omni_quarantine_hub_triad_gate_core_(                                                                                // | || [A.3.2] FN_HTC1 ||
    const omnicode_quarantine_cfg_t *probe_cfg,                                                                      // | || [A.3.2] FN_HTC2A||
    omnicode_quarantine_hub_source_t caller_src, bool sec2_ok,                                                       // | || [A.3.2] FN_HTC2 ||
    omnicode_quarantine_cfg_t *OMNI_RESTRICT out_res,                                                                // | || [A.3.2] FN_HTC3 ||
    omnicode_quarantine_hub_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                         // | || [A.3.2] FN_HTC4 ||
  omnicode_quarantine_cfg_t resolved;                                                                                // | || [A.3.2] RES_CF  ||
  omnicode_quarantine_hub_source_t src = OMNI_QUARANTINE_SRC_FALLBACK;                                               // | || [A.3.2] RES_SR  ||
  enum omnicode_quarantine_hub_status st;                                                                            // | || [A.3.2] ST_VAR  ||
  OMNI_TRIPWIRE_GATE(sec2_ok, OMNI_QUARANTINE_HUB_HALT);                                                             // | || [A.3.2] S3_HL1  ||
  st = omni_quarantine_resolve_cfg_from(probe_cfg, caller_src, &resolved, &src);                                     // | || [A.3.2] RES_RUN ||
  OMNI_TRIPWIRE_GATE(st != OMNI_QUARANTINE_HUB_HALT, OMNI_QUARANTINE_HUB_HALT);                                      // | || [A.3.2] PSN_HLT ||
  OMNI_THROW_IF(st == OMNI_QUARANTINE_HUB_ROLLBACK, OMNI_QUARANTINE_HUB_ROLLBACK);                                   // | || [A.3.2] RBK_THW ||
  if (out_res != OMNI_NULL) { *out_res = resolved; }                                                                 // | || [A.3.2] W_RES   ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [A.3.2] W_SRC   ||
  OMNI_CLEAR_IF(st == OMNI_QUARANTINE_HUB_PROCEED, OMNI_QUARANTINE_HUB_PROCEED);                                     // | || [A.3.2] CLR_RET ||
  return OMNI_QUARANTINE_HUB_AWAIT;                                                                                // ==| || [A.3.2] CAT_R2  ||
}                                                                                                                    // | || [A.3.2] END_HTC ||
OMNI_NODISCARD static inline enum omnicode_quarantine_hub_status omni_quarantine_hub_triad_gate(                     // | || [A.3.2] FN_HTG  ||
    const omnicode_quarantine_cfg_t *probe_cfg) OMNI_NOEXCEPT {                                                      // | || [A.3.2] ARG_HTG ||
  return omni_quarantine_hub_triad_gate_core_(                                                                       // | || [A.3.2] HTG_G1  ||
      probe_cfg, OMNI_QUARANTINE_SRC_DATA,                                                                           // | || [A.3.2] HTG_G2A ||
      omni_quarantine_hub_self_audit() >= OMNI_QUARANTINE_HUB_AWAIT,                                                 // | || [A.3.2] HTG_G2  ||
      (omnicode_quarantine_cfg_t *)OMNI_NULL, (omnicode_quarantine_hub_source_t *)OMNI_NULL);                      // ==| || [A.3.2] HTG_G3  ||
}                                                                                                                    // | || [A.3.2] END_HTG ||
#ifdef __cplusplus                                                                                                   // | || [C++] CLS_S3    ||
}                                                                                                                    // | || [C++] E_EXT_S3  ||
#endif                                                                                                               // | || [C++] E_CLS_S3  ||
#endif /* OMNICODE_TRACK0_BEDROCK_QUARANTINE_HUB_S3_DONE */                                                          // | || [A.3.2] END_S3D ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, 3-State DAG & DAR_MAP | Z=0 EMERGENCE ]---------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Verifies 3/4 coherent DAG emergence for Wave D bedrock.h & Track 1..6 + publishes DAR_MAP 1..4.     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Routes hub stage, QRN5 spec & frontier faults directly to 0x04DD..0x04E2 Rank-0 error IDs.          | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 probes edge emergence; A.4.2 binds 4-Signal Quad & exact DAR_MAP rows.                        | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (3-state DAG ok) | 0=AWAIT (hold) | -1=ROLLBACK (mask/spec err) | NULL=HALT (seal err)  | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up Hub Emergence Probe & DAR_MAP Ledger ]------------------------------------------------ | || [A.4.1] EMERGE  ||
#ifndef OMNICODE_TRACK0_BEDROCK_QUARANTINE_HUB_S4_DONE                                                               // | || [A.4.1] ONCE_S4 ||
#define OMNICODE_TRACK0_BEDROCK_QUARANTINE_HUB_S4_DONE 1                                                             // | || [A.4.1] SET_S4  ||
#ifdef __cplusplus                                                                                                   // | || [C++] OPN_S4    ||
extern "C" {                                                                                                         // | || [C++] EXT_S4    ||
#endif                                                                                                               // | || [C++] E_OPN_S4  ||
OMNI_NODISCARD static inline enum omnicode_quarantine_hub_status                                                     // | || [A.4.1] FN_EPC0 ||
omni_quarantine_hub_edge_probe_core_(                                                                                // | || [A.4.1] FN_EPC  ||
    bool sa_ok) OMNI_NOEXCEPT {                                                                                      // | || [A.4.1] ARG_EPC ||
  const bool dag_ok = (omni_quarantine_orch_triad_gate(0x00U) == 0)                                                  // | || [A.4.1] DG_00   ||
      && (omni_quarantine_orch_triad_gate(0x01U) == 0)                                                               // | || [A.4.1] DG_01   ||
      && (omni_quarantine_orch_triad_gate(0x03U) == 1)                                                               // | || [A.4.1] DG_03   ||
      && (omni_quarantine_orch_triad_gate(0x02U) == -1)                                                              // | || [A.4.1] DG_02   ||
      && (omni_quarantine_orch_triad_gate(0x04U) == -1);                                                             // | || [A.4.1] DG_BD   ||
  const bool leaf_ok = ((unsigned int)OMNI_CATCH_ALL_SEALED != 0U)                                                   // | || [A.4.1] LF_0    ||
      && ((unsigned int)OMNI_CHOICE_SEALED != 0U);                                                                   // | || [A.4.1] LF_1    ||
  OMNI_TRIPWIRE_GATE(sa_ok && leaf_ok, OMNI_QUARANTINE_HUB_HALT);                                                    // | || [A.4.1] EPC_HL  ||
  OMNI_CLEAR_IF(dag_ok, OMNI_QUARANTINE_HUB_PROCEED);                                                                // | || [A.4.1] EPC_OK  ||
  return OMNI_QUARANTINE_HUB_ROLLBACK;                                                                             // ==| || [A.4.1] EPC_RET ||
}                                                                                                                    // | || [A.4.1] END_EPC ||
#ifdef __cplusplus                                                                                                   // | || [C++] CLS_S4    ||
}                                                                                                                    // | || [C++] E_EXT_S4  ||
#endif                                                                                                               // | || [C++] E_CLS_S4  ||
#endif /* OMNICODE_TRACK0_BEDROCK_QUARANTINE_HUB_S4_DONE */                                                          // | || [A.4.1] END_S4D ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF4/F9/FB RBK) | NULL:TRIPWIRE (0xF3/FF)   | || [A.4.2] SIG_QUD ||
// || | DAR_MAP 1: sec=A.1 | target=quarantine.h:O.3..4 | res=R20 | code=T0.F4F.QUARANTINE.UPSTREAM_OR_FRONTIER | 0xF3  | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=quarantine.h:B.1..3 | res=R10 | code=T0.F4F.QUARANTINE.VOID_REV | 0xFF              | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=quarantine.h:dag    | res=R15 | code=T0.F4F.QUARANTINE.INCOHERENT_STAGE_MASK | 0xF9 | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=Track 1..6+WaveD    | res=R5  | code=T0.F4F.QUARANTINE.SPEC_TABLE_PARITY | 0xFB     | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis, Twin-Rail Clarity & Composite Hub Arbiter | Z=0 PROOF ]-----------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes single-tip readiness, Macro CPI- clarity & VALID+SOUND Proof Sheet ahead of Block 5.    | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees omni_quarantine_self_audit() converges all 4 audit sections before releasing baton 0x03. | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 computes frontier clarity in O(1) and emits machine-readable PROOF_SHEET lines.               | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Twin-Rail Transducers & Macro CPI- Hub Clarity ]--------------------------------------------------- | || [A.5.1] PROOF   ||
#ifndef OMNICODE_TRACK0_BEDROCK_QUARANTINE_HUB_S5_DONE                                                               // | || [A.5.1] ONCE_S5 ||
#define OMNICODE_TRACK0_BEDROCK_QUARANTINE_HUB_S5_DONE 1                                                             // | || [A.5.1] SET_S5  ||
#ifdef __cplusplus                                                                                                   // | || [C++] OPN_S5    ||
extern "C" {                                                                                                         // | || [C++] EXT_S5    ||
#endif                                                                                                               // | || [C++] E_OPN_S5  ||
OMNI_NODISCARD static inline enum omnicode_quarantine_hub_cpi_signal omni_quarantine_si_to_cpi(                      // | || [A.5.1] FN_S2C  ||
    enum omnicode_quarantine_hub_status st) OMNI_NOEXCEPT {                                                          // | || [A.5.1] ARG_S2C ||
  OMNI_CLEAR_IF(st == OMNI_QUARANTINE_HUB_PROCEED, OMNI_QUARANTINE_CPI_CLEAR);                                       // | || [A.5.1] S2C_CLR ||
  if (st == OMNI_QUARANTINE_HUB_AWAIT) { return OMNI_QUARANTINE_CPI_CATCH; }                                         // | || [A.5.1] S2C_CAT ||
  OMNI_THROW_IF(st == OMNI_QUARANTINE_HUB_ROLLBACK, OMNI_QUARANTINE_CPI_THROW);                                      // | || [A.5.1] S2C_THW ||
  return OMNI_QUARANTINE_CPI_TRIP;                                                                                 // ==| || [A.5.1] S2C_TRP ||
}                                                                                                                    // | || [A.5.1] END_S2C ||
OMNI_NODISCARD static inline enum omnicode_quarantine_hub_status omni_quarantine_cpi_to_si(                          // | || [A.5.1] FN_C2S  ||
    enum omnicode_quarantine_hub_cpi_signal sig) OMNI_NOEXCEPT {                                                     // | || [A.5.1] ARG_C2S ||
  OMNI_CLEAR_IF(sig == OMNI_QUARANTINE_CPI_CLEAR, OMNI_QUARANTINE_HUB_PROCEED);                                      // | || [A.5.1] C2S_PRD ||
  if (sig == OMNI_QUARANTINE_CPI_CATCH) { return OMNI_QUARANTINE_HUB_AWAIT; }                                        // | || [A.5.1] C2S_AWT ||
  OMNI_THROW_IF(sig == OMNI_QUARANTINE_CPI_THROW, OMNI_QUARANTINE_HUB_ROLLBACK);                                     // | || [A.5.1] C2S_RBK ||
  return OMNI_QUARANTINE_HUB_HALT;                                                                                 // ==| || [A.5.1] C2S_HLT ||
}                                                                                                                    // | || [A.5.1] END_C2S ||
OMNI_NODISCARD static inline enum omnicode_quarantine_hub_cpi_signal                                                 // | || [A.5.1] FN_MFG0 ||
omni_quarantine_macro_from_ground(                                                                                   // | || [A.5.1] FN_MFG  ||
    enum omnicode_quarantine_hub_status s_ground) OMNI_NOEXCEPT {                                                    // | || [A.5.1] ARG_MFG ||
  if ((s_ground == OMNI_QUARANTINE_HUB_PROCEED) && (OMNI_QUARANTINE_CFG_INJECTED > 0)) {                             // | || [A.5.1] MFG_INJ ||
    return OMNI_QUARANTINE_CPI_CATCH;                                                                                // | || [A.5.1] MFG_CAT ||
  }                                                                                                                  // | || [A.5.1] MFG_EN  ||
  return omni_quarantine_si_to_cpi(s_ground);                                                                      // ==| || [A.5.1] MFG_RET ||
}                                                                                                                    // | || [A.5.1] END_MFG ||
OMNI_NODISCARD static inline enum omnicode_quarantine_hub_cpi_signal                                                 // | || [A.5.1] FN_MAC0 ||
omni_quarantine_macro_clarity(void)                                                                                  // | || [A.5.1] FN_MAC1 ||
    OMNI_NOEXCEPT {                                                                                                  // | || [A.5.1] FN_MAC2 ||
  const bool chc_ok = ((unsigned int)OMNI_CHOICE_SEALED != 0U) && omni_choice_is_ready();                            // | || [A.5.1] MAC_CH  ||
  const enum omnicode_quarantine_hub_status s1 = omni_quarantine_hub_sec1_always_pass(true);                         // | || [A.5.1] MAC_S1  ||
  const enum omnicode_quarantine_hub_status s2 = omni_quarantine_hub_sec2_never_fail();                              // | || [A.5.1] MAC_S2  ||
  const enum omnicode_quarantine_hub_status s4 =                                                                     // | || [A.5.1] MAC_S4A ||
      omni_quarantine_hub_edge_probe_core_(                                                                          // | || [A.5.1] MAC_S4A ||
          omni_quarantine_hub_t4_meet(s1, s2) >= OMNI_QUARANTINE_HUB_AWAIT);                                         // | || [A.5.1] MAC_S4B ||
  const enum omnicode_quarantine_hub_status s_ground =                                                               // | || [A.5.1] MAC_GND ||
      omni_quarantine_hub_t4_meet(s1, omni_quarantine_hub_t4_meet(s2, s4));                                          // | || [A.5.1] MAC_GN2 ||
  OMNI_TRIPWIRE_GATE(chc_ok, OMNI_QUARANTINE_CPI_TRIP);                                                              // | || [A.5.1] MAC_TRP ||
  return omni_quarantine_macro_from_ground(s_ground);                                                              // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
#ifdef __cplusplus                                                                                                   // | || [C++] CLS_S5    ||
}                                                                                                                    // | || [C++] E_EXT_S5  ||
#endif                                                                                                               // | || [C++] E_CLS_S5  ||
#endif /* OMNICODE_TRACK0_BEDROCK_QUARANTINE_HUB_S5_DONE */                                                          // | || [A.5.1] END_S5D ||
#endif /* OMNICODE_TRACK0_BEDROCK_QUARANTINE_CHOICE_H */                                                             // | || [A.5.1] END_CHC ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Audits strictly the highest mounted Floor 4F leaf so staged and bare builds stay fast. : || [A.6] HUMAN     ||
// ||   : For Systems Programmers & Architects: Re-entrant c_sub_orchestrator 4x4 bench pinning 9 pins & 128B QRN5.     : || [A.6] ENGINE    ||
// ||   : @audit_contract class=c_sub_orchestrator | domain=bedrock | subsystems=3 | archetype=operational              : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=10 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | signal_quad=true | t4_tripwires=true | t4_conditions=true                : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ four_sections=true | live_assertions=true | proof_sheet=true | dar_table=true                : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ bounds_checked=true | dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true   : || [A.6] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY+EXEC | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS          || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=c_sub_orchestrator | role=facade_umbrella | AUDIT --> CLOSING) | Z=0 T4 PORT ]----+ || [C.0] INDEX     ||
// || | - [C.1..C.5] [PLAY] 20B Card + execute() + is_ready() | [PROJECT] 4 T4 exits | [RECORD] SEALED 0->1 | [WITNESS].| || [C.0] MAP       ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] 20B Hub Flight Card, Sandwich-Effect Execution & Readiness Probe | Z=0 PLAY ]------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Hub Flight Card, runs Block 4 proofs once & exports omni_quarantine_is_ready().     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures Limb 0x8000 MSB baton 0x03 commits strictly after Leaf 0/1 & 128B QRN5 parity clear.        | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 executes single-pass flight_card_resolved_(), execute_from() & readiness probe cleanly.       | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Single-Pass 20B Hub Flight Card, Sandwich Execution & Readiness Probe ]---------------------------- | || [C.1.1] PLAY    ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
#ifdef OMNICODE_TRACK0_BEDROCK_QUARANTINE_CHOICE_H                                                                   // | || [C.1.1] IF_CHC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_QUARANTINE_ORCH_C1_DONE                                                              // | || [C.1.1] ONCE_C1 ||
#define OMNICODE_TRACK0_BEDROCK_QUARANTINE_ORCH_C1_DONE 1                                                            // | || [C.1.1] SET_C1  ||
#ifdef __cplusplus                                                                                                   // | || [C++] OPN_C1    ||
extern "C" {                                                                                                         // | || [C++] EXT_C1    ||
#endif                                                                                                               // | || [C++] E_OPN_C1  ||
OMNI_NODISCARD static inline enum omnicode_quarantine_hub_status                                                     // | || [C.1.1] FN_FCR0 ||
omni_quarantine_flight_card_resolved_(                                                                               // | || [C.1.1] FN_FCR1 ||
    const omnicode_quarantine_cfg_t *cfg, omnicode_quarantine_hub_source_t caller_src,                               // | || [C.1.1] FN_FCR2 ||
    omnicode_quarantine_cfg_t *OMNI_RESTRICT out_res,                                                                // | || [C.1.1] FN_FCR3 ||
    omnicode_quarantine_hub_source_t *OMNI_RESTRICT out_src,                                                         // | || [C.1.1] FN_FCR4 ||
    omnicode_quarantine_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                       // | || [C.1.1] FN_FCR5 ||
  omnicode_quarantine_cfg_t res_cfg = OMNI_QUARANTINE_DEFAULT_CFG;                                                   // | || [C.1.1] RES_CF  ||
  omnicode_quarantine_hub_source_t res_src = OMNI_QUARANTINE_SRC_FALLBACK;                                           // | || [C.1.1] RES_SR  ||
  const bool chc_ok = ((unsigned int)OMNI_CHOICE_SEALED != 0U) && omni_choice_is_ready();                            // | || [C.1.1] CHC_OK  ||
  enum omnicode_quarantine_hub_status s1 = OMNI_CATCH_OR(                                                            // | || [C.1.1] RUN_S1A ||
      chc_ok, omni_quarantine_hub_sec1_always_pass(true), OMNI_QUARANTINE_HUB_HALT);                                 // | || [C.1.1] RUN_S1B ||
  const enum omnicode_quarantine_hub_status s2 = omni_quarantine_hub_sec2_never_fail();                              // | || [C.1.1] RUN_S2  ||
  const bool sa_ok = (omni_quarantine_hub_t4_meet(s1, s2) >= OMNI_QUARANTINE_HUB_AWAIT);                             // | || [C.1.1] SA_OK   ||
  const enum omnicode_quarantine_hub_status s3 =                                                                     // | || [C.1.1] RUN_S3A ||
      omni_quarantine_hub_triad_gate_core_(cfg, caller_src, sa_ok, &res_cfg, &res_src);                              // | || [C.1.1] RUN_S3B ||
  const enum omnicode_quarantine_hub_status s4 = omni_quarantine_hub_edge_probe_core_(sa_ok);                        // | || [C.1.1] RUN_S4  ||
  enum omnicode_quarantine_hub_cpi_signal macro_cpi = omni_quarantine_macro_from_ground(                             // | || [C.1.1] RUN_MC1 ||
      omni_quarantine_hub_t4_meet(s1, omni_quarantine_hub_t4_meet(s2, s4)));                                         // | || [C.1.1] RUN_MC2 ||
  enum omnicode_quarantine_hub_status final_st;                                                                      // | || [C.1.1] FIN_ST  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] CMT_OK  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] BTN_MK  ||
  if (!chc_ok) {                                                                                                     // | || [C.1.1] CH_CK   ||
    s1 = OMNI_QUARANTINE_HUB_HALT;                                                                                   // | || [C.1.1] CH_HL   ||
    macro_cpi = OMNI_QUARANTINE_CPI_TRIP;                                                                            // | || [C.1.1] CH_TR   ||
  }                                                                                                                  // | || [C.1.1] CH_EN   ||
  final_st = omni_quarantine_hub_t4_meet(                                                                            // | || [C.1.1] MT_A1   ||
      omni_quarantine_hub_t4_meet(omni_quarantine_cpi_to_si(macro_cpi), s3),                                         // | || [C.1.1] MT_A2   ||
      omni_quarantine_hub_t4_meet(s1, omni_quarantine_hub_t4_meet(s2, s4)));                                         // | || [C.1.1] MT_A3   ||
  if (final_st >= OMNI_QUARANTINE_HUB_AWAIT) {                                                                       // | || [C.1.1] CM_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_QUARANTINE_MASK_ALL;                                                                  // | || [C.1.1] SET_BT  ||
  }                                                                                                                  // | || [C.1.1] CM_EN   ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_quarantine_hub_t4_meet(final_st, OMNI_QUARANTINE_HUB_ROLLBACK);                                      // | || [C.1.1] NUL_IF2 ||
  }                                                                                                                  // | || [C.1.1] NUL_IF3 ||
  if (commit_ok != 0U) {                                                                                             // | || [C.1.1] WRT_IF  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_CF   ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SR   ||
  }                                                                                                                  // | || [C.1.1] WRT_EN  ||
  out_card->interface_rev = (uint32_t)OMNI_QUARANTINE_HUB_INTERFACE_REV;                                             // | || [C.1.1] ST_REV  ||
  out_card->coherent_states = (uint16_t)OMNI_QUARANTINE_COHERENT_STATES;                                             // | || [C.1.1] ST_COH  ||
  out_card->active_mask = (uint8_t)OMNI_QUARANTINE_MASK_ALL;                                                         // | || [C.1.1] ST_MSK  ||
  out_card->leaf_count = (uint8_t)OMNI_QUARANTINE_LEAF_COUNT;                                                        // | || [C.1.1] ST_LVS  ||
  out_card->tip_mask = (uint8_t)OMNI_QUARANTINE_BIT_CHOICE;                                                          // | || [C.1.1] ST_TIP  ||
  out_card->require_all = res_cfg.require_all;                                                                       // | || [C.1.1] ST_REQ  ||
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
  return final_st;                                                                                                 // ==| || [C.1.1] FCR_RET ||
}                                                                                                                    // | || [C.1.1] END_FCR ||
OMNI_NODISCARD static inline enum omnicode_quarantine_hub_status omni_quarantine_flight_card_from(                   // | || [C.1.1] FN_FCF1 ||
    const omnicode_quarantine_cfg_t *cfg, omnicode_quarantine_hub_source_t caller_src,                               // | || [C.1.1] FN_FCF2 ||
    omnicode_quarantine_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                       // | || [C.1.1] FN_FCF3 ||
  return omni_quarantine_flight_card_resolved_(                                                                      // | || [C.1.1] FCF_G1  ||
      cfg, caller_src, (omnicode_quarantine_cfg_t *)OMNI_NULL,                                                       // | || [C.1.1] FCF_G2A ||
      (omnicode_quarantine_hub_source_t *)OMNI_NULL,                                                                 // | || [C.1.1] FCF_G2  ||
      out_card);                                                                                                   // ==| || [C.1.1] FCF_G3  ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
OMNI_NODISCARD static inline enum omnicode_quarantine_hub_status omni_quarantine_flight_card(                        // | || [C.1.1] FN_FC1  ||
    const omnicode_quarantine_cfg_t *cfg,                                                                            // | || [C.1.1] FN_FC2A ||
    omnicode_quarantine_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                       // | || [C.1.1] FN_FC2  ||
  return omni_quarantine_flight_card_from(cfg, OMNI_QUARANTINE_SRC_DATA, out_card);                                // ==| || [C.1.1] FC_GO1  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
OMNI_NODISCARD static inline enum omnicode_quarantine_hub_status omni_quarantine_execute_from(                       // | || [C.1.1] FN_EF1  ||
    const omnicode_quarantine_cfg_t *cfg, omnicode_quarantine_hub_source_t caller_src,                               // | || [C.1.1] FN_EF2  ||
    omnicode_quarantine_cfg_t *OMNI_RESTRICT out_cfg,                                                                // | || [C.1.1] FN_EF3A ||
    omnicode_quarantine_hub_source_t *OMNI_RESTRICT out_src,                                                         // | || [C.1.1] FN_EF3  ||
    omnicode_quarantine_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                       // | || [C.1.1] FN_EF4  ||
  omnicode_quarantine_cfg_t res_cfg = OMNI_QUARANTINE_DEFAULT_CFG;                                                   // | || [C.1.1] EX_RCF  ||
  omnicode_quarantine_hub_source_t res_src = OMNI_QUARANTINE_SRC_FALLBACK;                                           // | || [C.1.1] EX_RSR  ||
  omnicode_quarantine_flight_card_t card;                                                                            // | || [C.1.1] EX_CRD  ||
  const enum omnicode_quarantine_hub_status card_st =                                                                // | || [C.1.1] EX_BLD1 ||
      omni_quarantine_flight_card_resolved_(cfg, caller_src, &res_cfg, &res_src, &card);                             // | || [C.1.1] EX_BLD2 ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_QUARANTINE_HUB_HALT);                                       // | || [C.1.1] EX_WHL  ||
    const enum omnicode_quarantine_hub_status final_st =                                                             // | || [C.1.1] EX_NRB  ||
        omni_quarantine_hub_t4_meet(card_st, OMNI_QUARANTINE_HUB_ROLLBACK);                                          // | || [C.1.1] EX_NRB2 ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(                                                                           // | || [C.1.1] EX_NM1A ||
        was_halt, OMNI_QUARANTINE_HUB_HALT, OMNI_QUARANTINE_HUB_ROLLBACK);                                           // | || [C.1.1] EX_NM1  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    card.commit_ok = 0U;                                                                                             // | || [C.1.1] EX_NCM  ||
    card.baton_mask = 0U;                                                                                            // | || [C.1.1] EX_NBT  ||
    if (out_card != OMNI_NULL) { *out_card = card; }                                                                 // | || [C.1.1] EX_NC   ||
    return final_st;                                                                                                 // | || [C.1.1] EX_NRT  ||
  }                                                                                                                  // | || [C.1.1] EX_NEN  ||
  if (card.commit_ok == 0U) {                                                                                        // | || [C.1.1] EX_RF1  ||
    if (out_card != OMNI_NULL) { *out_card = card; }                                                                 // | || [C.1.1] EX_RF2  ||
    return card_st;                                                                                                  // | || [C.1.1] EX_RFR  ||
  }                                                                                                                  // | || [C.1.1] EX_RFE  ||
  *out_cfg = res_cfg;                                                                                                // | || [C.1.1] EX_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                  // | || [C.1.1] EX_WSR  ||
  if (out_card != OMNI_NULL) { *out_card = card; }                                                                   // | || [C.1.1] EX_OC   ||
  return card_st;                                                                                                  // ==| || [C.1.1] EX_RET  ||
}                                                                                                                    // | || [C.1.1] END_EXF ||
OMNI_NODISCARD static inline enum omnicode_quarantine_hub_status omni_quarantine_execute(                            // | || [C.1.1] FN_EX1  ||
    const omnicode_quarantine_cfg_t *cfg, omnicode_quarantine_cfg_t *OMNI_RESTRICT out_cfg,                          // | || [C.1.1] FN_EX2  ||
    omnicode_quarantine_hub_source_t *OMNI_RESTRICT out_src,                                                         // | || [C.1.1] FN_EX3  ||
    omnicode_quarantine_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                       // | || [C.1.1] FN_EX4  ||
  return omni_quarantine_execute_from(cfg, OMNI_QUARANTINE_SRC_DATA, out_cfg, out_src, out_card);                  // ==| || [C.1.1] EX_DL1  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
OMNI_NODISCARD static inline uint8_t omni_quarantine_active_leaf_count(void) OMNI_NOEXCEPT {                         // | || [C.1.1] FN_CNT  ||
  return omni_popcount32((uint32_t)OMNI_QUARANTINE_ACTIVE_MASK);                                                   // ==| || [C.1.1] CNT_RET ||
}                                                                                                                    // | || [C.1.1] END_CNT ||
OMNI_NODISCARD static inline bool omni_quarantine_is_ready(void) OMNI_NOEXCEPT {                                     // | || [C.1.1] FN_RDY  ||
  const omnicode_quarantine_cfg_t act_cfg = OMNI_QUARANTINE_DEFAULT_CFG;                                             // | || [C.1.1] RDY_CF  ||
  omnicode_quarantine_flight_card_t card;                                                                            // | || [C.1.1] RDY_CD  ||
  const enum omnicode_quarantine_hub_status st = omni_quarantine_flight_card(&act_cfg, &card);                       // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_QUARANTINE_HUB_AWAIT)                                                                           // | || [C.1.1] RDY_OK0 ||
      && (card.active_mask == (uint8_t)OMNI_QUARANTINE_MASK_ALL)                                                     // | || [C.1.1] RDY_OK1 ||
      && (card.tip_mask == (uint8_t)OMNI_QUARANTINE_BIT_CHOICE) && (card.commit_ok != 0U)                            // | || [C.1.1] RDY_OK2 ||
      && (card.baton_mask == (uint8_t)OMNI_QUARANTINE_MASK_ALL);                                                   // ==| || [C.1.1] RDY_OK3 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
#ifdef __cplusplus                                                                                                   // | || [C++] CLS_C1    ||
}                                                                                                                    // | || [C++] E_EXT_C1  ||
#endif                                                                                                               // | || [C++] E_CLS_C1  ||
#endif /* OMNICODE_TRACK0_BEDROCK_QUARANTINE_ORCH_C1_DONE */                                                         // | || [C.1.1] END_C1D ||
#endif /* OMNICODE_TRACK0_BEDROCK_QUARANTINE_CHOICE_H */                                                             // | || [C.1.1] END_CHC ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI hub control.        | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps staged partial loads at calm 0:AWAIT while routing incoherence/seal faults cleanly.           | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail reverse walk.            | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( 0x03 ALL mounted, 96B CAT5, 64B CHC5 & 128B QRN5 ok; baton 0x03 )               | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( Partial stage 0x00..0x01, scrubbed airlock or withdrawn posture held calmly )   | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( Incoherent mask 0x02, QRN5 drift, stale rev or cfg corridor rejected cleanly )  | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( W^X exec breach, data hostage, Gen 3:22 brick attempt or void rev halted )      | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail   : Macro CPI- (+1:CLEAR..NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via T4 meet-lattice.   | || [C.2.2] DBL_RL  ||
// || | - triple_rail   : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler.         | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Re-Entrant SEALED Latch, and Outer-Hull Policy | Z=0 RECORD ]----------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD and latches OMNI_QUARANTINE_SEALED 0 -> 1 at 0x03.    | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Wave D bedrock.h & ASM TUs verifiable Limb 0x8000 hub identity without outer once-guard lock. | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD, HEADER_ID & re-entrant SEALED macro strictly inside the 143-col hull.        | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity & Re-Entrant SEALED Latch ]-------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[Track 1..6, Wave D Limb 0x8000]                     | || [C.3.1] PC_BAT  ||
#ifndef OMNI_QUARANTINE_HEADER_ID                                                                                    // | || [C.3.1] IF_ID   ||
#define OMNI_QUARANTINE_HEADER_ID "omnicode.track0.bedrock.quarantine.quarantine.h"                                  // | || [C.3.1] SEAL_ID ||
#endif                                                                                                               // | || [C.3.1] END_ID  ||
#ifdef OMNI_QUARANTINE_SEALED                                                                                        // | || [C.3.1] CLR_SL  ||
#undef OMNI_QUARANTINE_SEALED                                                                                        // | || [C.3.1] UN_SL   ||
#endif                                                                                                               // | || [C.3.1] E_SL    ||
#if (OMNI_QUARANTINE_ACTIVE_MASK == OMNI_QUARANTINE_MASK_ALL)                                                        // | || [C.3.1] IF_ALL  ||
#ifndef OMNICODE_TRACK0_BEDROCK_QUARANTINE_H                                                                         // | || [C.3.1] IF_GRD  ||
#define OMNICODE_TRACK0_BEDROCK_QUARANTINE_H 1                                                                       // | || [C.3.1] SET_GRD ||
#endif                                                                                                               // | || [C.3.1] END_GRD ||
#define OMNI_QUARANTINE_SEALED OMNI_U_CONST(1)                                                                     // ==| || [PIN] SEAL_ON   ||
#else                                                                                                                // | || [C.3.1] EL_ALL  ||
#define OMNI_QUARANTINE_SEALED OMNI_U_CONST(0)                                                                       // | || [PIN] SEAL_OFF  ||
#endif                                                                                                               // | || [C.3.1] END_ALL ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x03 strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   : @closing_contract class=c_sub_orchestrator | archetype=operational | role=facade_umbrella | seal_macro=true   : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=false | extern_c_close=false           : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20B Flight Card proving W^X quarantine & Vision-of-Choice stand clear.         : || [C.5] HUMAN     ||
// ||   : WHY Systems Programmers & Consumers: Executes Sandwich-Effect C.1 gating over single frontier-tip 0x02.       : || [C.5] ENGINE    ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x03 Floor 4F MSB wall, 96B CAT5, 64B CHC5 & 128B QRN5 ok.   : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR/CATCH:AWAIT; partial stage (<0x03), scrubbed airlock or withdrawn.    : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- THROW:ROLLBACK; incoherent mask (0x02), QRN5 drift, or cfg corridor breach. : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; W^X exec breach, data hostage, brick attempt or void rev.        : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Psalms 32:4 (open:WEB) [C59.25[--++0]]                                                   : || [C.5] 3RD_KEY   ||
// ||   :   "For day and night your hand was heavy on me. My strength was sapped in the heat of summer. Selah."         : || [Z:-1] VERSE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
