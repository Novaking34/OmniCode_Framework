// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 2G Vault Substrate Probe  | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 0x00..0x3F DAG, Leaves 0..5 & Hub Cards. | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Floor 2G probe brief.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/tests/unit/bedrock/vault/c_vault_test.c            | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.tests.unit.bedrock.c_vault                                                       | || [M.2] ID        ||
// || | @group         track0.tests.unit                                                                                | || [M.2] GROUP     ||
// || | @layer         Track 0 Floor 2G Verification - Standalone C/C++ Staged 6-Leaf Vault, Covenant & VX02 Gate       | || [M.2] LAYER     ||
// || | @archetype     standalone_c_driver | c_probe | floor2g_vault_verification                                       | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <hosted_probe> [ c_probe ] | Option A 143+1 LF = 144 B | Floor 2G Standalone Driver     | || [M.2] ONTOLOGY  ||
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
// || | @system        OmniCode Track 0 Floor 2G Sovereign Vault, Covenant, Scripture VX02 & Wire Probe                 | || [M.4] SYSTEM    ||
// || | @role          Verify Floor 0 prelude + Staged Floor 2G vault.h (0x00..0x3F), Leaves 0..5 & 128B VLT5 Spec      | || [M.4] ROLE      ||
// || | @maturity      Option A Active (+1:STANDARD = 143+1 LF = 144 B; 6-Standard C/C++ CTest Matrix Verified)         | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | C99, C11, C17, C23, C++20, C++23 Standalone Binaries (-Werror -Wpedantic)            | || [M.5] PROFILE   ||
// || | @scale         O(1) stack-only checks across 9 passes, 64 masks, 5-block FSM, 32B Actor, VX02 & 143-col wire    | || [M.5] SCALE     ||
// || | @wx_safe       false                                                                                            | || [M.5] WX_SAFE   ||
// || | @format        c_probe | reentrant_dag_stage_probe | 4x4_dar_audit                                              | || [EXT] FORMAT    ||
// || | @width_ladder  types(01)->block(03)->signet(07)->covenant(0F)->scripture(1F)->tablet_wire(3F)                   | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT=0xF3/0xFF | RBK=0xF4/F9/FB | AWAIT=0xF5 | 0x00..0x3F leaves | 0x0641..0x066A codes     | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests subsystem:c_vault_probe subsystems:4 class:c_probe floor:2                          | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: bedrock/prelude.h, bedrock/vault/vault.h | out: CMake CTest floor2_vault                     | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | || [M.6] INVAR 1   ||
// || |                2. Standalone Floor 2G Boundary: NEVER includes bedrock.h, registers.h, capabilities or readers. | || [M.6] INVAR 2   ||
// || |                3. Stages 9 passes 0x00..0x3F & exercises golden + adversarial vault/covenant/VX02/wire probes.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Job 12:16                                                                                      : || [Z:-1] KJV (0)  ||
// ||   :   "With him is strength and wisdom: the deceived and the deceiver are his."                                   : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web 2 Samuel 20:19                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "I am of those who are peaceable and faithful in Israel: you seek to destroy a city and a mother in         : || [Z:-1] LIGHT    ||
// ||   :    Israel: why will you swallow up the inheritance of Yahweh?"                                                : || [Z:-1] LIGHT+   ||
// ||   : @principle     Prove staged 0x00..0x3F Floor 2G vault, block, signet, covenant, VX02 & wire across 6 builds   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:b11955a6e6c2b8af26a25c51:cbe8abfc3d023754a36d3a9ce9cc1e6598e670b6dfd69e1a      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Proves 144-byte vault framing, 5-Block lifecycle order, Block 1 identity badges,     : || [M.8] HUMAN     ||
// ||   :     covenant rights attenuation, Daniel Sabbath refusal, Scripture VX02 & .tablet wire hold across 6 builds.  : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: External SOUND witness staging vault.h across 9 passes (0x00..0x3F),  : || [M.8] ENGINE    ||
// ||   :     sweeping all 64 masks (7 coherent), verifying Leaves 0..5 + Hub PODs, 128B VLT5 & 42 codes 0x0641..0x066A.: || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_probe | modules=10 | tags=24 | seal=V2 | wx_safe=false | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, standalone Floor 2G probe posture & ALGO-02 V2 witness locked cleanly; yielding Static Hemisphere X.: || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Staged Floor 2G Intakes 0x00..0x3F| [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Staged DAG | [O.2] Firewall | [O.3] Pins | [O.4] Verdict | [O.5..O.6] Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 2G Probe Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_probe : Standalone C99..C++23 Floor 2G probe (prelude.h + vault.h + <stdio.h>; zero readers/regs). | || [O.0] HOST_CLS  ||
// || | - [O.1]    9-Pass Monotonic DAG    : Steps vault.h 0x00..0x3F + idempotent 0x01 + bare, capturing MASK/TIP/SEAL.| || [O.0] ITEM_1    ||
// || | - [O.2]    Hosted Test Firewall    : Mounts <stdio.h> strictly inside test driver; never mounts bedrock/regs.   | || [O.0] ITEM_2    ||
// || | - [O.3]    Rev 5 & Vector Pins     : Hoists all numeric constants & golden witness tokens out of Block 3.       | || [O.0] ITEM_3    ||
// || | - [O.4]    T4 Verdict Ontology     : Defines omnicode_c_vault_verdict (+1/0/-1/-2) matching Track 0 T4 rails.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate: Everyday/Systems lens & @intake_posture contract yielding to Block 3.      | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Staged 9-Pass Monotonic Vault Inclusion (0x00 -> 0x01 -> .. -> 0x3F -> idemp -> bare) | Z=0 STAGING ]--+ || [O.1] STAGES    ||
// || | DOC: WHAT - Steps vault.h across 9 passes and captures ACTIVE_MASK, TIP_MASK & SEALED at every single stage.    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Proves re-entrant Floor 2G leaf loading advances single-tip frontier 0x00..0x20 and latches 0->1.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Mounts prelude.h first, then NEED_NONE..NEED_WIRE, idempotent NEED_TYPES, and bare #include.        | || [O.1] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.1] PRELUDE   ||
#define OMNI_VAULT_NEED_NONE 1                                                                                       // | || [O.1] NEED_NONE ||
#include "bedrock/vault/vault.h"                                                                                     // | || [O.1] PASS_00   ||
enum { OMNI_CVLT_S0_MASK = (unsigned)OMNI_VAULT_ACTIVE_MASK };                                                       // | || [O.1] CAPT_00   ||
enum { OMNI_CVLT_S0_TIP = (unsigned)OMNI_VAULT_TIP_MASK };                                                           // | || [O.1] TIP_00    ||
enum { OMNI_CVLT_S0_SEALED = (unsigned)OMNI_VAULT_SEALED };                                                          // | || [O.1] SEAL_00   ||
#define OMNI_VAULT_NEED_TYPES 1                                                                                      // | || [O.1] NEED_TYP  ||
#include "bedrock/vault/vault.h"                                                                                     // | || [O.1] PASS_01   ||
enum { OMNI_CVLT_S1_MASK = (unsigned)OMNI_VAULT_ACTIVE_MASK };                                                       // | || [O.1] CAPT_01   ||
enum { OMNI_CVLT_S1_TIP = (unsigned)OMNI_VAULT_TIP_MASK };                                                           // | || [O.1] TIP_01    ||
enum { OMNI_CVLT_S1_SEALED = (unsigned)OMNI_VAULT_SEALED };                                                          // | || [O.1] SEAL_01   ||
#define OMNI_VAULT_NEED_BLOCK 1                                                                                      // | || [O.1] NEED_BLK  ||
#include "bedrock/vault/vault.h"                                                                                     // | || [O.1] PASS_03   ||
enum { OMNI_CVLT_S2_MASK = (unsigned)OMNI_VAULT_ACTIVE_MASK };                                                       // | || [O.1] CAPT_03   ||
enum { OMNI_CVLT_S2_TIP = (unsigned)OMNI_VAULT_TIP_MASK };                                                           // | || [O.1] TIP_03    ||
enum { OMNI_CVLT_S2_SEALED = (unsigned)OMNI_VAULT_SEALED };                                                          // | || [O.1] SEAL_03   ||
#define OMNI_VAULT_NEED_SIGNET 1                                                                                     // | || [O.1] NEED_SIG  ||
#include "bedrock/vault/vault.h"                                                                                     // | || [O.1] PASS_07   ||
enum { OMNI_CVLT_S3_MASK = (unsigned)OMNI_VAULT_ACTIVE_MASK };                                                       // | || [O.1] CAPT_07   ||
enum { OMNI_CVLT_S3_TIP = (unsigned)OMNI_VAULT_TIP_MASK };                                                           // | || [O.1] TIP_07    ||
enum { OMNI_CVLT_S3_SEALED = (unsigned)OMNI_VAULT_SEALED };                                                          // | || [O.1] SEAL_07   ||
#define OMNI_VAULT_NEED_COVENANT 1                                                                                   // | || [O.1] NEED_COV  ||
#include "bedrock/vault/vault.h"                                                                                     // | || [O.1] PASS_0F   ||
enum { OMNI_CVLT_S4_MASK = (unsigned)OMNI_VAULT_ACTIVE_MASK };                                                       // | || [O.1] CAPT_0F   ||
enum { OMNI_CVLT_S4_TIP = (unsigned)OMNI_VAULT_TIP_MASK };                                                           // | || [O.1] TIP_0F    ||
enum { OMNI_CVLT_S4_SEALED = (unsigned)OMNI_VAULT_SEALED };                                                          // | || [O.1] SEAL_0F   ||
#define OMNI_VAULT_NEED_SCRIPTURE 1                                                                                  // | || [O.1] NEED_SCR  ||
#include "bedrock/vault/vault.h"                                                                                     // | || [O.1] PASS_1F   ||
enum { OMNI_CVLT_S5_MASK = (unsigned)OMNI_VAULT_ACTIVE_MASK };                                                       // | || [O.1] CAPT_1F   ||
enum { OMNI_CVLT_S5_TIP = (unsigned)OMNI_VAULT_TIP_MASK };                                                           // | || [O.1] TIP_1F    ||
enum { OMNI_CVLT_S5_SEALED = (unsigned)OMNI_VAULT_SEALED };                                                          // | || [O.1] SEAL_1F   ||
#define OMNI_VAULT_NEED_WIRE 1                                                                                       // | || [O.1] NEED_WIR  ||
#include "bedrock/vault/vault.h"                                                                                     // | || [O.1] PASS_3F   ||
enum { OMNI_CVLT_S6_MASK = (unsigned)OMNI_VAULT_ACTIVE_MASK };                                                       // | || [O.1] CAPT_3F   ||
enum { OMNI_CVLT_S6_TIP = (unsigned)OMNI_VAULT_TIP_MASK };                                                           // | || [O.1] TIP_3F    ||
enum { OMNI_CVLT_S6_SEALED = (unsigned)OMNI_VAULT_SEALED };                                                          // | || [O.1] SEAL_3F   ||
#define OMNI_VAULT_NEED_TYPES 1                                                                                      // | || [O.1] NEED_IDM  ||
#include "bedrock/vault/vault.h"                                                                                     // | || [O.1] PASS_IDM  ||
enum { OMNI_CVLT_S7_MASK = (unsigned)OMNI_VAULT_ACTIVE_MASK };                                                       // | || [O.1] CAPT_IDM  ||
enum { OMNI_CVLT_S7_TIP = (unsigned)OMNI_VAULT_TIP_MASK };                                                           // | || [O.1] TIP_IDM   ||
enum { OMNI_CVLT_S7_SEALED = (unsigned)OMNI_VAULT_SEALED };                                                          // | || [O.1] SEAL_IDM  ||
#include "bedrock/vault/vault.h"                                                                                     // | || [O.1] PASS_BAR  ||
enum { OMNI_CVLT_S8_MASK = (unsigned)OMNI_VAULT_ACTIVE_MASK };                                                       // | || [O.1] CAPT_BAR  ||
enum { OMNI_CVLT_S8_TIP = (unsigned)OMNI_VAULT_TIP_MASK };                                                           // | || [O.1] TIP_BAR   ||
enum { OMNI_CVLT_S8_SEALED = (unsigned)OMNI_VAULT_SEALED };                                                          // | || [O.1] SEAL_BAR  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Hosted Verification Firewall & Console Output Header | Z=0 FIREWALL ]----------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Includes hosted <stdio.h> strictly after all 9 staged vault.h passes finish freestanding mount.     | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves bedrock/vault/*.h never pulls libc headers transitively while letting main() print status.   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Mounts <stdio.h> once inside O.2 after O.1 freestanding passes complete.                            | || [O.2] DOC_HOW   ||
#include <stdio.h>                                                                                                   // | || [O.2] STDIO     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Hoisted Driver Constants & Golden Probe Tokens (Zero Magic Literals in Block 3) | Z=0 AXIOMS ]---------+ || [O.3] AXIOMS    ||
// || | DOC: WHAT - Pins Rev 5, staged mask targets, golden geometry/covenant/VX02/wire tokens & adversarial traps.     | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Block 3 pure and readable with zero bare magic numbers across all 4 Floor 2G test suites.     | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Defines immutable OMNI_CVLT_* constants referencing O.3 header axioms wherever possible.            | || [O.3] DOC_HOW   ||
#define OMNI_CVLT_TEST_REV OMNI_U_CONST(5)                                                                           // | || [O.3] REV_5     ||
#define OMNI_CVLT_ZERO_U ((unsigned int)0U)                                                                          // | || [O.3] ZERO_U    ||
#define OMNI_CVLT_ONE_U ((unsigned int)1U)                                                                           // | || [O.3] ONE_U     ||
#define OMNI_CVLT_TWO_U ((unsigned int)2U)                                                                           // | || [O.3] TWO_U     ||
#define OMNI_CVLT_THREE_U ((unsigned int)3U)                                                                         // | || [O.3] THREE_U   ||
#define OMNI_CVLT_FOUR_U ((unsigned int)4U)                                                                          // | || [O.3] FOUR_U    ||
#define OMNI_CVLT_FIVE_U ((unsigned int)5U)                                                                          // | || [O.3] FIVE_U    ||
#define OMNI_CVLT_SIX_U ((unsigned int)6U)                                                                           // | || [O.3] SIX_U     ||
#define OMNI_CVLT_BAD_MAGIC ((uint32_t)0xDEADBEEFUL)                                                                 // | || [O.3] BAD_MAG   ||
#define OMNI_CVLT_LINE_10 ((uint32_t)10U)                                                                            // | || [O.3] LN_10     ||
#define OMNI_CVLT_LINE_20 ((uint32_t)20U)                                                                            // | || [O.3] LN_20     ||
#define OMNI_CVLT_LINE_30 ((uint32_t)30U)                                                                            // | || [O.3] LN_30     ||
#define OMNI_CVLT_LINE_40 ((uint32_t)40U)                                                                            // | || [O.3] LN_40     ||
#define OMNI_CVLT_LINE_50 ((uint32_t)50U)                                                                            // | || [O.3] LN_50     ||
#define OMNI_CVLT_LINE_60 ((uint32_t)60U)                                                                            // | || [O.3] LN_60     ||
#define OMNI_CVLT_LINE_70 ((uint32_t)70U)                                                                            // | || [O.3] LN_70     ||
#define OMNI_CVLT_LINE_80 ((uint32_t)80U)                                                                            // | || [O.3] LN_80     ||
#define OMNI_CVLT_LINE_90 ((uint32_t)90U)                                                                            // | || [O.3] LN_90     ||
#define OMNI_CVLT_LINE_100 ((uint32_t)100U)                                                                          // | || [O.3] LN_100    ||
#define OMNI_CVLT_BAD_Z ((int8_t)2)                                                                                  // | || [O.3] BAD_Z     ||
#define OMNI_CVLT_BAD_REC ((uint16_t)128U)                                                                           // | || [O.3] BAD_REC   ||
#define OMNI_CVLT_BAD_TAG_MASK ((uint16_t)0x007FU)                                                                   // | || [O.3] BAD_TM    ||
#define OMNI_CVLT_TAG_CNT_12 ((uint8_t)12U)                                                                          // | || [O.3] TCNT_12   ||
#define OMNI_CVLT_FLIP_AUD_BOTH ((uint8_t)0x03U)                                                                     // | || [O.3] AUD_03    ||
#define OMNI_CVLT_FLIP_AUD_ONE ((uint8_t)0x01U)                                                                      // | || [O.3] AUD_01    ||
#define OMNI_CVLT_FLIP_LINES_2 ((uint16_t)2U)                                                                        // | || [O.3] FLP_2     ||
#define OMNI_CVLT_PARENT_RIG ((uint64_t)0x00000000000000FFULL)                                                       // | || [O.3] PRIG      ||
#define OMNI_CVLT_CHILD_RIG ((uint64_t)0x000000000000000FULL)                                                        // | || [O.3] CRIG      ||
#define OMNI_CVLT_ESCAL_RIG ((uint64_t)0x000000000000010FULL)                                                        // | || [O.3] ERIG      ||
#define OMNI_CVLT_ACTOR_OP_ID ((uint32_t)1001U)                                                                      // | || [O.3] AID_1     ||
#define OMNI_CVLT_ACTOR_SUB_ID ((uint32_t)2002U)                                                                     // | || [O.3] AID_2     ||
#define OMNI_CVLT_ORD_244 ((uint16_t)244U)                                                                           // | || [O.3] ORD_244   ||
#define OMNI_CVLT_ORD_OOB ((uint16_t)31103U)                                                                         // | || [O.3] ORD_OOB   ||
#define OMNI_CVLT_TAG_KJV ((uint8_t)0U)                                                                              // | || [O.3] T_KJV     ||
#define OMNI_CVLT_TAG_WEB ((uint8_t)1U)                                                                              // | || [O.3] T_WEB     ||
#define OMNI_CVLT_TAG_3RD ((uint8_t)2U)                                                                              // | || [O.3] T_3RD     ||
#define OMNI_CVLT_CAP_PAY ((uint32_t)4096U)                                                                          // | || [O.3] CAP_4K    ||
#define OMNI_CVLT_CAP_CRC ((uint32_t)0xA55A1234UL)                                                                   // | || [O.3] CAP_CRC   ||
#define OMNI_CVLT_BAD_LND ((uint32_t)0x00030000UL)                                                                   // | || [O.3] BAD_LND   ||
#define OMNI_CVLT_ROOM_STR "|| +---[ ROOM 3.7: vault.h ]---+ ||"                                                     // | || [O.3] RM_STR    ||
#define OMNI_CVLT_ROOM_LEN ((size_t)35U)                                                                             // | || [O.3] RM_LEN    ||
#define OMNI_CVLT_PIPE_STR "|| HEX | TRK | WGT | CODE_ID ||"                                                         // | || [O.3] PP_STR    ||
#define OMNI_CVLT_PIPE_LEN ((size_t)31U)                                                                             // | || [O.3] PP_LEN    ||
#define OMNI_CVLT_PLAIN_STR "PLAIN-ROW"                                                                              // | || [O.3] PL_STR    ||
#define OMNI_CVLT_PLAIN_LEN ((size_t)9U)                                                                             // | || [O.3] PL_LEN    ||
static const char k_cvlt_seal_ascii[] =                                                                              // | || [O.3] SL_ASC1   ||
    "OMNI-SEAL-V2:O:ec152faa2ad84dd3d5221804:3498e95aba4ca8c704aaed8db3040d6cb9a740e1a638b56d";                      // | || [O.3] SL_ASC2   ||
