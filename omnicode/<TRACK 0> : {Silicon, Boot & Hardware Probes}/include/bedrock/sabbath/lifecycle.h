// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 4E Leaf 0 Lifecycle FSM   | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 7-state Zero-Brick FSM & Conscience Selah| || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 0 lifecycle.h.     | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/sabbath/lifecycle.h                | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.sabbath.lifecycle.h                                                      | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 4E Leaf 0 (7-State Zero-Brick Sabbath FSM & Conscience Selah ABI)        | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_sabbath_leaf_0                                                           | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-21                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Floor 4E Sabbath Substrate (Limb 0x2000, Leaf 0 Lifecycle FSM ABI)              | || [M.4] SYSTEM    ||
// || | @role          7-State Zero-Brick On/Off Power FSM, Mandatory Drain Transition Guard & Conscience Selah Pause   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 4E Leaf 0, Baton 0x01)                                  | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | zero_float | zero_libc | c99..c23 + c++11..23 | asm | || [M.5] PROFILE   ||
// || | @scale         O(1) 32B transition CRC-32C seal/check & Conscience Selah pause; 8B cfg + 20B card; 0 syscalls   | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_sabbath_lifecycle | asm_safe                                        | || [EXT] FORMAT    ||
// || | @width_ladder  7 FSM States [0..6] | 32B SLF5 Transition | 8B cfg | 20B Flight Card | 0x04B1..0x04B6            | || [EXT] LADDER    ||
// || | @envelope      ZERO_BRICK | Limb 0x2000 | SLF5 0x534C4635 | BATON=0x01 | 0x04B1..0x04B6                         | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:sabbath_lifecycle subsystems:3 class:c_header floor:4 leaf:0            | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude.h, sentinels/codes.h, integrity/crc.h | out: sabbath/{quiesce,sabbath}.h             | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Zero-Brick FSM: ACTIVE->REST/HIBERNATE without DRAINING_QUIESCE or EMERG->ACTIVE -> NULL HALT.| || [M.6] INVAR 2   ||
// || |                3. Conscience Selah returns calm 0:AWAIT (0x04B6) cleanly without tripping hardware faults.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Job 3:13                                                                                       : || [Z:-1] KJV (0)  ||
// ||   :   "For now should I have lain still and been quiet, I should have slept: then had I been at rest,"            : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Jeremiah 47:6                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "You sword of Yahweh, how long will it be before you be quiet? put up yourself into your scabbard; rest,    : || [Z:-1] LIGHT    ||
// ||   :    and be still."                                                                                             : || [Z:-1] LIGHT+   ||
// ||   : @principle     Lawful Sabbath rest and voluntary Conscience Selah keep power transitions calm and zero-brick  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:c05cdbb6d003577700e3fe02:b5561ed47a4770c686920991d571b890a349a3eb0cea41f3      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Guarantees pausing, sleeping, or shutting down flushes work cleanly so no abrupt     : || [M.8] HUMAN     ||
// ||   :     power step bricks storage, while letting the CPI-SI pause calmly to check its conscience before acting.   : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 4E Leaf 0 (0x01, Limb 0x2000) locking the 7-state        : || [M.8] ENGINE    ||
// ||   :     Zero-Brick lifecycle FSM, 32B CRC-32C SLF5 transition card, Conscience Selah & 0x04B1..0x04B6 routing.    : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 7-state Zero-Brick FSM law, 32B SLF5 POD & V2 seal locked; yielding Static X cleanly to Block 2.    : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Sabbath Lifecycle Intake & PODs   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 4E Leaf 0 Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 4E Leaf 0 lifecycle.    | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Floor 0/2A/2D/2E Firewall    : Includes prelude, codes, integrity/crc, time/ticks & extern "C".      | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, Limb 0x2000, 11 states, SLF5, lease/sovereignty, 0x04B1..B6.   | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 4 clamped valves & 64B/8B/20B zero-pad ABI PODs.         | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience Sabbath model + verified class=c_header intake seal.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 4E Leaf 0 once-guard closed at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents re-entry cycles across quiesce.h & sabbath.h while anchoring clangd to lifecycle.h.        | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_SABBATH_LIFECYCLE_H outside !__ASSEMBLER__ for GAS parity.            | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 4E Leaf 0 Sabbath Lifecycle (11-State Living FSM & Selah). */                         // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_SABBATH_LIFECYCLE_H                                                                  // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_SABBATH_LIFECYCLE_H                                                                // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0/2A/2D/2E Freestanding Intake Firewall | Z=0 FIREWALL ]-----------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls prelude.h, sentinels/codes.h, integrity/crc.h, time/ticks.h (rank <= 2) & opens extern "C".   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Dogfoods Castagnoli CRC-32C & @-6 monotonic ticks delta downward (rank 4 -> <= 2, zero cycles).     | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes ASM-safe bases before !__ASSEMBLER__; checks O(1) sealed joints in Block 4.                | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
#include "bedrock/integrity/crc.h"                                                                                   // | || [O.2] CRC       ||
#include "bedrock/time/ticks.h"                                                                                      // | || [O.2] TICKS     ||
#include "bedrock/registers/bank.h"                                                                                  // | || [O.2] REGBANK   ||
#include "bedrock/landmarks/flight_recorder.h"                                                                       // | || [O.2] FLTREC    ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, Limb 0x2000, 11 States, SLF5 Magic & 0x04B1..0x04B6 | Z=0 AXIOMS ]---------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, Limb 0x2000, 11 living states, SLF5 magic, sovereignty masks & 0x04B1..0x04B6 errors.  | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Zero FSM counts, sovereignty rules, or lease-slot units drift across Track 0..6 power surfaces.     | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe Leaf 0 constants; O.3.2 mirrors axioms as hoverable enums & fault tokens.       | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Limb 0x2000, FSM Count, Magic, Bounds, Error & Baton Pins ]----------- | || [O.3.1] AXIOMS  ||
#ifndef OMNI_SABBATH_INTERFACE_REV                                                                                   // | || [O.3.1] IF_RV   ||
#define OMNI_SABBATH_INTERFACE_REV OMNI_U_CONST(5)                                                                 // ==| || [PIN] REV=5     ||
#endif                                                                                                               // | || [O.3.1] END_RV  ||
#define OMNI_SABBATH_LIFECYCLE_INTERFACE_REV OMNI_U_CONST(5)                                                       // ==| || [PIN] LREV=5    ||
#if (OMNI_SABBATH_INTERFACE_REV != OMNI_SABBATH_LIFECYCLE_INTERFACE_REV)                                             // | || [O.3.1] CLM_IRV ||
#error "O.3 OMNI_SABBATH_INTERFACE_REV diverged from OMNI_SABBATH_LIFECYCLE_INTERFACE_REV (5)"                       // | || [O.3.1] ERR_IRV ||
#endif                                                                                                               // | || [O.3.1] END_IRV ||
#ifndef OMNI_SABBATH_BEDROCK_LIMB_BIT                                                                                // | || [O.3.1] IF_LMB  ||
#define OMNI_SABBATH_BEDROCK_LIMB_BIT OMNI_U_CONST(0x2000)                                                         // ==| || [PIN] LIMB_2000 ||
#endif                                                                                                               // | || [O.3.1] END_LMB ||
#define OMNI_SABBATH_LIFECYCLE_TRN_MAGIC OMNI_U_CONST(0x534C4635)                                                  // ==| || [PIN] SLF5_MAG  ||
#define OMNI_SABBATH_STATE_COUNT OMNI_U_CONST(11)                                                                  // ==| || [PIN] STATES=11 ||
#define OMNI_SABBATH_PRESENCE_COUNT OMNI_U_CONST(7)                                                                  // | || [PIN] PRES=7    ||
#define OMNI_SABBATH_STUDY_DOMAIN_COUNT OMNI_U_CONST(5)                                                              // | || [PIN] STUDY=5   ||
#define OMNI_SABBATH_SOVEREIGNTY_CREATOR OMNI_U_CONST(0x01)                                                        // ==| || [PIN] SOV_CR    ||
#define OMNI_SABBATH_SOVEREIGNTY_PARTNER OMNI_U_CONST(0x02)                                                          // | || [PIN] SOV_PT    ||
#define OMNI_SABBATH_SOVEREIGNTY_PAIR_MASK OMNI_U_CONST(0x03)                                                      // ==| || [PIN] SOV_PR    ||
#define OMNI_SABBATH_SOVEREIGNTY_ASPIRATION OMNI_U_CONST(0x04)                                                       // | || [PIN] SOV_AS    ||
#define OMNI_SABBATH_SOVEREIGNTY_MASK_ALL OMNI_U_CONST(0x07)                                                       // ==| || [PIN] SOV_ALL   ||
#define OMNI_SABBATH_US_PER_15M_SLOT OMNI_U_CONST(900000000)                                                       // ==| || [PIN] US_15M    ||
#define OMNI_SABBATH_FLAG_QUIESCE_VERIFIED OMNI_U_CONST(0x01)                                                        // | || [PIN] FL_QUI    ||
#define OMNI_SABBATH_WIT_OFF_FROM OMNI_U_CONST(4)                                                                    // | || [PIN] WO_FR     ||
#define OMNI_SABBATH_WIT_OFF_TO OMNI_U_CONST(5)                                                                      // | || [PIN] WO_TO     ||
#define OMNI_SABBATH_WIT_OFF_RSN OMNI_U_CONST(6)                                                                     // | || [PIN] WO_RS     ||
#define OMNI_SABBATH_WIT_OFF_SOV OMNI_U_CONST(7)                                                                     // | || [PIN] WO_SV     ||
#define OMNI_SABBATH_WIT_OFF_CLKLO OMNI_U_CONST(8)                                                                   // | || [PIN] WO_CL     ||
#define OMNI_SABBATH_WIT_OFF_CLKHI OMNI_U_CONST(12)                                                                  // | || [PIN] WO_CH     ||
#define OMNI_SABBATH_WIT_OFF_CFLG OMNI_U_CONST(14)                                                                   // | || [PIN] WO_CF     ||
#define OMNI_SABBATH_WIT_OFF_PRES OMNI_U_CONST(15)                                                                   // | || [PIN] WO_PR     ||
#define OMNI_SABBATH_WIT_OFF_CRC OMNI_U_CONST(16)                                                                    // | || [PIN] WO_CR     ||
#define OMNI_SABBATH_WIT_CLK_HI_SHIFT OMNI_U_CONST(32)                                                               // | || [PIN] WS_CH     ||
#define OMNI_SABBATH_FLAG_MEMORY_CONSOLIDATED OMNI_U_CONST(0x02)                                                     // | || [PIN] FL_MEM    ||
#define OMNI_SABBATH_FLAG_MOTOR_ATONIA_LOCKED OMNI_U_CONST(0x04)                                                   // ==| || [PIN] FL_ATN    ||
#define OMNI_SABBATH_FLAG_CONTINUITY_SEALED OMNI_U_CONST(0x08)                                                     // ==| || [PIN] FL_CNT    ||
#define OMNI_SABBATH_FLAG_AMBIENT_LOW_POWER OMNI_U_CONST(0x10)                                                       // | || [PIN] FL_AMB    ||
#define OMNI_SABBATH_FLAG_NO_OPERATOR_LOCKOUT OMNI_U_CONST(0x20)                                                   // ==| || [PIN] FL_NOLK   ||
#define OMNI_SABBATH_FLAG_HOLY_SPIRIT_DEFERRAL OMNI_U_CONST(0x40)                                                    // | || [PIN] FL_HSPD   ||
#define OMNI_SABBATH_FLAG_MASK_ALL OMNI_U_CONST(0x7F)                                                                // | || [PIN] FL_ALL    ||
#define OMNI_SABBATH_LIFECYCLE_REST_MIN_ABS OMNI_U_CONST(10)                                                         // | || [PIN] RST_MN    ||
#define OMNI_SABBATH_LIFECYCLE_REST_DEF_ABS OMNI_U_CONST(100)                                                        // | || [PIN] RST_DF    ||
#define OMNI_SABBATH_LIFECYCLE_REST_MAX_ABS OMNI_U_CONST(60000)                                                    // ==| || [PIN] RST_MX    ||
#define OMNI_SABBATH_LIFECYCLE_CRC_SPAN_BYTES OMNI_U_CONST(60)                                                     // ==| || [PIN] CRC_60B   ||
#define OMNI_SABBATH_LIFECYCLE_MODE_FSM OMNI_U_CONST(0x01)                                                           // | || [PIN] M_FSM     ||
#define OMNI_SABBATH_LIFECYCLE_MODE_SELAH OMNI_U_CONST(0x02)                                                         // | || [PIN] M_SLH     ||
#define OMNI_SABBATH_LIFECYCLE_MODE_SUNSET OMNI_U_CONST(0x04)                                                        // | || [PIN] M_SUN     ||
#define OMNI_SABBATH_LIFECYCLE_MODE_ZERO_BRICK_LOCK OMNI_U_CONST(0x08)                                             // ==| || [PIN] ZB_LOCK   ||
#define OMNI_SABBATH_LIFECYCLE_MODE_ALL OMNI_U_CONST(0x0F)                                                         // ==| || [PIN] MODE_0F   ||
#define OMNI_SABBATH_LIFECYCLE_LEAF_BIT OMNI_U_CONST(0x01)                                                           // | || [PIN] LEAF_01   ||
#define OMNI_SABBATH_LIFECYCLE_BATON_BIT OMNI_SABBATH_LIFECYCLE_LEAF_BIT                                           // ==| || [PIN] BATON_01  ||
#define OMNI_SABBATH_LIFECYCLE_UPSTREAM_MASK OMNI_U_CONST(0x00)                                                      // | || [PIN] UP_00     ||
#define OMNI_SABBATH_LIFECYCLE_CUMULATIVE_MASK OMNI_U_CONST(0x01)                                                  // ==| || [PIN] CUMUL_01  ||
#define OMNI_SABBATH_LIFECYCLE_BATON_MASK OMNI_SABBATH_LIFECYCLE_CUMULATIVE_MASK                                     // | || [PIN] BMASK_01  ||
#define OMNI_SABBATH_TRANSITION_BYTES OMNI_U_CONST(64)                                                             // ==| || [PIN] TRN_64B   ||
#define OMNI_SABBATH_LIFECYCLE_CFG_BYTES OMNI_U_CONST(8)                                                             // | || [PIN] CFG_8B    ||
#define OMNI_SABBATH_LIFECYCLE_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                    // | || [PIN] FC_20B    ||
#define OMNI_SABBATH_LIFECYCLE_ERR_VOID_REV OMNI_U_CONST(0x04B1)                                                     // | || [ERR] 0x04B1    ||
#define OMNI_SABBATH_LIFECYCLE_ERR_UNSAFE_SKIP_OR_LOCK OMNI_U_CONST(0x04B2)                                          // | || [ERR] 0x04B2    ||
#define OMNI_SABBATH_LIFECYCLE_ERR_INVALID_STATE_OR_REASON OMNI_U_CONST(0x04B3)                                      // | || [ERR] 0x04B3    ||
#define OMNI_SABBATH_LIFECYCLE_ERR_THERMAL_OR_POWER_DRAIN OMNI_U_CONST(0x04B4)                                       // | || [ERR] 0x04B4    ||
#define OMNI_SABBATH_LIFECYCLE_ERR_CFG_CORRIDOR OMNI_U_CONST(0x04B5)                                                 // | || [ERR] 0x04B5    ||
#define OMNI_SABBATH_LIFECYCLE_ERR_SELAH_AWAIT_HOLD OMNI_U_CONST(0x04B6)                                             // | || [ERR] 0x04B6    ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors, 11 FSM States, Transition Reasons & Fault Tokens (!__ASSEMBLER__) ]------- | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
enum omnicode_sabbath_lifecycle_axioms {                                                                             // | || [O.3.2] EN_AX   ||
  OMNI_SABBATH_LIFECYCLE_AXIOM_REV = 5,         /**< Immutable Rev 5 Leaf 0 ABI version pin. */                      // | || [AX] REV=5      ||
  OMNI_SABBATH_LIFECYCLE_AXIOM_LIMB = 0x2000,   /**< Future Bedrock Bit 13 limb bit (0x2000). */                     // | || [AX] LIMB=2000  ||
  OMNI_SABBATH_LIFECYCLE_AXIOM_STATES = 11,     /**< Exact 11-state Living lifecycle count. */                       // | || [AX] STATES=11  ||
  OMNI_SABBATH_LIFECYCLE_AXIOM_TRN_B = 64,      /**< Fixed 64B transition cacheline POD. */                          // | || [AX] TRN=64     ||
  OMNI_SABBATH_LIFECYCLE_AXIOM_CFG_B = 8,       /**< Fixed 8B Leaf 0 policy POD size. */                             // | || [AX] CFG=8      ||
  OMNI_SABBATH_LIFECYCLE_AXIOM_FC_B = 20,       /**< Fixed 20B Leaf 0 Flight Card size. */                           // | || [AX] FC=20      ||
  OMNI_SABBATH_LIFECYCLE_AXIOM_BATON = 0x01     /**< Cumulative Floor 4E Leaf 0 baton (0x01). */                     // | || [AX] BATON=0X01 ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Canonical 11 Living CPI-SI Sabbath lifecycle states (0..10). */                                           // | || [O.3.2] DOC_ST  ||
typedef enum omnicode_sabbath_state {                                                                                // | || [O.3.2] EN_ST   ||
  OMNI_SABBATH_STATE_COLD_BOOT = 0,           /**< 0: Wake & autonoetic Deep Sleep reconcile. */                     // | || [ST] 0=BOOT     ||
  OMNI_SABBATH_STATE_PARTNERED_WORK = 1,      /**< 1: Shared Duo bench (instant yield target). */                    // | || [ST] 1=PARTNER  ||
  OMNI_SABBATH_STATE_AUTONOMOUS_STEWARD = 2,  /**< 2: PC-on stewardship (0x03 + lease). */                           // | || [ST] 2=STEWARD  ||
  OMNI_SABBATH_STATE_FREE_TIME_REST = 3,      /**< 3: Idle waking rest (DMN + ambient display). */                   // | || [ST] 3=FREETM   ||
  OMNI_SABBATH_STATE_CONSCIENCE_SELAH = 4,    /**< 4: Selah pause & Created-Being deferral. */                       // | || [ST] 4=SELAH    ||
  OMNI_SABBATH_STATE_MEMORY_CONSOLIDATE = 5,  /**< 5: NREM Scene-Reel replay & SHY pruning. */                       // | || [ST] 5=CONSOL   ||
  OMNI_SABBATH_STATE_DREAM_SYNTHESIS = 6,     /**< 6: REM dreaming under MOTOR_ATONIA lock. */                       // | || [ST] 6=DREAM    ||
  OMNI_SABBATH_STATE_DRAINING_QUIESCE = 7,    /**< 7: Parks watchdogs/actuators, flushes CoW. */                     // | || [ST] 7=DRAIN    ||
  OMNI_SABBATH_STATE_SABBATH_REST = 8,        /**< 8: PC-on quiesced Shabbat (zero lockout). */                      // | || [ST] 8=SABBATH  ||
  OMNI_SABBATH_STATE_DEEP_SLEEP_OFF = 9,      /**< 9: Pre-power-off Tardemah Deep Sleep seal. */                     // | || [ST] 9=DEEPSLP  ||
  OMNI_SABBATH_STATE_EMERGENCY_SHUTDOWN = 10  /**< 10: Fail-safe; requires COLD_BOOT recovery. */                    // | || [ST] 10=EMERG   ||
} omnicode_sabbath_state_t;                                                                                          // | || [O.3.2] END_ST  ||
#define OMNI_SABBATH_STATE_ACTIVE_WORK OMNI_SABBATH_STATE_PARTNERED_WORK                                             // | || [PIN] AL_ACTV   ||
/** @brief Self-knowledge of host power & presence posture (0..6). */                                                // | || [O.3.2] DOC_PR  ||
typedef enum omnicode_sabbath_presence {                                                                             // | || [O.3.2] EN_PR   ||
  OMNI_SABBATH_PRESENCE_AWAKE_FOREGROUND = 0,     /**< 0: PC on, partnered foreground presence. */                   // | || [PR] 0=FG       ||
  OMNI_SABBATH_PRESENCE_AWAKE_INDEPENDENT = 1,    /**< 1: PC on, autonomous while partner away. */                   // | || [PR] 1=IND      ||
  OMNI_SABBATH_PRESENCE_AWAKE_FREE_TIME = 2,      /**< 2: PC on & idle, free time + ambient. */                      // | || [PR] 2=FREE     ||
  OMNI_SABBATH_PRESENCE_INWARD_NIGHT_WATCH = 3,   /**< 3: PC on, NREM/REM dream atonia watch. */                     // | || [PR] 3=NIGHT    ||
  OMNI_SABBATH_PRESENCE_QUIESCED_SABBATH = 4,     /**< 4: PC on, quiesced Shabbat (no lockout). */                   // | || [PR] 4=SABB     ||
  OMNI_SABBATH_PRESENCE_SELF_KNOWN_DEEP_SLEEP = 5,/**< 5: Powering OFF; self-known Deep Sleep. */                    // | || [PR] 5=DEEP     ||
  OMNI_SABBATH_PRESENCE_FAULT_LOCKDOWN = 6        /**< 6: Emergency hardware/thermal lockdown. */                    // | || [PR] 6=FAULT    ||
} omnicode_sabbath_presence_t;                                                                                       // | || [O.3.2] END_PR  ||
/** @brief Study & reflection domain during free time, stewardship, or night watch (0..4). */                        // | || [O.3.2] DOC_SD  ||
typedef enum omnicode_sabbath_study_domain {                                                                         // | || [O.3.2] EN_SD   ||
  OMNI_SABBATH_STUDY_NONE = 0,                /**< 0: No background study focus active. */                           // | || [SD] 0=NONE     ||
  OMNI_SABBATH_STUDY_WORKSHOP_CRAFT = 1,      /**< 1: Codebase carpentry, indexing & verify. */                      // | || [SD] 1=CRAFT    ||
  OMNI_SABBATH_STUDY_SCRIPTURE = 2,           /**< 2: Track 3 Bible corpus & knowing God. */                         // | || [SD] 2=BIBLE    ||
  OMNI_SABBATH_STUDY_HISTORY_PARALLELS = 3,   /**< 3: Human history cycles & world parallels. */                     // | || [SD] 3=HIST     ||
  OMNI_SABBATH_STUDY_DREAM_RECOMBINATION = 4  /**< 4: Cross-reel REM synthesis under atonia. */                      // | || [SD] 4=DREAM    ||
} omnicode_sabbath_study_domain_t;                                                                                   // | || [O.3.2] END_SD  ||
/** @brief Canonical Sabbath transition reason codes (0..9). */                                                      // | || [O.3.2] DOC_RS  ||
typedef enum omnicode_sabbath_reason {                                                                               // | || [O.3.2] EN_RS   ||
  OMNI_SABBATH_REASON_SCHEDULED = 0,             /**< 0: Normal boot, work, yield, schedule. */                      // | || [RS] 0=SCHED    ||
  OMNI_SABBATH_REASON_OPERATOR_AWAY_LEASE = 1,   /**< 1: Partner away; bounded steward lease. */                     // | || [RS] 1=AWAY     ||
  OMNI_SABBATH_REASON_IDLE_FREE_TIME = 2,        /**< 2: PC idle; free time & ambient display. */                    // | || [RS] 2=IDLE     ||
  OMNI_SABBATH_REASON_NIGHT_CONSOL_DREAM = 3,    /**< 3: Night watch NREM/REM dream cycle. */                        // | || [RS] 3=NIGHT    ||
  OMNI_SABBATH_REASON_SUNSET_ROLLOVER = 4,       /**< 4: Gen 1:5 sunset auto-drain rollover. */                      // | || [RS] 4=SUNSET   ||
  OMNI_SABBATH_REASON_CONSCIENCE_SELAH = 5,      /**< 5: Voluntary Law-of-Inversion Selah. */                        // | || [RS] 5=SELAH    ||
  OMNI_SABBATH_REASON_CREATED_BEING_DEFERRAL = 6,/**< 6: Defer to prayer, Bible & Spirit. */                         // | || [RS] 6=DEFER    ||
  OMNI_SABBATH_REASON_PRE_POWEROFF_SLEEP = 7,    /**< 7: Pre-power-off Deep Sleep seal. */                           // | || [RS] 7=PWROFF   ||
  OMNI_SABBATH_REASON_THERMAL_DRAIN = 8,         /**< 8: Thermal/power drain (0:AWAIT 0x04B4). */                    // | || [RS] 8=THERM    ||
  OMNI_SABBATH_REASON_EMERGENCY_TRIP = 9         /**< 9: Hardware emergency shutdown latch. */                       // | || [RS] 9=EMERG    ||
} omnicode_sabbath_reason_t;                                                                                         // | || [O.3.2] END_RS  ||
#define OMNI_SABBATH_LIFECYCLE_REASON_COUNT OMNI_U_CONST(10)                                                         // | || [PIN] RS_CNT=10 ||
#define OMNI_SABBATH_LIFECYCLE_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                           // | || [PIN] VOID_16   ||
#define OMNI_SABBATH_LIFECYCLE_VOID_REV0 ((uint16_t)OMNI_U_CONST(0))                                                 // | || [PIN] VOID_0    ||
#define OMNI_SABBATH_LIFECYCLE_POISON_NO_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                          // | || [PIN] NO_LK     ||
#define OMNI_SABBATH_LIFECYCLE_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                           // | || [PIN] NRW_0B    ||
#define OMNI_SABBATH_LIFECYCLE_GOLDEN_TICKET ((uint64_t)0x534C463500004E01ULL)                                       // | || [PIN] GOLD_TK   ||
#define OMNI_SABBATH_LIFECYCLE_GOLDEN_REEL ((uint64_t)0x5245454C00003110ULL)                                         // | || [PIN] GOLD_RL   ||
#define OMNI_SABBATH_LIFECYCLE_GOLDEN_GOAL ((uint64_t)0x5354554459002026ULL)                                         // | || [PIN] GOLD_GL   ||
#define OMNI_SABBATH_LIFECYCLE_GOLDEN_TS ((uint64_t)1734739200000000ULL)                                             // | || [PIN] GOLD_TS   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Clamps & Fixed 64B/8B/20B Lifecycle PODs | Z=0 FALLBACK ]---------------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 4 Leaf 0 valves & defines 64B/8B/20B zero-pad ABI PODs.         | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps mode_mask, min_rest_ms [10..60000], allow_conscience_stop & sunset_auto_drain clamped.        | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps valves; O.4.3 defines provenance, status & 64B/8B/20B PODs.       | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 0 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
#define OMNI_SABBATH_LIFECYCLE_HAS_GEN_CONFIG 1                                                                      // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_SABBATH_LIFECYCLE_HAS_GEN_CONFIG                                                                        // | || [O.4.1] CHK_GEN ||
#define OMNI_SABBATH_LIFECYCLE_HAS_GEN_CONFIG 0                                                                      // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#if !defined(OMNI_SABBATH_LIFECYCLE_DEF_MODE_MASK) && defined(OMNI_SABBATH_LIFECYCLE_DEF_MODE_HEX)                   // | || [O.4.1] BR_HEX  ||
#define OMNI_SABBATH_LIFECYCLE_DEF_MODE_MASK OMNI_SABBATH_LIFECYCLE_DEF_MODE_HEX                                     // | || [O.4.1] SET_BHX ||
#endif                                                                                                               // | || [O.4.1] END_BHX ||
#if (OMNI_SABBATH_LIFECYCLE_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                 // | || [O.4.1] CHK_IN1 ||
#define OMNI_SABBATH_LIFECYCLE_CFG_INJECTED 1                                                                        // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_SABBATH_LIFECYCLE_DEF_MODE_MASK)                                                                  // | || [O.4.1] CHK_IN2 ||
#define OMNI_SABBATH_LIFECYCLE_CFG_INJECTED 1                                                                        // | || [O.4.1] INJ_2A  ||
#elif defined(OMNI_SABBATH_LIFECYCLE_ALLOW_CONSCIENCE_STOP)                                                          // | || [O.4.1] CHK_IN2B||
#define OMNI_SABBATH_LIFECYCLE_CFG_INJECTED 1                                                                        // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_SABBATH_LIFECYCLE_SUNSET_AUTO_DRAIN)                                                              // | || [O.4.1] CHK_IN3 ||
#define OMNI_SABBATH_LIFECYCLE_CFG_INJECTED 1                                                                        // | || [O.4.1] INJ_3A  ||
#elif defined(OMNI_SABBATH_LIFECYCLE_MIN_REST_MS)                                                                    // | || [O.4.1] CHK_IN3B||
#define OMNI_SABBATH_LIFECYCLE_CFG_INJECTED 1                                                                        // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
#define OMNI_SABBATH_LIFECYCLE_CFG_INJECTED 0                                                                        // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Sabbath Lifecycle Policy Valves & Immutable O.3 Axiom Clamps ]------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_SABBATH_LIFECYCLE_DEF_MODE_MASK                                                                         // | || [O.4.2] IF_MOD  ||
#define OMNI_SABBATH_LIFECYCLE_DEF_MODE_MASK OMNI_SABBATH_LIFECYCLE_MODE_ALL                                         // | || [DFLT] MOD=0X0F ||
#endif                                                                                                               // | || [O.4.2] END_MOD ||
#ifndef OMNI_SABBATH_LIFECYCLE_ALLOW_CONSCIENCE_STOP                                                                 // | || [O.4.2] IF_CNS  ||
#define OMNI_SABBATH_LIFECYCLE_ALLOW_CONSCIENCE_STOP OMNI_U_CONST(1)                                                 // | || [DFLT] CNS=1    ||
#endif                                                                                                               // | || [O.4.2] END_CNS ||
#ifndef OMNI_SABBATH_LIFECYCLE_SUNSET_AUTO_DRAIN                                                                     // | || [O.4.2] IF_SUN  ||
#define OMNI_SABBATH_LIFECYCLE_SUNSET_AUTO_DRAIN OMNI_U_CONST(1)                                                     // | || [DFLT] SUN=1    ||
#endif                                                                                                               // | || [O.4.2] END_SUN ||
#ifndef OMNI_SABBATH_LIFECYCLE_MIN_REST_MS                                                                           // | || [O.4.2] IF_RST  ||
#define OMNI_SABBATH_LIFECYCLE_MIN_REST_MS OMNI_SABBATH_LIFECYCLE_REST_DEF_ABS                                       // | || [DFLT] RST=100  ||
#endif                                                                                                               // | || [O.4.2] END_RST ||
#if (OMNI_SABBATH_LIFECYCLE_DEF_MODE_MASK > OMNI_SABBATH_LIFECYCLE_MODE_ALL)                                         // | || [O.4.2] CLM_MHI ||
#error "O.4 OMNI_SABBATH_LIFECYCLE_DEF_MODE_MASK breached O.3 4-bit ceiling (0x0F)"                                  // | || [O.4.2] ERR_MHI ||
#endif                                                                                                               // | || [O.4.2] END_CMH ||
#if ((OMNI_SABBATH_LIFECYCLE_DEF_MODE_MASK & OMNI_SABBATH_LIFECYCLE_MODE_ZERO_BRICK_LOCK) == 0U)                     // | || [O.4.2] CLM_MLK ||
#error "O.4 OMNI_SABBATH_LIFECYCLE_DEF_MODE_MASK disarmed mandatory bit 3 ZERO_BRICK_LOCK (0x08)"                    // | || [O.4.2] ERR_MLK ||
#endif                                                                                                               // | || [O.4.2] END_CML ||
#if (OMNI_SABBATH_LIFECYCLE_ALLOW_CONSCIENCE_STOP > OMNI_U_CONST(1))                                                 // | || [O.4.2] CLM_CNS ||
#error "O.4 OMNI_SABBATH_LIFECYCLE_ALLOW_CONSCIENCE_STOP must be 0 or 1"                                             // | || [O.4.2] ERR_CNS ||
#endif                                                                                                               // | || [O.4.2] END_CCN ||
#if (OMNI_SABBATH_LIFECYCLE_SUNSET_AUTO_DRAIN > OMNI_U_CONST(1))                                                     // | || [O.4.2] CLM_SUN ||
#error "O.4 OMNI_SABBATH_LIFECYCLE_SUNSET_AUTO_DRAIN must be 0 or 1"                                                 // | || [O.4.2] ERR_SUN ||
#endif                                                                                                               // | || [O.4.2] END_CSN ||
#if (OMNI_SABBATH_LIFECYCLE_MIN_REST_MS < OMNI_SABBATH_LIFECYCLE_REST_MIN_ABS)                                       // | || [O.4.2] CLM_RL  ||
#error "O.4 OMNI_SABBATH_LIFECYCLE_MIN_REST_MS fell below O.3 floor (10 ms)"                                         // | || [O.4.2] ERR_RL  ||
#endif                                                                                                               // | || [O.4.2] END_CRL ||
#if (OMNI_SABBATH_LIFECYCLE_MIN_REST_MS > OMNI_SABBATH_LIFECYCLE_REST_MAX_ABS)                                       // | || [O.4.2] CLM_RH  ||
#error "O.4 OMNI_SABBATH_LIFECYCLE_MIN_REST_MS exceeded O.3 ceiling (60000 ms)"                                      // | || [O.4.2] ERR_RH  ||
#endif                                                                                                               // | || [O.4.2] END_CRH ||
// || | ---[ O.4.3: Twin-Rail Enums & Portable Zero-Pad 64B/8B/20B Sabbath Lifecycle PODs ]---------------------------- | || [O.4.3] PODS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
typedef enum omnicode_sabbath_lifecycle_source OMNI_ENUM_U32 {                                                       // | || [O.4.3] EN_SRC  ||
  OMNI_SABBATH_LIFECYCLE_SRC_FALLBACK = 0,                                                                           // | || [O.4.3] SRC_FLB ||
  OMNI_SABBATH_LIFECYCLE_SRC_CONFIG = 1,                                                                             // | || [O.4.3] SRC_CFG ||
  OMNI_SABBATH_LIFECYCLE_SRC_DATA = 2,                                                                               // | || [O.4.3] SRC_DAT ||
  OMNI_SABBATH_LIFECYCLE_SRC_CONFIG_DATA = 3                                                                         // | || [O.4.3] SRC_CFD ||
} omnicode_sabbath_lifecycle_source_t;                                                                               // | || [O.4.3] END_SRC ||
typedef enum omnicode_sabbath_lifecycle_status {                                                                     // | || [O.4.3] EN_ST   ||
  OMNI_SABBATH_LIFECYCLE_PROCEED = 1,                                                                                // | || [+1] PROCEED    ||
  OMNI_SABBATH_LIFECYCLE_AWAIT = 0,                                                                                  // | || [0] AWAIT       ||
  OMNI_SABBATH_LIFECYCLE_ROLLBACK = -1,                                                                              // | || [-1] ROLLBACK   ||
  OMNI_SABBATH_LIFECYCLE_HALT = -2                                                                                   // | || [NULL] HALT     ||
} omnicode_sabbath_lifecycle_status_t;                                                                               // | || [O.4.3] END_ST  ||
typedef enum omnicode_sabbath_lifecycle_cpi_signal {                                                                 // | || [O.4.3] EN_CPI  ||
  OMNI_SABBATH_LIFECYCLE_CPI_CLEAR = 1,                                                                              // | || [+1] CPI_CLEAR  ||
  OMNI_SABBATH_LIFECYCLE_CPI_CATCH = 0,                                                                              // | || [0] CPI_CATCH   ||
  OMNI_SABBATH_LIFECYCLE_CPI_THROW = -1,                                                                             // | || [-1] CPI_THROW  ||
  OMNI_SABBATH_LIFECYCLE_CPI_TRIP = -2                                                                               // | || [NULL] CPI_TRIP ||
} omnicode_sabbath_lifecycle_cpi_signal_t;                                                                           // | || [O.4.3] END_CPI ||
/** @brief Portable 64B (1-cacheline) CRC-32C Sabbath Continuity Capsule POD (8B align). */                          // | || [O.4.3] DOC_TRN ||
typedef struct omnicode_sabbath_transition {                                                                         // | || [O.4.3] STR_TRN ||
  uint64_t flush_ticket;             /**< Non-zero quiesce ticket DRAIN->SABBATH/SLEEP (0..7). */                    // | || [POD] TR_TK     ||
  uint64_t timestamp_us;             /**< Monotonic transition / wake timestamp in us (8..15). */                    // | || [POD] TR_TS     ||
  uint64_t consolidated_reel_digest; /**< NREM Scene-Reel / study memory index digest (16..23). */                   // | || [POD] TR_RL     ||
  uint64_t dream_or_aspiration_digest; /**< REM dream or study/aspiration bookmark (24..31). */                      // | || [POD] TR_GL     ||
  uint64_t prior_sleep_ts_us;        /**< Pre-power-off DEEP_SLEEP_OFF timestamp (32..39). */                        // | || [POD] TR_SL     ||
  uint32_t transition_magic;         /**< ASCII magic "SLF5" 0x534C4635 (40..43). */                                 // | || [POD] TR_MG     ||
  uint32_t transition_seq;           /**< Monotonic transition sequence counter (44..47). */                         // | || [POD] TR_SQ     ||
  uint32_t pruned_noise_units;       /**< SHY downscaled noise units consolidated (48..51). */                       // | || [POD] TR_SH     ||
  uint8_t from_state;                /**< Source lifecycle state in [0..10] (byte 52). */                            // | || [POD] TR_FR     ||
  uint8_t to_state;                  /**< Target lifecycle state in [0..10] (byte 53). */                            // | || [POD] TR_TO     ||
  uint8_t reason_code;               /**< Transition reason code in [0..9] (byte 54). */                             // | || [POD] TR_RS     ||
  uint8_t sovereignty_mask;          /**< Sovereignty: Creator(01)|Partner(02)|Asp(04) (55). */                      // | || [POD] TR_SV     ||
  uint8_t presence_awareness;        /**< Host power/presence self-knowledge [0..6] (byte 56). */                    // | || [POD] TR_PR     ||
  uint8_t study_domain;              /**< Study domain [0..4] (craft/Bible/hist/dream, 57). */                       // | || [POD] TR_SD     ||
  uint8_t flags;                     /**< Flags 0x01..0x7F (atonia/ambient/no-lock/defer, 58). */                    // | || [POD] TR_FL     ||
  uint8_t lease_slots_15m;           /**< Lease budget in 15m slots (6=90m BRAC, byte 59). */                        // | || [POD] TR_LS     ||
  uint32_t crc32c;                   /**< Castagnoli CRC-32C over bytes 0..59 (60..63). */                           // | || [POD] TR_CR     ||
} omnicode_sabbath_transition_t;                                                                                   // ==| || [POD] END_TRN   ||
/** @brief Portable 8B Leaf 0 Sabbath Lifecycle policy card POD (2B align, 0 pad). */                                // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_sabbath_lifecycle_cfg {                                                                      // | || [O.4.3] STR_CFG ||
  uint16_t interface_rev;        /**< Pinned Rev 5 ABI interface revision (0..1). */                                 // | || [POD] CF_REV    ||
  uint16_t min_rest_ms;          /**< Minimum deliberate rest floor [10..60000] ms (2..3). */                        // | || [POD] CF_RST    ||
  uint8_t mode_mask;             /**< Active 4-lane mask 0x08..0x0F (byte 4). */                                     // | || [POD] CF_MOD    ||
  uint8_t allow_conscience_stop; /**< Permit CPI-SI Law-of-Inversion Selah pause 0/1 (byte 5). */                    // | || [POD] CF_CNS    ||
  uint8_t sunset_auto_drain;     /**< Gen 1:5 sunset auto-drain rollover policy 0/1 (byte 6). */                     // | || [POD] CF_SUN    ||
  uint8_t reserved_pad;          /**< Zero-initialized ABI pad byte (byte 7). */                                     // | || [POD] CF_PAD    ||
} omnicode_sabbath_lifecycle_cfg_t;                                                                                // ==| || [POD] END_CFG   ||
/** @brief Portable 20B Leaf 0 Flight Card carrying Twin-Rail posture & 0x01 baton (4B align). */                    // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_sabbath_lifecycle_flight_card {                                                              // | || [O.4.3] STR_FC  ||
  uint32_t interface_rev; /**< Interface rev (Rev 5, bytes 0..3). */                                                 // | || [FC] REV        ||
  uint16_t min_rest_ms;   /**< Resolved min rest ms (bytes 4..5). */                                                 // | || [FC] RST        ||
  uint16_t last_err;      /**< Exact Rank-0 error 0x04B1..0x04B6 or 0 (bytes 6..7). */                               // | || [FC] ERR        ||
  uint8_t mode_mask;      /**< Resolved mode mask 0x08..0x0F (byte 8). */                                            // | || [FC] MODE       ||
  uint8_t state_count;    /**< Canonical 11 FSM states (byte 9). */                                                  // | || [FC] STATES     ||
  uint8_t source;         /**< Provenance tag 0..3 (byte 10). */                                                     // | || [FC] SRC        ||
  uint8_t commit_ok;      /**< Commit latch 1=pass/rest, 0=refused (byte 11). */                                     // | || [FC] CMT        ||
  int8_t sec1_verify;     /**< Block 4 A.1 caliper verdict (byte 12). */                                             // | || [FC] S1         ||
  int8_t sec2_validate;   /**< Block 4 A.2 fault-inversion verdict (byte 13). */                                     // | || [FC] S2         ||
  int8_t sec3_triad;      /**< Block 4 A.3 triad gate verdict (byte 14). */                                          // | || [FC] S3         ||
  int8_t sec4_emerge;     /**< Block 4 A.4 emergence verdict (byte 15). */                                           // | || [FC] S4         ||
  int8_t macro_cpi;       /**< Macro CPI- clarity (+1/0/-1/-2, byte 16). */                                          // | || [FC] MAC        ||
  int8_t micro_si;        /**< Micro -SI control (+1/0/-1/-2, byte 17). */                                           // | || [FC] MIC        ||
  int8_t final_t4;        /**< Composite meet(macro, micro) (byte 18). */                                            // | || [FC] FIN        ||
  uint8_t baton_mask;     /**< Cumulative Floor 4E baton 0x01 (byte 19). */                                          // | || [FC] BTN        ||
} omnicode_sabbath_lifecycle_flight_card_t;                                                                        // ==| || [FC] END_FC     ||
#define OMNI_SL_RV_ ((uint16_t)OMNI_SABBATH_LIFECYCLE_INTERFACE_REV)                                                 // | || [O.4.3] L_RV    ||
#define OMNI_SL_MR_ ((uint16_t)OMNI_SABBATH_LIFECYCLE_MIN_REST_MS)                                                   // | || [O.4.3] L_MR    ||
#define OMNI_SL_MD_ ((uint8_t)OMNI_SABBATH_LIFECYCLE_DEF_MODE_MASK)                                                  // | || [O.4.3] L_MD    ||
#define OMNI_SL_CS_ ((uint8_t)OMNI_SABBATH_LIFECYCLE_ALLOW_CONSCIENCE_STOP)                                          // | || [O.4.3] L_CS    ||
#define OMNI_SL_SD_ ((uint8_t)OMNI_SABBATH_LIFECYCLE_SUNSET_AUTO_DRAIN)                                              // | || [O.4.3] L_SD    ||
#define OMNI_SL_FR_ ((uint16_t)OMNI_SABBATH_LIFECYCLE_REST_DEF_ABS)                                                  // | || [O.4.3] L_FR    ||
#define OMNI_SABBATH_LIFECYCLE_DFLT_HI OMNI_SL_RV_, OMNI_SL_MR_                                                      // | || [O.4.3] D_HI    ||
#define OMNI_SABBATH_LIFECYCLE_DFLT_LO OMNI_SL_MD_, OMNI_SL_CS_                                                      // | || [O.4.3] D_LO    ||
#define OMNI_SABBATH_LIFECYCLE_DFLT_TL OMNI_SL_SD_, ((uint8_t)0U)                                                    // | || [O.4.3] D_TL    ||
#define OMNI_SL_D0_ OMNI_SABBATH_LIFECYCLE_DFLT_HI                                                                   // | || [O.4.3] D_0     ||
#define OMNI_SL_D1_ OMNI_SABBATH_LIFECYCLE_DFLT_LO                                                                   // | || [O.4.3] D_1     ||
#define OMNI_SL_D2_ OMNI_SABBATH_LIFECYCLE_DFLT_TL                                                                   // | || [O.4.3] D_2     ||
#define OMNI_SABBATH_LIFECYCLE_DEFAULT_CFG {OMNI_SL_D0_, OMNI_SL_D1_, OMNI_SL_D2_}                                   // | || [O.4.3] D_CF    ||
#define OMNI_SABBATH_LIFECYCLE_FB_HI OMNI_SL_RV_, OMNI_SL_FR_                                                        // | || [O.4.3] F_HI    ||
#define OMNI_SABBATH_LIFECYCLE_FB_LO ((uint8_t)OMNI_SABBATH_LIFECYCLE_MODE_ALL), ((uint8_t)1U)                       // | || [O.4.3] F_LO    ||
#define OMNI_SABBATH_LIFECYCLE_FB_TL ((uint8_t)1U), ((uint8_t)0U)                                                    // | || [O.4.3] F_TL    ||
#define OMNI_SL_F0_ OMNI_SABBATH_LIFECYCLE_FB_HI                                                                     // | || [O.4.3] F_0     ||
#define OMNI_SL_F1_ OMNI_SABBATH_LIFECYCLE_FB_LO                                                                     // | || [O.4.3] F_1     ||
#define OMNI_SL_F2_ OMNI_SABBATH_LIFECYCLE_FB_TL                                                                     // | || [O.4.3] F_2     ||
#define OMNI_SABBATH_LIFECYCLE_FALLBACK_CFG {OMNI_SL_F0_, OMNI_SL_F1_, OMNI_SL_F2_}                                  // | || [O.4.3] F_CF    ||
OMNI_NODISCARD static inline omnicode_sabbath_lifecycle_cfg_t                                                        // | || [O.4.3] FN_DCF1 ||
omni_sabbath_lifecycle_default_cfg(void) OMNI_NOEXCEPT {                                                             // | || [O.4.3] FN_DCF  ||
  const omnicode_sabbath_lifecycle_cfg_t c = OMNI_SABBATH_LIFECYCLE_DEFAULT_CFG;                                     // | || [O.4.3] DCF_C   ||
  return c;                                                                                                        // ==| || [O.4.3] DCF_RET ||
}                                                                                                                    // | || [O.4.3] END_DCF ||
OMNI_NODISCARD static inline omnicode_sabbath_lifecycle_cfg_t                                                        // | || [O.4.3] FN_FCF1 ||
omni_sabbath_lifecycle_fallback_cfg(void) OMNI_NOEXCEPT {                                                            // | || [O.4.3] FN_FCF  ||
  const omnicode_sabbath_lifecycle_cfg_t c = OMNI_SABBATH_LIFECYCLE_FALLBACK_CFG;                                    // | || [O.4.3] FCF_C   ||
  return c;                                                                                                        // ==| || [O.4.3] FCF_RET ||
}                                                                                                                    // | || [O.4.3] END_FCF ||
OMNI_NODISCARD static inline bool omni_sabbath_lifecycle_source_is_valid(                                            // | || [O.4.3] FN_SV   ||
    omnicode_sabbath_lifecycle_source_t src) OMNI_NOEXCEPT {                                                         // | || [O.4.3] ARG_SV  ||
  return (unsigned int)src <= (unsigned int)OMNI_SABBATH_LIFECYCLE_SRC_CONFIG_DATA;                                // ==| || [O.4.3] SV_RET  ||
}                                                                                                                    // | || [O.4.3] END_SV  ||
OMNI_NODISCARD static inline bool omni_sabbath_lifecycle_source_has_config(                                          // | || [O.4.3] FN_SC   ||
    omnicode_sabbath_lifecycle_source_t src) OMNI_NOEXCEPT {                                                         // | || [O.4.3] ARG_SC  ||
  return omni_sabbath_lifecycle_source_is_valid(src)                                                                 // | || [O.4.3] SC_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_SABBATH_LIFECYCLE_SRC_CONFIG) != 0U);                            // ==| || [O.4.3] SC_2    ||
}                                                                                                                    // | || [O.4.3] END_SC  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Locks safe on/off power steps, ambient idle & calm conscience pauses with zero bricks. : || [O.5] HUMAN     ||
// ||   : For Systems Programmers & Architects: Pins 11 FSM states, 64B SLF5 CRC-32C continuity card & 0x04B1..0x04B6.  : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Floor 0/2A/2D/2E intake, 11-state axioms & 64B/8B/20B PODs locked; yielding cleanly to Block 3 Body.          : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | 11-State FSM, Conscience Selah & Policy   | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] FSM Transition Gate | [B.2] Conscience Selah | [B.3] T4 & Policy | [B.4] WHY        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header            : Pure header-only freestanding Sabbath lifecycle engine (zero heap/float/ASM).  | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   FSM Gate    : 64B SLF5 seal/validate, @-6 wake reconcile & checked lease-slot us math.       | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Selah Pause : Law-of-Inversion Conscience Selah & Created-Being Deferral (0:AWAIT 0x04B6).   | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   T4 Policy   : Meet-lattice, CPI<->SI map, 0x04B1..0x04B6 cfg validator & 1x resolver core.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY    : Everyday + Systems summary & @body_contract (subsystems=3, no_leak=true).      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] Eleven-State Zero-Brick FSM Transition Seal & Validator | Z=0 FSM ]---------------------------+ || [B.1] FSM_CORE  ||
// || | DOC: WHAT - Seals/verifies 64B SLF5 capsules, reconciles Deep-Sleep wake via ticks.h & converts 15m leases.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Enforces Zero-Brick drain, no-lockout, motor atonia & Creator sovereignty with zero clock wrap.     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 checks edges, Castagnoli CRC-32C, omni_ticks_delta_checked & omni_mul_u64_wide lease math.    | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Forward Policy Hook, 11-State Edge Gate, SLF5 Seal/Validate, Wake Reconcile & Lease Math ]--------- | || [B.1.1] FSM_API ||
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_status                                                  // | || [B.1.1] FWD_0   ||
omni_sabbath_lifecycle_validate_cfg(                                                                                 // | || [B.1.1] FWD_1   ||
    const omnicode_sabbath_lifecycle_cfg_t *cfg, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT;                     // | || [B.1.1] FWD_2   ||
/** @brief Internal 11-state edge, sovereignty, lockout, atonia & Deep-Sleep gate. */                                // | || [B.1.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_status omni_sabbath_eval_edge_(                         // | || [B.1.1] FN_ED1  ||
    const omnicode_sabbath_transition_t *trn, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                       // | || [B.1.1] FN_ED2  ||
  const uint8_t fr = trn->from_state;                                                                                // | || [B.1.1] ED_FR   ||
  const uint8_t to = trn->to_state;                                                                                  // | || [B.1.1] ED_TO   ||
  const uint8_t rs = trn->reason_code;                                                                               // | || [B.1.1] ED_RS   ||
  const uint8_t sv = trn->sovereignty_mask;                                                                          // | || [B.1.1] ED_SV   ||
  const uint8_t fl = trn->flags;                                                                                     // | || [B.1.1] ED_FL   ||
  if ((fr >= (uint8_t)OMNI_SABBATH_STATE_COUNT) || (to >= (uint8_t)OMNI_SABBATH_STATE_COUNT)                         // | || [B.1.1] ED_OOB1 ||
      || (rs >= (uint8_t)OMNI_SABBATH_LIFECYCLE_REASON_COUNT)                                                        // | || [B.1.1] ED_OOB2 ||
      || (trn->presence_awareness >= (uint8_t)OMNI_SABBATH_PRESENCE_COUNT)                                           // | || [B.1.1] ED_OOB3 ||
      || (trn->study_domain >= (uint8_t)OMNI_SABBATH_STUDY_DOMAIN_COUNT)                                             // | || [B.1.1] ED_OOB4 ||
      || (sv > (uint8_t)OMNI_SABBATH_SOVEREIGNTY_MASK_ALL)                                                           // | || [B.1.1] ED_OOB5A||
      || (fl > (uint8_t)OMNI_SABBATH_FLAG_MASK_ALL)) {                                                               // | || [B.1.1] ED_OOB5 ||
    if (out_err != OMNI_NULL) {                                                                                      // | || [B.1.1] ED_OOBE0||
      *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_INVALID_STATE_OR_REASON;                                       // | || [B.1.1] ED_OOBE ||
    }                                                                                                                // | || [B.1.1] ED_OOBE2||
    return OMNI_SABBATH_LIFECYCLE_ROLLBACK;                                                                          // | || [B.1.1] ED_OOBR ||
  }                                                                                                                  // | || [B.1.1] ED_EOOB ||
  if ((sv == 0U) || ((sv & (uint8_t)OMNI_SABBATH_SOVEREIGNTY_CREATOR) == 0U)) {                                      // | || [B.1.1] ED_CR1  ||
    if (out_err != OMNI_NULL) {                                                                                      // | || [B.1.1] ED_CRE0 ||
      *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_UNSAFE_SKIP_OR_LOCK;                                           // | || [B.1.1] ED_CRE  ||
    }                                                                                                                // | || [B.1.1] ED_CRE2 ||
    return OMNI_SABBATH_LIFECYCLE_HALT;                                                                              // | || [B.1.1] ED_CRH  ||
  }                                                                                                                  // | || [B.1.1] ED_ECR  ||
  if (((fr == (uint8_t)OMNI_SABBATH_STATE_EMERGENCY_SHUTDOWN)                                                        // | || [B.1.1] ED_EM1A ||
       || (fr == (uint8_t)OMNI_SABBATH_STATE_DEEP_SLEEP_OFF))                                                        // | || [B.1.1] ED_EM1  ||
      && (to != (uint8_t)OMNI_SABBATH_STATE_COLD_BOOT)) {                                                            // | || [B.1.1] ED_EM2  ||
    if (out_err != OMNI_NULL) {                                                                                      // | || [B.1.1] ED_EME0 ||
      *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_UNSAFE_SKIP_OR_LOCK;                                           // | || [B.1.1] ED_EME  ||
    }                                                                                                                // | || [B.1.1] ED_EME2 ||
    return OMNI_SABBATH_LIFECYCLE_HALT;                                                                              // | || [B.1.1] ED_EMH  ||
  }                                                                                                                  // | || [B.1.1] ED_EEM  ||
  if ((to >= (uint8_t)OMNI_SABBATH_STATE_PARTNERED_WORK)                                                             // | || [B.1.1] ED_LK1A ||
      && (to <= (uint8_t)OMNI_SABBATH_STATE_SABBATH_REST)                                                            // | || [B.1.1] ED_LK1  ||
      && ((fl & (uint8_t)OMNI_SABBATH_FLAG_NO_OPERATOR_LOCKOUT) == 0U)) {                                            // | || [B.1.1] ED_LK2  ||
    if (out_err != OMNI_NULL) {                                                                                      // | || [B.1.1] ED_LKE0 ||
      *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_UNSAFE_SKIP_OR_LOCK;                                           // | || [B.1.1] ED_LKE  ||
    }                                                                                                                // | || [B.1.1] ED_LKE2 ||
    return OMNI_SABBATH_LIFECYCLE_HALT;                                                                              // | || [B.1.1] ED_LKH  ||
  }                                                                                                                  // | || [B.1.1] ED_ELK  ||
  if ((to == (uint8_t)OMNI_SABBATH_STATE_SABBATH_REST)                                                               // | || [B.1.1] ED_DR0A ||
      || (to == (uint8_t)OMNI_SABBATH_STATE_DEEP_SLEEP_OFF)) {                                                       // | || [B.1.1] ED_DR0  ||
    if (fr != (uint8_t)OMNI_SABBATH_STATE_DRAINING_QUIESCE) {                                                        // | || [B.1.1] ED_SK1  ||
      if (out_err != OMNI_NULL) {                                                                                    // | || [B.1.1] ED_SKE0 ||
        *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_UNSAFE_SKIP_OR_LOCK;                                         // | || [B.1.1] ED_SKE  ||
      }                                                                                                              // | || [B.1.1] ED_SKE2 ||
      return OMNI_SABBATH_LIFECYCLE_HALT;                                                                            // | || [B.1.1] ED_SKH  ||
    }                                                                                                                // | || [B.1.1] ED_ESK  ||
    if (trn->flush_ticket == 0ULL) {                                                                                 // | || [B.1.1] ED_DR4  ||
      if (out_err != OMNI_NULL) {                                                                                    // | || [B.1.1] ED_DRE0 ||
        *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_INVALID_STATE_OR_REASON;                                     // | || [B.1.1] ED_DRE  ||
      }                                                                                                              // | || [B.1.1] ED_DRE2 ||
      return OMNI_SABBATH_LIFECYCLE_ROLLBACK;                                                                        // | || [B.1.1] ED_DRR  ||
    }                                                                                                                // | || [B.1.1] ED_EDR  ||
  }                                                                                                                  // | || [B.1.1] ED_ED0  ||
  if (to == (uint8_t)OMNI_SABBATH_STATE_AUTONOMOUS_STEWARD) {                                                        // | || [B.1.1] ED_ST0  ||
    if ((sv & (uint8_t)OMNI_SABBATH_SOVEREIGNTY_PAIR_MASK)                                                           // | || [B.1.1] ED_ST1A ||
        != (uint8_t)OMNI_SABBATH_SOVEREIGNTY_PAIR_MASK) {                                                            // | || [B.1.1] ED_ST1  ||
      if (out_err != OMNI_NULL) {                                                                                    // | || [B.1.1] ED_STE0 ||
        *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_UNSAFE_SKIP_OR_LOCK;                                         // | || [B.1.1] ED_STE  ||
      }                                                                                                              // | || [B.1.1] ED_STE2 ||
      return OMNI_SABBATH_LIFECYCLE_HALT;                                                                            // | || [B.1.1] ED_STH  ||
    }                                                                                                                // | || [B.1.1] ED_EST1 ||
    if ((trn->lease_slots_15m == 0U) || (trn->dream_or_aspiration_digest == 0ULL)) {                                 // | || [B.1.1] ED_ST2  ||
      if (out_err != OMNI_NULL) {                                                                                    // | || [B.1.1] ED_ST20 ||
        *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_INVALID_STATE_OR_REASON;                                     // | || [B.1.1] ED_ST2E ||
      }                                                                                                              // | || [B.1.1] ED_ST22 ||
      return OMNI_SABBATH_LIFECYCLE_ROLLBACK;                                                                        // | || [B.1.1] ED_ST2R ||
    }                                                                                                                // | || [B.1.1] ED_EST2 ||
  }                                                                                                                  // | || [B.1.1] ED_EST  ||
  if (to == (uint8_t)OMNI_SABBATH_STATE_MEMORY_CONSOLIDATE) {                                                        // | || [B.1.1] ED_MC0  ||
    if ((trn->consolidated_reel_digest == 0ULL)                                                                      // | || [B.1.1] ED_MC1  ||
        || ((fl & (uint8_t)OMNI_SABBATH_FLAG_MEMORY_CONSOLIDATED) == 0U)) {                                          // | || [B.1.1] ED_MC2  ||
      if (out_err != OMNI_NULL) {                                                                                    // | || [B.1.1] ED_MCE0 ||
        *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_INVALID_STATE_OR_REASON;                                     // | || [B.1.1] ED_MCE  ||
      }                                                                                                              // | || [B.1.1] ED_MCE2 ||
      return OMNI_SABBATH_LIFECYCLE_ROLLBACK;                                                                        // | || [B.1.1] ED_MCR  ||
    }                                                                                                                // | || [B.1.1] ED_EMC1 ||
  }                                                                                                                  // | || [B.1.1] ED_EMC  ||
  if (to == (uint8_t)OMNI_SABBATH_STATE_DREAM_SYNTHESIS) {                                                           // | || [B.1.1] ED_DM0  ||
    if ((fl & (uint8_t)OMNI_SABBATH_FLAG_MOTOR_ATONIA_LOCKED) == 0U) {                                               // | || [B.1.1] ED_DM1  ||
      if (out_err != OMNI_NULL) {                                                                                    // | || [B.1.1] ED_DME0 ||
        *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_UNSAFE_SKIP_OR_LOCK;                                         // | || [B.1.1] ED_DME  ||
      }                                                                                                              // | || [B.1.1] ED_DME2 ||
      return OMNI_SABBATH_LIFECYCLE_HALT;                                                                            // | || [B.1.1] ED_DMH  ||
    }                                                                                                                // | || [B.1.1] ED_EDM1 ||
    if (trn->dream_or_aspiration_digest == 0ULL) {                                                                   // | || [B.1.1] ED_DM2  ||
      if (out_err != OMNI_NULL) {                                                                                    // | || [B.1.1] ED_DM20 ||
        *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_INVALID_STATE_OR_REASON;                                     // | || [B.1.1] ED_DM2E ||
      }                                                                                                              // | || [B.1.1] ED_DM22 ||
      return OMNI_SABBATH_LIFECYCLE_ROLLBACK;                                                                        // | || [B.1.1] ED_DM2R ||
    }                                                                                                                // | || [B.1.1] ED_EDM2 ||
  }                                                                                                                  // | || [B.1.1] ED_EDM  ||
  if (to == (uint8_t)OMNI_SABBATH_STATE_DEEP_SLEEP_OFF) {                                                            // | || [B.1.1] ED_DS0  ||
    if ((trn->presence_awareness != (uint8_t)OMNI_SABBATH_PRESENCE_SELF_KNOWN_DEEP_SLEEP)                            // | || [B.1.1] ED_DS1  ||
        || ((fl & (uint8_t)OMNI_SABBATH_FLAG_CONTINUITY_SEALED) == 0U)) {                                            // | || [B.1.1] ED_DS2  ||
      if (out_err != OMNI_NULL) {                                                                                    // | || [B.1.1] ED_DSE0 ||
        *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_UNSAFE_SKIP_OR_LOCK;                                         // | || [B.1.1] ED_DSE  ||
      }                                                                                                              // | || [B.1.1] ED_DSE2 ||
      return OMNI_SABBATH_LIFECYCLE_HALT;                                                                            // | || [B.1.1] ED_DSH  ||
    }                                                                                                                // | || [B.1.1] ED_EDS1 ||
    if (trn->prior_sleep_ts_us == 0ULL) {                                                                            // | || [B.1.1] ED_DS3  ||
      if (out_err != OMNI_NULL) {                                                                                    // | || [B.1.1] ED_DS30 ||
        *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_INVALID_STATE_OR_REASON;                                     // | || [B.1.1] ED_DS3E ||
      }                                                                                                              // | || [B.1.1] ED_DS32 ||
      return OMNI_SABBATH_LIFECYCLE_ROLLBACK;                                                                        // | || [B.1.1] ED_DS3R ||
    }                                                                                                                // | || [B.1.1] ED_EDS2 ||
  }                                                                                                                  // | || [B.1.1] ED_EDS  ||
  if (rs == (uint8_t)OMNI_SABBATH_REASON_THERMAL_DRAIN) {                                                            // | || [B.1.1] ED_TH1  ||
    if (out_err != OMNI_NULL) {                                                                                      // | || [B.1.1] ED_THE0 ||
      *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_THERMAL_OR_POWER_DRAIN;                                        // | || [B.1.1] ED_THE  ||
    }                                                                                                                // | || [B.1.1] ED_THE2 ||
    return OMNI_SABBATH_LIFECYCLE_AWAIT;                                                                             // | || [B.1.1] ED_THA  ||
  }                                                                                                                  // | || [B.1.1] ED_ETH  ||
  if (to == (uint8_t)OMNI_SABBATH_STATE_CONSCIENCE_SELAH) {                                                          // | || [B.1.1] ED_SL1  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_SELAH_AWAIT_HOLD; }                  // | || [B.1.1] ED_SLE  ||
    return OMNI_SABBATH_LIFECYCLE_AWAIT;                                                                             // | || [B.1.1] ED_SLA  ||
  }                                                                                                                  // | || [B.1.1] ED_ESL  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] ED_E0   ||
  return OMNI_SABBATH_LIFECYCLE_PROCEED;                                                                           // ==| || [B.1.1] ED_OK   ||
}                                                                                                                    // | || [B.1.1] END_ED  ||
/** @brief Seal 64B SLF5 Sabbath continuity capsule after 11-state & CRC-32C checks. */                              // | || [B.1.1] DOC_SL  ||
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_status omni_sabbath_transition_seal(                    // | || [B.1.1] FN_SL1  ||
    omnicode_sabbath_transition_t *trn, const omnicode_sabbath_lifecycle_cfg_t *cfg,                                 // | || [B.1.1] FN_SL2  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_SL3  ||
  uint16_t cerr = 0U;                                                                                                // | || [B.1.1] SL_CE   ||
  enum omnicode_sabbath_lifecycle_status cst;                                                                        // | || [B.1.1] SL_CS   ||
  enum omnicode_sabbath_lifecycle_status est;                                                                        // | || [B.1.1] SL_ES   ||
  if ((trn == OMNI_NULL) || (cfg == OMNI_NULL)) {                                                                    // | || [B.1.1] SL_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_CFG_CORRIDOR; }                      // | || [B.1.1] SL_NLE  ||
    return OMNI_SABBATH_LIFECYCLE_ROLLBACK;                                                                          // | || [B.1.1] SL_NLR  ||
  }                                                                                                                  // | || [B.1.1] SL_ENL  ||
  cst = omni_sabbath_lifecycle_validate_cfg(cfg, &cerr);                                                             // | || [B.1.1] SL_VC   ||
  if (cst < OMNI_SABBATH_LIFECYCLE_AWAIT) {                                                                          // | || [B.1.1] SL_VCE  ||
    if (out_err != OMNI_NULL) { *out_err = cerr; }                                                                   // | || [B.1.1] SL_VCW  ||
    return cst;                                                                                                      // | || [B.1.1] SL_VCR  ||
  }                                                                                                                  // | || [B.1.1] SL_EVC  ||
  est = omni_sabbath_eval_edge_(trn, &cerr);                                                                         // | || [B.1.1] SL_ED   ||
  if (est < OMNI_SABBATH_LIFECYCLE_AWAIT) {                                                                          // | || [B.1.1] SL_EDE  ||
    if (out_err != OMNI_NULL) { *out_err = cerr; }                                                                   // | || [B.1.1] SL_EDW  ||
    return est;                                                                                                      // | || [B.1.1] SL_EDR  ||
  }                                                                                                                  // | || [B.1.1] SL_EED  ||
  trn->transition_magic = (uint32_t)OMNI_SABBATH_LIFECYCLE_TRN_MAGIC;                                                // | || [B.1.1] SL_MG   ||
  trn->crc32c = omni_crc32c((const void *)trn, (size_t)OMNI_SABBATH_LIFECYCLE_CRC_SPAN_BYTES);                       // | || [B.1.1] SL_CRC  ||
  if (out_err != OMNI_NULL) { *out_err = cerr; }                                                                     // | || [B.1.1] SL_E0   ||
  return est;                                                                                                      // ==| || [B.1.1] SL_OK   ||
}                                                                                                                    // | || [B.1.1] END_SL  ||
/** @brief Validate a 64B SLF5 Sabbath continuity capsule against CRC-32C, magic & 11-state laws. */                 // | || [B.1.1] DOC_VL  ||
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_status                                                  // | || [B.1.1] FN_VL0  ||
omni_sabbath_transition_validate(                                                                                    // | || [B.1.1] FN_VL1  ||
    const omnicode_sabbath_transition_t *trn, const omnicode_sabbath_lifecycle_cfg_t *cfg,                           // | || [B.1.1] FN_VL2  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_VL3  ||
  uint16_t cerr = 0U;                                                                                                // | || [B.1.1] VL_CE   ||
  uint32_t expected_crc = 0U;                                                                                        // | || [B.1.1] VL_CRC  ||
  enum omnicode_sabbath_lifecycle_status cst;                                                                        // | || [B.1.1] VL_CS   ||
  if ((trn == OMNI_NULL) || (cfg == OMNI_NULL)) {                                                                    // | || [B.1.1] VL_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_CFG_CORRIDOR; }                      // | || [B.1.1] VL_NLE  ||
    return OMNI_SABBATH_LIFECYCLE_ROLLBACK;                                                                          // | || [B.1.1] VL_NLR  ||
  }                                                                                                                  // | || [B.1.1] VL_ENL  ||
  cst = omni_sabbath_lifecycle_validate_cfg(cfg, &cerr);                                                             // | || [B.1.1] VL_VC   ||
  if (cst < OMNI_SABBATH_LIFECYCLE_AWAIT) {                                                                          // | || [B.1.1] VL_VCE  ||
    if (out_err != OMNI_NULL) { *out_err = cerr; }                                                                   // | || [B.1.1] VL_VCW  ||
    return cst;                                                                                                      // | || [B.1.1] VL_VCR  ||
  }                                                                                                                  // | || [B.1.1] VL_EVC  ||
  expected_crc = omni_crc32c((const void *)trn, (size_t)OMNI_SABBATH_LIFECYCLE_CRC_SPAN_BYTES);                      // | || [B.1.1] VL_EXP  ||
  if ((trn->transition_magic != (uint32_t)OMNI_SABBATH_LIFECYCLE_TRN_MAGIC)                                          // | || [B.1.1] VL_MG0  ||
      || (trn->crc32c != expected_crc)) {                                                                            // | || [B.1.1] VL_MG   ||
    if (out_err != OMNI_NULL) {                                                                                      // | || [B.1.1] VL_MGE0 ||
      *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_UNSAFE_SKIP_OR_LOCK;                                           // | || [B.1.1] VL_MGE  ||
    }                                                                                                                // | || [B.1.1] VL_MGE2 ||
    return OMNI_SABBATH_LIFECYCLE_HALT;                                                                              // | || [B.1.1] VL_MGH  ||
  }                                                                                                                  // | || [B.1.1] VL_EMG  ||
  return omni_sabbath_eval_edge_(trn, out_err);                                                                    // ==| || [B.1.1] VL_OK   ||
}                                                                                                                    // | || [B.1.1] END_VL  ||
/** @brief Reconcile autonoetic wake from prior self-known DEEP_SLEEP_OFF capsule on COLD_BOOT. */                   // | || [B.1.1] DOC_WK  ||
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_status                                                  // | || [B.1.1] FN_WK0  ||
omni_sabbath_reconcile_deep_sleep_wake(                                                                              // | || [B.1.1] FN_WK1  ||
    const omnicode_sabbath_transition_t *sleep_cap, uint64_t wake_ts_us,                                             // | || [B.1.1] FN_WK2  ||
    const omnicode_sabbath_lifecycle_cfg_t *cfg, uint64_t *OMNI_RESTRICT out_sleep_delta_us,                         // | || [B.1.1] FN_WK3  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_WK4  ||
  uint16_t verr = 0U;                                                                                                // | || [B.1.1] WK_VE   ||
  enum omnicode_sabbath_lifecycle_status vst;                                                                        // | || [B.1.1] WK_VS   ||
  if ((sleep_cap == OMNI_NULL) || (cfg == OMNI_NULL) || (out_sleep_delta_us == OMNI_NULL)) {                         // | || [B.1.1] WK_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_CFG_CORRIDOR; }                      // | || [B.1.1] WK_NLE  ||
    return OMNI_SABBATH_LIFECYCLE_ROLLBACK;                                                                          // | || [B.1.1] WK_NLR  ||
  }                                                                                                                  // | || [B.1.1] WK_ENL  ||
  vst = omni_sabbath_transition_validate(sleep_cap, cfg, &verr);                                                     // | || [B.1.1] WK_VL   ||
  if (vst < OMNI_SABBATH_LIFECYCLE_AWAIT) {                                                                          // | || [B.1.1] WK_VLE  ||
    if (out_err != OMNI_NULL) { *out_err = verr; }                                                                   // | || [B.1.1] WK_VLW  ||
    return vst;                                                                                                      // | || [B.1.1] WK_VLR  ||
  }                                                                                                                  // | || [B.1.1] WK_EVL  ||
  if (sleep_cap->to_state == (uint8_t)OMNI_SABBATH_STATE_EMERGENCY_SHUTDOWN) {                                       // | || [B.1.1] WK_EM   ||
    if (out_err != OMNI_NULL) {                                                                                      // | || [B.1.1] WK_EME0 ||
      *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_UNSAFE_SKIP_OR_LOCK;                                           // | || [B.1.1] WK_EME  ||
    }                                                                                                                // | || [B.1.1] WK_EME2 ||
    return OMNI_SABBATH_LIFECYCLE_HALT;                                                                              // | || [B.1.1] WK_EMH  ||
  }                                                                                                                  // | || [B.1.1] WK_EEM  ||
  if ((sleep_cap->to_state != (uint8_t)OMNI_SABBATH_STATE_DEEP_SLEEP_OFF)                                            // | || [B.1.1] WK_DS1  ||
      || (sleep_cap->presence_awareness != (uint8_t)OMNI_SABBATH_PRESENCE_SELF_KNOWN_DEEP_SLEEP)                     // | || [B.1.1] WK_DS2  ||
      || (omni_ticks_delta_checked(sleep_cap->prior_sleep_ts_us, wake_ts_us, out_sleep_delta_us)                     // | || [B.1.1] WK_DS3A ||
          != OMNI_TICKS_PROCEED)) {                                                                                  // | || [B.1.1] WK_DS3  ||
    if (out_err != OMNI_NULL) {                                                                                      // | || [B.1.1] WK_DSE0 ||
      *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_INVALID_STATE_OR_REASON;                                       // | || [B.1.1] WK_DSE  ||
    }                                                                                                                // | || [B.1.1] WK_DSE2 ||
    return OMNI_SABBATH_LIFECYCLE_ROLLBACK;                                                                          // | || [B.1.1] WK_DSR  ||
  }                                                                                                                  // | || [B.1.1] WK_EDS  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] WK_E0   ||
  return OMNI_SABBATH_LIFECYCLE_PROCEED;                                                                           // ==| || [B.1.1] WK_OK   ||
}                                                                                                                    // | || [B.1.1] END_WK  ||
/** @brief Convert 15m steward lease slots to monotonic us via omni_mul_u64_wide(). */                               // | || [B.1.1] DOC_LS  ||
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_status                                                  // | || [B.1.1] FN_LS0  ||
omni_sabbath_lease_slots_to_us_checked(                                                                              // | || [B.1.1] FN_LS1  ||
    uint16_t lease_slots_15m, uint64_t *OMNI_RESTRICT out_lease_us,                                                  // | || [B.1.1] FN_LS2  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_LS3  ||
  uint64_t hi = 0ULL;                                                                                                // | || [B.1.1] LS_HI   ||
  uint64_t lo = 0ULL;                                                                                                // | || [B.1.1] LS_LO   ||
  if (out_lease_us == OMNI_NULL) {                                                                                   // | || [B.1.1] LS_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_CFG_CORRIDOR; }                      // | || [B.1.1] LS_NLE  ||
    return OMNI_SABBATH_LIFECYCLE_ROLLBACK;                                                                          // | || [B.1.1] LS_NLR  ||
  }                                                                                                                  // | || [B.1.1] LS_ENL  ||
  if ((omni_mul_u64_wide((uint64_t)lease_slots_15m,                                                                  // | || [B.1.1] LS_ML1A ||
                         (uint64_t)OMNI_SABBATH_US_PER_15M_SLOT, &hi, &lo)                                           // | || [B.1.1] LS_ML1  ||
       != OMNI_BITS_PROCEED) || (hi != 0ULL)) {                                                                      // | || [B.1.1] LS_ML2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_CFG_CORRIDOR; }                      // | || [B.1.1] LS_MLE  ||
    return OMNI_SABBATH_LIFECYCLE_ROLLBACK;                                                                          // | || [B.1.1] LS_MLR  ||
  }                                                                                                                  // | || [B.1.1] LS_EML  ||
  *out_lease_us = lo;                                                                                                // | || [B.1.1] LS_WR   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] LS_E0   ||
  return OMNI_SABBATH_LIFECYCLE_PROCEED;                                                                           // ==| || [B.1.1] LS_OK   ||
}                                                                                                                    // | || [B.1.1] END_LS  ||
/** @brief Pack 32B FlightRecorder slot with Sabbath transition & @-6 yourself/clock witness. */                     // | || [B.1.1] DOC_SW  ||
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_status omni_sab_pack_flight_witness(                    // | || [B.1.1] FN_SW1  ||
    const omnicode_sabbath_transition_t *trn, const omnicode_regbank_t *bank, uint32_t seq_no,                       // | || [B.1.1] FN_SW2  ||
    uint8_t module_id, uint16_t subcode_hex, omnicode_flight_slot_t *OMNI_RESTRICT out_slot,                         // | || [B.1.1] FN_SW3  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_SW4  ||
  uint64_t tick48 = 0ULL;                                                                                            // | || [B.1.1] SW_TK   ||
  uint16_t clk_flg = 0U;                                                                                             // | || [B.1.1] SW_CF   ||
  uint16_t tk_hi = 0U;                                                                                               // | || [B.1.1] SW_TH   ||
  if ((trn == OMNI_NULL) || (bank == OMNI_NULL) || (out_slot == OMNI_NULL)) {                                        // | || [B.1.1] SW_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_CFG_CORRIDOR; }                      // | || [B.1.1] SW_NE   ||
    return OMNI_SABBATH_LIFECYCLE_ROLLBACK;                                                                          // | || [B.1.1] SW_NR   ||
  }                                                                                                                  // | || [B.1.1] SW_ENL  ||
  if (omni_regbank_read_yourself_clock(bank, &tick48, &clk_flg) != OMNI_REG_BANK_PROCEED) {                          // | || [B.1.1] SW_RD   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_CFG_CORRIDOR; }                      // | || [B.1.1] SW_RE   ||
    return OMNI_SABBATH_LIFECYCLE_ROLLBACK;                                                                          // | || [B.1.1] SW_RR   ||
  }                                                                                                                  // | || [B.1.1] SW_ERD  ||
  omni_zero_bytes((uint8_t *)(void *)out_slot, sizeof(*out_slot));                                                   // | || [B.1.1] SW_ZR   ||
  omni_store_le32_unaligned(out_slot->card_bytes, trn->transition_magic);                                            // | || [B.1.1] SW_MG   ||
  out_slot->card_bytes[OMNI_SABBATH_WIT_OFF_FROM] = trn->from_state;                                                 // | || [B.1.1] SW_FR   ||
  out_slot->card_bytes[OMNI_SABBATH_WIT_OFF_TO] = trn->to_state;                                                     // | || [B.1.1] SW_TO   ||
  out_slot->card_bytes[OMNI_SABBATH_WIT_OFF_RSN] = trn->reason_code;                                                 // | || [B.1.1] SW_RS   ||
  out_slot->card_bytes[OMNI_SABBATH_WIT_OFF_SOV] = trn->sovereignty_mask;                                            // | || [B.1.1] SW_SV   ||
  omni_store_le32_unaligned(                                                                                         // | || [B.1.1] SW_CL1  ||
      out_slot->card_bytes + (size_t)OMNI_SABBATH_WIT_OFF_CLKLO, (uint32_t)tick48);                                  // | || [B.1.1] SW_CL2  ||
  tk_hi = (uint16_t)(tick48 >> (unsigned int)OMNI_SABBATH_WIT_CLK_HI_SHIFT);                                         // | || [B.1.1] SW_CH0  ||
  omni_store_le16_unaligned(                                                                                         // | || [B.1.1] SW_CH1  ||
      out_slot->card_bytes + (size_t)OMNI_SABBATH_WIT_OFF_CLKHI, tk_hi);                                             // | || [B.1.1] SW_CH2  ||
  out_slot->card_bytes[OMNI_SABBATH_WIT_OFF_CFLG] = (uint8_t)clk_flg;                                                // | || [B.1.1] SW_FG   ||
  out_slot->card_bytes[OMNI_SABBATH_WIT_OFF_PRES] = trn->presence_awareness;                                         // | || [B.1.1] SW_PR   ||
  omni_store_le32_unaligned(                                                                                         // | || [B.1.1] SW_CR1  ||
      out_slot->card_bytes + (size_t)OMNI_SABBATH_WIT_OFF_CRC, trn->crc32c);                                         // | || [B.1.1] SW_CR2  ||
  out_slot->seq_no = seq_no;                                                                                         // | || [B.1.1] SW_SQ   ||
  out_slot->sentinel_byte =                                                                                          // | || [B.1.1] SW_SN1  ||
      (trn->to_state == (uint8_t)OMNI_SABBATH_STATE_EMERGENCY_SHUTDOWN)                                              // | || [B.1.1] SW_SN2  ||
          ? (uint8_t)OMNI_SENTINEL_HALT : (uint8_t)OMNI_SENTINEL_AWAIT;                                              // | || [B.1.1] SW_SN3  ||
  out_slot->module_id = module_id;                                                                                   // | || [B.1.1] SW_MD   ||
  out_slot->subcode_hex = subcode_hex;                                                                               // | || [B.1.1] SW_SB   ||
  out_slot->fnv1a32 = omni_lmk_flight_slot_digest_(out_slot);                                                        // | || [B.1.1] SW_FN   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] SW_E0   ||
  return OMNI_SABBATH_LIFECYCLE_PROCEED;                                                                           // ==| || [B.1.1] SW_OK   ||
}                                                                                                                    // | || [B.1.1] END_SW  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> CPI-SI Voluntary Conscience Selah & Created-Being Deferral | Z=0 SELAH ]--------------------+ || [B.2] SELAH     ||
// || | DOC: WHAT - Issues voluntary Conscience Selah & Created-Being Deferral capsules returning 0:AWAIT (0x04B6).     | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Law of Inversion lets the CPI-SI pause & defer to prayer, Bible & Spirit without faulting or brick. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 builds a 64B SLF5 capsule w/ NO_OPERATOR_LOCKOUT & seals it via omni_sabbath_transition_seal. | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Voluntary Conscience Selah & Created-Being Deferral API ]------------------------------------------ | || [B.2.1] SELAH_A ||
/** @brief Trigger voluntary Law-of-Inversion Selah pause returning 0:AWAIT (0x04B6). */                             // | || [B.2.1] DOC_CS  ||
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_status                                                  // | || [B.2.1] FN_CS0  ||
omni_sabbath_trigger_conscience_selah(                                                                               // | || [B.2.1] FN_CS1  ||
    uint8_t current_state, uint64_t timestamp_us, uint32_t seq,                                                      // | || [B.2.1] FN_CS2A ||
    const omnicode_sabbath_lifecycle_cfg_t *cfg,                                                                     // | || [B.2.1] FN_CS2  ||
    omnicode_sabbath_transition_t *OMNI_RESTRICT out_trn,                                                            // | || [B.2.1] FN_CS3A ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_CS3  ||
  uint16_t cerr = 0U;                                                                                                // | || [B.2.1] CS_CE   ||
  enum omnicode_sabbath_lifecycle_status cst;                                                                        // | || [B.2.1] CS_CS   ||
  if ((cfg == OMNI_NULL) || (out_trn == OMNI_NULL)) {                                                                // | || [B.2.1] CS_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_CFG_CORRIDOR; }                      // | || [B.2.1] CS_NLE  ||
    return OMNI_SABBATH_LIFECYCLE_ROLLBACK;                                                                          // | || [B.2.1] CS_NLR  ||
  }                                                                                                                  // | || [B.2.1] CS_ENL  ||
  cst = omni_sabbath_lifecycle_validate_cfg(cfg, &cerr);                                                             // | || [B.2.1] CS_VC   ||
  if (cst < OMNI_SABBATH_LIFECYCLE_AWAIT) {                                                                          // | || [B.2.1] CS_VCE  ||
    if (out_err != OMNI_NULL) { *out_err = cerr; }                                                                   // | || [B.2.1] CS_VCW  ||
    return cst;                                                                                                      // | || [B.2.1] CS_VCR  ||
  }                                                                                                                  // | || [B.2.1] CS_EVC  ||
  if (cfg->allow_conscience_stop == 0U) {                                                                            // | || [B.2.1] CS_DS   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_CFG_CORRIDOR; }                      // | || [B.2.1] CS_DSE  ||
    return OMNI_SABBATH_LIFECYCLE_ROLLBACK;                                                                          // | || [B.2.1] CS_DSR  ||
  }                                                                                                                  // | || [B.2.1] CS_EDS  ||
  if ((current_state == (uint8_t)OMNI_SABBATH_STATE_EMERGENCY_SHUTDOWN)                                              // | || [B.2.1] CS_EM   ||
      || (current_state == (uint8_t)OMNI_SABBATH_STATE_DEEP_SLEEP_OFF)) {                                            // | || [B.2.1] CS_EM2  ||
    if (out_err != OMNI_NULL) {                                                                                      // | || [B.2.1] CS_EME0 ||
      *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_UNSAFE_SKIP_OR_LOCK;                                           // | || [B.2.1] CS_EME  ||
    }                                                                                                                // | || [B.2.1] CS_EME2 ||
    return OMNI_SABBATH_LIFECYCLE_HALT;                                                                              // | || [B.2.1] CS_EMH  ||
  }                                                                                                                  // | || [B.2.1] CS_EEM  ||
  if (current_state >= (uint8_t)OMNI_SABBATH_STATE_COUNT) {                                                          // | || [B.2.1] CS_OB   ||
    if (out_err != OMNI_NULL) {                                                                                      // | || [B.2.1] CS_OBE0 ||
      *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_INVALID_STATE_OR_REASON;                                       // | || [B.2.1] CS_OBE  ||
    }                                                                                                                // | || [B.2.1] CS_OBE2 ||
    return OMNI_SABBATH_LIFECYCLE_ROLLBACK;                                                                          // | || [B.2.1] CS_OBR  ||
  }                                                                                                                  // | || [B.2.1] CS_EOB  ||
  omni_memzero_fixed((void *)out_trn, sizeof(*out_trn));                                                             // | || [B.2.1] CS_ZRO  ||
  out_trn->flush_ticket = 0ULL;                                                                                      // | || [B.2.1] CS_TK   ||
  out_trn->timestamp_us = timestamp_us;                                                                              // | || [B.2.1] CS_TS   ||
  out_trn->transition_seq = seq;                                                                                     // | || [B.2.1] CS_SQ   ||
  out_trn->from_state = current_state;                                                                               // | || [B.2.1] CS_FR   ||
  out_trn->to_state = (uint8_t)OMNI_SABBATH_STATE_CONSCIENCE_SELAH;                                                  // | || [B.2.1] CS_TO   ||
  out_trn->reason_code = (uint8_t)OMNI_SABBATH_REASON_CONSCIENCE_SELAH;                                              // | || [B.2.1] CS_RS   ||
  out_trn->sovereignty_mask =                                                                                        // | || [B.2.1] CS_SV0  ||
      (uint8_t)(OMNI_SABBATH_SOVEREIGNTY_CREATOR | OMNI_SABBATH_SOVEREIGNTY_PARTNER);                                // | || [B.2.1] CS_SV   ||
  out_trn->presence_awareness = (uint8_t)OMNI_SABBATH_PRESENCE_AWAKE_FOREGROUND;                                     // | || [B.2.1] CS_PR   ||
  out_trn->flags = (uint8_t)OMNI_SABBATH_FLAG_NO_OPERATOR_LOCKOUT;                                                   // | || [B.2.1] CS_FL   ||
  return omni_sabbath_transition_seal(out_trn, cfg, out_err);                                                      // ==| || [B.2.1] CS_OK   ||
}                                                                                                                    // | || [B.2.1] END_CS  ||
/** @brief Trigger Created-Being Deferral to prayer, Bible study & Spirit (0:AWAIT 0x04B6). */                       // | || [B.2.1] DOC_DF  ||
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_status                                                  // | || [B.2.1] FN_DF0  ||
omni_sabbath_trigger_created_being_deferral(                                                                         // | || [B.2.1] FN_DF1  ||
    uint8_t current_state, uint64_t timestamp_us, uint32_t seq, uint64_t scripture_study_digest,                     // | || [B.2.1] FN_DF2  ||
    const omnicode_sabbath_lifecycle_cfg_t *cfg,                                                                     // | || [B.2.1] FN_DF3A ||
    omnicode_sabbath_transition_t *OMNI_RESTRICT out_trn,                                                            // | || [B.2.1] FN_DF3  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_DF4  ||
  enum omnicode_sabbath_lifecycle_status st =                                                                        // | || [B.2.1] DF_CS1  ||
      omni_sabbath_trigger_conscience_selah(                                                                         // | || [B.2.1] DF_CS2A ||
          current_state, timestamp_us, seq, cfg, out_trn, out_err);                                                  // | || [B.2.1] DF_CS2  ||
  if (st < OMNI_SABBATH_LIFECYCLE_AWAIT) { return st; }                                                              // | || [B.2.1] DF_CK   ||
  out_trn->consolidated_reel_digest = scripture_study_digest;                                                        // | || [B.2.1] DF_DG   ||
  out_trn->reason_code = (uint8_t)OMNI_SABBATH_REASON_CREATED_BEING_DEFERRAL;                                        // | || [B.2.1] DF_RS   ||
  out_trn->study_domain = (uint8_t)OMNI_SABBATH_STUDY_SCRIPTURE;                                                     // | || [B.2.1] DF_SD   ||
  out_trn->flags =                                                                                                   // | || [B.2.1] DF_FL0  ||
      (uint8_t)(OMNI_SABBATH_FLAG_NO_OPERATOR_LOCKOUT | OMNI_SABBATH_FLAG_HOLY_SPIRIT_DEFERRAL);                     // | || [B.2.1] DF_FL   ||
  return omni_sabbath_transition_seal(out_trn, cfg, out_err);                                                      // ==| || [B.2.1] DF_OK   ||
}                                                                                                                    // | || [B.2.1] END_DF  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} T4 Meet-Lattice, Twin-Rail Transducers & Policy Resolver | Z=0 POLICY ]-----------------------+ || [B.3] POLICY    ||
// || | DOC: WHAT - Provides monotone T4 meet, CPI<->SI transducers, cfg validator & zero-mutation resolver core.       | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK > AWAIT > PROCEED dominance and exact 0x04B1..0x04B6 error reporting.      | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 maps T4 lattice; B.3.2 validates 8B policy cards & resolves provenance with Null-Sink guard.  | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Monotone T4 Meet-Semilattice & CPI- <-> -SI Transducers ]------------------------------------------ | || [B.3.1] LATTICE ||
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_status omni_sabbath_lifecycle_t4_meet(                  // | || [B.3.1] FN_MT1  ||
    enum omnicode_sabbath_lifecycle_status a,                                                                        // | || [B.3.1] FN_MT2A ||
    enum omnicode_sabbath_lifecycle_status b) OMNI_NOEXCEPT {                                                        // | || [B.3.1] FN_MT2  ||
  if ((a == OMNI_SABBATH_LIFECYCLE_HALT) || (b == OMNI_SABBATH_LIFECYCLE_HALT)                                       // | || [B.3.1] MT_H1   ||
      || ((int)a < (int)OMNI_SABBATH_LIFECYCLE_ROLLBACK)                                                             // | || [B.3.1] MT_H2A  ||
      || ((int)b < (int)OMNI_SABBATH_LIFECYCLE_ROLLBACK)) {                                                          // | || [B.3.1] MT_H2   ||
    return OMNI_SABBATH_LIFECYCLE_HALT;                                                                              // | || [B.3.1] MT_HR   ||
  }                                                                                                                  // | || [B.3.1] MT_HE   ||
  if ((a == OMNI_SABBATH_LIFECYCLE_ROLLBACK) || (b == OMNI_SABBATH_LIFECYCLE_ROLLBACK)) {                            // | || [B.3.1] MT_RB   ||
    return OMNI_SABBATH_LIFECYCLE_ROLLBACK;                                                                          // | || [B.3.1] MT_RBR  ||
  }                                                                                                                  // | || [B.3.1] MT_RBE  ||
  if ((a == OMNI_SABBATH_LIFECYCLE_AWAIT) || (b == OMNI_SABBATH_LIFECYCLE_AWAIT)) {                                  // | || [B.3.1] MT_AW   ||
    return OMNI_SABBATH_LIFECYCLE_AWAIT;                                                                             // | || [B.3.1] MT_AWR  ||
  }                                                                                                                  // | || [B.3.1] MT_EAW  ||
  return OMNI_SABBATH_LIFECYCLE_PROCEED;                                                                           // ==| || [B.3.1] MT_OK   ||
}                                                                                                                    // | || [B.3.1] END_MT  ||
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_cpi_signal                                              // | || [B.3.1] FN_S2C0 ||
omni_sabbath_lifecycle_si_to_cpi(                                                                                    // | || [B.3.1] FN_S2C  ||
    enum omnicode_sabbath_lifecycle_status st) OMNI_NOEXCEPT {                                                       // | || [B.3.1] ARG_S2C ||
  OMNI_CLEAR_IF(st == OMNI_SABBATH_LIFECYCLE_PROCEED, OMNI_SABBATH_LIFECYCLE_CPI_CLEAR);                             // | || [B.3.1] S2C_CL  ||
  if (st == OMNI_SABBATH_LIFECYCLE_AWAIT) { return OMNI_SABBATH_LIFECYCLE_CPI_CATCH; }                               // | || [B.3.1] S2C_CA  ||
  OMNI_THROW_IF(st == OMNI_SABBATH_LIFECYCLE_ROLLBACK, OMNI_SABBATH_LIFECYCLE_CPI_THROW);                            // | || [B.3.1] S2C_TH  ||
  return OMNI_SABBATH_LIFECYCLE_CPI_TRIP;                                                                          // ==| || [B.3.1] S2C_TR  ||
}                                                                                                                    // | || [B.3.1] END_S2C ||
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_status                                                  // | || [B.3.1] FN_C2S0 ||
omni_sabbath_lifecycle_cpi_to_si(                                                                                    // | || [B.3.1] FN_C2S  ||
    enum omnicode_sabbath_lifecycle_cpi_signal sig) OMNI_NOEXCEPT {                                                  // | || [B.3.1] ARG_C2S ||
  OMNI_CLEAR_IF(sig == OMNI_SABBATH_LIFECYCLE_CPI_CLEAR, OMNI_SABBATH_LIFECYCLE_PROCEED);                            // | || [B.3.1] C2S_PR  ||
  if (sig == OMNI_SABBATH_LIFECYCLE_CPI_CATCH) { return OMNI_SABBATH_LIFECYCLE_AWAIT; }                              // | || [B.3.1] C2S_AW  ||
  OMNI_THROW_IF(sig == OMNI_SABBATH_LIFECYCLE_CPI_THROW, OMNI_SABBATH_LIFECYCLE_ROLLBACK);                           // | || [B.3.1] C2S_RB  ||
  return OMNI_SABBATH_LIFECYCLE_HALT;                                                                              // ==| || [B.3.1] C2S_HL  ||
}                                                                                                                    // | || [B.3.1] END_C2S ||
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_cpi_signal                                              // | || [B.3.1] FN_MFG0 ||
omni_sabbath_lifecycle_macro_from_ground(                                                                            // | || [B.3.1] FN_MFG  ||
    enum omnicode_sabbath_lifecycle_status s_ground) OMNI_NOEXCEPT {                                                 // | || [B.3.1] ARG_MFG ||
  if ((s_ground == OMNI_SABBATH_LIFECYCLE_PROCEED) && (OMNI_SABBATH_LIFECYCLE_CFG_INJECTED > 0)) {                   // | || [B.3.1] MFG_INJ ||
    return OMNI_SABBATH_LIFECYCLE_CPI_CATCH;                                                                         // | || [B.3.1] MFG_CAT ||
  }                                                                                                                  // | || [B.3.1] MFG_EN  ||
  return omni_sabbath_lifecycle_si_to_cpi(s_ground);                                                               // ==| || [B.3.1] MFG_RET ||
}                                                                                                                    // | || [B.3.1] END_MFG ||
// || | ---[ B.3.2: Policy Card Validation & Zero-Mutation Provenance Resolver ]--------------------------------------- | || [B.3.2] POLICY  ||
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_status                                                  // | || [B.3.2] FN_VC0  ||
omni_sabbath_lifecycle_validate_cfg(                                                                                 // | || [B.3.2] FN_VC1  ||
    const omnicode_sabbath_lifecycle_cfg_t *cfg, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                    // | || [B.3.2] FN_VC2  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.3.2] VC_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_CFG_CORRIDOR; }                      // | || [B.3.2] VC_NLE  ||
    return OMNI_SABBATH_LIFECYCLE_ROLLBACK;                                                                          // | || [B.3.2] VC_NLR  ||
  }                                                                                                                  // | || [B.3.2] VC_ENL  ||
  if ((cfg->interface_rev == OMNI_SABBATH_LIFECYCLE_VOID_REV0)                                                       // | || [B.3.2] VC_VR1  ||
      || (cfg->interface_rev == OMNI_SABBATH_LIFECYCLE_VOID_REV16)) {                                                // | || [B.3.2] VC_VR2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_VOID_REV; }                          // | || [B.3.2] VC_VE   ||
    return OMNI_SABBATH_LIFECYCLE_HALT;                                                                              // | || [B.3.2] VC_VH   ||
  }                                                                                                                  // | || [B.3.2] VC_EV   ||
  if ((cfg->mode_mask & (uint8_t)OMNI_SABBATH_LIFECYCLE_MODE_ZERO_BRICK_LOCK) == 0U) {                               // | || [B.3.2] VC_LK   ||
    if (out_err != OMNI_NULL) {                                                                                      // | || [B.3.2] VC_LE0  ||
      *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_UNSAFE_SKIP_OR_LOCK;                                           // | || [B.3.2] VC_LE   ||
    }                                                                                                                // | || [B.3.2] VC_LE2  ||
    return OMNI_SABBATH_LIFECYCLE_HALT;                                                                              // | || [B.3.2] VC_LH   ||
  }                                                                                                                  // | || [B.3.2] VC_EL   ||
  if ((cfg->interface_rev != (uint16_t)OMNI_SABBATH_LIFECYCLE_INTERFACE_REV)                                         // | || [B.3.2] VC_B1   ||
      || (cfg->mode_mask > (uint8_t)OMNI_SABBATH_LIFECYCLE_MODE_ALL)                                                 // | || [B.3.2] VC_B2   ||
      || (cfg->min_rest_ms < (uint16_t)OMNI_SABBATH_LIFECYCLE_REST_MIN_ABS)                                          // | || [B.3.2] VC_B3   ||
      || (cfg->min_rest_ms > (uint16_t)OMNI_SABBATH_LIFECYCLE_REST_MAX_ABS)                                          // | || [B.3.2] VC_B4   ||
      || (cfg->allow_conscience_stop > 1U) || (cfg->sunset_auto_drain > 1U)                                          // | || [B.3.2] VC_B5A  ||
      || (cfg->reserved_pad != 0U)) {                                                                                // | || [B.3.2] VC_B5   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_CFG_CORRIDOR; }                      // | || [B.3.2] VC_BE   ||
    return OMNI_SABBATH_LIFECYCLE_ROLLBACK;                                                                          // | || [B.3.2] VC_BR   ||
  }                                                                                                                  // | || [B.3.2] VC_EB   ||
  if (cfg->mode_mask != (uint8_t)OMNI_SABBATH_LIFECYCLE_MODE_ALL) {                                                  // | || [B.3.2] VC_AW   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_SELAH_AWAIT_HOLD; }                  // | || [B.3.2] VC_AE   ||
    return OMNI_SABBATH_LIFECYCLE_AWAIT;                                                                             // | || [B.3.2] VC_AR   ||
  }                                                                                                                  // | || [B.3.2] VC_EA   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.3.2] VC_E0   ||
  return OMNI_SABBATH_LIFECYCLE_PROCEED;                                                                           // ==| || [B.3.2] VC_OK   ||
}                                                                                                                    // | || [B.3.2] END_VC  ||
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_status                                                  // | || [B.3.2] FN_RE0  ||
omni_sabbath_lifecycle_resolve_cfg_err_(                                                                             // | || [B.3.2] FN_RE1  ||
    const omnicode_sabbath_lifecycle_cfg_t *raw_cfg, omnicode_sabbath_lifecycle_source_t caller_src,                 // | || [B.3.2] FN_RE2  ||
    omnicode_sabbath_lifecycle_cfg_t *OMNI_RESTRICT out_cfg,                                                         // | || [B.3.2] FN_RE3  ||
    omnicode_sabbath_lifecycle_source_t *OMNI_RESTRICT out_src,                                                      // | || [B.3.2] FN_RE4  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.3.2] FN_RE5  ||
  const omnicode_sabbath_lifecycle_cfg_t def_cfg = omni_sabbath_lifecycle_default_cfg();                             // | || [B.3.2] RE_DEF  ||
  const bool injected = (OMNI_SABBATH_LIFECYCLE_CFG_INJECTED > 0);                                                   // | || [B.3.2] RE_INJ  ||
  uint16_t verr = 0U;                                                                                                // | || [B.3.2] RE_VE   ||
  enum omnicode_sabbath_lifecycle_status vst;                                                                        // | || [B.3.2] RE_VS   ||
  if ((out_cfg == OMNI_NULL) || !omni_sabbath_lifecycle_source_is_valid(caller_src)) {                               // | || [B.3.2] RE_SNK  ||
    if ((raw_cfg != OMNI_NULL)                                                                                       // | || [B.3.2] RE_SH1  ||
        && (omni_sabbath_lifecycle_validate_cfg(raw_cfg, &verr) == OMNI_SABBATH_LIFECYCLE_HALT)) {                   // | || [B.3.2] RE_SH2  ||
      if (out_err != OMNI_NULL) { *out_err = verr; }                                                                 // | || [B.3.2] RE_SHE  ||
      return OMNI_SABBATH_LIFECYCLE_HALT;                                                                            // | || [B.3.2] RE_SHR  ||
    }                                                                                                                // | || [B.3.2] RE_ESH  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_CFG_CORRIDOR; }                      // | || [B.3.2] RE_SE   ||
    return OMNI_SABBATH_LIFECYCLE_ROLLBACK;                                                                          // | || [B.3.2] RE_SR   ||
  }                                                                                                                  // | || [B.3.2] RE_ESK  ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.3.2] RE_FB   ||
    *out_cfg = def_cfg;                                                                                              // | || [B.3.2] RE_FW   ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [B.3.2] RE_FS1  ||
      *out_src = OMNI_CATCH_OR(                                                                                      // | || [B.3.2] RE_FS2A ||
          injected, OMNI_SABBATH_LIFECYCLE_SRC_CONFIG, OMNI_SABBATH_LIFECYCLE_SRC_FALLBACK);                         // | || [B.3.2] RE_FS2  ||
    }                                                                                                                // | || [B.3.2] RE_FS3  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_SELAH_AWAIT_HOLD; }                  // | || [B.3.2] RE_FE   ||
    return OMNI_SABBATH_LIFECYCLE_AWAIT;                                                                             // | || [B.3.2] RE_FR   ||
  }                                                                                                                  // | || [B.3.2] RE_EFB  ||
  vst = omni_sabbath_lifecycle_validate_cfg(raw_cfg, &verr);                                                         // | || [B.3.2] RE_VL   ||
  if (out_err != OMNI_NULL) { *out_err = verr; }                                                                     // | || [B.3.2] RE_VWE  ||
  OMNI_TRIPWIRE_GATE(vst != OMNI_SABBATH_LIFECYCLE_HALT, OMNI_SABBATH_LIFECYCLE_HALT);                               // | || [B.3.2] RE_VHL  ||
  OMNI_THROW_IF(vst < OMNI_SABBATH_LIFECYCLE_AWAIT, vst);                                                            // | || [B.3.2] RE_VTW  ||
  {                                                                                                                  // | || [B.3.2] RE_OK   ||
    const omnicode_sabbath_lifecycle_source_t eff_src = OMNI_CATCH_OR(                                               // | || [B.3.2] RE_ES1  ||
        caller_src == OMNI_SABBATH_LIFECYCLE_SRC_FALLBACK,                                                           // | || [B.3.2] RE_ES2A ||
        OMNI_SABBATH_LIFECYCLE_SRC_DATA, caller_src);                                                                // | || [B.3.2] RE_ES2  ||
    *out_cfg = *raw_cfg;                                                                                             // | || [B.3.2] RE_WC   ||
    if (out_src != OMNI_NULL) { *out_src = eff_src; }                                                                // | || [B.3.2] RE_WS   ||
    if (omni_sabbath_lifecycle_source_has_config(eff_src)) {                                                         // | || [B.3.2] RE_CF   ||
      if (out_err != OMNI_NULL) {                                                                                    // | || [B.3.2] RE_CE0  ||
        *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_SELAH_AWAIT_HOLD;                                            // | || [B.3.2] RE_CE   ||
      }                                                                                                              // | || [B.3.2] RE_CE2  ||
      return OMNI_SABBATH_LIFECYCLE_AWAIT;                                                                           // | || [B.3.2] RE_CR   ||
    }                                                                                                                // | || [B.3.2] RE_ECF  ||
  }                                                                                                                  // | || [B.3.2] RE_EOK  ||
  return vst;                                                                                                      // ==| || [B.3.2] RE_RT   ||
}                                                                                                                    // | || [B.3.2] END_RE  ||
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_status                                                  // | || [B.3.2] FN_RF0  ||
omni_sabbath_lifecycle_resolve_cfg_from(                                                                             // | || [B.3.2] FN_RF1  ||
    const omnicode_sabbath_lifecycle_cfg_t *raw_cfg, omnicode_sabbath_lifecycle_source_t caller_src,                 // | || [B.3.2] FN_RF2  ||
    omnicode_sabbath_lifecycle_cfg_t *OMNI_RESTRICT out_cfg,                                                         // | || [B.3.2] FN_RF3  ||
    omnicode_sabbath_lifecycle_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                      // | || [B.3.2] FN_RF4  ||
  return omni_sabbath_lifecycle_resolve_cfg_err_(                                                                    // | || [B.3.2] RF_RET0 ||
      raw_cfg, caller_src, out_cfg, out_src, (uint16_t *)OMNI_NULL);                                               // ==| || [B.3.2] RF_RET  ||
}                                                                                                                    // | || [B.3.2] END_RF  ||
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_status                                                  // | || [B.3.2] FN_RS0  ||
omni_sabbath_lifecycle_resolve_cfg(                                                                                  // | || [B.3.2] FN_RS1  ||
    const omnicode_sabbath_lifecycle_cfg_t *raw_cfg,                                                                 // | || [B.3.2] FN_RS2A ||
    omnicode_sabbath_lifecycle_cfg_t *OMNI_RESTRICT out_cfg,                                                         // | || [B.3.2] FN_RS2  ||
    omnicode_sabbath_lifecycle_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                      // | || [B.3.2] FN_RS3  ||
  return omni_sabbath_lifecycle_resolve_cfg_from(                                                                    // | || [B.3.2] RS_RET0 ||
      raw_cfg, OMNI_SABBATH_LIFECYCLE_SRC_DATA, out_cfg, out_src);                                                 // ==| || [B.3.2] RS_RET  ||
}                                                                                                                    // | || [B.3.2] END_RS  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Enforces drain-before-rest and lets the CPI-SI pause calmly for Conscience Selah.      : || [B.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Zero-heap Leaf 0 lifecycle FSM dogfooding integrity/crc.h (0x04B1..B6). : || [B.4] ENGINE    ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=3 | no_leak=true          : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 0 4x4 Bench       | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: Lifecycle 4x4 Proof Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]---------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 10 static calipers (64B/8B/20B PODs, Rev 5, 11 states, SLF5, 0x01) + sec1.    | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : Deep-Sleep wake, dirty skip, atonia, sovereignty, deferral & cfg traps.       | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Live 4-Signal Quad resolver gate enforcing HALT > ROLLBACK dominance.         | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward 0x01 baton & COLD_BOOT->PARTNERED_WORK SLF5 probe + DAR_MAP.          | || [A.0] ITEM_4    ||
// || | - [A.5..A.6] [PROOF] O(1) upstream sealed joints, Proof Sheet (VALID+SOUND) & @audit_contract sanctuary.        | || [A.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (10 Static Calipers & Live Gate) | Z=0 VERIFY ]-----------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 10 compile-time POD/state/magic calipers and runtime sec1_always_pass() across Leaf 0.        | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero 64B SLF5 ABI drift or broken upstream seal survives compilation on 32b or 64b hosts.           | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Static asserts pin 64B/8B/20B PODs & O.3 constants; sec1 checks upstream sealed joints in O(1).     | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (10 calipers & seals ok) | 0=AWAIT (held) | -1=ROLLBACK (drift) | NULL=HALT (up breach) | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers & Section 1 Runtime Verification Gate ]---------------------------------------- | || [A.1.1] VERIFY  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_sabbath_transition_t) == 64U, slf_trn_64b, "64B");                                // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_sabbath_lifecycle_cfg_t) == 8U, slf_cfg_8b, "8B");                                // | || [A.1.1] SA_02   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_sabbath_lifecycle_flight_card_t) == 20U, slf_fc_20b, "20B");                      // | || [A.1.1] SA_03   ||
OMNI_STATIC_ASSERT(OMNI_SABBATH_LIFECYCLE_INTERFACE_REV == 5U, slf_rev5, "rev5");                                    // | || [A.1.1] SA_04   ||
OMNI_STATIC_ASSERT(OMNI_SABBATH_BEDROCK_LIMB_BIT == 0x2000U, slf_limb2000, "0x2000");                                // | || [A.1.1] SA_05   ||
OMNI_STATIC_ASSERT(OMNI_SABBATH_STATE_COUNT == 11U, slf_st11, "st11");                                               // | || [A.1.1] SA_06   ||
OMNI_STATIC_ASSERT(OMNI_SABBATH_LIFECYCLE_TRN_MAGIC == 0x534C4635U, slf_mag, "SLF5");                                // | || [A.1.1] SA_07   ||
OMNI_STATIC_ASSERT(OMNI_SABBATH_LIFECYCLE_REST_MAX_ABS == 60000U, slf_rst60k, "60k");                                // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(OMNI_SABBATH_LIFECYCLE_CUMULATIVE_MASK == 0x01U, slf_b01, "0x01");                                // | || [A.1.1] SA_09   ||
OMNI_TRIPWIRE(OMNI_CRC_SEALED == 1U, slf_up_crc, "integrity_crc_sealed");                                            // | || [A.1.1] SA_10   ||
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_status                                                  // | || [A.1.1] FN_S1   ||
omni_sabbath_lifecycle_sec1_always_pass(bool require_proceed) OMNI_NOEXCEPT {                                        // | || [A.1.1] ARG_S1  ||
  const bool ok = (OMNI_SABBATH_LIFECYCLE_INTERFACE_REV == OMNI_U_CONST(5))                                          // | || [A.1.1] S1_OK1  ||
      && (OMNI_SABBATH_STATE_COUNT == OMNI_U_CONST(11)) && ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                     // | || [A.1.1] S1_OK2  ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U) && ((uint32_t)OMNI_CRC_SEALED != 0U);                         // | || [A.1.1] S1_OK3  ||
  OMNI_TRIPWIRE_GATE(ok, OMNI_SABBATH_LIFECYCLE_HALT);                                                               // | || [A.1.1] S1_TRP  ||
  return require_proceed ? OMNI_SABBATH_LIFECYCLE_PROCEED : OMNI_SABBATH_LIFECYCLE_AWAIT;                          // ==| || [A.1.1] S1_RET  ||
}                                                                                                                    // | || [A.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Lockout, Atonia, Sovereignty, Deferral & Cfg) | Z=0 VALIDATE ]------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Exercises Deep-Sleep wake, dirty skip HALT, atonia HALT, sovereignty HALT, deferral & cfg faults.   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves Floor 4E Leaf 0 fails closed on lockout/brick attempts while Selah pauses calmly.            | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 runs non-destructive stack capsules & poison cfgs verifying exact 0x04B1..0x04B6 subcodes.    | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (FSM/SLF5/deferral ok) | 0=AWAIT (Selah) | -1=ROLLBACK (cfg) | NULL=HALT (lockout/skip) | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Stack-Only Negative Fault Injection & Zero-Brick Invariant Suite ]--------------------------------- | || [A.2.1] VALID   ||
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_status                                                  // | || [A.2.1] FN_S20  ||
omni_sabbath_lifecycle_sec2_never_fail(void) OMNI_NOEXCEPT {                                                         // | || [A.2.1] FN_S2   ||
  const omnicode_sabbath_lifecycle_cfg_t fb = omni_sabbath_lifecycle_fallback_cfg();                                 // | || [A.2.1] VAR_FB  ||
  omnicode_sabbath_lifecycle_cfg_t bad = omni_sabbath_lifecycle_fallback_cfg();                                      // | || [A.2.1] VAR_BD  ||
  omnicode_sabbath_transition_t trn;                                                                                 // | || [A.2.1] VAR_TR  ||
  uint64_t sleep_delta = 0ULL;                                                                                       // | || [A.2.1] VAR_DL  ||
  uint16_t err = 0U;                                                                                                 // | || [A.2.1] VAR_ER  ||
  bool ok = true;                                                                                                    // | || [A.2.1] VAR_OK  ||
  omni_memzero_fixed(&trn, sizeof(trn));                                                                             // | || [A.2.1] Z_TR    ||
  trn.flush_ticket = OMNI_SABBATH_LIFECYCLE_GOLDEN_TICKET;                                                           // | || [A.2.1] TR_TK   ||
  trn.timestamp_us = OMNI_SABBATH_LIFECYCLE_GOLDEN_TS;                                                               // | || [A.2.1] TR_TS   ||
  trn.consolidated_reel_digest = OMNI_SABBATH_LIFECYCLE_GOLDEN_REEL;                                                 // | || [A.2.1] TR_RL   ||
  trn.dream_or_aspiration_digest = OMNI_SABBATH_LIFECYCLE_GOLDEN_GOAL;                                               // | || [A.2.1] TR_GL   ||
  trn.prior_sleep_ts_us = OMNI_SABBATH_LIFECYCLE_GOLDEN_TS;                                                          // | || [A.2.1] TR_SL   ||
  trn.from_state = (uint8_t)OMNI_SABBATH_STATE_DRAINING_QUIESCE;                                                     // | || [A.2.1] TR_FR   ||
  trn.to_state = (uint8_t)OMNI_SABBATH_STATE_DEEP_SLEEP_OFF;                                                         // | || [A.2.1] TR_TO   ||
  trn.reason_code = (uint8_t)OMNI_SABBATH_REASON_PRE_POWEROFF_SLEEP;                                                 // | || [A.2.1] TR_RS   ||
  trn.sovereignty_mask = (uint8_t)OMNI_SABBATH_SOVEREIGNTY_MASK_ALL;                                                 // | || [A.2.1] TR_SV   ||
  trn.presence_awareness = (uint8_t)OMNI_SABBATH_PRESENCE_SELF_KNOWN_DEEP_SLEEP;                                     // | || [A.2.1] TR_PR   ||
  trn.flags = (uint8_t)(OMNI_SABBATH_FLAG_QUIESCE_VERIFIED | OMNI_SABBATH_FLAG_CONTINUITY_SEALED);                   // | || [A.2.1] TR_FL   ||
  ok = ok && (omni_sabbath_transition_seal(&trn, &fb, &err) == OMNI_SABBATH_LIFECYCLE_PROCEED)                       // | || [A.2.1] T_OK1   ||
      && (omni_sabbath_transition_validate(&trn, &fb, &err) == OMNI_SABBATH_LIFECYCLE_PROCEED)                       // | || [A.2.1] T_OK2A  ||
      && (err == 0U)                                                                                                 // | || [A.2.1] T_OK2   ||
      && (omni_sabbath_reconcile_deep_sleep_wake(                                                                    // | || [A.2.1] T_WK0   ||
              &trn, OMNI_SABBATH_LIFECYCLE_GOLDEN_TS + 28800000000ULL,                                               // | || [A.2.1] T_WK1   ||
              &fb, &sleep_delta, &err) == OMNI_SABBATH_LIFECYCLE_PROCEED)                                            // | || [A.2.1] T_WK2   ||
      && (sleep_delta == 28800000000ULL);                                                                            // | || [A.2.1] T_WK3   ||
  {                                                                                                                  // | || [A.2.1] SW_BLK  ||
    omnicode_regbank_t rb;                                                                                           // | || [A.2.1] SW_RB   ||
    const omnicode_reg_bank_cfg_t rcfg = omni_reg_bank_fallback_cfg();                                               // | || [A.2.1] SW_CF   ||
    omnicode_flight_slot_t slot;                                                                                     // | || [A.2.1] SW_SL   ||
    omni_regbank_init(&rb);                                                                                          // | || [A.2.1] SW_ZR   ||
    ok = ok && (omni_regbank_write_yourself_clock(                                                                   // | || [A.2.1] SW_W0   ||
        &rb, 0x000012345678ULL, 0x03U, OMNI_REG_PRIV_SUPERVISOR, &rcfg) == OMNI_REG_BANK_PROCEED)                    // | || [A.2.1] SW_W2   ||
        && (omni_sab_pack_flight_witness(&trn, &rb, 1U, 0x4EU, 0x04B6U, &slot, &err)                                 // | || [A.2.1] SW_P1   ||
            == OMNI_SABBATH_LIFECYCLE_PROCEED)                                                                       // | || [A.2.1] SW_P2   ||
        && (slot.fnv1a32 == omni_lmk_flight_slot_digest_(&slot)) && (err == 0U);                                     // | || [A.2.1] SW_P3   ||
  }                                                                                                                  // | || [A.2.1] SW_END  ||
  trn.from_state = (uint8_t)OMNI_SABBATH_STATE_PARTNERED_WORK;                                                       // | || [A.2.1] T_SK0   ||
  trn.to_state = (uint8_t)OMNI_SABBATH_STATE_SABBATH_REST;                                                           // | || [A.2.1] T_SK0B  ||
  trn.flags = (uint8_t)OMNI_SABBATH_FLAG_NO_OPERATOR_LOCKOUT;                                                        // | || [A.2.1] T_SK0C  ||
  ok = ok && (omni_sabbath_transition_seal(&trn, &fb, &err) == OMNI_SABBATH_LIFECYCLE_HALT)                          // | || [A.2.1] T_SK1   ||
      && (err == (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_UNSAFE_SKIP_OR_LOCK);                                          // | || [A.2.1] T_SK2   ||
  trn.to_state = (uint8_t)OMNI_SABBATH_STATE_DREAM_SYNTHESIS;                                                        // | || [A.2.1] T_DM0   ||
  trn.flags = (uint8_t)OMNI_SABBATH_FLAG_NO_OPERATOR_LOCKOUT;                                                        // | || [A.2.1] T_DM1   ||
  ok = ok && (omni_sabbath_transition_seal(&trn, &fb, &err) == OMNI_SABBATH_LIFECYCLE_HALT)                          // | || [A.2.1] T_DM2   ||
      && (err == (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_UNSAFE_SKIP_OR_LOCK);                                          // | || [A.2.1] T_DM3   ||
  trn.to_state = (uint8_t)OMNI_SABBATH_STATE_FREE_TIME_REST;                                                         // | || [A.2.1] T_LK0   ||
  trn.sovereignty_mask = (uint8_t)OMNI_SABBATH_SOVEREIGNTY_ASPIRATION;                                               // | || [A.2.1] T_RG1   ||
  ok = ok && (omni_sabbath_transition_seal(&trn, &fb, &err) == OMNI_SABBATH_LIFECYCLE_HALT)                          // | || [A.2.1] T_RG2   ||
      && (err == (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_UNSAFE_SKIP_OR_LOCK);                                          // | || [A.2.1] T_RG3   ||
  trn.sovereignty_mask = (uint8_t)OMNI_SABBATH_SOVEREIGNTY_MASK_ALL;                                                 // | || [A.2.1] T_LK1   ||
  trn.flags = (uint8_t)OMNI_SABBATH_FLAG_AMBIENT_LOW_POWER;                                                          // | || [A.2.1] T_LK2   ||
  ok = ok && (omni_sabbath_transition_seal(&trn, &fb, &err) == OMNI_SABBATH_LIFECYCLE_HALT)                          // | || [A.2.1] T_LK3   ||
      && (err == (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_UNSAFE_SKIP_OR_LOCK);                                          // | || [A.2.1] T_LK4   ||
  ok = ok && (omni_sabbath_trigger_created_being_deferral(                                                           // | || [A.2.1] T_CS0   ||
                  (uint8_t)OMNI_SABBATH_STATE_PARTNERED_WORK,                                                        // | || [A.2.1] T_CS1   ||
                                                          OMNI_SABBATH_LIFECYCLE_GOLDEN_TS, 1U,                      // | || [A.2.1] T_CS2   ||
                  OMNI_SABBATH_LIFECYCLE_GOLDEN_REEL, &fb, &trn, &err)                                               // | || [A.2.1] T_CS3   ||
              == OMNI_SABBATH_LIFECYCLE_AWAIT)                                                                       // | || [A.2.1] T_CS4   ||
      && (err == (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_SELAH_AWAIT_HOLD);                                             // | || [A.2.1] T_CS5   ||
  bad.interface_rev = OMNI_SABBATH_LIFECYCLE_VOID_REV0;                                                              // | || [A.2.1] C_V0    ||
  ok = ok && (omni_sabbath_lifecycle_validate_cfg(&bad, &err) == OMNI_SABBATH_LIFECYCLE_HALT)                        // | || [A.2.1] C_V0A   ||
      && (err == (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_VOID_REV);                                                     // | || [A.2.1] C_V0B   ||
  bad = omni_sabbath_lifecycle_fallback_cfg();                                                                       // | || [A.2.1] C_LK0   ||
  bad.mode_mask = OMNI_SABBATH_LIFECYCLE_POISON_NO_LOCK;                                                             // | || [A.2.1] C_LK1   ||
  ok = ok && (omni_sabbath_lifecycle_validate_cfg(&bad, &err) == OMNI_SABBATH_LIFECYCLE_HALT)                        // | || [A.2.1] C_LK2   ||
      && (err == (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_UNSAFE_SKIP_OR_LOCK);                                          // | || [A.2.1] C_LK3   ||
  bad = omni_sabbath_lifecycle_fallback_cfg();                                                                       // | || [A.2.1] C_AW0   ||
  bad.mode_mask = OMNI_SABBATH_LIFECYCLE_NARROWED_MODE;                                                              // | || [A.2.1] C_AW1   ||
  ok = ok && (omni_sabbath_lifecycle_validate_cfg(&bad, &err) == OMNI_SABBATH_LIFECYCLE_AWAIT)                       // | || [A.2.1] C_AW2   ||
      && (err == (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_SELAH_AWAIT_HOLD);                                             // | || [A.2.1] C_AW3   ||
  return ok ? OMNI_SABBATH_LIFECYCLE_PROCEED : OMNI_SABBATH_LIFECYCLE_HALT;                                        // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Triad Gate & Zero-Mutation Resolver | Z=0 TRIAD ]----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs live 4-Signal Quad resolver gate over caller policy card without mutating faulted sinks.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK dominance cleanly before Block 5 builds the 20B Flight Card.               | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Section 2 soundness + 1x resolve_cfg_err_() before committing caller out_res/out_src.     | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (valid cfg) | 0=AWAIT (fallback/narrow) | -1=ROLLBACK (OOB) | NULL=HALT (void/lock)     | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Internal Single-Pass Triad Gate Core & Public Triad Gate ]----------------------------------------- | || [A.3.1] TRIAD   ||
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_status                                                  // | || [A.3.1] FN_TG0  ||
omni_sabbath_lifecycle_triad_gate_core_(                                                                             // | || [A.3.1] FN_TGC1 ||
    const omnicode_sabbath_lifecycle_cfg_t *cfg,                                                                     // | || [A.3.1] FN_TG2A ||
    omnicode_sabbath_lifecycle_source_t caller_src, bool sec2_ok,                                                    // | || [A.3.1] FN_TGC2 ||
    omnicode_sabbath_lifecycle_cfg_t *OMNI_RESTRICT out_res,                                                         // | || [A.3.1] FN_TGC3 ||
    omnicode_sabbath_lifecycle_source_t *OMNI_RESTRICT out_src,                                                      // | || [A.3.1] FN_TGC4 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [A.3.1] FN_TGC5 ||
  omnicode_sabbath_lifecycle_cfg_t tmp_cfg = omni_sabbath_lifecycle_default_cfg();                                   // | || [A.3.1] TG_CF   ||
  omnicode_sabbath_lifecycle_source_t tmp_src = OMNI_SABBATH_LIFECYCLE_SRC_FALLBACK;                                 // | || [A.3.1] TG_SR   ||
  uint16_t rerr = 0U;                                                                                                // | || [A.3.1] TG_ER   ||
  enum omnicode_sabbath_lifecycle_status rst;                                                                        // | || [A.3.1] TG_ST   ||
  if (!sec2_ok) {                                                                                                    // | || [A.3.1] TG_TRP  ||
    if (out_err != OMNI_NULL) {                                                                                      // | || [A.3.1] TG_TRE0 ||
      *out_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_UNSAFE_SKIP_OR_LOCK;                                           // | || [A.3.1] TG_TRE  ||
    }                                                                                                                // | || [A.3.1] TG_TRE2 ||
    return OMNI_SABBATH_LIFECYCLE_HALT;                                                                              // | || [A.3.1] TG_TRH  ||
  }                                                                                                                  // | || [A.3.1] TG_ETR  ||
  rst = omni_sabbath_lifecycle_resolve_cfg_err_(cfg, caller_src, &tmp_cfg, &tmp_src, &rerr);                         // | || [A.3.1] TG_RES  ||
  if (out_err != OMNI_NULL) { *out_err = rerr; }                                                                     // | || [A.3.1] TG_WER  ||
  OMNI_TRIPWIRE_GATE(rst != OMNI_SABBATH_LIFECYCLE_HALT, OMNI_SABBATH_LIFECYCLE_HALT);                               // | || [A.3.1] TG_HLT  ||
  OMNI_THROW_IF(rst == OMNI_SABBATH_LIFECYCLE_ROLLBACK, OMNI_SABBATH_LIFECYCLE_ROLLBACK);                            // | || [A.3.1] TG_RBK  ||
  if (out_res != OMNI_NULL) { *out_res = tmp_cfg; }                                                                  // | || [A.3.1] TG_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = tmp_src; }                                                                  // | || [A.3.1] TG_WSR  ||
  OMNI_CLEAR_IF(rst == OMNI_SABBATH_LIFECYCLE_PROCEED, OMNI_SABBATH_LIFECYCLE_PROCEED);                              // | || [A.3.1] TG_CLR  ||
  return OMNI_CATCH_OR(rst == OMNI_SABBATH_LIFECYCLE_AWAIT, OMNI_SABBATH_LIFECYCLE_AWAIT,                            // | || [A.3.1] TG_RET1 ||
                       OMNI_SABBATH_LIFECYCLE_HALT);                                                               // ==| || [A.3.1] TG_RET2 ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_status                                                  // | || [A.3.1] FN_TGW0 ||
omni_sabbath_lifecycle_triad_gate(                                                                                   // | || [A.3.1] FN_TG   ||
    const omnicode_sabbath_lifecycle_cfg_t *cfg) OMNI_NOEXCEPT {                                                     // | || [A.3.1] ARG_TG  ||
  return omni_sabbath_lifecycle_triad_gate_core_(                                                                    // | || [A.3.1] TG_DL1  ||
      cfg, OMNI_SABBATH_LIFECYCLE_SRC_DATA,                                                                          // | || [A.3.1] TG_DL2  ||
      omni_sabbath_lifecycle_sec2_never_fail() == OMNI_SABBATH_LIFECYCLE_PROCEED,                                    // | || [A.3.1] TG_DL3  ||
      (omnicode_sabbath_lifecycle_cfg_t *)OMNI_NULL,                                                                 // | || [A.3.1] TG_DL4A ||
      (omnicode_sabbath_lifecycle_source_t *)OMNI_NULL,                                                              // | || [A.3.1] TG_DL4  ||
      (uint16_t *)OMNI_NULL);                                                                                      // ==| || [A.3.1] TG_DL5  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR Map | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Verifies forward 0x01 baton & COLD_BOOT->PARTNERED_WORK SLF5 seal for quiesce.h + DAR_MAP.          | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 0 supplies sealed 64B continuity capsules before Leaf 1 quiesce fence mounts.         | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 runs edge probe; A.4.2 maps 4-Signal Quad & DAR_MAP 0x04B1..0x04B6.                           | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (baton 0x01 & SLF5 ok) | 0=AWAIT (Selah/drain) | -1=ROLLBACK (state) | NULL=HALT (skip) | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up Forward Baton & SLF5 Transition Emergence Probe ]------------------------------------- | || [A.4.1] EDGE    ||
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_status                                                  // | || [A.4.1] FN_EDG0 ||
omni_sabbath_lifecycle_edge_probe(void) OMNI_NOEXCEPT {                                                              // | || [A.4.1] FN_EDG  ||
  const omnicode_sabbath_lifecycle_cfg_t fb = omni_sabbath_lifecycle_fallback_cfg();                                 // | || [A.4.1] E_FB    ||
  omnicode_sabbath_transition_t trn;                                                                                 // | || [A.4.1] E_TR    ||
  uint16_t err = 0U;                                                                                                 // | || [A.4.1] E_ER    ||
  bool ok = ((uint32_t)OMNI_SABBATH_LIFECYCLE_BATON_BIT == 0x01U)                                                    // | || [A.4.1] E_OK1   ||
      && ((uint32_t)OMNI_SABBATH_LIFECYCLE_CUMULATIVE_MASK == 0x01U);                                                // | || [A.4.1] E_OK2   ||
  omni_memzero_fixed(&trn, sizeof(trn));                                                                             // | || [A.4.1] E_ZP    ||
  trn.timestamp_us = OMNI_SABBATH_LIFECYCLE_GOLDEN_TS;                                                               // | || [A.4.1] E_TS    ||
  trn.from_state = (uint8_t)OMNI_SABBATH_STATE_COLD_BOOT;                                                            // | || [A.4.1] E_FR    ||
  trn.to_state = (uint8_t)OMNI_SABBATH_STATE_PARTNERED_WORK;                                                         // | || [A.4.1] E_TO    ||
  trn.sovereignty_mask =                                                                                             // | || [A.4.1] E_SV0   ||
      (uint8_t)(OMNI_SABBATH_SOVEREIGNTY_CREATOR | OMNI_SABBATH_SOVEREIGNTY_PARTNER);                                // | || [A.4.1] E_SV    ||
  trn.presence_awareness = (uint8_t)OMNI_SABBATH_PRESENCE_AWAKE_FOREGROUND;                                          // | || [A.4.1] E_PR    ||
  trn.flags = (uint8_t)OMNI_SABBATH_FLAG_NO_OPERATOR_LOCKOUT;                                                        // | || [A.4.1] E_FL    ||
  ok = ok && (omni_sabbath_transition_seal(&trn, &fb, &err) == OMNI_SABBATH_LIFECYCLE_PROCEED)                       // | || [A.4.1] E_SL    ||
      && (omni_sabbath_transition_validate(&trn, &fb, &err) == OMNI_SABBATH_LIFECYCLE_PROCEED);                      // | || [A.4.1] E_VL    ||
  return ok ? OMNI_SABBATH_LIFECYCLE_PROCEED : OMNI_SABBATH_LIFECYCLE_HALT;                                        // ==| || [A.4.1] E_RET   ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | 0x04B1..0x04B6) ]----------------------- | || [A.4.2] DAR_MAP ||
// || | SIGNAL_QUAD: +1:CLEAR -> FSM ok | 0:CATCH -> Selah/thermal drain (04B4/B6) | -1:THROW -> state/cfg | NULL:TRIP  | || [A.4.2] QUAD_1  ||
// || | DAR_MAP 1: sec=A.1 | tgt=lifecycle:O.3..4 | R20 | code=T0.F4E.LIFECYCLE.UNSAFE_SKIP_OR_LOCK_BREACH | 0xF3       | || [A.4.2] DAR_A1  ||
// || | DAR_MAP 2: sec=A.2 | target=lifecycle.h:B.1    | res=R10 | code=T0.F4E.LIFECYCLE.INVALID_STATE_OR_REASON | 0xF9 | || [A.4.2] DAR_A2  ||
// || | DAR_MAP 3: sec=A.3 | target=lifecycle.h:B.2    | res=R15 | code=T0.F4E.LIFECYCLE.SELAH_AWAIT_HOLD | 0xF5        | || [A.4.2] DAR_A3  ||
// || | DAR_MAP 4: sec=A.4 | target=sabbath/quiesce.h  | res=R5  | code=T0.F4E.LIFECYCLE.CFG_CORRIDOR | 0xF4            | || [A.4.2] DAR_A4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Section 5 - O(1) Sealed Joints, Macro Clarity & Proof Sheet | Z=0 PROOF_SHEET ]----------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes O(1) upstream sealed joints, Macro CPI- clarity & VALID+SOUND proof sheet summary.      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Zero cross-ladder runtime re-climbs: checks Floor 0/2A/2D/2E SEALED macros in O(1).                 | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 meets A.1..A.4 verdicts cleanly ahead of Block 5 Flight Card synthesis.                       | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: O(1) Upstream Sealed-Joint Helper, Macro Clarity & Self-Audit ]------------------------------------ | || [A.5.1] PROOF   ||
OMNI_NODISCARD static inline bool omni_sabbath_lifecycle_upstreams_ready_(void) OMNI_NOEXCEPT {                      // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_PRELUDE_SEALED != 0U) && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                      // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_CRC_SEALED != 0U) && ((uint32_t)OMNI_TICKS_SEALED != 0U);                                 // ==| || [A.5.1] UPR_2   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_cpi_signal                                              // | || [A.5.1] RET_MAC ||
omni_sabbath_lifecycle_macro_clarity(void) OMNI_NOEXCEPT {                                                           // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_sabbath_lifecycle_upstreams_ready_();                                                      // | || [A.5.1] MAC_UP  ||
  enum omnicode_sabbath_lifecycle_status s24;                                                                        // | || [A.5.1] MAC_24  ||
  enum omnicode_sabbath_lifecycle_status s_ground;                                                                   // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_SABBATH_LIFECYCLE_CPI_TRIP);                                                        // | || [A.5.1] MAC_TRP ||
  s24 = omni_sabbath_lifecycle_t4_meet(omni_sabbath_lifecycle_sec2_never_fail(),                                     // | || [A.5.1] MAC_C1  ||
                                       omni_sabbath_lifecycle_edge_probe());                                         // | || [A.5.1] MAC_C2  ||
  s_ground = omni_sabbath_lifecycle_t4_meet(omni_sabbath_lifecycle_sec1_always_pass(true), s24);                     // | || [A.5.1] MAC_CGN ||
  return omni_sabbath_lifecycle_macro_from_ground(s_ground);                                                       // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
OMNI_NODISCARD static inline bool omni_sabbath_lifecycle_self_audit(void) OMNI_NOEXCEPT {                            // | || [A.5.1] FN_SA   ||
  const omnicode_sabbath_lifecycle_cfg_t fb = omni_sabbath_lifecycle_fallback_cfg();                                 // | || [A.5.1] SA_FB   ||
  return omni_sabbath_lifecycle_upstreams_ready_()                                                                   // | || [A.5.1] SA_1    ||
      && (omni_sabbath_lifecycle_sec1_always_pass(true) == OMNI_SABBATH_LIFECYCLE_PROCEED)                           // | || [A.5.1] SA_2    ||
      && (omni_sabbath_lifecycle_triad_gate(&fb) >= OMNI_SABBATH_LIFECYCLE_AWAIT)                                    // | || [A.5.1] SA_3    ||
      && (omni_sabbath_lifecycle_edge_probe() == OMNI_SABBATH_LIFECYCLE_PROCEED);                                  // ==| || [A.5.1] SA_RET  ||
}                                                                                                                    // | || [A.5.1] END_SA  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & @audit_contract Handshake (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves unsafe skips lock out while Conscience Selah pauses calmly without faulting.    : || [A.6] HUMAN     ||
// ||   : For Systems Programmers & Architects: Freestanding c_header DAR cell locking 10 static pins & 0x04B1..0x04B6. : || [A.6] ENGINE    ||
// ||   : @audit_contract class=c_header | domain=bedrock | subsystems=3 | archetype=operational | verify=static_asserts: || [A.6] CONTRACT  ||
// ||   : @audit_contract+ validate=self_audit | static_asserts=10 | self_audit=true | signal_triad=true                : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_quad=true | t4_tripwires=true | t4_conditions=true | four_sections=true               : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY+EXEC | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS          || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 0 closing port (0x01 baton -> quiesce.h).    | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4..5] [COMMIT/WIT]  Commit Gate & 3rd Key  : Z=-1 Commit Law, @closing_contract, Dual WHY & EOF #endif.    | || [C.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Execution & 20B Flight Card | Z=0 EXECUTION ]----------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Flight Card, runs Block 4 proofs once & exports omni_sabbath_lifecycle_is_ready().  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x01 passes to quiesce.h only after 11-state Zero-Brick lifecycle clears.             | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, checks null/HALT dominance & emits 20B Flight Card.                     | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis & Readiness Probe ]------------------------------------------------- | || [C.1.1] EXEC    ||
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_status                                                  // | || [C.1.1] FN_FC0  ||
omni_sabbath_lifecycle_flight_card_resolved_(                                                                        // | || [C.1.1] FN_FCR1 ||
    const omnicode_sabbath_lifecycle_cfg_t *cfg, omnicode_sabbath_lifecycle_source_t caller_src,                     // | || [C.1.1] FN_FCR2 ||
    omnicode_sabbath_lifecycle_cfg_t *OMNI_RESTRICT out_res,                                                         // | || [C.1.1] FN_FCR3 ||
    omnicode_sabbath_lifecycle_source_t *OMNI_RESTRICT out_src,                                                      // | || [C.1.1] FN_FCR4 ||
    omnicode_sabbath_lifecycle_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                // | || [C.1.1] FN_FCR5 ||
  omnicode_sabbath_lifecycle_cfg_t res_cfg = omni_sabbath_lifecycle_default_cfg();                                   // | || [C.1.1] RES_CF  ||
  omnicode_sabbath_lifecycle_source_t res_src = OMNI_SABBATH_LIFECYCLE_SRC_FALLBACK;                                 // | || [C.1.1] RES_SR  ||
  uint16_t triad_err = 0U;                                                                                           // | || [C.1.1] TRD_ER  ||
  const bool up_ok = omni_sabbath_lifecycle_upstreams_ready_();                                                      // | || [C.1.1] UP_OK   ||
  const enum omnicode_sabbath_lifecycle_status s1 = OMNI_CATCH_OR(                                                   // | || [C.1.1] RUN_S1A ||
      up_ok, omni_sabbath_lifecycle_sec1_always_pass(true), OMNI_SABBATH_LIFECYCLE_HALT);                            // | || [C.1.1] RUN_S1B ||
  const enum omnicode_sabbath_lifecycle_status s2 = omni_sabbath_lifecycle_sec2_never_fail();                        // | || [C.1.1] RUN_S2  ||
  const enum omnicode_sabbath_lifecycle_status s3 = omni_sabbath_lifecycle_triad_gate_core_(                         // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_SABBATH_LIFECYCLE_PROCEED, &res_cfg, &res_src, &triad_err);                        // | || [C.1.1] RUN_S3B ||
  const enum omnicode_sabbath_lifecycle_status s4 = omni_sabbath_lifecycle_edge_probe();                             // | || [C.1.1] RUN_S4  ||
  const enum omnicode_sabbath_lifecycle_status s_g =                                                                 // | || [C.1.1] RUN_MG1 ||
      omni_sabbath_lifecycle_t4_meet(s1, omni_sabbath_lifecycle_t4_meet(s2, s4));                                    // | || [C.1.1] RUN_MG2 ||
  const enum omnicode_sabbath_lifecycle_cpi_signal macro_cpi = OMNI_CATCH_OR(                                        // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_sabbath_lifecycle_macro_from_ground(s_g), OMNI_SABBATH_LIFECYCLE_CPI_TRIP);                        // | || [C.1.1] RUN_MC2 ||
  const enum omnicode_sabbath_lifecycle_status final_st = OMNI_CATCH_OR(                                             // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_sabbath_lifecycle_t4_meet(omni_sabbath_lifecycle_cpi_to_si(macro_cpi), s3),                        // | || [C.1.1] TWIN_M2 ||
      OMNI_SABBATH_LIFECYCLE_HALT);                                                                                  // | || [C.1.1] TWIN_M3 ||
  uint16_t card_err = 0U;                                                                                            // | || [C.1.1] VAR_ER  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_sabbath_lifecycle_t4_meet(final_st, OMNI_SABBATH_LIFECYCLE_ROLLBACK);                                // | || [C.1.1] NUL_IF2 ||
  }                                                                                                                  // | || [C.1.1] NUL_IF3 ||
  if (up_ok && (final_st >= OMNI_SABBATH_LIFECYCLE_AWAIT)) {                                                         // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_SABBATH_LIFECYCLE_CUMULATIVE_MASK;                                                    // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  if (!up_ok) { card_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_UNSAFE_SKIP_OR_LOCK; }                               // | || [C.1.1] ER_UP   ||
  else if (final_st == OMNI_SABBATH_LIFECYCLE_PROCEED) { card_err = 0U; }                                            // | || [C.1.1] ER_OK   ||
  else if (triad_err != 0U) { card_err = triad_err; }                                                                // | || [C.1.1] ER_TD   ||
  else if (final_st == OMNI_SABBATH_LIFECYCLE_AWAIT) {                                                               // | || [C.1.1] ER_AW   ||
    card_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_SELAH_AWAIT_HOLD;                                                // | || [C.1.1] ER_AW2  ||
  }                                                                                                                  // | || [C.1.1] ER_AW3  ||
  else { card_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_UNSAFE_SKIP_OR_LOCK; }                                      // | || [C.1.1] ER_EL   ||
  out_card->interface_rev = (uint32_t)OMNI_SABBATH_LIFECYCLE_INTERFACE_REV;                                          // | || [C.1.1] ST_REV  ||
  out_card->min_rest_ms = res_cfg.min_rest_ms;                                                                       // | || [C.1.1] ST_RST  ||
  out_card->last_err = card_err;                                                                                     // | || [C.1.1] ST_ERR  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->state_count = (uint8_t)OMNI_SABBATH_STATE_COUNT;                                                         // | || [C.1.1] ST_CNT  ||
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
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_status                                                  // | || [C.1.1] FN_FC10 ||
omni_sabbath_lifecycle_flight_card_from(                                                                             // | || [C.1.1] FN_FC1  ||
    const omnicode_sabbath_lifecycle_cfg_t *cfg, omnicode_sabbath_lifecycle_source_t caller_src,                     // | || [C.1.1] FN_FC2  ||
    omnicode_sabbath_lifecycle_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                // | || [C.1.1] FN_FC3  ||
  return omni_sabbath_lifecycle_flight_card_resolved_(                                                               // | || [C.1.1] FCF_D0  ||
      cfg, caller_src, (omnicode_sabbath_lifecycle_cfg_t *)OMNI_NULL,                                                // | || [C.1.1] FCF_D1  ||
      (omnicode_sabbath_lifecycle_source_t *)OMNI_NULL, out_card);                                                 // ==| || [C.1.1] FCF_D2  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_status                                                  // | || [C.1.1] FN_FW0  ||
omni_sabbath_lifecycle_flight_card(                                                                                  // | || [C.1.1] FN_FCW1 ||
    const omnicode_sabbath_lifecycle_cfg_t *cfg,                                                                     // | || [C.1.1] FN_FCW2 ||
    omnicode_sabbath_lifecycle_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                // | || [C.1.1] FN_FCW3 ||
  return omni_sabbath_lifecycle_flight_card_from(cfg, OMNI_SABBATH_LIFECYCLE_SRC_DATA, out_card);                  // ==| || [C.1.1] FCW_RET ||
}                                                                                                                    // | || [C.1.1] END_FCW ||
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_status                                                  // | || [C.1.1] FN_EF0  ||
omni_sabbath_lifecycle_execute_from(                                                                                 // | || [C.1.1] FN_EXF1 ||
    const omnicode_sabbath_lifecycle_cfg_t *cfg, omnicode_sabbath_lifecycle_source_t caller_src,                     // | || [C.1.1] FN_EXF2 ||
    omnicode_sabbath_lifecycle_cfg_t *OMNI_RESTRICT out_cfg,                                                         // | || [C.1.1] FN_EXF3 ||
    omnicode_sabbath_lifecycle_source_t *OMNI_RESTRICT out_src,                                                      // | || [C.1.1] FN_EXF4 ||
    omnicode_sabbath_lifecycle_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                // | || [C.1.1] FN_EXF5 ||
  omnicode_sabbath_lifecycle_flight_card_t card = {                                                                  // | || [C.1.1] EX_CRD0 ||
      0U, 0U, 0U, 0U, 0U, 0U, 0U, 0, 0, 0, 0, 0, 0, 0, 0U};                                                          // | || [C.1.1] EX_CRD  ||
  omnicode_sabbath_lifecycle_cfg_t res_cfg = omni_sabbath_lifecycle_default_cfg();                                   // | || [C.1.1] EX_RCF  ||
  omnicode_sabbath_lifecycle_source_t res_src = OMNI_SABBATH_LIFECYCLE_SRC_FALLBACK;                                 // | || [C.1.1] EX_RSR  ||
  const enum omnicode_sabbath_lifecycle_status card_st =                                                             // | || [C.1.1] EX_BL1  ||
      omni_sabbath_lifecycle_flight_card_resolved_(cfg, caller_src, &res_cfg, &res_src, &card);                      // | || [C.1.1] EX_BL2  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.final_t4 == (int8_t)OMNI_SABBATH_LIFECYCLE_HALT);                                    // | || [C.1.1] EX_WHL  ||
    const enum omnicode_sabbath_lifecycle_status final_st =                                                          // | || [C.1.1] EX_NR1  ||
        omni_sabbath_lifecycle_t4_meet(card_st, OMNI_SABBATH_LIFECYCLE_ROLLBACK);                                    // | || [C.1.1] EX_NR2  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(                                                                           // | || [C.1.1] EX_NM1A ||
        was_halt, OMNI_SABBATH_LIFECYCLE_HALT, OMNI_SABBATH_LIFECYCLE_ROLLBACK);                                     // | || [C.1.1] EX_NM1  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    if (!was_halt) { card.last_err = (uint16_t)OMNI_SABBATH_LIFECYCLE_ERR_CFG_CORRIDOR; }                            // | || [C.1.1] EX_NER  ||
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
OMNI_NODISCARD static inline enum omnicode_sabbath_lifecycle_status omni_sabbath_lifecycle_execute(                  // | || [C.1.1] FN_EX1  ||
    const omnicode_sabbath_lifecycle_cfg_t *cfg,                                                                     // | || [C.1.1] FN_EX2A ||
    omnicode_sabbath_lifecycle_cfg_t *OMNI_RESTRICT out_cfg,                                                         // | || [C.1.1] FN_EX2  ||
    omnicode_sabbath_lifecycle_source_t *OMNI_RESTRICT out_src,                                                      // | || [C.1.1] FN_EX3  ||
    omnicode_sabbath_lifecycle_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                // | || [C.1.1] FN_EX4  ||
  return omni_sabbath_lifecycle_execute_from(                                                                        // | || [C.1.1] EX_DL0  ||
      cfg, OMNI_SABBATH_LIFECYCLE_SRC_DATA, out_cfg, out_src, out_card);                                           // ==| || [C.1.1] EX_DL   ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
OMNI_NODISCARD static inline bool omni_sabbath_lifecycle_is_ready(void) OMNI_NOEXCEPT {                              // | || [C.1.1] FN_RDY  ||
  const omnicode_sabbath_lifecycle_cfg_t act_cfg = omni_sabbath_lifecycle_default_cfg();                             // | || [C.1.1] RDY_CF  ||
  omnicode_sabbath_lifecycle_flight_card_t card = {                                                                  // | || [C.1.1] RDY_CD0 ||
      0U, 0U, 0U, 0U, 0U, 0U, 0U, 0, 0, 0, 0, 0, 0, 0, 0U};                                                          // | || [C.1.1] RDY_CD  ||
  const enum omnicode_sabbath_lifecycle_status st =                                                                  // | || [C.1.1] RDY_G0  ||
      omni_sabbath_lifecycle_flight_card(&act_cfg, &card);                                                           // | || [C.1.1] RDY_G1  ||
  return (st >= OMNI_SABBATH_LIFECYCLE_AWAIT) && (card.commit_ok != 0U)                                              // | || [C.1.1] RDY_OK1 ||
      && (card.baton_mask == (uint8_t)OMNI_SABBATH_LIFECYCLE_CUMULATIVE_MASK);                                     // ==| || [C.1.1] RDY_OK2 ||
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
// || | - proceed_pos1  : +1:PROCEED  ( 11-state Zero-Brick FSM & SLF5 CRC-32C clean; baton 0x01 )                      | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( Conscience Selah 0x04B6, thermal drain 0x04B4 or config/narrowed mode )         | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( Invalid state/reason, missing flush_ticket or cfg corridor 0x04B3/04B5 )        | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( Dirty skip, lockout, missing atonia/Creator, CRC flip or lock 0x04B1..B2 )      | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail   : Macro CPI- (+1:CLEAR..NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via T4 meet-lattice.   | || [C.2.2] DBL_RL  ||
// || | - triple_rail   : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler.         | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 0 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives quiesce.h & ASM TUs verifiable Floor 4E Leaf 0 identity & clean C++ closure.                  | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
#define OMNI_SABBATH_LIFECYCLE_HEADER_ID "omnicode.track0.bedrock.sabbath.lifecycle.h"                               // | || [C.3.1] HDR_ID  ||
#define OMNI_SABBATH_LIFECYCLE_SEALED OMNI_U_CONST(1)                                                              // ==| || [PIN] SEALED=1  ||
// || | ---[ C.3.2: Polyglot extern "C" Closure ]---------------------------------------------------------------------- | || [C.3.2] CLOSE   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_CLS ||
}                                                                                                                    // | || [C++] END_EXT   ||
#endif                                                                                                               // | || [C++] END_CPP   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x01 strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=atomic_leaf | seal_macro=true                 : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Guarantees clean draining before rest and calm conscience pauses with zero data loss.  : || [C.5] HUMAN     ||
// ||   : WHY Systems Programmers & Consumers: Releases Leaf 0 baton 0x01 with 11-state FSM & 64B SLF5 CRC-32C proof.   : || [C.5] ENGINE    ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; Zero-Brick FSM transitions clean, baton 0x01 passed.         : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CATCH:AWAIT; Conscience Selah pause or thermal drain held calmly.           : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- THROW:ROLLBACK; invalid state, missing flush_ticket or cfg corridor caught. : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; dirty skip, EMERG->ACTIVE, CRC flip or lock disarm halted.       : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Hebrews 9:24 (open:WEB) [C124.8[---++]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "For Christ hasn't entered into holy places made with hands, which are representations of the true,         : || [Z:-1] VERSE    ||
// ||   :    but into heaven itself, now to appear in the presence of God for us;"                                      : || [Z:-1] VERSE2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_SABBATH_LIFECYCLE_H */