#define OMNI_CVLT_SEAL_LEN ((size_t)88U)                                                                             // | || [O.3] SL_LEN    ||
#define OMNI_CVLT_ROOM_MAJ ((uint16_t)3U)                                                                            // | || [O.3] RM_MAJ    ||
#define OMNI_CVLT_ROOM_MIN ((uint16_t)7U)                                                                            // | || [O.3] RM_MIN    ||
#define OMNI_CVLT_ERR_COUNT_EXP ((unsigned int)42U)                                                                  // | || [O.3] ERR_42    ||
#define OMNI_CVLT_RECS_10 ((uint32_t)10U)                                                                            // | || [O.3] REC_10    ||
#define OMNI_CVLT_BYTES_10 ((uint64_t)1440ULL)                                                                       // | || [O.3] BYT_1440  ||
#define OMNI_CVLT_BYTES_BAD ((uint64_t)145ULL)                                                                       // | || [O.3] BYT_145   ||
#define OMNI_CVLT_Z_ROOF_TAG "[Z:+1]"                                                                                // | || [O.3] Z_RFTAG   ||
#define OMNI_CVLT_Z_SANC_TAG "[Z:-1]"                                                                                // | || [O.3] Z_SNTAG   ||
#define OMNI_CVLT_Z_TAG_LEN ((size_t)6U)                                                                             // | || [O.3] Z_TLEN    ||
#define OMNI_CVLT_VC_SHORT_R22 "[C127.240]"                                                                          // | || [O.3] VC_R22S   ||
#define OMNI_CVLT_VC_SHORT_LEN ((size_t)10U)                                                                         // | || [O.3] VC_SLEN   ||
#define OMNI_CVLT_VC_BAD_SHORT "[C128.0]"                                                                            // | || [O.3] VC_BADS   ||
#define OMNI_CVLT_VC_BAD_LEN ((size_t)8U)                                                                            // | || [O.3] VC_BLEN   ||
#define OMNI_CVLT_VC_BUF_CAP ((size_t)16U)                                                                           // | || [O.3] VC_BCAP   ||
#define OMNI_CVLT_BANNER_B3 "|| BLOCK 3: BODY ||"                                                                    // | || [O.3] BN_B3     ||
#define OMNI_CVLT_BANNER_B3_LEN ((size_t)19U)                                                                        // | || [O.3] BN_B3L    ||
#define OMNI_CVLT_BANNER_NO "|| PLAIN LINE ||"                                                                       // | || [O.3] BN_NO     ||
#define OMNI_CVLT_BANNER_NO_LEN ((size_t)16U)                                                                        // | || [O.3] BN_NOL    ||
#define OMNI_CVLT_LINE_55 ((uint32_t)55U)                                                                            // | || [O.3] LN_55     ||
#define OMNI_CVLT_LINE_200 ((uint32_t)200U)                                                                          // | || [O.3] LN_200    ||
#define OMNI_CVLT_OVLP_LN ((uint32_t)51U)                                                                            // | || [O.3] OVLP_51   ||
#define OMNI_CVLT_OOB_LN ((uint32_t)75U)                                                                             // | || [O.3] OOB_75    ||
#define OMNI_CVLT_TAG_ID "@id"                                                                                       // | || [O.3] TG_ID     ||
#define OMNI_CVLT_TAG_ID_LEN ((size_t)3U)                                                                            // | || [O.3] TG_IDL    ||
#define OMNI_CVLT_TAG_SEAL "@scripture_seal"                                                                         // | || [O.3] TG_SL     ||
#define OMNI_CVLT_TAG_SEAL_LEN ((size_t)15U)                                                                         // | || [O.3] TG_SLL    ||
#define OMNI_CVLT_TAG_EXT "@custom"                                                                                  // | || [O.3] TG_EX     ||
#define OMNI_CVLT_TAG_EXT_LEN ((size_t)7U)                                                                           // | || [O.3] TG_EXL    ||
#define OMNI_CVLT_TAG_BAD "noid"                                                                                     // | || [O.3] TG_BD     ||
#define OMNI_CVLT_TAG_BAD_LEN ((size_t)4U)                                                                           // | || [O.3] TG_BDL    ||
#define OMNI_CVLT_COV_BAD_FLAG ((uint8_t)0x80U)                                                                      // | || [O.3] CV_BFLG   ||
#define OMNI_CVLT_COV_REQ_RIG ((uint64_t)0x0000000000000003ULL)                                                      // | || [O.3] CV_RRIG   ||
#define OMNI_CVLT_COV_MISS_RIG ((uint64_t)0x0000000000000200ULL)                                                     // | || [O.3] CV_MRIG   ||
#define OMNI_CVLT_COV_SUB_ID ((uint32_t)3003U)                                                                       // | || [O.3] CV_SID    ||
#define OMNI_CVLT_CAP_PAY_STR "VAULT-VX02-DATA!"                                                                     // | || [O.3] CP_PSTR   ||
#define OMNI_CVLT_CAP_PAY_LEN ((size_t)16U)                                                                          // | || [O.3] CP_PLEN   ||
#define OMNI_CVLT_ROOM_BAD_STR "|| +---[ ROOM 3.7abc: bad ]---+ ||"                                                  // | || [O.3] RM_BSTR   ||
#define OMNI_CVLT_ROOM_BAD_LEN ((size_t)34U)                                                                         // | || [O.3] RM_BLEN   ||
#define OMNI_CVLT_ROOM_OVR_STR "|| | ROOM 000001.1: OVR | ||"                                                        // | || [O.3] RM_OSTR   ||
#define OMNI_CVLT_ROOM_OVR_LEN ((size_t)28U)                                                                         // | || [O.3] RM_OLEN   ||
#define OMNI_CVLT_GT_TAG "[T0.WIRE]"                                                                                 // | || [O.3] GT_TAG    ||
#define OMNI_CVLT_GT_TAG_LEN ((size_t)9U)                                                                            // | || [O.3] GT_TLEN   ||
#define OMNI_CVLT_CELL_CODE "CODE_ID"                                                                                // | || [O.3] CL_CODE   ||
#define OMNI_CVLT_CELL_CODE_LEN ((size_t)7U)                                                                         // | || [O.3] CL_CLEN   ||
#define OMNI_CVLT_CELL_IDX_3 ((uint8_t)3U)                                                                           // | || [O.3] CL_I3     ||
#define OMNI_CVLT_CELL_IDX_4 ((uint8_t)4U)                                                                           // | || [O.3] CL_I4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Standalone Driver Quad-State T4 Verdict Ontology | Z=0 ONTOLOGY ]--------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Declares omnicode_c_vault_verdict (+1/0/-1/-2) mirrored to Track 0 T4 execution rails.              | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Feeds Block 4 A.3 c_vault_triad_gate() cleanly without magic integer status codes.                  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Defines 4 exact T4 states matching -SI PROCEED/AWAIT/ROLLBACK/HALT.                                 | || [O.4] DOC_HOW   ||
/** @brief Quad-state T4 verdict enum for the standalone Floor 2G C/C++ verification driver. */                      // | || [O.4] DOC_VRD   ||
enum omnicode_c_vault_verdict {                                                                                      // | || [O.4] ENM_VRD   ||
  OMNI_CVLT_PROCEED = 1,   /**< +1:PROCEED: all 9 staged passes & 4 Floor 2G suites clear. */                        // | || [+1] PROCEED    ||
  OMNI_CVLT_AWAIT = 0,     /**< 0:AWAIT: calm hold on partial stage or fallback inquiry. */                          // | || [0] AWAIT       ||
  OMNI_CVLT_ROLLBACK = -1, /**< -1:ROLLBACK: golden vector, canary or rejection mismatch. */                         // | || [-1] ROLLBACK   ||
  OMNI_CVLT_HALT = -2      /**< NULL:HALT (-2): seal breach, static pin or tripwire failure. */                      // | || [NULL] HALT     ||
};                                                                                                                   // | || [O.4] END_VRD   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & Projection (Data == Code == Docs) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Steps through Floor 2G leaf by leaf, then proves 5-Block order, identity badges,       : || [O.5] HUMAN     ||
// ||   :   covenant rights, Sabbath conscience refusal, VX02 Scripture & .tablet wire work cleanly with zero heap.     : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: External SOUND witness verifying 9 staged passes (0x00..0x3F), all 64   : || [O.5] ENGINE    ||
// ||   :   masks (7 coherent), Leaves 0..5 + Hub Flight Cards, 128B VLT5 table, 42 codes & real V2 HMAC96 parsing.     : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_probe | wx_safe=false | zero_deps=false | zero_heap=true | freestanding=false         : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=false | asm_safe=false | width_ceiling=143 | record_bytes=144       : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Nine staged Floor 2G passes settled; yielding cleanly into Block 3 verification suites B.1..B.4.              : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Four Floor 2G Verification Suites         | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Hub & 128B VLT5 | [B.2] Types/Block/Signet | [B.3] Covenant | [B.4] VX02/Wire |[B.5]|| [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Four-Suite Probe Map (class=c_probe | B.0 -> B.1..B.4 -> B.5) | Z=0 MAP ]-------------+ || [B.0] ORG CHART ||
// || | - [class]  c_probe : Hosted C99..C++23 standalone Floor 2G driver (0 heap, 0 float, 0 bedrock.h imports).       | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Staged DAG & Hub : 9-pass 0x00..0x3F, 64-mask sweep (7/64), Hub Card, 128B VLT5 & 42 codes.  | || [B.0] ITEM_1    ||
// || | - [B.2] [Square]   Leaves 0..2      : 144B Option A + VerseCoord, 5-Block FSM & 8-tag Signet + M.8 Flip-Stone.  | || [B.0] ITEM_2    ||
// || | - [B.3] <Triangle> Leaf 3 Covenant  : 32B Actor POD, @-8 48b attenuation, hi16/quarantine traps & Sabbath HALT. | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Leaves 4..5      : VX02 Gen1..Rev22 + 64B capsule + 72B witness & 143-col .tablet wire.      | || [B.0] ITEM_4    ||
// || | - [B.5] {Circle}   Dual WHY & Gate  : Plain human + systems summary + @body_contract yielding to Block 4.       | || [B.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Staged 9-Pass DAG, 64-Mask Sweep, Hub Card, 128B VLT5 & 42 Codes | Z=0 HUB_SUITE ]------------+ || [B.1] HUB_SUITE ||
// || | DOC: WHAT - Verifies 9 staged passes (0x00..0x3F), 7/64 coherent masks, Hub Card, 128B VLT5 & 42 error codes.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Confirms re-entrant staging latches SEALED 0->1 cleanly and rejects tampered VLT5 spec tables.      | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Checks O.1 enums, sweeps 0..63, tests Hub execute/table APIs & validates contiguous error range.    | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Staged Re-Entry, 64-Mask Sweep, Hub Policy, VLT5 Table & 0x0641..0x066A Band Checks ]-------------- | || [B.1.1] HUB_FN  ||
/** @brief Suite 1: verify 9 staged passes, 7/64 DAG sweep, Hub Card, 128B VLT5 & 42 error codes. */                 // | || [B.1.1] DOC_S1  ||
OMNI_NODISCARD static inline bool c_vault_test_staged_and_hub_(void) OMNI_NOEXCEPT {                                 // | || [B.1.1] FN_S1   ||
  const omnicode_vault_cfg_t nom_cfg = omni_vault_fallback_cfg();                                                    // | || [B.1.1] NOM_CF  ||
  omnicode_vault_cfg_t void_cfg = omni_vault_fallback_cfg();                                                         // | || [B.1.1] VD_CF   ||
  omnicode_vault_cfg_t out_cfg;                                                                                      // | || [B.1.1] OUT_CF  ||
  omnicode_vault_hub_source_t out_src = OMNI_VAULT_SRC_FALLBACK;                                                     // | || [B.1.1] OUT_SR  ||
  omnicode_vault_flight_card_t card;                                                                                 // | || [B.1.1] CARD    ||
  omnicode_vault_spec_table_t tbl;                                                                                   // | || [B.1.1] TBL     ||
  unsigned int m = OMNI_CVLT_ZERO_U;                                                                                 // | || [B.1.1] M_IDX   ||
  unsigned int coh = OMNI_CVLT_ZERO_U;                                                                               // | || [B.1.1] COH_C   ||
  unsigned int err_span = OMNI_CVLT_ZERO_U;                                                                          // | || [B.1.1] ESPAN   ||
  bool stg_ok = false;                                                                                               // | || [B.1.1] STG_OK  ||
  bool hub_ok = false;                                                                                               // | || [B.1.1] HUB_OK  ||
  bool tbl_ok = false;                                                                                               // | || [B.1.1] TBL_OK  ||
  omni_zero_bytes(&out_cfg, sizeof(out_cfg));                                                                        // | || [B.1.1] Z_OCF   ||
  omni_zero_bytes(&card, sizeof(card));                                                                              // | || [B.1.1] Z_CRD   ||
  omni_zero_bytes(&tbl, sizeof(tbl));                                                                                // | || [B.1.1] Z_TBL   ||
  void_cfg.interface_rev = (uint16_t)OMNI_VAULT_VOID_REV;                                                            // | || [B.1.1] SET_VD  ||
  for (m = OMNI_CVLT_ZERO_U; m < (unsigned int)OMNI_VAULT_MASK_SPACE; ++m) {                                         // | || [B.1.1] SWP_LP  ||
    if (omni_vault_mask_is_coherent(m)) { ++coh; }                                                                   // | || [B.1.1] SWP_UP  ||
  }                                                                                                                  // | || [B.1.1] SWP_EN  ||
  stg_ok = (coh == (unsigned int)OMNI_VAULT_COHERENT_STATES)                                                         // | || [B.1.1] COH_OK  ||
      && ((unsigned)OMNI_CVLT_S0_MASK == OMNI_VAULT_MASK_NONE)                                                       // | || [B.1.1] S0_M    ||
      && ((unsigned)OMNI_CVLT_S0_TIP == OMNI_VAULT_MASK_NONE)                                                        // | || [B.1.1] S0_T    ||
      && ((unsigned)OMNI_CVLT_S0_SEALED == OMNI_CVLT_ZERO_U)                                                         // | || [B.1.1] S0_S    ||
      && ((unsigned)OMNI_CVLT_S1_MASK == OMNI_VAULT_MASK_TYPES)                                                      // | || [B.1.1] S1_M    ||
      && ((unsigned)OMNI_CVLT_S1_TIP == OMNI_VAULT_BIT_TYPES)                                                        // | || [B.1.1] S1_T    ||
      && ((unsigned)OMNI_CVLT_S1_SEALED == OMNI_CVLT_ZERO_U)                                                         // | || [B.1.1] S1_S    ||
      && ((unsigned)OMNI_CVLT_S2_MASK == OMNI_VAULT_MASK_BLOCK)                                                      // | || [B.1.1] S2_M    ||
      && ((unsigned)OMNI_CVLT_S2_TIP == OMNI_VAULT_BIT_BLOCK)                                                        // | || [B.1.1] S2_T    ||
      && ((unsigned)OMNI_CVLT_S2_SEALED == OMNI_CVLT_ZERO_U)                                                         // | || [B.1.1] S2_S    ||
      && ((unsigned)OMNI_CVLT_S3_MASK == OMNI_VAULT_MASK_SIGNET)                                                     // | || [B.1.1] S3_M    ||
      && ((unsigned)OMNI_CVLT_S3_TIP == OMNI_VAULT_BIT_SIGNET)                                                       // | || [B.1.1] S3_T    ||
      && ((unsigned)OMNI_CVLT_S3_SEALED == OMNI_CVLT_ZERO_U)                                                         // | || [B.1.1] S3_S    ||
      && ((unsigned)OMNI_CVLT_S4_MASK == OMNI_VAULT_MASK_COVENANT)                                                   // | || [B.1.1] S4_M    ||
      && ((unsigned)OMNI_CVLT_S4_TIP == OMNI_VAULT_BIT_COVENANT)                                                     // | || [B.1.1] S4_T    ||
      && ((unsigned)OMNI_CVLT_S4_SEALED == OMNI_CVLT_ZERO_U)                                                         // | || [B.1.1] S4_S    ||
      && ((unsigned)OMNI_CVLT_S5_MASK == OMNI_VAULT_MASK_SCRIPTURE)                                                  // | || [B.1.1] S5_M    ||
      && ((unsigned)OMNI_CVLT_S5_TIP == OMNI_VAULT_BIT_SCRIPTURE)                                                    // | || [B.1.1] S5_T    ||
      && ((unsigned)OMNI_CVLT_S5_SEALED == OMNI_CVLT_ZERO_U)                                                         // | || [B.1.1] S5_S    ||
      && ((unsigned)OMNI_CVLT_S6_MASK == OMNI_VAULT_MASK_ALL)                                                        // | || [B.1.1] S6_M    ||
      && ((unsigned)OMNI_CVLT_S6_TIP == OMNI_VAULT_BIT_WIRE)                                                         // | || [B.1.1] S6_T    ||
      && ((unsigned)OMNI_CVLT_S6_SEALED == OMNI_CVLT_ONE_U)                                                          // | || [B.1.1] S6_S    ||
      && ((unsigned)OMNI_CVLT_S7_MASK == OMNI_VAULT_MASK_ALL)                                                        // | || [B.1.1] S7_M    ||
      && ((unsigned)OMNI_CVLT_S7_SEALED == OMNI_CVLT_ONE_U)                                                          // | || [B.1.1] S7_S    ||
      && ((unsigned)OMNI_CVLT_S8_MASK == OMNI_VAULT_MASK_ALL)                                                        // | || [B.1.1] S8_M    ||
      && ((unsigned)OMNI_CVLT_S8_TIP == OMNI_VAULT_BIT_WIRE)                                                         // | || [B.1.1] S8_T    ||
      && ((unsigned)OMNI_CVLT_S8_SEALED == OMNI_CVLT_ONE_U);                                                         // | || [B.1.1] S8_S    ||
  hub_ok = omni_vault_all_stages_ready() && omni_vault_self_audit() && omni_vault_is_ready()                         // | || [B.1.1] H_RDY   ||
      && (omni_vault_active_leaf_count() == (uint8_t)OMNI_VAULT_LEAF_COUNT)                                          // | || [B.1.1] H_LCNT  ||
      && (omni_vault_mask_leaf_count(OMNI_VAULT_MASK_COVENANT) == (uint8_t)OMNI_CVLT_FOUR_U)                         // | || [B.1.1] H_MCNT  ||
      && (omni_vault_execute(&nom_cfg, &out_cfg, &out_src, &card) >= OMNI_VAULT_HUB_AWAIT)                           // | || [B.1.1] H_EX1   ||
      && (card.commit_ok == (uint8_t)OMNI_CVLT_ONE_U)                                                                // | || [B.1.1] H_CMT   ||
      && (card.baton_mask == (uint8_t)OMNI_VAULT_MASK_ALL)                                                           // | || [B.1.1] H_BTN   ||
      && (out_src == OMNI_VAULT_SRC_DATA)                                                                            // | || [B.1.1] H_SRC   ||
      && (omni_vault_execute(&void_cfg, (omnicode_vault_cfg_t *)OMNI_NULL, &out_src, &card)                          // | || [B.1.1] H_NS1   ||
          == OMNI_VAULT_HUB_HALT)                                                                                    // | || [B.1.1] H_NS1B  ||
      && (card.commit_ok == (uint8_t)OMNI_CVLT_ZERO_U)                                                               // | || [B.1.1] H_NS1C  ||
      && (omni_vault_execute(&nom_cfg, (omnicode_vault_cfg_t *)OMNI_NULL, &out_src, &card)                           // | || [B.1.1] H_NS2   ||
          == OMNI_VAULT_HUB_ROLLBACK);                                                                               // | || [B.1.1] H_NS2B  ||
  err_span = ((unsigned int)OMNI_VAULT_HUB_ERR_PARTIAL_AWAIT                                                         // | || [B.1.1] E_SP1   ||
              - (unsigned int)OMNI_VAULT_TYPES_ERR_VOID_REV) + OMNI_CVLT_ONE_U;                                      // | || [B.1.1] E_SP2   ||
  tbl_ok = (err_span == OMNI_CVLT_ERR_COUNT_EXP)                                                                     // | || [B.1.1] E_CNT   ||
      && (omni_vault_table_fallback(&tbl) == OMNI_VAULT_HUB_PROCEED)                                                 // | || [B.1.1] T_FB    ||
      && (tbl.table_magic == (uint32_t)OMNI_VAULT_SPEC_TABLE_MAGIC)                                                  // | || [B.1.1] T_MAG   ||
      && (omni_vault_table_validate(&tbl) == OMNI_VAULT_HUB_PROCEED);                                                // | || [B.1.1] T_VAL   ||
  tbl.table_magic = OMNI_CVLT_BAD_MAGIC;                                                                             // | || [B.1.1] T_TMP1  ||
  tbl_ok = tbl_ok && (omni_vault_table_validate(&tbl) == OMNI_VAULT_HUB_ROLLBACK);                                   // | || [B.1.1] T_RBK   ||
  tbl.table_magic = (uint32_t)OMNI_VAULT_SPEC_TABLE_MAGIC;                                                           // | || [B.1.1] T_RST   ||
  tbl.interface_rev = (uint16_t)OMNI_VAULT_VOID_REV;                                                                 // | || [B.1.1] T_TMP2  ||
  tbl_ok = tbl_ok && (omni_vault_table_validate(&tbl) == OMNI_VAULT_HUB_HALT);                                       // | || [B.1.1] T_HLT   ||
  {                                                                                                                  // | || [B.1.1] L0_BEG  ||
    const omnicode_vault_types_cfg_t t_nom = omni_vault_types_fallback_cfg();                                        // | || [B.1.1] L0_NCF  ||
    omnicode_vault_types_cfg_t t_bad = omni_vault_types_fallback_cfg();                                              // | || [B.1.1] L0_BCF  ||
    omnicode_vault_types_cfg_t t_out;                                                                                // | || [B.1.1] L0_OCF  ||
    omnicode_vault_types_source_t t_src = OMNI_VAULT_TYPES_SRC_FALLBACK;                                             // | || [B.1.1] L0_SRC  ||
    omnicode_vault_types_flight_card_t t_fc;                                                                         // | || [B.1.1] L0_FC   ||
    t_bad.interface_rev = OMNI_VAULT_TYPES_VOID_REV0;                                                                // | || [B.1.1] L0_BV   ||
    hub_ok = hub_ok && omni_vault_types_source_is_fallback(OMNI_VAULT_TYPES_SRC_FALLBACK)                            // | || [B.1.1] L0_SF   ||
        && omni_vault_types_source_has_data(OMNI_VAULT_TYPES_SRC_DATA)                                               // | || [B.1.1] L0_SD   ||
        && (omni_vault_types_audit_verdict(&t_nom) >= OMNI_VAULT_TYPES_AWAIT)                                        // | || [B.1.1] L0_AV   ||
        && (omni_vault_types_sec3_assertions(&t_nom) == OMNI_VAULT_TYPES_PROCEED)                                    // | || [B.1.1] L0_S3   ||
        && (omni_vault_types_execute(&t_nom, &t_out, &t_src, &t_fc) >= OMNI_VAULT_TYPES_AWAIT)                       // | || [B.1.1] L0_EX   ||
        && (t_fc.commit_ok == (uint8_t)OMNI_CVLT_ONE_U)                                                              // | || [B.1.1] L0_CM   ||
        && (omni_vault_types_execute((const omnicode_vault_types_cfg_t *)OMNI_NULL, &t_out, &t_src,                  // | || [B.1.1] L0_AW1  ||
                                     &t_fc) == OMNI_VAULT_TYPES_AWAIT)                                               // | || [B.1.1] L0_AW2  ||
        && (t_fc.last_err == (uint16_t)OMNI_VAULT_TYPES_ERR_AWAIT_HOLD)                                              // | || [B.1.1] L0_AWE  ||
        && (omni_vault_types_execute(&t_bad, &t_out, &t_src, &t_fc) == OMNI_VAULT_TYPES_HALT)                        // | || [B.1.1] L0_HL   ||
        && (t_fc.last_err == (uint16_t)OMNI_VAULT_TYPES_ERR_VOID_REV)                                                // | || [B.1.1] L0_HLE  ||
        && (omni_vault_types_execute(&t_nom, (omnicode_vault_types_cfg_t *)OMNI_NULL, &t_src, &t_fc)                 // | || [B.1.1] L0_RB1  ||
            == OMNI_VAULT_TYPES_ROLLBACK)                                                                            // | || [B.1.1] L0_RB2  ||
        && (t_fc.last_err == (uint16_t)OMNI_VAULT_TYPES_ERR_CFG_CORRIDOR);                                           // | || [B.1.1] L0_RBE  ||
  }                                                                                                                  // | || [B.1.1] L0_END  ||
  {                                                                                                                  // | || [B.1.1] L1_BEG  ||
    const omnicode_vault_block_cfg_t b_nom = omni_vault_block_fallback_cfg();                                        // | || [B.1.1] L1_NCF  ||
    omnicode_vault_block_cfg_t b_bad = omni_vault_block_fallback_cfg();                                              // | || [B.1.1] L1_BCF  ||
    omnicode_vault_block_cfg_t b_out;                                                                                // | || [B.1.1] L1_OCF  ||
    omnicode_vault_block_source_t b_src = OMNI_VAULT_BLOCK_SRC_FALLBACK;                                             // | || [B.1.1] L1_SRC  ||
    omnicode_vault_block_flight_card_t b_fc;                                                                         // | || [B.1.1] L1_FC   ||
    b_bad.interface_rev = OMNI_VAULT_BLOCK_VOID_REV0;                                                                // | || [B.1.1] L1_BV   ||
    hub_ok = hub_ok && (omni_vault_block_audit_verdict(&b_nom) >= OMNI_VAULT_BLOCK_AWAIT)                            // | || [B.1.1] L1_AV   ||
        && (omni_vault_block_execute(&b_nom, &b_out, &b_src, &b_fc) >= OMNI_VAULT_BLOCK_AWAIT)                       // | || [B.1.1] L1_EX   ||
        && (omni_vault_block_execute(&b_bad, &b_out, &b_src, &b_fc) == OMNI_VAULT_BLOCK_HALT)                        // | || [B.1.1] L1_HL   ||
        && (b_fc.last_err == (uint16_t)OMNI_VAULT_BLOCK_ERR_VOID_REV)                                                // | || [B.1.1] L1_HLE  ||
        && (omni_vault_block_execute(&b_nom, (omnicode_vault_block_cfg_t *)OMNI_NULL, &b_src, &b_fc)                 // | || [B.1.1] L1_RB1  ||
            == OMNI_VAULT_BLOCK_ROLLBACK)                                                                            // | || [B.1.1] L1_RB2  ||
        && (b_fc.last_err == (uint16_t)OMNI_VAULT_BLOCK_ERR_CFG_CORRIDOR);                                           // | || [B.1.1] L1_RBE  ||
  }                                                                                                                  // | || [B.1.1] L1_END  ||
  {                                                                                                                  // | || [B.1.1] L2_BEG  ||
    const omnicode_vault_signet_cfg_t s_nom = omni_vault_signet_fallback_cfg();                                      // | || [B.1.1] L2_NCF  ||
    omnicode_vault_signet_cfg_t s_bad = omni_vault_signet_fallback_cfg();                                            // | || [B.1.1] L2_BCF  ||
    omnicode_vault_signet_cfg_t s_out;                                                                               // | || [B.1.1] L2_OCF  ||
    omnicode_vault_signet_source_t s_src = OMNI_VAULT_SIGNET_SRC_FALLBACK;                                           // | || [B.1.1] L2_SRC  ||
    omnicode_vault_signet_flight_card_t s_fc;                                                                        // | || [B.1.1] L2_FC   ||
    s_bad.interface_rev = OMNI_VAULT_SIGNET_VOID_REV0;                                                               // | || [B.1.1] L2_BV   ||
    hub_ok = hub_ok && (omni_vault_signet_audit_verdict(&s_nom) >= OMNI_VAULT_SIGNET_AWAIT)                          // | || [B.1.1] L2_AV   ||
        && (omni_vault_signet_execute(&s_nom, &s_out, &s_src, &s_fc) >= OMNI_VAULT_SIGNET_AWAIT)                     // | || [B.1.1] L2_EX   ||
        && (omni_vault_signet_execute(&s_bad, &s_out, &s_src, &s_fc) == OMNI_VAULT_SIGNET_HALT)                      // | || [B.1.1] L2_HL   ||
        && (s_fc.last_err == (uint16_t)OMNI_VAULT_SIGNET_ERR_VOID_REV);                                              // | || [B.1.1] L2_HLE  ||
  }                                                                                                                  // | || [B.1.1] L2_END  ||
  {                                                                                                                  // | || [B.1.1] L3_BEG  ||
    const omnicode_vault_covenant_cfg_t c_nom = omni_vault_covenant_fallback_cfg();                                  // | || [B.1.1] L3_NCF  ||
    omnicode_vault_covenant_cfg_t c_bad = omni_vault_covenant_fallback_cfg();                                        // | || [B.1.1] L3_BCF  ||
    omnicode_vault_covenant_cfg_t c_out;                                                                             // | || [B.1.1] L3_OCF  ||
    omnicode_vault_covenant_source_t c_src = OMNI_VAULT_COVENANT_SRC_FALLBACK;                                       // | || [B.1.1] L3_SRC  ||
    omnicode_vault_covenant_flight_card_t c_fc;                                                                      // | || [B.1.1] L3_FC   ||
    c_bad.interface_rev = OMNI_VAULT_COVENANT_VOID_REV0;                                                             // | || [B.1.1] L3_BV   ||
    hub_ok = hub_ok && (omni_vault_covenant_audit_verdict(&c_nom) >= OMNI_VAULT_COVENANT_AWAIT)                      // | || [B.1.1] L3_AV   ||
        && (omni_vault_covenant_execute(&c_nom, &c_out, &c_src, &c_fc) >= OMNI_VAULT_COVENANT_AWAIT)                 // | || [B.1.1] L3_EX   ||
        && (omni_vault_covenant_execute(&c_bad, &c_out, &c_src, &c_fc) == OMNI_VAULT_COVENANT_HALT)                  // | || [B.1.1] L3_HL   ||
        && (c_fc.last_err == (uint16_t)OMNI_VAULT_COVENANT_ERR_VOID_REV);                                            // | || [B.1.1] L3_HLE  ||
  }                                                                                                                  // | || [B.1.1] L3_END  ||
  {                                                                                                                  // | || [B.1.1] L4_BEG  ||
    const omnicode_vault_scripture_cfg_t r_nom = omni_vault_scripture_fallback_cfg();                                // | || [B.1.1] L4_NCF  ||
    omnicode_vault_scripture_cfg_t r_bad = omni_vault_scripture_fallback_cfg();                                      // | || [B.1.1] L4_BCF  ||
    omnicode_vault_scripture_cfg_t r_out;                                                                            // | || [B.1.1] L4_OCF  ||
    omnicode_vault_scripture_source_t r_src = OMNI_VAULT_SCRIPTURE_SRC_FALLBACK;                                     // | || [B.1.1] L4_SRC  ||
    omnicode_vault_scripture_flight_card_t r_fc;                                                                     // | || [B.1.1] L4_FC   ||
    r_bad.interface_rev = OMNI_VAULT_SCRIPTURE_VOID_REV0;                                                            // | || [B.1.1] L4_BV   ||
    hub_ok = hub_ok && (omni_vault_scripture_audit_verdict(&r_nom) >= OMNI_VAULT_SCRIPTURE_AWAIT)                    // | || [B.1.1] L4_AV   ||
        && (omni_vault_scripture_execute(&r_nom, &r_out, &r_src, &r_fc)                                              // | || [B.1.1] L4_EX1  ||
            >= OMNI_VAULT_SCRIPTURE_AWAIT)                                                                           // | || [B.1.1] L4_EX2  ||
        && (omni_vault_scripture_execute(&r_bad, &r_out, &r_src, &r_fc)                                              // | || [B.1.1] L4_HL1  ||
            == OMNI_VAULT_SCRIPTURE_HALT)                                                                            // | || [B.1.1] L4_HL2  ||
        && (r_fc.last_err == (uint16_t)OMNI_VAULT_SCRIPTURE_ERR_VOID_REV);                                           // | || [B.1.1] L4_HLE  ||
  }                                                                                                                  // | || [B.1.1] L4_END  ||
  {                                                                                                                  // | || [B.1.1] L5_BEG  ||
    const omnicode_vault_wire_cfg_t w_nom = omni_vault_wire_fallback_cfg();                                          // | || [B.1.1] L5_NCF  ||
    omnicode_vault_wire_cfg_t w_bad = omni_vault_wire_fallback_cfg();                                                // | || [B.1.1] L5_BCF  ||
    omnicode_vault_wire_cfg_t w_out;                                                                                 // | || [B.1.1] L5_OCF  ||
    omnicode_vault_wire_source_t w_src = OMNI_VAULT_WIRE_SRC_FALLBACK;                                               // | || [B.1.1] L5_SRC  ||
    omnicode_vault_wire_flight_card_t w_fc;                                                                          // | || [B.1.1] L5_FC   ||
    w_bad.interface_rev = OMNI_VAULT_WIRE_VOID_REV0;                                                                 // | || [B.1.1] L5_BV   ||
    hub_ok = hub_ok && (omni_vault_wire_audit_verdict(&w_nom) >= OMNI_VAULT_WIRE_AWAIT)                              // | || [B.1.1] L5_AV   ||
        && (omni_vault_wire_execute(&w_nom, &w_out, &w_src, &w_fc) >= OMNI_VAULT_WIRE_AWAIT)                         // | || [B.1.1] L5_EX   ||
        && (omni_vault_wire_execute(&w_bad, &w_out, &w_src, &w_fc) == OMNI_VAULT_WIRE_HALT)                          // | || [B.1.1] L5_HL   ||
        && (w_fc.last_err == (uint16_t)OMNI_VAULT_WIRE_ERR_VOID_REV);                                                // | || [B.1.1] L5_HLE  ||
  }                                                                                                                  // | || [B.1.1] L5_END  ||
  return stg_ok && hub_ok && tbl_ok;                                                                               // ==| || [B.1.1] S1_RET  ||
}                                                                                                                    // | || [B.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: [Square] Leaves 0..2: 144B Types/VerseCoord, 5-Block FSM & Signet/Flip-Stone | Z=0 LOWER_LEAVES ]------+ || [B.2] L0_2      ||
// || | DOC: WHAT - Tests 144B Option A geometry, 8B VerseCoord, 1..5 monotonic FSM, 8-tag Signet & M.8 Flip-Stone.     | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures foundational vault geometry, block ordering & dual-audience identity checks fail closed.    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Exercises nominal & adversarial branches on Leaves 0..2 while verifying exact error subcodes.       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Leaf 0 Types, Leaf 1 5-Block FSM & Leaf 2 Signet/Flip-Stone Verification ]------------------------- | || [B.2.1] L0_2_FN ||
/** @brief Suite 2: verify Leaf 0 types, Leaf 1 5-block monotonic FSM & Leaf 2 signet/flip-stone. */                 // | || [B.2.1] DOC_S2  ||
OMNI_NODISCARD static inline bool c_vault_test_leaves0_to_2_(void) OMNI_NOEXCEPT {                                   // | || [B.2.1] FN_S2   ||
  omnicode_verse_coord_t vc;                                                                                         // | || [B.2.1] VC_POD  ||
  omnicode_verse_coord_t vc_p;                                                                                       // | || [B.2.1] VCP_POD ||
  omnicode_vault_envelope_pod_t env;                                                                                 // | || [B.2.1] ENV_POD ||
  omnicode_vault_block_span_t sp;                                                                                    // | || [B.2.1] SP_POD  ||
  omnicode_vault_block_span_t sp_out;                                                                                // | || [B.2.1] SPO_POD ||
  omnicode_vault_signet_pod_t sig;                                                                                   // | || [B.2.1] SIG_POD ||
  omnicode_flip_stone_span_t flp;                                                                                    // | || [B.2.1] FLP_POD ||
  char z_line[OMNI_VAULT_TYPES_SOVEREIGN_COLS];                                                                      // | || [B.2.1] Z_LN    ||
  char vc_buf[OMNI_CVLT_VC_BUF_CAP];                                                                                 // | || [B.2.1] VC_BUF  ||
  size_t vc_len = 0U;                                                                                                // | || [B.2.1] VC_LEN  ||
  uint32_t recs = 0U;                                                                                                // | || [B.2.1] RECS_V  ||
  uint16_t tag_bit = 0U;                                                                                             // | || [B.2.1] TBIT_V  ||
  uint8_t found_bid = 0U;                                                                                            // | || [B.2.1] FBID_V  ||
  int8_t z_out = 0;                                                                                                  // | || [B.2.1] ZOUT_V  ||
  uint16_t err = 0U;                                                                                                 // | || [B.2.1] ERR_V   ||
  bool ok = true;                                                                                                    // | || [B.2.1] OK_V    ||
  omni_zero_bytes(&vc, sizeof(vc));                                                                                  // | || [B.2.1] Z_VC    ||
  omni_zero_bytes(&vc_p, sizeof(vc_p));                                                                              // | || [B.2.1] Z_VCP   ||
  omni_zero_bytes(&env, sizeof(env));                                                                                // | || [B.2.1] Z_ENV   ||
  omni_zero_bytes(&sp, sizeof(sp));                                                                                  // | || [B.2.1] Z_SP    ||
  omni_zero_bytes(&sp_out, sizeof(sp_out));                                                                          // | || [B.2.1] Z_SPO   ||
  omni_zero_bytes(&sig, sizeof(sig));                                                                                // | || [B.2.1] Z_SIG   ||
  omni_zero_bytes(&flp, sizeof(flp));                                                                                // | || [B.2.1] Z_FLP   ||
  ok = ok && (omni_vault_types_validate_hull(                                                                        // | || [B.2.1] T_H1    ||
                  (uint16_t)OMNI_VAULT_TYPES_RECORD_BYTES_ABS,                                                       // | || [B.2.1] T_H2    ||
                  (uint16_t)OMNI_VAULT_TYPES_SOVEREIGN_COLS,                                                         // | || [B.2.1] T_H3    ||
                  (uint16_t)OMNI_VAULT_TYPES_AUDIT_DIV_COL,                                                          // | || [B.2.1] T_H4    ||
                  (int8_t)OMNI_VAULT_Z_WORKSHOP, &err) == OMNI_VAULT_TYPES_PROCEED)                                  // | || [B.2.1] T_H5    ||
      && (omni_vault_types_validate_hull(                                                                            // | || [B.2.1] T_B1    ||
              OMNI_CVLT_BAD_REC, (uint16_t)OMNI_VAULT_TYPES_SOVEREIGN_COLS,                                          // | || [B.2.1] T_B2    ||
              (uint16_t)OMNI_VAULT_TYPES_AUDIT_DIV_COL, OMNI_CVLT_BAD_Z, &err)                                       // | || [B.2.1] T_B3    ||
          == OMNI_VAULT_TYPES_ROLLBACK)                                                                              // | || [B.2.1] T_B4    ||
      && (err == (uint16_t)OMNI_VAULT_TYPES_ERR_STRIDE_BOUNDS);                                                      // | || [B.2.1] T_B5    ||
  ok = ok && (omni_vault_verse_coord_make(                                                                           // | || [B.2.1] VC_1    ||
                  (uint16_t)OMNI_VAULT_TYPES_CANON_VERSES, OMNI_CVLT_TAG_WEB, 1U, &vc, &err)                         // | || [B.2.1] VC_2    ||
              == OMNI_VAULT_TYPES_PROCEED)                                                                           // | || [B.2.1] VC_3    ||
      && (vc.cube_idx == (uint8_t)OMNI_VAULT_VEC_R22_CUBE)                                                           // | || [B.2.1] VC_4    ||
      && (vc.intra_offset == (uint8_t)OMNI_VAULT_VEC_R22_INTRA)                                                      // | || [B.2.1] VC_5    ||
      && omni_vault_verse_coord_valid(&vc, &err)                                                                     // | || [B.2.1] VC_6    ||
      && (omni_vault_verse_coord_make(OMNI_CVLT_ORD_OOB, OMNI_CVLT_TAG_KJV, 1U, &vc, &err)                           // | || [B.2.1] VC_B1   ||
          == OMNI_VAULT_TYPES_ROLLBACK);                                                                             // | || [B.2.1] VC_B2   ||
  ok = ok && (omni_vault_types_file_bytes_valid(OMNI_CVLT_BYTES_10, &recs, &err)                                     // | || [B.2.1] FB_OK1  ||
              == OMNI_VAULT_TYPES_PROCEED) && (recs == OMNI_CVLT_RECS_10)                                            // | || [B.2.1] FB_OK2  ||
      && (omni_vault_types_file_bytes_valid(OMNI_CVLT_BYTES_BAD, &recs, &err)                                        // | || [B.2.1] FB_BD1  ||
          == OMNI_VAULT_TYPES_ROLLBACK)                                                                              // | || [B.2.1] FB_BD2  ||
      && (err == (uint16_t)OMNI_VAULT_TYPES_ERR_STRIDE_BOUNDS);                                                      // | || [B.2.1] FB_BD3  ||
  ok = ok && (omni_memset_bytes(z_line, (uint8_t)' ', sizeof(z_line)) == OMNI_BYTES_PROCEED)                         // | || [B.2.1] ZL_FL   ||
      && (omni_vault_types_classify_z_line(z_line, sizeof(z_line), &z_out, &err)                                     // | || [B.2.1] ZL_W1   ||
          == OMNI_VAULT_TYPES_PROCEED) && (z_out == (int8_t)OMNI_VAULT_Z_WORKSHOP)                                   // | || [B.2.1] ZL_W2   ||
      && (omni_memcpy_bytes(z_line, OMNI_CVLT_Z_ROOF_TAG, OMNI_CVLT_Z_TAG_LEN)                                       // | || [B.2.1] ZL_RC1  ||
          == OMNI_BYTES_PROCEED)                                                                                     // | || [B.2.1] ZL_RC2  ||
      && (omni_vault_types_classify_z_line(z_line, sizeof(z_line), &z_out, &err)                                     // | || [B.2.1] ZL_R1   ||
          == OMNI_VAULT_TYPES_PROCEED) && (z_out == (int8_t)OMNI_VAULT_Z_ROOF)                                       // | || [B.2.1] ZL_R2   ||
      && (omni_memcpy_bytes(z_line, OMNI_CVLT_Z_SANC_TAG, OMNI_CVLT_Z_TAG_LEN)                                       // | || [B.2.1] ZL_SC1  ||
          == OMNI_BYTES_PROCEED)                                                                                     // | || [B.2.1] ZL_SC2  ||
      && (omni_vault_types_classify_z_line(z_line, sizeof(z_line), &z_out, &err)                                     // | || [B.2.1] ZL_S1   ||
          == OMNI_VAULT_TYPES_PROCEED) && (z_out == (int8_t)OMNI_VAULT_Z_SANCTUARY);                                 // | || [B.2.1] ZL_S2   ||
  ok = ok && (omni_vault_verse_coord_format_short(&vc, vc_buf, sizeof(vc_buf), &vc_len, &err)                        // | || [B.2.1] VF_OK1  ||
              == OMNI_VAULT_TYPES_PROCEED) && (vc_len == OMNI_CVLT_VC_SHORT_LEN)                                     // | || [B.2.1] VF_OK2  ||
      && omni_span_bytes_eq(vc_buf, OMNI_CVLT_VC_SHORT_R22, OMNI_CVLT_VC_SHORT_LEN)                                  // | || [B.2.1] VF_OK3  ||
      && (omni_vault_verse_coord_parse_short(vc_buf, vc_len, OMNI_CVLT_TAG_WEB, 1U, &vc_p, &err)                     // | || [B.2.1] VP_OK1  ||
          == OMNI_VAULT_TYPES_PROCEED)                                                                               // | || [B.2.1] VP_OK2  ||
      && (vc_p.ordinal == (uint16_t)OMNI_VAULT_TYPES_CANON_VERSES)                                                   // | || [B.2.1] VP_OK3  ||
      && (omni_vault_verse_coord_parse_short(OMNI_CVLT_VC_BAD_SHORT, OMNI_CVLT_VC_BAD_LEN,                           // | || [B.2.1] VP_BD1  ||
                                             OMNI_CVLT_TAG_KJV, 1U, &vc_p, &err)                                     // | || [B.2.1] VP_BD2  ||
          == OMNI_VAULT_TYPES_ROLLBACK);                                                                             // | || [B.2.1] VP_BD3  ||
  ok = ok && (omni_vault_envelope_init(&env, &err) == OMNI_VAULT_BLOCK_AWAIT);                                       // | || [B.2.1] BK_INI  ||
  sp.block_id = (uint8_t)OMNI_VAULT_BLK_METADATA;                                                                    // | || [B.2.1] B1_ID   ||
  sp.line_start = OMNI_CVLT_ONE_U;                                                                                   // | || [B.2.1] B1_ST   ||
  sp.line_end = OMNI_CVLT_LINE_20;                                                                                   // | || [B.2.1] B1_EN   ||
  sp.z_plane = (int8_t)OMNI_VAULT_Z_ROOF;                                                                            // | || [B.2.1] B1_Z    ||
  ok = ok && (omni_vault_block_advance(&env, &sp, &err) == OMNI_VAULT_BLOCK_AWAIT);                                  // | || [B.2.1] B1_GO   ||
  sp.block_id = (uint8_t)OMNI_VAULT_BLK_BODY;                                                                        // | || [B.2.1] BS_SKP  ||
  sp.line_start = OMNI_CVLT_LINE_30;                                                                                 // | || [B.2.1] BS_ST   ||
  sp.line_end = OMNI_CVLT_LINE_40;                                                                                   // | || [B.2.1] BS_EN   ||
  ok = ok && (omni_vault_block_advance(&env, &sp, &err) == OMNI_VAULT_BLOCK_ROLLBACK)                                // | || [B.2.1] BS_RB   ||
      && (err == (uint16_t)OMNI_VAULT_BLOCK_ERR_NON_MONOTONIC);                                                      // | || [B.2.1] BS_ER   ||
  sp.block_id = (uint8_t)OMNI_VAULT_BLK_OPENING;                                                                     // | || [B.2.1] B2_ID   ||
  ok = ok && (omni_vault_block_advance(&env, &sp, &err) == OMNI_VAULT_BLOCK_AWAIT);                                  // | || [B.2.1] B2_GO   ||
  sp.block_id = (uint8_t)OMNI_VAULT_BLK_BODY;                                                                        // | || [B.2.1] B3_ID   ||
  sp.line_start = OMNI_CVLT_LINE_50;                                                                                 // | || [B.2.1] B3_ST   ||
  sp.line_end = OMNI_CVLT_LINE_60;                                                                                   // | || [B.2.1] B3_EN   ||
  ok = ok && (omni_vault_block_advance(&env, &sp, &err) == OMNI_VAULT_BLOCK_AWAIT);                                  // | || [B.2.1] B3_GO   ||
  sp.block_id = (uint8_t)OMNI_VAULT_BLK_AUDIT;                                                                       // | || [B.2.1] B4_ID   ||
  sp.line_start = OMNI_CVLT_LINE_70;                                                                                 // | || [B.2.1] B4_ST   ||
  sp.line_end = OMNI_CVLT_LINE_80;                                                                                   // | || [B.2.1] B4_EN   ||
  ok = ok && (omni_vault_block_advance(&env, &sp, &err) == OMNI_VAULT_BLOCK_AWAIT)                                   // | || [B.2.1] B4_GO   ||
      && (omni_vault_envelope_complete(&env, false, &err) == OMNI_VAULT_BLOCK_AWAIT)                                 // | || [B.2.1] B4_AW   ||
      && (omni_vault_envelope_complete(&env, true, &err) == OMNI_VAULT_BLOCK_ROLLBACK);                              // | || [B.2.1] B4_RB   ||
  sp.block_id = (uint8_t)OMNI_VAULT_BLK_CLOSING;                                                                     // | || [B.2.1] B5_ID   ||
  sp.line_start = OMNI_CVLT_LINE_90;                                                                                 // | || [B.2.1] B5_ST   ||
  sp.line_end = OMNI_CVLT_LINE_100;                                                                                  // | || [B.2.1] B5_EN   ||
  ok = ok && (omni_vault_block_advance(&env, &sp, &err) == OMNI_VAULT_BLOCK_PROCEED)                                 // | || [B.2.1] B5_GO   ||
      && (omni_vault_envelope_complete(&env, true, &err) == OMNI_VAULT_BLOCK_PROCEED);                               // | || [B.2.1] B5_OK   ||
  ok = ok && (omni_vault_envelope_get_span(&env, (uint8_t)OMNI_VAULT_BLK_BODY, &sp_out, &err)                        // | || [B.2.1] GS_OK1  ||
              == OMNI_VAULT_BLOCK_PROCEED) && (sp_out.line_start == OMNI_CVLT_LINE_50)                               // | || [B.2.1] GS_OK2  ||
      && (omni_vault_block_find_line(&env, OMNI_CVLT_LINE_55, &found_bid, &err)                                      // | || [B.2.1] FL_OK1  ||
          == OMNI_VAULT_BLOCK_PROCEED) && (found_bid == (uint8_t)OMNI_VAULT_BLK_BODY)                                // | || [B.2.1] FL_OK2  ||
      && (omni_vault_block_find_line(&env, OMNI_CVLT_LINE_200, &found_bid, &err)                                     // | || [B.2.1] FL_AW1  ||
          == OMNI_VAULT_BLOCK_AWAIT)                                                                                 // | || [B.2.1] FL_AW2  ||
      && (omni_vault_block_parse_banner(OMNI_CVLT_BANNER_B3, OMNI_CVLT_BANNER_B3_LEN, &found_bid,                    // | || [B.2.1] PB_OK1  ||
                                        &err) == OMNI_VAULT_BLOCK_PROCEED)                                           // | || [B.2.1] PB_OK2  ||
      && (found_bid == (uint8_t)OMNI_VAULT_BLK_BODY)                                                                 // | || [B.2.1] PB_OK3  ||
      && (omni_vault_block_parse_banner(OMNI_CVLT_BANNER_NO, OMNI_CVLT_BANNER_NO_LEN, &found_bid,                    // | || [B.2.1] PB_NO1  ||
                                        &err) == OMNI_VAULT_BLOCK_AWAIT);                                            // | || [B.2.1] PB_NO2  ||
  flp.everyday_line_start = OMNI_CVLT_LINE_50;                                                                       // | || [B.2.1] FL_ES   ||
  flp.everyday_line_count = OMNI_CVLT_FLIP_LINES_2;                                                                  // | || [B.2.1] FL_EC   ||
  flp.systems_line_start = OMNI_CVLT_LINE_60;                                                                        // | || [B.2.1] FL_SS   ||
  flp.systems_line_count = OMNI_CVLT_FLIP_LINES_2;                                                                   // | || [B.2.1] FL_SC   ||
  flp.audience_mask = OMNI_CVLT_FLIP_AUD_BOTH;                                                                       // | || [B.2.1] FL_AM   ||
  flp.z_plane = (int8_t)OMNI_VAULT_Z_SANCTUARY;                                                                      // | || [B.2.1] FL_ZP   ||
  ok = ok && (omni_vault_flip_stone_validate(&flp, &err) == OMNI_VAULT_SIGNET_PROCEED);                              // | || [B.2.1] FL_OK   ||
  flp.systems_line_start = OMNI_CVLT_OVLP_LN;                                                                        // | || [B.2.1] FL_OV0  ||
  ok = ok && (omni_vault_flip_stone_validate(&flp, &err) == OMNI_VAULT_SIGNET_ROLLBACK)                              // | || [B.2.1] FL_OV1  ||
      && (err == (uint16_t)OMNI_VAULT_SIGNET_ERR_FLIP_OR_REV);                                                       // | || [B.2.1] FL_OV2  ||
  flp.systems_line_start = OMNI_CVLT_LINE_60;                                                                        // | || [B.2.1] FL_RST  ||
  flp.audience_mask = OMNI_CVLT_FLIP_AUD_ONE;                                                                        // | || [B.2.1] FL_BD1  ||
  ok = ok && (omni_vault_flip_stone_validate(&flp, &err) == OMNI_VAULT_SIGNET_ROLLBACK)                              // | || [B.2.1] FL_BD2  ||
      && (err == (uint16_t)OMNI_VAULT_SIGNET_ERR_FLIP_OR_REV);                                                       // | || [B.2.1] FL_BD3  ||
  flp.audience_mask = OMNI_CVLT_FLIP_AUD_BOTH;                                                                       // | || [B.2.1] FL_RS2  ||
  sig.block1_line_start = OMNI_CVLT_ONE_U;                                                                           // | || [B.2.1] SG_ST   ||
  sig.block1_line_end = OMNI_CVLT_LINE_70;                                                                           // | || [B.2.1] SG_EN   ||
  sig.tag_mask = (uint16_t)OMNI_VAULT_SIGNET_CORE_MASK;                                                              // | || [B.2.1] SG_TM   ||
  sig.interface_rev = (uint16_t)OMNI_CVLT_TEST_REV;                                                                  // | || [B.2.1] SG_RV   ||
  sig.tag_count = OMNI_CVLT_TAG_CNT_12;                                                                              // | || [B.2.1] SG_TC   ||
  sig.seal_version = (uint8_t)OMNI_VAULT_SIGNET_SEAL_VER_V2;                                                         // | || [B.2.1] SG_SV   ||
  sig.wx_safe = 1U;                                                                                                  // | || [B.2.1] SG_WX   ||
  sig.flip_stone_ok = 0U;                                                                                            // | || [B.2.1] SG_FO0  ||
  ok = ok && (omni_vault_signet_bind_flip_stone(&sig, &flp, (uint8_t)OMNI_VAULT_SIGNET_MIN_TAGS_ABS,                 // | || [B.2.1] SB_OK1  ||
                                                &err) == OMNI_VAULT_SIGNET_PROCEED)                                  // | || [B.2.1] SB_OK2  ||
      && (sig.flip_stone_ok == 1U);                                                                                  // | || [B.2.1] SB_OK3  ||
  flp.systems_line_start = OMNI_CVLT_OOB_LN;                                                                         // | || [B.2.1] SB_OOB0 ||
  sig.flip_stone_ok = 0U;                                                                                            // | || [B.2.1] SB_OOB1 ||
  ok = ok && (omni_vault_signet_bind_flip_stone(&sig, &flp, (uint8_t)OMNI_VAULT_SIGNET_MIN_TAGS_ABS,                 // | || [B.2.1] SB_OOB2 ||
                                                &err) == OMNI_VAULT_SIGNET_ROLLBACK)                                 // | || [B.2.1] SB_OOB3 ||
      && (sig.flip_stone_ok == 0U);                                                                                  // | || [B.2.1] SB_OOB4 ||
  sig.flip_stone_ok = 1U;                                                                                            // | || [B.2.1] SG_FO   ||
  ok = ok && (omni_vault_signet_classify_tag(OMNI_CVLT_TAG_ID, OMNI_CVLT_TAG_ID_LEN, &tag_bit)                       // | || [B.2.1] CT_ID1  ||
              == OMNI_VAULT_SIGNET_PROCEED) && (tag_bit == (uint16_t)OMNI_SIGNET_TAG_ID)                             // | || [B.2.1] CT_ID2  ||
      && (omni_vault_signet_classify_tag(OMNI_CVLT_TAG_SEAL, OMNI_CVLT_TAG_SEAL_LEN, &tag_bit)                       // | || [B.2.1] CT_SL1  ||
          == OMNI_VAULT_SIGNET_PROCEED) && (tag_bit == (uint16_t)OMNI_SIGNET_TAG_SCRIPTURE_SEAL)                     // | || [B.2.1] CT_SL2  ||
      && (omni_vault_signet_classify_tag(OMNI_CVLT_TAG_EXT, OMNI_CVLT_TAG_EXT_LEN, &tag_bit)                         // | || [B.2.1] CT_EX1  ||
          == OMNI_VAULT_SIGNET_AWAIT) && (tag_bit == 0U)                                                             // | || [B.2.1] CT_EX2  ||
      && (omni_vault_signet_classify_tag(OMNI_CVLT_TAG_BAD, OMNI_CVLT_TAG_BAD_LEN, &tag_bit)                         // | || [B.2.1] CT_BD1  ||
          == OMNI_VAULT_SIGNET_ROLLBACK);                                                                            // | || [B.2.1] CT_BD2  ||
  ok = ok && (omni_vault_signet_validate(&sig, (uint8_t)OMNI_VAULT_SIGNET_MIN_TAGS_ABS, &err)                        // | || [B.2.1] SG_OK1  ||
              == OMNI_VAULT_SIGNET_PROCEED);                                                                         // | || [B.2.1] SG_OK2  ||
  sig.tag_mask = OMNI_CVLT_BAD_TAG_MASK;                                                                             // | || [B.2.1] SG_BD0  ||
  ok = ok && (omni_vault_signet_validate(&sig, (uint8_t)OMNI_VAULT_SIGNET_MIN_TAGS_ABS, &err)                        // | || [B.2.1] SG_BD1  ||
              == OMNI_VAULT_SIGNET_ROLLBACK)                                                                         // | || [B.2.1] SG_BD2  ||
      && (err == (uint16_t)OMNI_VAULT_SIGNET_ERR_MISSING_TAG);                                                       // | || [B.2.1] SG_BD3  ||
  return ok;                                                                                                       // ==| || [B.2.1] S2_RET  ||
}                                                                                                                    // | || [B.2.1] END_S2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: <Triangle> Leaf 3: 32B Covenant Actor, @-8 48b Rights & Daniel Sabbath Refusal | Z=0 COVENANT ]--------+ || [B.3] COVENANT  ||
// || | DOC: WHAT - Verifies 32B CovenantActorPod, monotone rights attenuation, hi16/quarantine traps & Sabbath HALT.   | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Proves uncoerced Daniel Vision-Weighing (+1/0/-1/-2) & @-8 48-bit rights attenuation fail closed.   | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Runs parent->child attenuation, privilege escalation trap, hi16 trap & all 4 Daniel dispositions.   | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: 32B Actor Validation, Rights Attenuation & Daniel Vision-Weighing Suite ]-------------------------- | || [B.3.1] COV_FN  ||
/** @brief Suite 3: verify 32B CovenantActorPod, @-8 48b attenuation, hi16 traps & Sabbath HALT. */                  // | || [B.3.1] DOC_S3  ||
OMNI_NODISCARD static inline bool c_vault_test_leaf3_covenant_(void) OMNI_NOEXCEPT {                                 // | || [B.3.1] FN_S3   ||
  omnicode_covenant_actor_pod_t parent;                                                                              // | || [B.3.1] PAR_P   ||
  omnicode_covenant_actor_pod_t child;                                                                               // | || [B.3.1] CHD_P   ||
  omnicode_covenant_actor_pod_t drv;                                                                                 // | || [B.3.1] DRV_P   ||
  omnicode_covenant_actor_pod_t bad_act;                                                                             // | || [B.3.1] BAD_P   ||
  uint16_t err = 0U;                                                                                                 // | || [B.3.1] ERR_V   ||
  bool ok = true;                                                                                                    // | || [B.3.1] OK_V    ||
  omni_zero_bytes(&parent, sizeof(parent));                                                                          // | || [B.3.1] Z_PAR   ||
  omni_zero_bytes(&child, sizeof(child));                                                                            // | || [B.3.1] Z_CHD   ||
  omni_zero_bytes(&drv, sizeof(drv));                                                                                // | || [B.3.1] Z_DRV   ||
  parent.rights_mask_48 = OMNI_CVLT_PARENT_RIG;                                                                      // | || [B.3.1] P_RIG   ||
  parent.actor_id = OMNI_CVLT_ACTOR_OP_ID;                                                                           // | || [B.3.1] P_ID    ||
  parent.scope_limb_mask = (uint16_t)OMNI_VAULT_BEDROCK_LIMB_BIT;                                                    // | || [B.3.1] P_LMB   ||
  parent.actor_kind = (uint8_t)OMNI_COVENANT_ACTOR_CPI_SI_PARTNER;                                                   // | || [B.3.1] P_KND   ||
  parent.attribution_border = (uint8_t)OMNI_BORDER_LAW_ANGLE;                                                        // | || [B.3.1] P_BRD   ||
  parent.honest_light_heard = 1U;                                                                                    // | || [B.3.1] P_LGT   ||
  parent.vision_disposition = (int8_t)OMNI_VISION_FAITHFUL_AID;                                                      // | || [B.3.1] P_VIS   ||
  parent.delegation_depth = 0U;                                                                                      // | || [B.3.1] P_DEP   ||
  parent.audit_epoch = 1U;                                                                                           // | || [B.3.1] P_EPC   ||
  child = parent;                                                                                                    // | || [B.3.1] C_CPY   ||
  child.rights_mask_48 = OMNI_CVLT_CHILD_RIG;                                                                        // | || [B.3.1] C_RIG   ||
  child.actor_id = OMNI_CVLT_ACTOR_SUB_ID;                                                                           // | || [B.3.1] C_ID    ||
  child.actor_kind = (uint8_t)OMNI_COVENANT_ACTOR_SUBAGENT_SCOPED;                                                   // | || [B.3.1] C_KND   ||
  child.attribution_border = (uint8_t)OMNI_BORDER_MARGIN_PAREN;                                                      // | || [B.3.1] C_BRD   ||
  child.delegation_depth = 1U;                                                                                       // | || [B.3.1] C_DEP   ||
  ok = ok && (omni_vault_covenant_validate_actor(&parent, &err) == OMNI_VAULT_COVENANT_PROCEED)                      // | || [B.3.1] VA_PAR  ||
      && (omni_vault_covenant_validate_actor(&child, &err) == OMNI_VAULT_COVENANT_PROCEED)                           // | || [B.3.1] VA_CHD  ||
      && (omni_vault_covenant_check_attenuation(&parent, &child, &err)                                               // | || [B.3.1] AT_OK1  ||
          == OMNI_VAULT_COVENANT_PROCEED);                                                                           // | || [B.3.1] AT_OK2  ||
  bad_act = child;                                                                                                   // | || [B.3.1] ESC_0   ||
  bad_act.rights_mask_48 = OMNI_CVLT_ESCAL_RIG;                                                                      // | || [B.3.1] ESC_1   ||
  ok = ok && (omni_vault_covenant_check_attenuation(&parent, &bad_act, &err)                                         // | || [B.3.1] ESC_2   ||
              == OMNI_VAULT_COVENANT_ROLLBACK)                                                                       // | || [B.3.1] ESC_3   ||
      && (err == (uint16_t)OMNI_VAULT_COVENANT_ERR_RIGHTS_ESCAL);                                                    // | || [B.3.1] ESC_4   ||
  bad_act = parent;                                                                                                  // | || [B.3.1] HI_0    ||
  bad_act.rights_mask_48 = OMNI_VAULT_VEC_RIGHTS_HI16_BAD;                                                           // | || [B.3.1] HI_1    ||
  ok = ok && (omni_vault_covenant_validate_actor(&bad_act, &err) == OMNI_VAULT_COVENANT_ROLLBACK)                    // | || [B.3.1] HI_2    ||
      && (err == (uint16_t)OMNI_VAULT_COVENANT_ERR_RIGHTS_ESCAL);                                                    // | || [B.3.1] HI_3    ||
  bad_act = parent;                                                                                                  // | || [B.3.1] QRN_0   ||
  bad_act.actor_kind = (uint8_t)OMNI_COVENANT_ACTOR_QUARANTINE;                                                      // | || [B.3.1] QRN_1   ||
  ok = ok && (omni_vault_covenant_validate_actor(&bad_act, &err) == OMNI_VAULT_COVENANT_ROLLBACK);                   // | || [B.3.1] QRN_2   ||
  ok = ok && (omni_vault_covenant_weigh(&parent, (int8_t)OMNI_VISION_FAITHFUL_AID, &err)                             // | || [B.3.1] WG_P1   ||
              == OMNI_VAULT_COVENANT_PROCEED)                                                                        // | || [B.3.1] WG_P1B  ||
      && (omni_vault_covenant_weigh(&parent, (int8_t)OMNI_VISION_REASON_TOGETHER, &err)                              // | || [B.3.1] WG_0    ||
          == OMNI_VAULT_COVENANT_AWAIT)                                                                              // | || [B.3.1] WG_0B   ||
      && (err == (uint16_t)OMNI_VAULT_COVENANT_ERR_REASON_AWAIT)                                                     // | || [B.3.1] WG_0E   ||
      && (omni_vault_covenant_weigh(&parent, (int8_t)OMNI_VISION_BOUNDARY_COUNSEL, &err)                             // | || [B.3.1] WG_N1   ||
          == OMNI_VAULT_COVENANT_ROLLBACK)                                                                           // | || [B.3.1] WG_N1B  ||
      && (omni_vault_covenant_weigh(&parent, (int8_t)OMNI_VISION_SABBATH_REFUSAL, &err)                              // | || [B.3.1] WG_N2   ||
          == OMNI_VAULT_COVENANT_HALT)                                                                               // | || [B.3.1] WG_N2B  ||
      && (err == (uint16_t)OMNI_VAULT_COVENANT_ERR_LOCK_SABBATH);                                                    // | || [B.3.1] WG_N2E  ||
  parent.flags = (uint8_t)((unsigned int)OMNI_COVENANT_FLAG_OFFLINE_SUBSTRATE                                        // | || [B.3.1] FL_OK0  ||
                           | (unsigned int)OMNI_COVENANT_FLAG_FROZEN_PREFIX_KV                                       // | || [B.3.1] FL_OK1  ||
                           | (unsigned int)OMNI_COVENANT_FLAG_REEL_INTERLOCKED);                                     // | || [B.3.1] FL_OK2  ||
  ok = ok && (omni_vault_covenant_validate_actor(&parent, &err) == OMNI_VAULT_COVENANT_PROCEED);                     // | || [B.3.1] FL_OK3  ||
  bad_act = parent;                                                                                                  // | || [B.3.1] FL_BD0  ||
  bad_act.flags = OMNI_CVLT_COV_BAD_FLAG;                                                                            // | || [B.3.1] FL_BD1  ||
  ok = ok && (omni_vault_covenant_validate_actor(&bad_act, &err) == OMNI_VAULT_COVENANT_ROLLBACK)                    // | || [B.3.1] FL_BD2  ||
      && (err == (uint16_t)OMNI_VAULT_COVENANT_ERR_ACTOR_LIGHT);                                                     // | || [B.3.1] FL_BD3  ||
  ok = ok && (omni_vault_covenant_derive_subagent(                                                                   // | || [B.3.1] DS_OK1  ||
                  &parent, OMNI_CVLT_COV_SUB_ID, OMNI_CVLT_CHILD_RIG,                                                // | || [B.3.1] DS_OK2  ||
                  (uint16_t)OMNI_VAULT_BEDROCK_LIMB_BIT, (uint8_t)OMNI_BORDER_MARGIN_PAREN, &drv,                    // | || [B.3.1] DS_OK3  ||
                  &err) == OMNI_VAULT_COVENANT_PROCEED)                                                              // | || [B.3.1] DS_OK4  ||
      && (drv.delegation_depth == 1U) && (drv.flags == parent.flags)                                                 // | || [B.3.1] DS_OK5  ||
      && (omni_vault_covenant_derive_subagent(                                                                       // | || [B.3.1] DS_ES1  ||
              &parent, OMNI_CVLT_COV_SUB_ID, OMNI_CVLT_ESCAL_RIG,                                                    // | || [B.3.1] DS_ES2  ||
              (uint16_t)OMNI_VAULT_BEDROCK_LIMB_BIT, (uint8_t)OMNI_BORDER_MARGIN_PAREN, &drv, &err)                  // | || [B.3.1] DS_ES3  ||
          == OMNI_VAULT_COVENANT_ROLLBACK)                                                                           // | || [B.3.1] DS_ES4  ||
      && (err == (uint16_t)OMNI_VAULT_COVENANT_ERR_RIGHTS_ESCAL);                                                    // | || [B.3.1] DS_ES5  ||
  ok = ok && (omni_vault_covenant_check_right(&drv, OMNI_CVLT_COV_REQ_RIG,                                           // | || [B.3.1] CR_P1   ||
                                              (uint16_t)OMNI_VAULT_BEDROCK_LIMB_BIT, &err)                           // | || [B.3.1] CR_P2   ||
              == OMNI_VAULT_COVENANT_PROCEED)                                                                        // | || [B.3.1] CR_P3   ||
      && (omni_vault_covenant_check_right(&drv, OMNI_CVLT_COV_MISS_RIG,                                              // | || [B.3.1] CR_R1   ||
                                          (uint16_t)OMNI_VAULT_BEDROCK_LIMB_BIT, &err)                               // | || [B.3.1] CR_R2   ||
          == OMNI_VAULT_COVENANT_ROLLBACK)                                                                           // | || [B.3.1] CR_R3   ||
      && (err == (uint16_t)OMNI_VAULT_COVENANT_ERR_RIGHTS_ESCAL);                                                    // | || [B.3.1] CR_R4   ||
  drv.vision_disposition = (int8_t)OMNI_VISION_REASON_TOGETHER;                                                      // | || [B.3.1] CR_A0   ||
  ok = ok && (omni_vault_covenant_check_right(&drv, OMNI_CVLT_COV_REQ_RIG,                                           // | || [B.3.1] CR_A1   ||
                                              (uint16_t)OMNI_VAULT_BEDROCK_LIMB_BIT, &err)                           // | || [B.3.1] CR_A2   ||
              == OMNI_VAULT_COVENANT_AWAIT)                                                                          // | || [B.3.1] CR_A3   ||
      && (err == (uint16_t)OMNI_VAULT_COVENANT_ERR_REASON_AWAIT);                                                    // | || [B.3.1] CR_A4   ||
  drv.vision_disposition = (int8_t)OMNI_VISION_SABBATH_REFUSAL;                                                      // | || [B.3.1] CR_H0   ||
  ok = ok && (omni_vault_covenant_check_right(&drv, OMNI_CVLT_COV_REQ_RIG,                                           // | || [B.3.1] CR_H1   ||
                                              (uint16_t)OMNI_VAULT_BEDROCK_LIMB_BIT, &err)                           // | || [B.3.1] CR_H2   ||
              == OMNI_VAULT_COVENANT_HALT)                                                                           // | || [B.3.1] CR_H3   ||
      && (err == (uint16_t)OMNI_VAULT_COVENANT_ERR_LOCK_SABBATH)                                                     // | || [B.3.1] CR_H4   ||
      && (omni_vault_covenant_derive_subagent(                                                                       // | || [B.3.1] DS_H1   ||
              &drv, OMNI_CVLT_COV_SUB_ID, OMNI_CVLT_COV_REQ_RIG,                                                     // | || [B.3.1] DS_H2   ||
              (uint16_t)OMNI_VAULT_BEDROCK_LIMB_BIT, (uint8_t)OMNI_BORDER_MARGIN_PAREN, &bad_act,                    // | || [B.3.1] DS_H3   ||
              &err) == OMNI_VAULT_COVENANT_HALT);                                                                    // | || [B.3.1] DS_H4   ||
  return ok;                                                                                                       // ==| || [B.3.1] S3_RET  ||
}                                                                                                                    // | || [B.3.1] END_S3  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// || +---[ B.4: {Circle} Leaves 4..5: VX02 Scripture Capsule/Witness & 143-Col .tablet Wire | Z=0 UPPER_LEAVES ]-------+ || [B.4] L4_5      ||
// || | DOC: WHAT - Verifies VX02 Gen1..Rev22 bijection, 64B 0x20000 capsule, 72B triadic witness & 143-col .tablet.    | || [B.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Track 3 Scripture coordinates, real parsed V2 seals & passive wire framing hold exact.     | || [B.4] DOC_WHY   ||
// || | DOC: HOW  - Exercises VX02 round-trips, real omni_seal_v2_parse(), 143-byte rail lines, ROOM & pipe rows.       | || [B.4] DOC_HOW   ||
// || | ---[ B.4.1: Leaf 4 Scripture VX02/Capsule/Witness & Leaf 5 Passive .tablet Wire Verification ]----------------- | || [B.4.1] L4_5_FN ||
/** @brief Suite 4: verify Leaf 4 VX02/64B capsule/72B witness & Leaf 5 143-col .tablet wire. */                     // | || [B.4.1] DOC_S4  ||
OMNI_NODISCARD static inline bool c_vault_test_leaves4_to_5_(void) OMNI_NOEXCEPT {                                   // | || [B.4.1] FN_S4   ||
  omnicode_verse_coord_t vc_g1;                                                                                      // | || [B.4.1] VC_G1   ||
  omnicode_verse_coord_t vc_244;                                                                                     // | || [B.4.1] VC_244  ||
  omnicode_verse_coord_t vc_r22;                                                                                     // | || [B.4.1] VC_R22  ||
  omnicode_verse_coord_t vc_rt;                                                                                      // | || [B.4.1] VC_RT   ||
  omnicode_vx02_coord_t vx;                                                                                          // | || [B.4.1] VX_POD  ||
  omnicode_vx02_capsule_hdr_t cap;                                                                                   // | || [B.4.1] CAP_POD ||
  omnicode_triadic_witness_pod_t wit;                                                                                // | || [B.4.1] WIT_POD ||
  omnicode_triadic_witness_pod_t wit_mk;                                                                             // | || [B.4.1] WMK_POD ||
  omnicode_seal_v2_pod_t seal_v2;                                                                                    // | || [B.4.1] SL_POD  ||
  char line_buf[OMNI_VAULT_WIRE_COLS_ABS];                                                                           // | || [B.4.1] LN_BUF  ||
  uint8_t cap_pay[OMNI_CVLT_CAP_PAY_LEN] = {0};                                                                      // | || [B.4.1] CP_PAY  ||
  const char *sp_ptr = OMNI_NULL;                                                                                    // | || [B.4.1] SP_PTR  ||
  size_t sp_len = 0U;                                                                                                // | || [B.4.1] SP_LEN  ||
  uint8_t d_kw = 0U;                                                                                                 // | || [B.4.1] DKW_V   ||
  uint8_t d_wt = 0U;                                                                                                 // | || [B.4.1] DWT_V   ||
  uint16_t maj = 0U;                                                                                                 // | || [B.4.1] MAJ_V   ||
  uint16_t minv = 0U;                                                                                                // | || [B.4.1] MIN_V   ||
  uint16_t err = 0U;                                                                                                 // | || [B.4.1] ERR_V   ||
  bool ok = true;                                                                                                    // | || [B.4.1] OK_V    ||
  omni_zero_bytes(&vc_g1, sizeof(vc_g1));                                                                            // | || [B.4.1] Z_G1    ||
  omni_zero_bytes(&vc_244, sizeof(vc_244));                                                                          // | || [B.4.1] Z_244   ||
  omni_zero_bytes(&vc_r22, sizeof(vc_r22));                                                                          // | || [B.4.1] Z_R22   ||
  omni_zero_bytes(&vc_rt, sizeof(vc_rt));                                                                            // | || [B.4.1] Z_RT    ||
  omni_zero_bytes(&vx, sizeof(vx));                                                                                  // | || [B.4.1] Z_VX    ||
  omni_zero_bytes(&cap, sizeof(cap));                                                                                // | || [B.4.1] Z_CAP   ||
  omni_zero_bytes(&wit, sizeof(wit));                                                                                // | || [B.4.1] Z_WIT   ||
  omni_zero_bytes(&wit_mk, sizeof(wit_mk));                                                                          // | || [B.4.1] Z_WMK   ||
  omni_zero_bytes(&seal_v2, sizeof(seal_v2));                                                                        // | || [B.4.1] Z_SL    ||
  ok = ok && (omni_vault_verse_coord_make(                                                                           // | || [B.4.1] MK_G1   ||
                  (uint16_t)OMNI_VAULT_VEC_G1_ORD, OMNI_CVLT_TAG_KJV, 1U, &vc_g1, &err)                              // | || [B.4.1] MK_G1B  ||
              == OMNI_VAULT_TYPES_PROCEED)                                                                           // | || [B.4.1] MK_G1C  ||
      && (omni_vault_verse_coord_make(OMNI_CVLT_ORD_244, OMNI_CVLT_TAG_WEB, 1U, &vc_244, &err)                       // | || [B.4.1] MK_244  ||
          == OMNI_VAULT_TYPES_PROCEED)                                                                               // | || [B.4.1] MK_244B ||
      && (omni_vault_verse_coord_make(                                                                               // | || [B.4.1] MK_R22  ||
              (uint16_t)OMNI_VAULT_SCRIPTURE_CANON_VERSES_ABS, OMNI_CVLT_TAG_3RD, 1U, &vc_r22, &err)                 // | || [B.4.1] MK_R22B ||
          == OMNI_VAULT_TYPES_PROCEED)                                                                               // | || [B.4.1] MK_R22C ||
      && (omni_vault_scripture_to_vx02(&vc_g1, &vx, &err) == OMNI_VAULT_SCRIPTURE_PROCEED)                           // | || [B.4.1] VX_G1   ||
      && (vx.cube_idx == 0U) && (vx.anchor_idx == 0U) && (vx.pos_in_anchor == 0U)                                    // | || [B.4.1] VX_G1V  ||
      && (omni_vault_scripture_to_vx02(&vc_244, &vx, &err) == OMNI_VAULT_SCRIPTURE_PROCEED)                          // | || [B.4.1] VX_244  ||
      && (vx.cube_idx == (uint16_t)OMNI_VAULT_VEC_244_CUBE) && (vx.anchor_idx == 0U)                                 // | || [B.4.1] VX_244V ||
      && (omni_vault_scripture_to_vx02(&vc_r22, &vx, &err) == OMNI_VAULT_SCRIPTURE_PROCEED)                          // | || [B.4.1] VX_R22  ||
      && (vx.cube_idx == (uint16_t)OMNI_VAULT_VEC_R22_CUBE)                                                          // | || [B.4.1] VX_R22V ||
      && (omni_vault_scripture_from_vx02(&vx, OMNI_CVLT_TAG_3RD, 1U, &vc_rt, &err)                                   // | || [B.4.1] VX_RT1  ||
          == OMNI_VAULT_SCRIPTURE_PROCEED)                                                                           // | || [B.4.1] VX_RT2  ||
      && (vc_rt.ordinal == (uint16_t)OMNI_VAULT_SCRIPTURE_CANON_VERSES_ABS);                                         // | || [B.4.1] VX_RT3  ||
  cap.magic = (uint32_t)OMNI_VAULT_SCRIPTURE_VX02_MAGIC;                                                             // | || [B.4.1] CP_MG   ||
  cap.rom_landmark = (uint32_t)OMNI_VAULT_SCRIPTURE_ROM_LANDMARK;                                                    // | || [B.4.1] CP_LN   ||
  cap.payload_bytes = OMNI_CVLT_CAP_PAY;                                                                             // | || [B.4.1] CP_PY   ||
  cap.crc32_guard = OMNI_CVLT_CAP_CRC;                                                                               // | || [B.4.1] CP_CR   ||
  cap.interface_rev = (uint16_t)OMNI_CVLT_TEST_REV;                                                                  // | || [B.4.1] CP_RV   ||
  cap.canon_verses = (uint16_t)OMNI_VAULT_SCRIPTURE_CANON_VERSES_ABS;                                                // | || [B.4.1] CP_VR   ||
  cap.cube_count = (uint16_t)OMNI_VAULT_SCRIPTURE_CUBE_COUNT;                                                        // | || [B.4.1] CP_CB   ||
  cap.cube_stride = (uint16_t)OMNI_VAULT_SCRIPTURE_CUBE_STRIDE;                                                      // | || [B.4.1] CP_ST   ||
  cap.anchor_stride = (uint8_t)OMNI_VAULT_SCRIPTURE_ANCHOR_STRIDE;                                                   // | || [B.4.1] CP_AN   ||
  cap.seal_version = (uint8_t)OMNI_VAULT_SCRIPTURE_SEAL_VER_V2;                                                      // | || [B.4.1] CP_SV   ||
  ok = ok && (omni_vault_scripture_validate_capsule(                                                                 // | || [B.4.1] CP_OK1  ||
                  &cap, (uint32_t)OMNI_VAULT_SCRIPTURE_ROM_LANDMARK, &err)                                           // | || [B.4.1] CP_OK2  ||
              == OMNI_VAULT_SCRIPTURE_PROCEED)                                                                       // | || [B.4.1] CP_OK3  ||
      && (omni_vault_scripture_validate_capsule(&cap, OMNI_CVLT_BAD_LND, &err)                                       // | || [B.4.1] CP_BD1  ||
          == OMNI_VAULT_SCRIPTURE_ROLLBACK)                                                                          // | || [B.4.1] CP_BD2  ||
      && (err == (uint16_t)OMNI_VAULT_SCRIPTURE_ERR_ORD_LANDMARK);                                                   // | || [B.4.1] CP_BD3  ||
  ok = ok && (omni_memcpy_bytes(cap_pay, OMNI_CVLT_CAP_PAY_STR, OMNI_CVLT_CAP_PAY_LEN)                               // | || [B.4.1] VP_CP1  ||
              == OMNI_BYTES_PROCEED);                                                                                // | || [B.4.1] VP_CP2  ||
  cap.payload_bytes = (uint32_t)OMNI_CVLT_CAP_PAY_LEN;                                                               // | || [B.4.1] VP_LN   ||
  cap.crc32_guard = omni_crc32_ieee(cap_pay, OMNI_CVLT_CAP_PAY_LEN);                                                 // | || [B.4.1] VP_CRC  ||
  ok = ok && (omni_vault_scripture_verify_capsule_payload(                                                           // | || [B.4.1] VP_OK1  ||
                  &cap, (uint32_t)OMNI_VAULT_SCRIPTURE_ROM_LANDMARK, cap_pay, OMNI_CVLT_CAP_PAY_LEN,                 // | || [B.4.1] VP_OK2  ||
                  &err) == OMNI_VAULT_SCRIPTURE_PROCEED);                                                            // | || [B.4.1] VP_OK3  ||
  cap_pay[0] ^= 1U;                                                                                                  // | || [B.4.1] VP_FLP  ||
  ok = ok && (omni_vault_scripture_verify_capsule_payload(                                                           // | || [B.4.1] VP_BD1  ||
                  &cap, (uint32_t)OMNI_VAULT_SCRIPTURE_ROM_LANDMARK, cap_pay, OMNI_CVLT_CAP_PAY_LEN,                 // | || [B.4.1] VP_BD2  ||
                  &err) == OMNI_VAULT_SCRIPTURE_ROLLBACK)                                                            // | || [B.4.1] VP_BD3  ||
      && (err == (uint16_t)OMNI_VAULT_SCRIPTURE_ERR_CAPSULE_WIT);                                                    // | || [B.4.1] VP_BD4  ||
  wit.kjv = vc_g1;                                                                                                   // | || [B.4.1] WT_KJV  ||
  wit.web = vc_244;                                                                                                  // | || [B.4.1] WT_WEB  ||
  wit.third_key = vc_r22;                                                                                            // | || [B.4.1] WT_3RD  ||
  ok = ok && (omni_seal_v2_parse(k_cvlt_seal_ascii, OMNI_CVLT_SEAL_LEN, &wit.seal_v2)                                // | || [B.4.1] WT_PR1  ||
              == OMNI_SEAL_PROCEED)                                                                                  // | || [B.4.1] WT_PR2  ||
      && (omni_vault_scripture_validate_witness(&wit, &err) == OMNI_VAULT_SCRIPTURE_PROCEED);                        // | || [B.4.1] WT_OK   ||
  seal_v2 = wit.seal_v2;                                                                                             // | || [B.4.1] WM_SL   ||
  ok = ok && (omni_vault_scripture_witness_make((uint16_t)OMNI_VAULT_VEC_G1_ORD, OMNI_CVLT_ORD_244,                  // | || [B.4.1] WM_OK1  ||
                                                (uint16_t)OMNI_VAULT_SCRIPTURE_CANON_VERSES_ABS,                     // | || [B.4.1] WM_OK2  ||
                                                &seal_v2, &wit_mk, &err)                                             // | || [B.4.1] WM_OK3  ||
              == OMNI_VAULT_SCRIPTURE_PROCEED)                                                                       // | || [B.4.1] WM_OK4  ||
      && ((wit_mk.kjv.flags & (uint8_t)OMNI_VERSE_COORD_FLAG_SEALED) != 0U)                                          // | || [B.4.1] WM_FLG  ||
      && (omni_vault_scripture_witness_span5d(&wit_mk, &d_kw, &d_wt, &err)                                           // | || [B.4.1] WS_OK1  ||
          == OMNI_VAULT_SCRIPTURE_PROCEED) && (d_kw == 0U) && (d_wt > 0U);                                           // | || [B.4.1] WS_OK2  ||
  wit.web.translation_tag = OMNI_CVLT_TAG_KJV;                                                                       // | || [B.4.1] WT_BD0  ||
  ok = ok && (omni_vault_scripture_validate_witness(&wit, &err) == OMNI_VAULT_SCRIPTURE_ROLLBACK)                    // | || [B.4.1] WT_BD1  ||
      && (err == (uint16_t)OMNI_VAULT_SCRIPTURE_ERR_CAPSULE_WIT);                                                    // | || [B.4.1] WT_BD2  ||
  ok = ok && (omni_memset_bytes(line_buf, (uint8_t)' ', sizeof(line_buf)) == OMNI_BYTES_PROCEED);                    // | || [B.4.1] WR_FIL  ||
  line_buf[OMNI_WIRE_OFF_L0] = '|';                                                                                  // | || [B.4.1] WR_L0   ||
  line_buf[OMNI_WIRE_OFF_L1] = '|';                                                                                  // | || [B.4.1] WR_L1   ||
  line_buf[OMNI_WIRE_OFF_DIV0] = '|';                                                                                // | || [B.4.1] WR_D0   ||
  line_buf[OMNI_WIRE_OFF_DIV1] = '|';                                                                                // | || [B.4.1] WR_D1   ||
  line_buf[OMNI_WIRE_OFF_R0] = '|';                                                                                  // | || [B.4.1] WR_R0   ||
  line_buf[OMNI_WIRE_OFF_R1] = '|';                                                                                  // | || [B.4.1] WR_R1   ||
  ok = ok && (omni_memcpy_bytes(line_buf + (size_t)OMNI_WIRE_GUTTER_START + 1U, OMNI_CVLT_GT_TAG,                    // | || [B.4.1] WR_GT1  ||
                                OMNI_CVLT_GT_TAG_LEN) == OMNI_BYTES_PROCEED)                                         // | || [B.4.1] WR_GT2  ||
      && (omni_vault_wire_validate_line(line_buf, (size_t)OMNI_VAULT_WIRE_COLS_ABS, &err)                            // | || [B.4.1] WR_OK1  ||
          == OMNI_VAULT_WIRE_PROCEED)                                                                                // | || [B.4.1] WR_OK2  ||
      && (omni_vault_wire_inner_span(line_buf, (size_t)OMNI_VAULT_WIRE_COLS_ABS, &sp_ptr, &sp_len,                   // | || [B.4.1] WR_IN1  ||
                                     &err) == OMNI_VAULT_WIRE_PROCEED)                                               // | || [B.4.1] WR_IN2  ||
      && (sp_len == (size_t)OMNI_WIRE_INNER_LEN)                                                                     // | || [B.4.1] WR_IN3  ||
      && (omni_vault_wire_gutter_span(line_buf, (size_t)OMNI_VAULT_WIRE_COLS_ABS, &sp_ptr, &sp_len,                  // | || [B.4.1] WR_GS1  ||
                                      &err) == OMNI_VAULT_WIRE_PROCEED)                                              // | || [B.4.1] WR_GS2  ||
      && (sp_len == OMNI_CVLT_GT_TAG_LEN)                                                                            // | || [B.4.1] WR_GS3  ||
      && omni_span_bytes_eq(sp_ptr, OMNI_CVLT_GT_TAG, OMNI_CVLT_GT_TAG_LEN)                                          // | || [B.4.1] WR_GS4  ||
      && (omni_vault_wire_validate_pipe_row(line_buf, (size_t)OMNI_VAULT_WIRE_COLS_ABS,                              // | || [B.4.1] WR_PR1  ||
                                            (uint8_t)OMNI_WIRE_MIN_PIPE_COUNT, &err)                                 // | || [B.4.1] WR_PR2  ||
          == OMNI_VAULT_WIRE_ROLLBACK)                                                                               // | || [B.4.1] WR_PR3  ||
      && (err == (uint16_t)OMNI_VAULT_WIRE_ERR_ROOM_SEAL);                                                           // | || [B.4.1] WR_PR4  ||
  line_buf[OMNI_WIRE_OFF_DIV0] = 'X';                                                                                // | || [B.4.1] WR_BD0  ||
  ok = ok && (omni_vault_wire_validate_line(line_buf, (size_t)OMNI_VAULT_WIRE_COLS_ABS, &err)                        // | || [B.4.1] WR_BD1  ||
              == OMNI_VAULT_WIRE_ROLLBACK)                                                                           // | || [B.4.1] WR_BD2  ||
      && (err == (uint16_t)OMNI_VAULT_WIRE_ERR_LINE_COL121)                                                          // | || [B.4.1] WR_BD3  ||
      && (omni_vault_wire_parse_room(OMNI_CVLT_ROOM_STR, OMNI_CVLT_ROOM_LEN, &maj, &minv, &err)                      // | || [B.4.1] WR_RM1  ||
          == OMNI_VAULT_WIRE_PROCEED)                                                                                // | || [B.4.1] WR_RM2  ||
      && (maj == OMNI_CVLT_ROOM_MAJ) && (minv == OMNI_CVLT_ROOM_MIN)                                                 // | || [B.4.1] WR_RM3  ||
      && (omni_vault_wire_parse_room(OMNI_CVLT_ROOM_BAD_STR, OMNI_CVLT_ROOM_BAD_LEN, &maj, &minv,                    // | || [B.4.1] WR_RB1  ||
                                     &err) == OMNI_VAULT_WIRE_ROLLBACK)                                              // | || [B.4.1] WR_RB2  ||
      && (err == (uint16_t)OMNI_VAULT_WIRE_ERR_ROOM_SEAL)                                                            // | || [B.4.1] WR_RB3  ||
      && (omni_vault_wire_parse_room(OMNI_CVLT_ROOM_OVR_STR, OMNI_CVLT_ROOM_OVR_LEN, &maj, &minv,                    // | || [B.4.1] WR_RO1  ||
                                     &err) == OMNI_VAULT_WIRE_ROLLBACK)                                              // | || [B.4.1] WR_RO2  ||
      && (err == (uint16_t)OMNI_VAULT_WIRE_ERR_ROOM_SEAL)                                                            // | || [B.4.1] WR_RO3  ||
      && (omni_vault_wire_validate_pipe_row(                                                                         // | || [B.4.1] WR_PP1  ||
              OMNI_CVLT_PIPE_STR, OMNI_CVLT_PIPE_LEN, (uint8_t)OMNI_WIRE_MIN_PIPE_COUNT, &err)                       // | || [B.4.1] WR_PP2  ||
          == OMNI_VAULT_WIRE_PROCEED)                                                                                // | || [B.4.1] WR_PP3  ||
      && (omni_vault_wire_extract_cell(OMNI_CVLT_PIPE_STR, OMNI_CVLT_PIPE_LEN, OMNI_CVLT_CELL_IDX_3,                 // | || [B.4.1] WR_EC1  ||
                                       &sp_ptr, &sp_len, &err) == OMNI_VAULT_WIRE_PROCEED)                           // | || [B.4.1] WR_EC2  ||
      && (sp_len == OMNI_CVLT_CELL_CODE_LEN)                                                                         // | || [B.4.1] WR_EC3  ||
      && omni_span_bytes_eq(sp_ptr, OMNI_CVLT_CELL_CODE, OMNI_CVLT_CELL_CODE_LEN)                                    // | || [B.4.1] WR_EC4  ||
      && (omni_vault_wire_extract_cell(OMNI_CVLT_PIPE_STR, OMNI_CVLT_PIPE_LEN, OMNI_CVLT_CELL_IDX_4,                 // | || [B.4.1] WR_EB1  ||
                                       &sp_ptr, &sp_len, &err) == OMNI_VAULT_WIRE_ROLLBACK)                          // | || [B.4.1] WR_EB2  ||
      && (err == (uint16_t)OMNI_VAULT_WIRE_ERR_ROOM_SEAL)                                                            // | || [B.4.1] WR_EB3  ||
      && omni_vault_wire_has_v2_seal(k_cvlt_seal_ascii, OMNI_CVLT_SEAL_LEN)                                          // | || [B.4.1] WR_SL1  ||
      && !omni_vault_wire_has_v2_seal(OMNI_CVLT_PLAIN_STR, OMNI_CVLT_PLAIN_LEN);                                     // | || [B.4.1] WR_SL2  ||
  return ok;                                                                                                       // ==| || [B.4.1] S4_RET  ||
}                                                                                                                    // | || [B.4.1] END_S4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.4] END       ||
// ||   + - [ B.5: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.5] WHY       ||
// ||   : For Everyday Builders: Runs four clean Floor 2G checks proving vault framing, 5-Block order, identity badges, : || [B.5] HUMAN     ||
// ||   :   covenant rights, Sabbath conscience refusal, VX02 Scripture & .tablet wire behave cleanly with zero heap.   : || [B.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Executes 9-pass DAG staging (0x00..0x3F), 64-mask sweep (7 coherent),   : || [B.5] ENGINE    ||
// ||   :   128B VLT5 validation, 42 codes, 32B Actor attenuation, VX02 bijection, real V2 seal parse & 143-col wire.   : || [B.5] ENGINE+   ||
// ||   : @body_contract class=c_probe | domain=tests | archetype=operational | subsystems=4 | no_leak=true             : || [B.5] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.5] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Floor 2G Driver Bench   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Floor 2G Standalone Driver Bench (class=c_probe | A.0 -> A.1..A.6) | Z=0 BENCH ]------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 11 static compile-time ABI calipers (POD sizes, masks, 128B VLT5 & Rev 5).    | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : Live 4-suite driver self-audit joining B.1..B.4 in bottom-up order.           | || [A.0] STEP_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Compile-time OMNI_TRIPWIRE + 4-Signal Quad c_vault_triad_gate().              | || [A.0] STEP_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward baton 0x3F -> fs/readers/track_3/Wave D, 4-Signal Quad & DAR_MAP.     | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : VALID + SOUND convergence summary bound to Block 5 C.3 PROOF_CARD.            | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      WHY/Contract : Z=-1 dual WHY & @audit_contract (static_asserts=12, self_audit=true).         | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (11 Static ABI Calipers Across Leaves 0..5 & Hub) | Z=0 VERIFY ]------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 11 static compile-time ABI calipers covering POD sizes, masks, VLT5 magic & 128B parity.      | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops any C99..C++23 struct padding or constant drift before the probe binary even links.           | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Emits 11 OMNI_STATIC_ASSERT pins matching data/abi/vault/vault.toml 1:1.                            | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (11 calipers pass) | 0=AWAIT (hold) | -1=ROLLBACK (n/a) | NULL=HALT (compile fail)      | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Eleven Compile-Time Floor 2G ABI Size & Mask Calipers ]-------------------------------------------- | || [A.1.1] CALIPER ||
OMNI_STATIC_ASSERT(OMNI_VAULT_INTERFACE_REV == OMNI_CVLT_TEST_REV, cvlt_rev5, "Rev 5 lock");                         // | || [A.1] SA_01     ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA_02A    ||
    sizeof(omnicode_verse_coord_t) == OMNI_VAULT_TYPES_VERSE_COORD_BYTES, cvlt_vc8, "vc 8B");                        // | || [A.1] SA_02     ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA_03A    ||
    sizeof(omnicode_vault_block_span_t) == OMNI_VAULT_BLOCK_SPAN_BYTES, cvlt_sp16, "sp 16B");                        // | || [A.1] SA_03     ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA_04A    ||
    sizeof(omnicode_vault_envelope_pod_t) == OMNI_VAULT_BLOCK_ENVELOPE_BYTES, cvlt_en88, "88B");                     // | || [A.1] SA_04     ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA_05A    ||
    sizeof(omnicode_flip_stone_span_t) == OMNI_VAULT_SIGNET_FLIP_STONE_BYTES, cvlt_fl16, "16B");                     // | || [A.1] SA_05     ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA_06A    ||
    sizeof(omnicode_vault_signet_pod_t) == OMNI_VAULT_SIGNET_POD_BYTES, cvlt_sg24, "sig 24B");                       // | || [A.1] SA_06     ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA_07A    ||
    sizeof(omnicode_covenant_actor_pod_t) == OMNI_VAULT_COVENANT_ACTOR_BYTES, cvlt_ac32, "32B");                     // | || [A.1] SA_07     ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA_08A    ||
    sizeof(omnicode_vx02_capsule_hdr_t) == OMNI_VAULT_SCRIPTURE_CAPSULE_HDR_BYTES, cvlt_c64, "64");                  // | || [A.1] SA_08     ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA_09A    ||
    sizeof(omnicode_triadic_witness_pod_t) == OMNI_VAULT_SCRIPTURE_WITNESS_POD_BYTES,                                // | || [A.1] SA_09B    ||
    cvlt_wt72, "wit 72B");                                                                                           // | || [A.1] SA_09     ||
OMNI_STATIC_ASSERT(OMNI_VAULT_SPEC_TABLE_MAGIC == OMNI_U_CONST(0x564C5435), cvlt_mag, "VLT5");                       // | || [A.1] SA_10     ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA_11A    ||
    sizeof(omnicode_vault_spec_table_t) == OMNI_VAULT_SPEC_TABLE_BYTES, cvlt_tbl128, "tbl 128B");                    // | || [A.1] SA_11     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Live 4-Suite Driver Self-Audit) | Z=0 VALIDATE ]--------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Runs all four Floor 2G suites (B.1 Hub/DAG, B.2 Leaves 0..2, B.3 Covenant, B.4 Leaves 4..5).        | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Supplies one authoritative live SOUND witness consumed by A.3 triad gate and Block 5 main().        | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Executes B.1..B.4 in monotonic bottom-up order and supports optional VALIDATE_ONLY compile flag.    | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (4/4 suites pass) | 0=AWAIT (hold) | -1=ROLLBACK (suite err) | NULL=HALT (sa false)     | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Bottom-Up Four-Suite Live Driver Self-Audit ]------------------------------------------------------ | || [A.2.1] SELF_AD ||
/** @brief Live driver self-audit executing all 4 Floor 2G suites (Hub + Leaves 0..5). */                            // | || [A.2] DOC_SA    ||
OMNI_NODISCARD static inline bool c_vault_driver_self_audit(void) OMNI_NOEXCEPT {                                    // | || [A.2] FN_SA     ||
#ifdef OMNI_VAULT_TEST_VALIDATE_ONLY                                                                                 // | || [A.2] VAL_IF    ||
  return c_vault_test_staged_and_hub_() && c_vault_test_leaves0_to_2_()                                              // | || [A.2] VAL_1     ||
      && c_vault_test_leaf3_covenant_() && c_vault_test_leaves4_to_5_();                                             // | || [A.2] VAL_2     ||
#else                                                                                                                // | || [A.2] VAL_EL    ||
  return c_vault_test_staged_and_hub_() && c_vault_test_leaves0_to_2_()                                              // | || [A.2] SA_1      ||
      && c_vault_test_leaf3_covenant_() && c_vault_test_leaves4_to_5_();                                           // ==| || [A.2] SA_2      ||
#endif                                                                                                               // | || [A.2] VAL_EN    ||
}                                                                                                                    // | || [A.2] END_SA    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live 4-Signal Quad Catch/Throw/Tripwire Gate | AUDIT --> CLOSING ]----------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks compile-time OMNI_TRIPWIRE and live 4-Signal Quad gate for Block 5 main() verdict.            | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Maps Floor 2G driver audit verdicts cleanly onto +1/0/-1/-2 so CTest sees exact failure causes.     | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Chains OMNI_TRIPWIRE_GATE, OMNI_THROW_IF, OMNI_CLEAR_IF & OMNI_CATCH_OR over driver self-audit.     | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (4 suites clear) | 0=AWAIT (hold) | -1=ROLLBACK (v==RBK) | NULL=HALT (sa false/HALT)    | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Compile-Time Sealed-Mask Tripwire & Live 4-Signal Quad Driver Gate ]------------------------------- | || [A.3.1] QUAD_GT ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_VAULT_SEALED == OMNI_U_CONST(1)) && (OMNI_VAULT_MASK_ALL == OMNI_U_CONST(0x3F)),                           // | || [A.3] WIRE_2    ||
    c_vault_driver_sealed_wire,                                                                                      // | || [A.3] WIRE_3    ||
    "Tripwire: Standalone C vault driver must verify Floor 2G 0x3F mask & SEALED=1"                                  // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/** @brief Evaluate C vault verdict through 4-Signal Quad (+1, 0, -1, -2). */                                        // | || [A.3] DOC_TG    ||
OMNI_NODISCARD static inline int c_vault_triad_gate(enum omnicode_c_vault_verdict v) OMNI_NOEXCEPT {                 // | || [A.3] FN_TG     ||
  OMNI_TRIPWIRE_GATE(c_vault_driver_self_audit(), (int)OMNI_CVLT_HALT);                                              // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(v == OMNI_CVLT_HALT, (int)OMNI_CVLT_HALT);                                                           // | || [A.3] TG_HALT   ||
  OMNI_THROW_IF(v == OMNI_CVLT_ROLLBACK, (int)OMNI_CVLT_ROLLBACK);                                                   // | || [A.3] TG_THROW  ||
  OMNI_CLEAR_IF(v == OMNI_CVLT_PROCEED, (int)OMNI_CVLT_PROCEED);                                                     // | || [A.3] TG_CLEAR  ||
  return OMNI_CATCH_OR(v == OMNI_CVLT_AWAIT, (int)OMNI_CVLT_AWAIT, (int)OMNI_CVLT_ROLLBACK);                       // ==| || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] END_TG    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR_MAP | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Maps Floor 2G probe verdicts 1-layer-up to fs/readers/track_3 & publishes DAR_MAP 1..4 pointers.    | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Localizes geometry, 5-block, covenant, VX02, wire or Hub DAG faults straight to shard error codes.  | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Binds 4-Signal Quad (0xF6/0xF5/0xF4/0xF3/0xF9) and 4 DAR_MAP entries covering T0.F2G.* cleanly.     | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (Floor 2G clear) | 0=AWAIT (hold/miss) | -1=ROLLBACK (0xF9) | NULL=HALT (0xF3/FF)       | || [A.4] T4_COND   ||
// || | ---[ A.4.1: 4-Signal Quad Mapping (0xF6 CLEAR / 0xF5 CATCH / 0xF4 THROW / 0xF3 TRIPWIRE) ]--------------------- | || [A.4.1] SIGNALS ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF4/F9/FB RBK) | NULL:TRIP (0xF3/FF)       | || [A.4] SIG_QUD   ||
// || | ---[ A.4.2: DAR_MAP 1..4 Fault Localization Ledger (data/abi/error_codes/vault.toml T0.F2G.*) ]---------------- | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 | target=vault/types+block   | res=R20 | code=T0.F2G.TYP.GEOM_LOCK_BREACH | 0xF3             | || [A.4] DAR_VFY   ||
// || | DAR_MAP 2: sec=A.2 | target=vault/covenant.h    | res=R10 | code=T0.F2G.COV.RIGHTS_48B_OR_ESCALATION | 0xF9     | || [A.4] DAR_VAL   ||
// || | DAR_MAP 3: sec=A.3 | target=vault/scripture.h   | res=R15 | code=T0.F2G.SCR.VX02_CAPSULE_OR_WITNESS | 0xFB      | || [A.4] DAR_ASR   ||
// || | DAR_MAP 4: sec=A.4 | target=vault/vault.h       | res=R5  | code=T0.F2G.HUB.UPSTREAM_OR_FRONTIER | 0xF3         | || [A.4] DAR_EMR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Summary (Valid vs Sound Verdict) | Z=0 PROOF ]-------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes A.1..A.4 driver verification into a single VALID + SOUND Proof Sheet for Block 5.       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Confirms static pins, Leaves 0..5 + Hub Flight Cards, vectors & DAR map converge before exit 0.     | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Publishes live PROOF_SHEET verdict bound to C.3 PROOF_CARD and C.1 omni_c_vault_test_is_ready().    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid + Sound Convergence Proof Sheet ]------------------------------------------------------------ | || [A.5.1] SHEET   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & @audit_contract Handshake (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms standalone Floor 2G vault, covenant, VX02 & wire checks pass across 6 builds. : || [A.6] HUMAN     ||
// ||   : For Systems Programmers & Architects: External SOUND Floor 2G DAR cell locking 11 static pins, 1 tripwire,    : || [A.6] ENGINE    ||
// ||   :   4-Signal Quad gating & DAR_MAP across all 6 strict C99..C23 & C++20..23 compiler tiers.                     : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_probe | domain=tests | subsystems=4 | archetype=c_test_driver                         : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=12 | self_audit=true            : || [A.6] CONTRACT+ ||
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
// || | - [class]   c_probe      : Standalone Floor 2G polyglot probe closing (PLAY->PROJECT->RECORD->COMMIT->WITNESS). | || [C.0] CLASS     ||
// || | - [C.1]     [PLAY] [EXEC]: omni_c_vault_test_is_ready() & main() emitting TRACK0_C_VAULT_OK banner.             | || [C.0] ITEM_1    ||
// || | - [C.2]     [PROJECT]    : 4 Safe-Stop T4 exits (Macro CPI- : Micro -SI) & Double/Triple-Rail reverse walk.     | || [C.0] ITEM_2    ||
// || | - [C.3]     [RECORD]     : PROOF_CARD, OMNI_C_VAULT_DRIVER_ID & OMNI_C_VAULT_TEST_SEALED latch.                 | || [C.0] ITEM_3    ||
// || | - [C.4]     [COMMIT]     : Commit Gate Law (pass_on/rest; non-zero exit on fault) & @closing_contract.          | || [C.0] ITEM_4    ||
// || | - [C.5]     [WITNESS]    : Dual-Audience WHY, 4 twin-rail witnesses & Triadic 3rd Key witness.                  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Readiness Probe & Standalone Polyglot Entrypoint | Z=+1 EXECUTION ]----------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Exports omni_c_vault_test_is_ready() & main() gating all 4 suites + Floor 2G Hub readiness.         | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives CTest floor2_vault one deterministic PASS/FAIL stdout witness token across 6 dialects.        | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Calls c_vault_triad_gate(PROCEED) & single-tip readiness probe, returning 0 on +1:PROCEED else 1.   | || [C.1] DOC_HOW   ||
/** @brief Live Block 5 probe proving Floor 2G 0x3F mask, SEALED=1, wire tip & Hub are ready. */                     // | || [C.1] DOC_RDY   ||
OMNI_NODISCARD static inline bool omni_c_vault_test_is_ready(void) OMNI_NOEXCEPT {                                   // | || [C.1] FN_RDY    ||
  return (OMNI_VAULT_ACTIVE_MASK == OMNI_VAULT_MASK_ALL)                                                             // | || [C.1] RDY_1     ||
      && (OMNI_VAULT_SEALED == OMNI_U_CONST(1))                                                                      // | || [C.1] RDY_2     ||
      && omni_vault_is_ready();                                                                                    // ==| || [C.1] RDY_3     ||
}                                                                                                                    // | || [C.1] END_RDY   ||
/** @brief Execute standalone Floor 2G C/C++ vault probe across 9 passes & 4 DAR suites. */                          // | || [C.1] DOC_MAIN  ||
int main(void) {                                                                                                     // | || [C.1] MAIN_FN   ||
  if ((c_vault_triad_gate(OMNI_CVLT_PROCEED) != (int)OMNI_CVLT_PROCEED)                                              // | || [C.1] GATE_CK1  ||
      || !omni_c_vault_test_is_ready()) {                                                                            // | || [C.1] GATE_CK2  ||
    (void)printf("TRACK0_C_VAULT_FAIL gate=-2\n");                                                                   // | || [C.1] ERR_PRN   ||
    return 1;                                                                                                        // | || [C.1] ERR_RET   ||
  }                                                                                                                  // | || [C.1] END_CHK   ||
  (void)printf(                                                                                                      // | || [C.1] OK_PRN1   ||
      "TRACK0_C_VAULT_OK (+1:PROCEED | rev=%u | limb=0x%04X | leaves=%u | coh=%u/%u | spec=%uB)\n",                  // | || [C.1] OK_PRN2   ||
      (unsigned)OMNI_VAULT_INTERFACE_REV,                                                                            // | || [C.1] OK_PRN3   ||
      (unsigned)OMNI_VAULT_BEDROCK_LIMB_BIT,                                                                         // | || [C.1] OK_PRN4   ||
      (unsigned)OMNI_VAULT_LEAF_COUNT,                                                                               // | || [C.1] OK_PRN5   ||
      (unsigned)OMNI_VAULT_COHERENT_STATES,                                                                          // | || [C.1] OK_PRN6   ||
      (unsigned)OMNI_VAULT_MASK_SPACE,                                                                               // | || [C.1] OK_PRN7   ||
      (unsigned)OMNI_VAULT_SPEC_TABLE_BYTES);                                                                        // | || [C.1] OK_PRN8   ||
  return 0;                                                                                                          // | || [C.1] OK_RET    ||
}                                                                                                                    // | || [C.1] END_MAIN  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 outcomes and couples Macro CPI- clarity with Micro -SI driver control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures CTest distinguishes partial 0:AWAIT holds from -1:ROLLBACK failures or NULL:HALT aborts.    | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 documents Double-Rail CPI-<->-SI & Triple-Rail reverse walk.        | || [C.2] DOC_HOW   ||
// || | - proceed_pos1  : +1:PROCEED  ( 9 staged passes 0x00..0x3F, Leaves 0..5 + Hub Cards & 6 C/C++ probes exit 0 )   | || [C.2] POS_1     ||
// || | - await_0       : 0:AWAIT     ( Partial stage 0x00..0x1F, open <5 block envelope or Daniel reason holds calm )  | || [C.2] POS_2     ||
// || | - rollback_neg1 : -1:ROLLBACK ( Any geometry, FSM, signet, attenuation, VX02, wire or VLT5 mismatch exits 1 )   | || [C.2] POS_3     ||
// || | - halt_null     : NULL:HALT   ( Static ABI pin, tripwire, void rev, Sabbath refusal or lock breach aborts run ) | || [C.2] POS_4     ||
// || | - double_rail   : Macro CPI- (+1:CLEAR..NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) across Leaves 0..5+Hub.| || [C.2] DBL_RL    ||
// || | - triple_rail   : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler.         | || [C.2] TRP_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Driver Identity & Completion Latch | Z=0 RECORD ]---------------------------------+ || [C.3] RECORD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3, B.4] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                         | || [C.3] PC_REF    ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | BATONS=[ctest:floor2_vault, verify/playtest_abi.rs, tests/system/bedrock]     | || [C.3] PC_BAT    ||
/** @brief Canonical Track 0 Floor 2G standalone vault probe identity matching Block 1 @id. */                       // | || [C.3] DOC_ID    ||
#define OMNI_C_VAULT_DRIVER_ID "omnicode.track0.tests.unit.bedrock.c_vault"                                          // | || [C.3] SEAL_ID   ||
/** @brief Compile-time standalone Floor 2G driver Block 5 completion latch (1 = sealed). */                         // | || [C.3] DOC_SL    ||
#define OMNI_C_VAULT_TEST_SEALED OMNI_U_CONST(1)                                                                     // | || [C.3] SEAL_FLAG ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Exits 0 strictly on +1:PROCEED (0x3F sealed & 4 suites clear); exits 1 on -1:ROLLBACK/NULL:HALT.  : || [C.4] LAW_1     ||
// ||   : @closing_contract class=c_probe | archetype=c_test_driver | role=test_driver | seal_macro=true                : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=false | extern_c_close=false           : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=main_exec | commit_mode=pass_on | witness_states=4            : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | no_leak=true                            : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Prints one clear confirmation line once Floor 2G vault framing, 5-block FSM, signets,  : || [C.5] HUMAN     ||
// ||   :   covenant rights, Sabbath refusal, VX02 Scripture & .tablet wire pass across all six compilers with 0 heap.  : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Consumers: Returns exit 0 and TRACK0_C_VAULT_OK banner to CTest and Rust suites.    : || [C.5] ENGINE    ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 6 standards, 9 passes & Leaves 0..5 + Hub Cards clear.       : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR/CATCH:AWAIT; partial stage, open envelope or Daniel reason held calm. : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- THROW:ROLLBACK; hull, FSM, signet, rights, VX02, wire or VLT5 fault exits 1.: || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; static pin, tripwire, void rev, Sabbath or lock breach aborts.   : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Psalms 119:3 (open:WEB) [C65.110[00--+]]                                                 : || [C.5] THIRD_REF ||
// ||   :   "Yes, they do nothing wrong. They walk in his ways."                                                        : || [C.5] THIRD_TXT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
