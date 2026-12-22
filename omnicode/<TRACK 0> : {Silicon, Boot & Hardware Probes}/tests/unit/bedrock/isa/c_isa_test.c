// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 3B ISA Substrate Probe    | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 0x00..0x0F DAG, Leaves 0..3 & Hub Cards. | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Floor 3B probe brief.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/tests/unit/bedrock/isa/c_isa_test.c                | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.tests.unit.bedrock.c_isa                                                         | || [M.2] ID        ||
// || | @group         track0.tests.unit                                                                                | || [M.2] GROUP     ||
// || | @layer         Track 0 Floor 3B Verification - Standalone C/C++ Staged 4-Leaf ISA, DAR & Trap Frame Gate        | || [M.2] LAYER     ||
// || | @archetype     standalone_c_driver | c_probe | floor3b_isa_verification                                         | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <hosted_probe> [ c_probe ] | Option A 143+1 LF = 144 B | Floor 3B Standalone Driver     | || [M.2] ONTOLOGY  ||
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
// || | @system        OmniCode Track 0 Floor 3B Paged ISA, 3-ISA Encoder, CSR @-4 Syndrome, DAR & 256B Frame Probe     | || [M.4] SYSTEM    ||
// || | @role          Verify Floor 0 prelude + Staged Floor 3B isa.h (0x00..0x0F), Leaves 0..3 & 128B ISA5 Spec        | || [M.4] ROLE      ||
// || | @maturity      Option A Active (+1:STANDARD = 143+1 LF = 144 B; 6-Standard C/C++ CTest Matrix Verified)         | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | C99, C11, C17, C23, C++20, C++23 Standalone Binaries (-Werror -Wpedantic)            | || [M.5] PROFILE   ||
// || | @scale         O(1) stack checks across 7 passes, 16 masks, 29+paged ops, 3 ISAs, @-4/@-9 CSRs, DAR & 256B frm  | || [M.5] SCALE     ||
// || | @wx_safe       false                                                                                            | || [M.5] WX_SAFE   ||
// || | @format        c_probe | reentrant_dag_stage_probe | 4x4_dar_audit                                              | || [EXT] FORMAT    ||
// || | @width_ladder  opcodes(01)->syndrome(03)->dar(07)->frame(0F) | 5/16 Coherent Linear DAG States                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT=0xF3/0xFF | RBK=0xF4/F8/F9/FB | AWAIT=0xF5 | 0x00..0x0F | 0x0341..0x035E (30 codes)    | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests subsystem:c_isa_probe subsystems:4 class:c_probe floor:3 limb:0x0100                | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: bedrock/prelude.h, bedrock/isa/isa.h | out: CMake CTest floor3_isa                           | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | || [M.6] INVAR 1   ||
// || |                2. Standalone Floor 3B Boundary: NEVER includes bedrock.h, capabilities.h, or readers.h.         | || [M.6] INVAR 2   ||
// || |                3. Stages 7 passes 0x00..0x0F & verifies 29+paged ops, 3 ISAs, @-4/@-9, 3-grace DAR & 256B frame.| || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Deuteronomy 17:8                                                                               : || [Z:-1] KJV (0)  ||
// ||   :   "If there arise a matter too hard for thee in judgment, between blood and blood, between plea and plea, and : || [Z:-1] ANCHOR   ||
// ||   :    between stroke and stroke, being matters of controversy within thy gates: then shalt thou arise, and get   : || [Z:-1] ANCHOR+  ||
// ||   :    thee up into the place which the LORD thy God shall choose;"                                               : || [Z:-1] ANCHOR++ ||
// ||   : @scripture_web Proverbs 28:6                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "Better is the poor who walks in his integrity, than he who is perverse in his ways, and he is rich."       : || [Z:-1] LIGHT    ||
// ||   : @principle     Prove Floor 3B staged 0x00..0x0F ISA opcodes, 3-ISA bytes, @-4/@-9, 3-grace DAR & 256B frame   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:c69fc39d12ca3e9e1ac76936:f769c87eb65e7f4770844c386e8c5563f60a0dd14c81da36      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Proves OmniCode's growable machine opcodes, real x86_64/ARM64/RISC-V instruction     : || [M.8] HUMAN     ||
// ||   :     bytes, 64-bit fault records, calm 3-retry DAR tickets, and 256-byte trap frames hold across 6 compilers.  : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: External SOUND witness staging isa.h across 7 passes (0x00..0x0F),    : || [M.8] ENGINE    ||
// ||   :     sweeping 16 masks (5 coherent), verifying Leaves 0..3 + Hub Cards, 128B ISA5 & 30 codes 0x0341..0x035E.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_probe | modules=10 | tags=24 | seal=V2 | wx_safe=false | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, standalone Floor 3B probe posture & ALGO-02 V2 witness locked cleanly; yielding Static Hemisphere X.: || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Staged Floor 3B Intakes 0x00..0x0F| [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Staged DAG | [O.2] Firewall | [O.3] Pins | [O.4] Verdict | [O.5..O.6] Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 3B Probe Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_probe : Standalone C99..C++23 Floor 3B probe (prelude.h + isa.h + <stdio.h>; zero bedrock.h).      | || [O.0] HOST_CLS  ||
// || | - [O.1]    7-Pass Monotonic DAG    : Steps isa.h 0x00..0x0F + idempotent 0x01 + bare, capturing MASK/TIP/SEAL.  | || [O.0] ITEM_1    ||
// || | - [O.2]    Hosted Test Firewall    : Mounts <stdio.h> strictly after freestanding Floor 3B passes finish.       | || [O.0] ITEM_2    ||
// || | - [O.3]    Rev 5 & Vector Pins     : Hoists all numeric constants & golden ISA/CSR/DAR/frame tokens from B3.    | || [O.0] ITEM_3    ||
// || | - [O.4]    T4 Verdict Ontology     : Defines omnicode_c_isa_verdict (+1/0/-1/-2) matching Track 0 T4 rails.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate: Everyday/Systems lens & @intake_posture contract yielding to Block 3.      | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Staged 7-Pass Monotonic ISA Inclusion (0x00 -> 0x01 -> 0x03 -> 0x07 -> 0x0F -> idemp -> bare) | Z=0 ]--+ || [O.1] STAGES    ||
// || | DOC: WHAT - Steps isa.h across 7 passes and captures ACTIVE_MASK, TIP_MASK & SEALED at every single stage.      | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Proves re-entrant Floor 3B leaf loading advances single-tip frontier 0x00..0x08 and latches 0->1.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Mounts prelude.h first, then NEED_NONE..NEED_FRAME, idempotent NEED_OPCODES, and bare #include.     | || [O.1] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.1] PRELUDE   ||
#define OMNI_ISA_NEED_NONE 1                                                                                         // | || [O.1] NEED_NONE ||
#include "bedrock/isa/isa.h"                                                                                         // | || [O.1] PASS_00   ||
enum { OMNI_CISA_S0_MASK = (unsigned)OMNI_ISA_ACTIVE_MASK };                                                         // | || [O.1] CAPT_00   ||
enum { OMNI_CISA_S0_TIP = (unsigned)OMNI_ISA_TIP_MASK };                                                             // | || [O.1] TIP_00    ||
enum { OMNI_CISA_S0_SEALED = (unsigned)OMNI_ISA_SEALED };                                                            // | || [O.1] SEAL_00   ||
#define OMNI_ISA_NEED_OPCODES 1                                                                                      // | || [O.1] NEED_OPC  ||
#include "bedrock/isa/isa.h"                                                                                         // | || [O.1] PASS_01   ||
enum { OMNI_CISA_S1_MASK = (unsigned)OMNI_ISA_ACTIVE_MASK };                                                         // | || [O.1] CAPT_01   ||
enum { OMNI_CISA_S1_TIP = (unsigned)OMNI_ISA_TIP_MASK };                                                             // | || [O.1] TIP_01    ||
enum { OMNI_CISA_S1_SEALED = (unsigned)OMNI_ISA_SEALED };                                                            // | || [O.1] SEAL_01   ||
#define OMNI_ISA_NEED_SYNDROME 1                                                                                     // | || [O.1] NEED_SYN  ||
#include "bedrock/isa/isa.h"                                                                                         // | || [O.1] PASS_03   ||
enum { OMNI_CISA_S2_MASK = (unsigned)OMNI_ISA_ACTIVE_MASK };                                                         // | || [O.1] CAPT_03   ||
enum { OMNI_CISA_S2_TIP = (unsigned)OMNI_ISA_TIP_MASK };                                                             // | || [O.1] TIP_03    ||
enum { OMNI_CISA_S2_SEALED = (unsigned)OMNI_ISA_SEALED };                                                            // | || [O.1] SEAL_03   ||
#define OMNI_ISA_NEED_DAR 1                                                                                          // | || [O.1] NEED_DAR  ||
#include "bedrock/isa/isa.h"                                                                                         // | || [O.1] PASS_07   ||
enum { OMNI_CISA_S3_MASK = (unsigned)OMNI_ISA_ACTIVE_MASK };                                                         // | || [O.1] CAPT_07   ||
enum { OMNI_CISA_S3_TIP = (unsigned)OMNI_ISA_TIP_MASK };                                                             // | || [O.1] TIP_07    ||
enum { OMNI_CISA_S3_SEALED = (unsigned)OMNI_ISA_SEALED };                                                            // | || [O.1] SEAL_07   ||
#define OMNI_ISA_NEED_FRAME 1                                                                                        // | || [O.1] NEED_FRM  ||
#include "bedrock/isa/isa.h"                                                                                         // | || [O.1] PASS_0F   ||
enum { OMNI_CISA_S4_MASK = (unsigned)OMNI_ISA_ACTIVE_MASK };                                                         // | || [O.1] CAPT_0F   ||
enum { OMNI_CISA_S4_TIP = (unsigned)OMNI_ISA_TIP_MASK };                                                             // | || [O.1] TIP_0F    ||
enum { OMNI_CISA_S4_SEALED = (unsigned)OMNI_ISA_SEALED };                                                            // | || [O.1] SEAL_0F   ||
#define OMNI_ISA_NEED_OPCODES 1                                                                                      // | || [O.1] NEED_IDM  ||
#include "bedrock/isa/isa.h"                                                                                         // | || [O.1] PASS_IDM  ||
enum { OMNI_CISA_S5_MASK = (unsigned)OMNI_ISA_ACTIVE_MASK };                                                         // | || [O.1] CAPT_IDM  ||
enum { OMNI_CISA_S5_TIP = (unsigned)OMNI_ISA_TIP_MASK };                                                             // | || [O.1] TIP_IDM   ||
enum { OMNI_CISA_S5_SEALED = (unsigned)OMNI_ISA_SEALED };                                                            // | || [O.1] SEAL_IDM  ||
#include "bedrock/isa/isa.h"                                                                                         // | || [O.1] PASS_BAR  ||
enum { OMNI_CISA_S6_MASK = (unsigned)OMNI_ISA_ACTIVE_MASK };                                                         // | || [O.1] CAPT_BAR  ||
enum { OMNI_CISA_S6_TIP = (unsigned)OMNI_ISA_TIP_MASK };                                                             // | || [O.1] TIP_BAR   ||
enum { OMNI_CISA_S6_SEALED = (unsigned)OMNI_ISA_SEALED };                                                            // | || [O.1] SEAL_BAR  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Hosted Verification Firewall & Console Output Header | Z=0 FIREWALL ]----------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Includes hosted <stdio.h> strictly after all 7 staged isa.h passes finish freestanding mount.       | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves bedrock/isa/*.h never pulls libc headers transitively while letting main() print status.     | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Mounts <stdio.h> once inside O.2 after O.1 freestanding passes complete.                            | || [O.2] DOC_HOW   ||
#include <stdio.h>                                                                                                   // | || [O.2] STDIO     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Hoisted Driver Constants & Golden Probe Tokens (Zero Magic Literals in Block 3) | Z=0 AXIOMS ]---------+ || [O.3] AXIOMS    ||
// || | DOC: WHAT - Pins Rev 5, 30 error count, 3-ISA golden machine words, CSR @-4/@-9 probes, DAR grace & frame vecs. | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Block 3 pure and readable with zero bare magic numbers across all 4 Floor 3B test suites.     | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Defines immutable OMNI_CISA_* constants referencing O.3 header axioms wherever possible.            | || [O.3] DOC_HOW   ||
#define OMNI_CISA_TEST_REV OMNI_U_CONST(5)                                                                           // | || [O.3] REV_5     ||
#define OMNI_CISA_ZERO_U ((unsigned int)0U)                                                                          // | || [O.3] ZERO_U    ||
#define OMNI_CISA_ONE_U ((unsigned int)1U)                                                                           // | || [O.3] ONE_U     ||
#define OMNI_CISA_ERR_COUNT_EXP ((unsigned int)30U)                                                                  // | || [O.3] ERR_30    ||
#define OMNI_CISA_BAD_MAGIC ((uint32_t)0xDEADBEEFUL)                                                                 // | || [O.3] BAD_MAG   ||
#define OMNI_CISA_SLOT_P1 ((int8_t)1)                                                                                // | || [O.3] SLT_P1    ||
#define OMNI_CISA_SLOT_P4 ((int8_t)4)                                                                                // | || [O.3] SLT_P4    ||
#define OMNI_CISA_SLOT_P5 ((int8_t)5)                                                                                // | || [O.3] SLT_P5    ||
#define OMNI_CISA_SLOT_M4 ((int8_t)-4)                                                                               // | || [O.3] SLT_M4    ||
#define OMNI_CISA_SLOT_OOB ((int8_t)14)                                                                              // | || [O.3] SLT_OOB   ||
#define OMNI_CISA_ARCH_BAD ((uint8_t)9U)                                                                             // | || [O.3] ARC_BAD   ||
#define OMNI_CISA_WIDTH_64 ((uint8_t)64U)                                                                            // | || [O.3] WID_64    ||
#define OMNI_CISA_WIDTH_BAD ((uint8_t)24U)                                                                           // | || [O.3] WID_BAD   ||
#define OMNI_CISA_X86_ADD_RAX_RCX ((uint32_t)0x00C80148UL)                                                           // | || [O.3] X86_ADD   ||
#define OMNI_CISA_A64_ADD_X0_X1 ((uint32_t)0x8B010000UL)                                                             // | || [O.3] A64_ADD   ||
#define OMNI_CISA_RV64_ADD_A0_A1 ((uint32_t)0x00B50533UL)                                                            // | || [O.3] RV_ADD    ||
#define OMNI_CISA_X86_NEG_RAX ((uint32_t)0x00D8F748UL)                                                               // | || [O.3] X86_NEG   ||
#define OMNI_CISA_A64_NEG_X0 ((uint32_t)0xCB0003E0UL)                                                                // | || [O.3] A64_NEG   ||
#define OMNI_CISA_RV64_NEG_A0 ((uint32_t)0x40A00533UL)                                                               // | || [O.3] RV_NEG    ||
#define OMNI_CISA_IMM_42 ((uint64_t)42ULL)                                                                           // | || [O.3] IMM_42    ||
#define OMNI_CISA_A64_MOVZ_X0_42 ((uint32_t)0xD2800540UL)                                                            // | || [O.3] A64_MVZ   ||
#define OMNI_CISA_RV64_ADDI_A0_42 ((uint32_t)0x02A00513UL)                                                           // | || [O.3] RV_ADDI   ||
#define OMNI_CISA_X86_LEN_2 ((uint8_t)2U)                                                                            // | || [O.3] XLEN_2    ||
#define OMNI_CISA_X86_LEN_3 ((uint8_t)3U)                                                                            // | || [O.3] XLEN_3    ||
#define OMNI_CISA_X86_LEN_7 ((uint8_t)7U)                                                                            // | || [O.3] XLEN_7    ||
#define OMNI_CISA_WORD_LEN_4 ((uint8_t)4U)                                                                           // | || [O.3] WLEN_4    ||
#define OMNI_CISA_WIDTH_MASK_64 ((uint8_t)0x10U)                                                                     // | || [O.3] WMSK_64   ||
#define OMNI_CISA_APPEND_CAP_4 ((size_t)4U)                                                                          // | || [O.3] APCAP_4   ||
#define OMNI_CISA_PAD_CANARY ((uint8_t)0xA5U)                                                                        // | || [O.3] PAD_CAN   ||
#define OMNI_CISA_REM_GRACE_1 ((uint8_t)1U)                                                                          // | || [O.3] RM_GR1    ||
#define OMNI_CISA_REM_GRACE_2 ((uint8_t)2U)                                                                          // | || [O.3] RM_GR2    ||
#define OMNI_CISA_REM_GRACE_3 ((uint8_t)3U)                                                                          // | || [O.3] RM_GR3    ||
#define OMNI_CISA_ARCH_ARM_ONLY ((uint8_t)0x02U)                                                                     // | || [O.3] ARC_ARM   ||
#define OMNI_CISA_X86_MOVI_B0 ((uint8_t)0x48U)                                                                       // | || [O.3] XMVI_0    ||
#define OMNI_CISA_X86_MOVI_B1 ((uint8_t)0xC7U)                                                                       // | || [O.3] XMVI_1    ||
#define OMNI_CISA_X86_MOVI_B2 ((uint8_t)0xC0U)                                                                       // | || [O.3] XMVI_2    ||
#define OMNI_CISA_X86_MOVI_B3 ((uint8_t)0x2AU)                                                                       // | || [O.3] XMVI_3    ||
#define OMNI_CISA_EXT_OP_0101 ((uint16_t)0x0101U)                                                                    // | || [O.3] EX_0101   ||
#define OMNI_CISA_EXT_OP_MISS ((uint16_t)0x0177U)                                                                    // | || [O.3] EX_MISS   ||
#define OMNI_CISA_FENCE_PG_F0 ((uint16_t)0xF000U)                                                                    // | || [O.3] FNC_F0    ||
#define OMNI_CISA_FENCE_PG_F3 ((uint16_t)0xF300U)                                                                    // | || [O.3] FNC_F3    ||
#define OMNI_CISA_FENCE_SUB_F3 ((uint16_t)0x00F3U)                                                                   // | || [O.3] FNC_SF3   ||
#define OMNI_CISA_EXT_FLG_ACTIVE ((uint8_t)0x81U)                                                                    // | || [O.3] EX_ACT    ||
#define OMNI_CISA_EXT_OP_FLAGS ((uint8_t)0x91U)                                                                      // | || [O.3] EX_OFLG   ||
#define OMNI_CISA_HW_VEC_PF ((uint16_t)14U)                                                                          // | || [O.3] VEC_PF    ||
#define OMNI_CISA_HW_VEC_IRQ ((uint16_t)32U)                                                                         // | || [O.3] VEC_IRQ   ||
#define OMNI_CISA_BAD_SENT ((uint8_t)0x42U)                                                                          // | || [O.3] BAD_SNT   ||
#define OMNI_CISA_ATT_0 ((uint8_t)0U)                                                                                // | || [O.3] ATT_0     ||
#define OMNI_CISA_ATT_1 ((uint8_t)1U)                                                                                // | || [O.3] ATT_1     ||
#define OMNI_CISA_ATT_2 ((uint8_t)2U)                                                                                // | || [O.3] ATT_2     ||
#define OMNI_CISA_ATT_3 ((uint8_t)3U)                                                                                // | || [O.3] ATT_3     ||
#define OMNI_CISA_RING_OOB ((uint8_t)9U)                                                                             // | || [O.3] RNG_OOB   ||
#define OMNI_CISA_REG_SEED_VAL ((uint64_t)0xCAFEBABE12345678ULL)                                                     // | || [O.3] REG_VAL   ||
#define OMNI_CISA_PC_ODD ((uint64_t)0x0000000040100001ULL)                                                           // | || [O.3] PC_ODD    ||
#define OMNI_CISA_PC_2B ((uint64_t)0x0000000040100002ULL)                                                            // | || [O.3] PC_2B     ||
#define OMNI_CISA_SP_BAD ((uint64_t)0x00007FFFFFFFE008ULL)                                                           // | || [O.3] SP_BAD    ||
#define OMNI_CISA_FAULT_ADDR ((uint64_t)0x00000000DEADC0DEULL)                                                       // | || [O.3] FLT_ADR   ||
#define OMNI_CISA_FRAME_TAG_1 ((uint64_t)0x4F4D4E4900000342ULL)                                                      // | || [O.3] FRM_TG1   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Standalone Driver Quad-State T4 Verdict Ontology | Z=0 ONTOLOGY ]--------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Declares omnicode_c_isa_verdict (+1/0/-1/-2) mirrored to Track 0 T4 execution rails.                | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Feeds Block 4 A.3 c_isa_triad_gate() cleanly without magic integer status codes.                    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Defines 4 exact T4 states matching -SI PROCEED/AWAIT/ROLLBACK/HALT.                                 | || [O.4] DOC_HOW   ||
/** @brief Quad-state T4 verdict enum for the standalone Floor 3B C/C++ verification driver. */                      // | || [O.4] DOC_VRD   ||
enum omnicode_c_isa_verdict {                                                                                        // | || [O.4] ENM_VRD   ||
  OMNI_CISA_PROCEED = 1,   /**< +1:PROCEED: all 7 staged passes & 4 Floor 3B suites clear. */                        // | || [+1] PROCEED    ||
  OMNI_CISA_AWAIT = 0,     /**< 0:AWAIT: calm hold on partial stage or fallback inquiry. */                          // | || [0] AWAIT       ||
  OMNI_CISA_ROLLBACK = -1, /**< -1:ROLLBACK: golden vector, encoding, CSR or frame mismatch. */                      // | || [-1] ROLLBACK   ||
  OMNI_CISA_HALT = -2      /**< NULL:HALT (-2): seal breach, static pin, W+X or tripwire failure. */                 // | || [NULL] HALT     ||
};                                                                                                                   // | || [O.4] END_VRD   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & Projection (Data == Code == Docs) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Steps through Floor 3B leaf by leaf, then proves paged opcodes, native 3-CPU bytes,    : || [O.5] HUMAN     ||
// ||   :   64-bit CSR @-4 fault witnesses, 3-retry DAR recovery & 256-byte trap frames hold cleanly with zero heap.    : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: External SOUND witness verifying 7 staged passes (0x00..0x0F), all 16   : || [O.5] ENGINE    ||
// ||   :   masks (5 coherent), Leaves 0..3 + Hub Flight Cards, 128B ISA5 table, 30 codes & W^X/sentinel hard fences.   : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_probe | wx_safe=false | zero_deps=false | zero_heap=true | freestanding=false         : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=false | asm_safe=false | width_ceiling=143 | record_bytes=144       : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Seven staged Floor 3B passes settled; yielding cleanly into Block 3 verification suites B.1..B.4.             : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Four Floor 3B Verification Suites         | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Hub & 128B ISA5 | [B.2] Opcodes/3-ISA | [B.3] Syndrome/DAR | [B.4] Frame | [B.5]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Four-Suite Probe Map (class=c_probe | B.0 -> B.1..B.4 -> B.5) | Z=0 MAP ]-------------+ || [B.0] ORG CHART ||
// || | - [class]  c_probe : Hosted C99..C++23 standalone Floor 3B driver (0 heap, 0 float, 0 bedrock.h imports).       | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Staged DAG & Hub : 7-pass 0x00..0x0F, 16-mask sweep (5/16), Hub/Leaf Cards & 128B ISA5.      | || [B.0] ITEM_1    ||
// || | - [B.2] [Square]   Leaf 0 Opcodes   : 29 seed ops, ext page 0x01, 0xF0..0xFF fence, 3-ISA reg & native bytes.   | || [B.0] ITEM_2    ||
// || | - [B.3] <Triangle> Leaves 1..2      : 64b CSR @-4 pack/unpack/latch + 24B DAR 3-grace & Academy Trial lock.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Leaf 3 Frame     : 256B FRM5 capture, CSR @-9 tag, 3-ISA align, W+X HALT, restore & scrub.   | || [B.0] ITEM_4    ||
// || | - [B.5] {Circle}   Dual WHY & Gate  : Plain human + systems summary + @body_contract yielding to Block 4.       | || [B.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Staged 7-Pass DAG, 16-Mask Sweep, Hub/Leaf Cards, 128B ISA5 & 30 Codes | Z=0 HUB_SUITE ]------+ || [B.1] HUB_SUITE ||
// || | DOC: WHAT - Verifies 7 staged passes (0x00..0x0F), 5/16 coherent masks, Hub/Leaf Cards, 128B ISA5 & 30 codes.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Confirms re-entrant staging latches SEALED 0->1 cleanly and rejects tampered ISA5 spec tables.      | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Checks O.1 enums, sweeps 0..15, exercises Hub + Leaves 0..3 execute/cards & verifies 0x0341..0x035E.| || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Staged Re-Entry, 16-Mask Sweep, Hub/Leaf Cards, 128B ISA5 & 30-Code Range Checks ]----------------- | || [B.1.1] HUB_FN  ||
/** @brief Suite 1: verify 7 staged passes, 5/16 DAG sweep, Hub/Leaf Cards, 128B ISA5 & 30 codes. */                 // | || [B.1.1] DOC_S1  ||
OMNI_NODISCARD static inline bool c_isa_test_staged_and_hub_(void) OMNI_NOEXCEPT {                                   // | || [B.1.1] FN_S1   ||
  const omnicode_isa_cfg_t nom_cfg = omni_isa_fallback_cfg();                                                        // | || [B.1.1] NOM_CF  ||
  omnicode_isa_cfg_t void_cfg = omni_isa_fallback_cfg();                                                             // | || [B.1.1] VD_CF   ||
  omnicode_isa_cfg_t out_cfg;                                                                                        // | || [B.1.1] OUT_CF  ||
  omnicode_isa_hub_source_t out_src = OMNI_ISA_SRC_FALLBACK;                                                         // | || [B.1.1] OUT_SR  ||
  omnicode_isa_flight_card_t card;                                                                                   // | || [B.1.1] CARD    ||
  omnicode_isa_spec_table_t tbl;                                                                                     // | || [B.1.1] TBL     ||
  unsigned int m = OMNI_CISA_ZERO_U;                                                                                 // | || [B.1.1] M_IDX   ||
  unsigned int coh = OMNI_CISA_ZERO_U;                                                                               // | || [B.1.1] COH_C   ||
  unsigned int err_span = OMNI_CISA_ZERO_U;                                                                          // | || [B.1.1] ESPAN   ||
  bool stg_ok = false;                                                                                               // | || [B.1.1] STG_OK  ||
  bool hub_ok = false;                                                                                               // | || [B.1.1] HUB_OK  ||
  bool tbl_ok = false;                                                                                               // | || [B.1.1] TBL_OK  ||
  omni_memzero_fixed(&out_cfg, sizeof(out_cfg));                                                                     // | || [B.1.1] Z_OCF   ||
  omni_memzero_fixed(&card, sizeof(card));                                                                           // | || [B.1.1] Z_CRD   ||
  omni_memzero_fixed(&tbl, sizeof(tbl));                                                                             // | || [B.1.1] Z_TBL   ||
  void_cfg.interface_rev = (uint16_t)OMNI_ISA_VOID_REV;                                                              // | || [B.1.1] SET_VD  ||
  for (m = OMNI_CISA_ZERO_U; m < (unsigned int)OMNI_ISA_MASK_SPACE; ++m) {                                           // | || [B.1.1] SWP_LP  ||
    if (omni_isa_mask_is_coherent(m)) { ++coh; }                                                                     // | || [B.1.1] SWP_UP  ||
  }                                                                                                                  // | || [B.1.1] SWP_EN  ||
  stg_ok = (coh == (unsigned int)OMNI_ISA_COHERENT_STATES)                                                           // | || [B.1.1] COH_OK  ||
      && ((unsigned)OMNI_CISA_S0_MASK == OMNI_ISA_MASK_NONE)                                                         // | || [B.1.1] S0_M    ||
      && ((unsigned)OMNI_CISA_S0_TIP == OMNI_ISA_MASK_NONE)                                                          // | || [B.1.1] S0_T    ||
      && ((unsigned)OMNI_CISA_S0_SEALED == OMNI_CISA_ZERO_U)                                                         // | || [B.1.1] S0_S    ||
      && ((unsigned)OMNI_CISA_S1_MASK == OMNI_ISA_MASK_OPCODES)                                                      // | || [B.1.1] S1_M    ||
      && ((unsigned)OMNI_CISA_S1_TIP == OMNI_ISA_BIT_OPCODES)                                                        // | || [B.1.1] S1_T    ||
      && ((unsigned)OMNI_CISA_S1_SEALED == OMNI_CISA_ZERO_U)                                                         // | || [B.1.1] S1_S    ||
      && ((unsigned)OMNI_CISA_S2_MASK == OMNI_ISA_MASK_SYNDROME)                                                     // | || [B.1.1] S2_M    ||
      && ((unsigned)OMNI_CISA_S2_TIP == OMNI_ISA_BIT_SYNDROME)                                                       // | || [B.1.1] S2_T    ||
      && ((unsigned)OMNI_CISA_S2_SEALED == OMNI_CISA_ZERO_U)                                                         // | || [B.1.1] S2_S    ||
      && ((unsigned)OMNI_CISA_S3_MASK == OMNI_ISA_MASK_DAR)                                                          // | || [B.1.1] S3_M    ||
      && ((unsigned)OMNI_CISA_S3_TIP == OMNI_ISA_BIT_DAR)                                                            // | || [B.1.1] S3_T    ||
      && ((unsigned)OMNI_CISA_S3_SEALED == OMNI_CISA_ZERO_U)                                                         // | || [B.1.1] S3_S    ||
      && ((unsigned)OMNI_CISA_S4_MASK == OMNI_ISA_MASK_ALL)                                                          // | || [B.1.1] S4_M    ||
      && ((unsigned)OMNI_CISA_S4_TIP == OMNI_ISA_BIT_FRAME)                                                          // | || [B.1.1] S4_T    ||
      && ((unsigned)OMNI_CISA_S4_SEALED == OMNI_CISA_ONE_U)                                                          // | || [B.1.1] S4_S    ||
      && ((unsigned)OMNI_CISA_S5_MASK == OMNI_ISA_MASK_ALL)                                                          // | || [B.1.1] S5_M    ||
      && ((unsigned)OMNI_CISA_S5_TIP == OMNI_ISA_BIT_FRAME)                                                          // | || [B.1.1] S5_T    ||
      && ((unsigned)OMNI_CISA_S5_SEALED == OMNI_CISA_ONE_U)                                                          // | || [B.1.1] S5_S    ||
      && ((unsigned)OMNI_CISA_S6_MASK == OMNI_ISA_MASK_ALL)                                                          // | || [B.1.1] S6_M    ||
      && ((unsigned)OMNI_CISA_S6_TIP == OMNI_ISA_BIT_FRAME)                                                          // | || [B.1.1] S6_T    ||
      && ((unsigned)OMNI_CISA_S6_SEALED == OMNI_CISA_ONE_U)                                                          // | || [B.1.1] S6_S    ||
      && omni_isa_all_stages_ready() && omni_isa_self_audit()                                                        // | || [B.1.1] ALL_ST  ||
      && (omni_isa_active_leaf_count() == (uint8_t)OMNI_ISA_LEAF_COUNT);                                             // | || [B.1.1] CNT_4   ||
  err_span = (unsigned int)(OMNI_ISA_HUB_ERR_PARTIAL_AWAIT - OMNI_ISA_OPCODES_ERR_VOID_REV)                          // | || [B.1.1] ER_SP1  ||
      + OMNI_CISA_ONE_U;                                                                                             // | || [B.1.1] ER_SP2  ||
  hub_ok = (err_span == OMNI_CISA_ERR_COUNT_EXP)                                                                     // | || [B.1.1] ER_30   ||
      && (omni_isa_execute(&nom_cfg, &out_cfg, &out_src, &card) >= OMNI_ISA_HUB_AWAIT)                               // | || [B.1.1] HX_NOM  ||
      && (card.commit_ok == (uint8_t)OMNI_CISA_ONE_U)                                                                // | || [B.1.1] HX_CMT  ||
      && (card.baton_mask == (uint8_t)OMNI_ISA_MASK_ALL)                                                             // | || [B.1.1] HX_BTN  ||
      && (omni_isa_execute((const omnicode_isa_cfg_t *)OMNI_NULL, &out_cfg, &out_src, &card)                         // | || [B.1.1] HX_AW1  ||
          == OMNI_ISA_HUB_AWAIT)                                                                                     // | || [B.1.1] HX_AW2  ||
      && (omni_isa_execute(&void_cfg, &out_cfg, &out_src, &card) == OMNI_ISA_HUB_HALT)                               // | || [B.1.1] HX_HL   ||
      && (card.commit_ok == 0U) && (card.baton_mask == 0U)                                                           // | || [B.1.1] HX_H0   ||
      && (omni_isa_execute(&nom_cfg, (omnicode_isa_cfg_t *)OMNI_NULL, &out_src, &card)                               // | || [B.1.1] HX_RB1  ||
          == OMNI_ISA_HUB_ROLLBACK);                                                                                 // | || [B.1.1] HX_RB2  ||
  tbl_ok = (omni_isa_table_fallback(&tbl) == OMNI_ISA_HUB_PROCEED)                                                   // | || [B.1.1] TB_FB   ||
      && (omni_isa_table_validate(&tbl) == OMNI_ISA_HUB_PROCEED)                                                     // | || [B.1.1] TB_VL   ||
      && (tbl.table_magic == (uint32_t)OMNI_ISA_SPEC_TABLE_MAGIC)                                                    // | || [B.1.1] TB_MG   ||
      && (tbl.seed_op_count == (uint16_t)OMNI_ISA_SEED_OP_COUNT)                                                     // | || [B.1.1] TB_S29  ||
      && (tbl.trap_frame_bytes == (uint32_t)OMNI_ISA_FRAME_POD_BYTES)                                                // | || [B.1.1] TB_F256 ||
      && (omni_isa_table_eval_from(&tbl, OMNI_ISA_SRC_DATA, &nom_cfg, OMNI_ISA_SRC_DATA, &out_cfg,                   // | || [B.1.1] TB_EV1  ||
                                   &out_src) == OMNI_ISA_HUB_PROCEED)                                                // | || [B.1.1] TB_EV2  ||
      && (out_src == OMNI_ISA_SRC_DATA);                                                                             // | || [B.1.1] TB_EV3  ||
  tbl.table_magic = OMNI_CISA_BAD_MAGIC;                                                                             // | || [B.1.1] TB_TMP  ||
  tbl_ok = tbl_ok && (omni_isa_table_validate(&tbl) == OMNI_ISA_HUB_ROLLBACK);                                       // | || [B.1.1] TB_RBK  ||
  tbl.interface_rev = (uint16_t)OMNI_ISA_VOID_REV;                                                                   // | || [B.1.1] TB_VD   ||
  tbl_ok = tbl_ok && (omni_isa_table_validate(&tbl) == OMNI_ISA_HUB_HALT);                                           // | || [B.1.1] TB_HLT  ||
  {                                                                                                                  // | || [B.1.1] L0_BEG  ||
    const omnicode_isa_opcodes_cfg_t c_nom = omni_isa_opcodes_fallback_cfg();                                        // | || [B.1.1] L0_NCF  ||
    omnicode_isa_opcodes_cfg_t c_bad = omni_isa_opcodes_fallback_cfg();                                              // | || [B.1.1] L0_BCF  ||
    omnicode_isa_opcodes_cfg_t c_out;                                                                                // | || [B.1.1] L0_OCF  ||
    omnicode_isa_opcodes_source_t c_src = OMNI_ISA_OPCODES_SRC_FALLBACK;                                             // | || [B.1.1] L0_SRC  ||
    omnicode_isa_opcodes_flight_card_t c_fc;                                                                         // | || [B.1.1] L0_FC   ||
    c_bad.interface_rev = OMNI_ISA_OPCODES_VOID_REV0;                                                                // | || [B.1.1] L0_BV   ||
    hub_ok = hub_ok && omni_isa_opcodes_is_ready()                                                                   // | || [B.1.1] L0_RDY  ||
        && (omni_isa_opcodes_execute(&c_nom, &c_out, &c_src, &c_fc) >= OMNI_ISA_OPCODES_AWAIT)                       // | || [B.1.1] L0_EX   ||
        && (c_fc.commit_ok == (uint8_t)OMNI_CISA_ONE_U)                                                              // | || [B.1.1] L0_CM   ||
        && (omni_isa_opcodes_execute(&c_bad, &c_out, &c_src, &c_fc) == OMNI_ISA_OPCODES_HALT)                        // | || [B.1.1] L0_HL   ||
        && (c_fc.last_err == (uint16_t)OMNI_ISA_OPCODES_ERR_VOID_REV);                                               // | || [B.1.1] L0_HLE  ||
  }                                                                                                                  // | || [B.1.1] L0_END  ||
  {                                                                                                                  // | || [B.1.1] L1_BEG  ||
    const omnicode_isa_syndrome_cfg_t s_nom = omni_isa_syndrome_fallback_cfg();                                      // | || [B.1.1] L1_NCF  ||
    omnicode_isa_syndrome_cfg_t s_bad = omni_isa_syndrome_fallback_cfg();                                            // | || [B.1.1] L1_BCF  ||
    omnicode_isa_syndrome_cfg_t s_out;                                                                               // | || [B.1.1] L1_OCF  ||
    omnicode_isa_syndrome_source_t s_src = OMNI_ISA_SYNDROME_SRC_FALLBACK;                                           // | || [B.1.1] L1_SRC  ||
    omnicode_isa_syndrome_flight_card_t s_fc;                                                                        // | || [B.1.1] L1_FC   ||
    s_bad.interface_rev = OMNI_ISA_SYNDROME_VOID_REV0;                                                               // | || [B.1.1] L1_BV   ||
    hub_ok = hub_ok && omni_isa_syndrome_is_ready()                                                                  // | || [B.1.1] L1_RDY  ||
        && (omni_isa_syndrome_execute(&s_nom, &s_out, &s_src, &s_fc) >= OMNI_ISA_SYNDROME_AWAIT)                     // | || [B.1.1] L1_EX   ||
        && (s_fc.commit_ok == (uint8_t)OMNI_CISA_ONE_U)                                                              // | || [B.1.1] L1_CM   ||
        && (omni_isa_syndrome_execute(&s_bad, &s_out, &s_src, &s_fc) == OMNI_ISA_SYNDROME_HALT)                      // | || [B.1.1] L1_HL   ||
        && (s_fc.last_err == (uint16_t)OMNI_ISA_SYNDROME_ERR_VOID_REV);                                              // | || [B.1.1] L1_HLE  ||
  }                                                                                                                  // | || [B.1.1] L1_END  ||
  {                                                                                                                  // | || [B.1.1] L2_BEG  ||
    const omnicode_isa_dar_cfg_t d_nom = omni_isa_dar_fallback_cfg();                                                // | || [B.1.1] L2_NCF  ||
    omnicode_isa_dar_cfg_t d_bad = omni_isa_dar_fallback_cfg();                                                      // | || [B.1.1] L2_BCF  ||
    omnicode_isa_dar_cfg_t d_out;                                                                                    // | || [B.1.1] L2_OCF  ||
    omnicode_isa_dar_source_t d_src = OMNI_ISA_DAR_SRC_FALLBACK;                                                     // | || [B.1.1] L2_SRC  ||
    omnicode_isa_dar_flight_card_t d_fc;                                                                             // | || [B.1.1] L2_FC   ||
    d_bad.interface_rev = OMNI_ISA_DAR_VOID_REV0;                                                                    // | || [B.1.1] L2_BV   ||
    hub_ok = hub_ok && omni_isa_dar_is_ready()                                                                       // | || [B.1.1] L2_RDY  ||
        && (omni_isa_dar_execute(&d_nom, &d_out, &d_src, &d_fc) >= OMNI_ISA_DAR_AWAIT)                               // | || [B.1.1] L2_EX   ||
        && (d_fc.commit_ok == (uint8_t)OMNI_CISA_ONE_U)                                                              // | || [B.1.1] L2_CM   ||
        && (omni_isa_dar_execute(&d_bad, &d_out, &d_src, &d_fc) == OMNI_ISA_DAR_HALT)                                // | || [B.1.1] L2_HL   ||
        && (d_fc.last_err == (uint16_t)OMNI_ISA_DAR_ERR_VOID_REV);                                                   // | || [B.1.1] L2_HLE  ||
  }                                                                                                                  // | || [B.1.1] L2_END  ||
  {                                                                                                                  // | || [B.1.1] L3_BEG  ||
    const omnicode_isa_frame_cfg_t f_nom = omni_isa_frame_fallback_cfg();                                            // | || [B.1.1] L3_NCF  ||
    omnicode_isa_frame_cfg_t f_bad = omni_isa_frame_fallback_cfg();                                                  // | || [B.1.1] L3_BCF  ||
    omnicode_isa_frame_cfg_t f_out;                                                                                  // | || [B.1.1] L3_OCF  ||
    omnicode_isa_frame_source_t f_src = OMNI_ISA_FRAME_SRC_FALLBACK;                                                 // | || [B.1.1] L3_SRC  ||
    omnicode_isa_frame_flight_card_t f_fc;                                                                           // | || [B.1.1] L3_FC   ||
    f_bad.interface_rev = OMNI_ISA_FRAME_VOID_REV0;                                                                  // | || [B.1.1] L3_BV   ||
    hub_ok = hub_ok && omni_isa_frame_is_ready()                                                                     // | || [B.1.1] L3_RDY  ||
        && (omni_isa_frame_execute(&f_nom, &f_out, &f_src, &f_fc) >= OMNI_ISA_FRAME_AWAIT)                           // | || [B.1.1] L3_EX   ||
        && (f_fc.commit_ok == (uint8_t)OMNI_CISA_ONE_U)                                                              // | || [B.1.1] L3_CM   ||
        && (omni_isa_frame_execute(&f_bad, &f_out, &f_src, &f_fc) == OMNI_ISA_FRAME_HALT)                            // | || [B.1.1] L3_HL   ||
        && (f_fc.last_err == (uint16_t)OMNI_ISA_FRAME_ERR_VOID_REV);                                                 // | || [B.1.1] L3_HLE  ||
  }                                                                                                                  // | || [B.1.1] L3_END  ||
  return stg_ok && hub_ok && tbl_ok;                                                                               // ==| || [B.1.1] S1_RET  ||
}                                                                                                                    // | || [B.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: [Square] Leaf 0 Opcodes: 29 Seed Ops, Extension Page 0x01, Fence & 3-ISA Native Bytes | Z=0 OPCODES ]--+ || [B.2] OPCODES   ||
// || | DOC: WHAT - Verifies all 29 seed ops, 0x0000 VOID, ext page 0x01, 0xF0..0xFF fence, 3-ISA regs & native bytes.  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures paged opcode growth & native x86_64/aarch64/riscv64 lowering never collide with sentinels.  | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Sweeps 0x0001..0x001D, builds an ISPG page, checks 3-ISA reg tables & verifies exact machine words. | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Seed ROM, Extension Page, Sentinel Fence, 3-ISA Reg Lowering & Native Encoder Verification ]------- | || [B.2.1] OPC_FN  ||
/** @brief Suite 2: verify Leaf 0 29 seed ops, ext page 0x01, sentinel fence & 3-ISA encoding. */                    // | || [B.2.1] DOC_S2  ||
OMNI_NODISCARD static inline bool c_isa_test_leaf0_opcodes_(void) OMNI_NOEXCEPT {                                    // | || [B.2.1] FN_S2   ||
  omnicode_isa_op_desc_t desc;                                                                                       // | || [B.2.1] DSC     ||
  omnicode_isa_page_desc_t ext_pg;                                                                                   // | || [B.2.1] EPG     ||
  omnicode_isa_op_desc_t ext_ops[OMNI_CISA_ONE_U];                                                                   // | || [B.2.1] EOP     ||
  omnicode_isa_operand_t op0;                                                                                        // | || [B.2.1] OP0     ||
  omnicode_isa_operand_t op1;                                                                                        // | || [B.2.1] OP1     ||
  omnicode_mach_inst_t inst;                                                                                         // | || [B.2.1] INS     ||
  omnicode_isa_lowering_plan_t plan;                                                                                 // | || [B.2.1] PLN     ||
  uint16_t op_id = 0U;                                                                                               // | || [B.2.1] OID     ||
  uint16_t err = 0U;                                                                                                 // | || [B.2.1] ERR     ||
  uint8_t hw = 0U;                                                                                                   // | || [B.2.1] HWR     ||
  int8_t slot = 0;                                                                                                   // | || [B.2.1] SLT     ||
  bool ok = true;                                                                                                    // | || [B.2.1] OK_V    ||
  omni_memzero_fixed(&desc, sizeof(desc));                                                                           // | || [B.2.1] Z_DSC   ||
  omni_memzero_fixed(&ext_pg, sizeof(ext_pg));                                                                       // | || [B.2.1] Z_EPG   ||
  omni_memzero_fixed(ext_ops, sizeof(ext_ops));                                                                      // | || [B.2.1] Z_EOP   ||
  omni_memzero_fixed(&op0, sizeof(op0));                                                                             // | || [B.2.1] Z_OP0   ||
  omni_memzero_fixed(&op1, sizeof(op1));                                                                             // | || [B.2.1] Z_OP1   ||
  omni_memzero_fixed(&inst, sizeof(inst));                                                                           // | || [B.2.1] Z_INS   ||
  omni_memzero_fixed(&plan, sizeof(plan));                                                                           // | || [B.2.1] Z_PLN   ||
  for (op_id = (uint16_t)OMNI_ISA_OP_ADD; op_id <= (uint16_t)OMNI_ISA_OP_HALT; ++op_id) {                            // | || [B.2.1] LP_29   ||
    ok = ok && (omni_isa_lookup_seed_op(op_id, &desc, &err) == OMNI_ISA_OPCODES_PROCEED)                             // | || [B.2.1] LK_OK   ||
        && (desc.opcode_id == op_id) && (err == 0U);                                                                 // | || [B.2.1] LK_ID   ||
  }                                                                                                                  // | || [B.2.1] END_29  ||
  ok = ok && (omni_isa_lookup_seed_op((uint16_t)OMNI_ISA_OP_VOID, &desc, &err)                                       // | || [B.2.1] LK_VD1  ||
              == OMNI_ISA_OPCODES_ROLLBACK)                                                                          // | || [B.2.1] LK_VD2  ||
      && (err == (uint16_t)OMNI_ISA_OPCODES_ERR_UNKNOWN_OP)                                                          // | || [B.2.1] LK_VDE  ||
      && (omni_isa_lookup_seed_op(OMNI_CISA_FENCE_PG_F0, &desc, &err) == OMNI_ISA_OPCODES_HALT)                      // | || [B.2.1] FN_F0   ||
      && (err == (uint16_t)OMNI_ISA_OPCODES_ERR_SENTINEL_LOCK)                                                       // | || [B.2.1] FN_F0E  ||
      && (omni_isa_lookup_seed_op(OMNI_CISA_FENCE_PG_F3, &desc, &err) == OMNI_ISA_OPCODES_HALT)                      // | || [B.2.1] FN_F3   ||
      && (err == (uint16_t)OMNI_ISA_OPCODES_ERR_SENTINEL_LOCK)                                                       // | || [B.2.1] FN_F3E  ||
      && (omni_isa_lookup_seed_op(OMNI_CISA_FENCE_SUB_F3, &desc, &err) == OMNI_ISA_OPCODES_HALT)                     // | || [B.2.1] FN_SF   ||
      && (err == (uint16_t)OMNI_ISA_OPCODES_ERR_SENTINEL_LOCK);                                                      // | || [B.2.1] FN_SFE  ||
  ext_pg.page_magic = (uint32_t)OMNI_ISA_PAGE_DESC_MAGIC;                                                            // | || [B.2.1] PG_MG   ||
  ext_pg.op_count = (uint16_t)OMNI_CISA_ONE_U;                                                                       // | || [B.2.1] PG_CN   ||
  ext_pg.abi_rev = (uint16_t)OMNI_CISA_TEST_REV;                                                                     // | || [B.2.1] PG_RV   ||
  ext_pg.page_id = (uint8_t)OMNI_ISA_PAGE_BIT_SWAR;                                                                  // | || [B.2.1] PG_ID   ||
  ext_pg.band_kind = (uint8_t)OMNI_ISA_PAGE_BIT_SWAR;                                                                // | || [B.2.1] PG_BD   ||
  ext_pg.arch_mask = (uint8_t)OMNI_ISA_ARCH_MASK_ALL;                                                                // | || [B.2.1] PG_AR   ||
  ext_pg.flags = OMNI_CISA_EXT_FLG_ACTIVE;                                                                           // | || [B.2.1] PG_FL   ||
  ext_ops[0].opcode_id = OMNI_CISA_EXT_OP_0101;                                                                      // | || [B.2.1] EO_ID   ||
  ext_ops[0].family = (uint8_t)OMNI_ISA_FAM_ARITH;                                                                   // | || [B.2.1] EO_FM   ||
  ext_ops[0].arity = (uint8_t)OMNI_ISA_K_AR2;                                                                        // | || [B.2.1] EO_AR   ||
  ext_ops[0].width_mask = (uint8_t)OMNI_ISA_K_W3F;                                                                   // | || [B.2.1] EO_WM   ||
  ext_ops[0].wall_mask = (uint8_t)OMNI_ISA_K_L0F;                                                                    // | || [B.2.1] EO_WL   ||
  ext_ops[0].enc_flags = OMNI_CISA_EXT_OP_FLAGS;                                                                     // | || [B.2.1] EO_EF   ||
  ext_ops[0].x86_min_len = OMNI_CISA_X86_LEN_3;                                                                      // | || [B.2.1] EO_X8   ||
  ext_ops[0].arm64_len = OMNI_CISA_WORD_LEN_4;                                                                       // | || [B.2.1] EO_A6   ||
  ext_ops[0].rv64_len = OMNI_CISA_WORD_LEN_4;                                                                        // | || [B.2.1] EO_RV   ||
  ext_ops[0].seq_min = (uint8_t)OMNI_CISA_ONE_U;                                                                     // | || [B.2.1] EO_SQ   ||
  ok = ok && (omni_isa_validate_page_desc(&ext_pg, &err) == OMNI_ISA_OPCODES_PROCEED)                                // | || [B.2.1] VP_OK   ||
      && (omni_isa_lookup_op_ext(&ext_pg, ext_ops, OMNI_CISA_EXT_OP_0101, &desc, &err)                               // | || [B.2.1] LE_OK1  ||
          == OMNI_ISA_OPCODES_PROCEED) && (desc.opcode_id == OMNI_CISA_EXT_OP_0101)                                  // | || [B.2.1] LE_OK2  ||
      && (omni_isa_query_lowering_ext(&ext_pg, ext_ops, OMNI_CISA_EXT_OP_0101,                                       // | || [B.2.1] QEX_1   ||
                                      (uint8_t)OMNI_ARCH_X86_64, OMNI_CISA_WIDTH_64,                                 // | || [B.2.1] QEX_2   ||
                                      (uint8_t)OMNI_ISA_WALL_TRAP, &plan, &err)                                      // | || [B.2.1] QEX_3A  ||
          == OMNI_ISA_OPCODES_PROCEED)                                                                               // | || [B.2.1] QEX_3B  ||
      && (plan.opcode_id == OMNI_CISA_EXT_OP_0101)                                                                   // | || [B.2.1] QEX_4   ||
      && (omni_isa_lookup_op_ext(&ext_pg, ext_ops, OMNI_CISA_EXT_OP_MISS, &desc, &err)                               // | || [B.2.1] LE_MS1  ||
          == OMNI_ISA_OPCODES_ROLLBACK)                                                                              // | || [B.2.1] LE_MS2  ||
      && (err == (uint16_t)OMNI_ISA_OPCODES_ERR_UNKNOWN_OP);                                                         // | || [B.2.1] LE_MSE  ||
  ext_pg.arch_mask = OMNI_CISA_ARCH_ARM_ONLY;                                                                        // | || [B.2.1] EX_AMO  ||
  ok = ok && (omni_isa_query_lowering_ext(&ext_pg, ext_ops, OMNI_CISA_EXT_OP_0101,                                   // | || [B.2.1] QXA_1   ||
                                          (uint8_t)OMNI_ARCH_X86_64, OMNI_CISA_WIDTH_64,                             // | || [B.2.1] QXA_2   ||
                                          (uint8_t)OMNI_ISA_WALL_TRAP, &plan, &err)                                  // | || [B.2.1] QXA_3   ||
              == OMNI_ISA_OPCODES_ROLLBACK);                                                                         // | || [B.2.1] QXA_4   ||
  ext_pg.arch_mask = (uint8_t)OMNI_ISA_ARCH_MASK_ALL;                                                                // | || [B.2.1] EX_AMA  ||
  ok = ok && (omni_isa_width_to_mask(OMNI_CISA_WIDTH_64) == OMNI_CISA_WIDTH_MASK_64)                                 // | || [B.2.1] WM_64   ||
      && (omni_isa_width_to_mask(OMNI_CISA_WIDTH_BAD) == 0U)                                                         // | || [B.2.1] WM_BD   ||
      && omni_isa_op_supports_width_wall(                                                                            // | || [B.2.1] SWW_O1  ||
             &ext_ops[0], OMNI_CISA_WIDTH_64, (uint8_t)OMNI_ISA_WALL_TRAP)                                           // | || [B.2.1] SWW_O2  ||
      && !omni_isa_op_supports_width_wall(                                                                           // | || [B.2.1] SWW_B1  ||
             &ext_ops[0], OMNI_CISA_WIDTH_BAD, (uint8_t)OMNI_ISA_WALL_TRAP)                                          // | || [B.2.1] SWW_B2  ||
      && omni_isa_reg_is_callee_saved(OMNI_CISA_SLOT_P1)                                                             // | || [B.2.1] CS_P1   ||
      && !omni_isa_reg_is_callee_saved(OMNI_CISA_SLOT_P4);                                                           // | || [B.2.1] CS_P4   ||
  ext_pg.page_id = (uint8_t)OMNI_ISA_SENTINEL_PAGE_MIN;                                                              // | || [B.2.1] PG_SNT  ||
  ok = ok && (omni_isa_validate_page_desc(&ext_pg, &err) == OMNI_ISA_OPCODES_HALT)                                   // | || [B.2.1] VP_HLT  ||
      && (err == (uint16_t)OMNI_ISA_OPCODES_ERR_SENTINEL_LOCK);                                                      // | || [B.2.1] VP_HLE  ||
  for (slot = (int8_t)OMNI_CISA_ONE_U; slot <= (int8_t)OMNI_REG_ADDR_MAX; ++slot) {                                  // | || [B.2.1] LP_RG   ||
    ok = ok                                                                                                          // | || [B.2.1] RG_0    ||
        && (omni_isa_lower_reg(slot, (uint8_t)OMNI_ARCH_X86_64, &hw, &err)                                           // | || [B.2.1] RG_X8A  ||
            == OMNI_ISA_OPCODES_PROCEED)                                                                             // | || [B.2.1] RG_X8B  ||
        && (omni_isa_lower_reg(slot, (uint8_t)OMNI_ARCH_AARCH64, &hw, &err)                                          // | || [B.2.1] RG_A6A  ||
            == OMNI_ISA_OPCODES_PROCEED)                                                                             // | || [B.2.1] RG_A6B  ||
        && (omni_isa_lower_reg(slot, (uint8_t)OMNI_ARCH_RISCV64, &hw, &err)                                          // | || [B.2.1] RG_RVA  ||
            == OMNI_ISA_OPCODES_PROCEED);                                                                            // | || [B.2.1] RG_RVB  ||
  }                                                                                                                  // | || [B.2.1] END_RG  ||
  ok = ok && (omni_isa_lower_reg(0, (uint8_t)OMNI_ARCH_AARCH64, &hw, &err)                                           // | || [B.2.1] ZR_A6A  ||
              == OMNI_ISA_OPCODES_PROCEED)                                                                           // | || [B.2.1] ZR_A6B  ||
      && (hw == (uint8_t)OMNI_ISA_A64_ZR)                                                                            // | || [B.2.1] ZR_A6V  ||
      && (omni_isa_lower_reg(0, (uint8_t)OMNI_ARCH_RISCV64, &hw, &err) == OMNI_ISA_OPCODES_PROCEED)                  // | || [B.2.1] ZR_RV   ||
      && (hw == 0U)                                                                                                  // | || [B.2.1] ZR_RVV  ||
      && (omni_isa_lower_reg(0, (uint8_t)OMNI_ARCH_X86_64, &hw, &err) == OMNI_ISA_OPCODES_ROLLBACK)                  // | || [B.2.1] ZR_X8   ||
      && (omni_isa_lower_reg(OMNI_CISA_SLOT_M4, (uint8_t)OMNI_ARCH_X86_64, &hw, &err)                                // | || [B.2.1] RM_M41  ||
          == OMNI_ISA_OPCODES_ROLLBACK)                                                                              // | || [B.2.1] RM_M42  ||
      && (omni_isa_lower_reg(OMNI_CISA_SLOT_OOB, (uint8_t)OMNI_ARCH_X86_64, &hw, &err)                               // | || [B.2.1] RM_OB1  ||
          == OMNI_ISA_OPCODES_ROLLBACK);                                                                             // | || [B.2.1] RM_OB2  ||
  op0.reg_slot = OMNI_CISA_SLOT_P4;                                                                                  // | || [B.2.1] O0_R    ||
  op0.kind = (uint8_t)OMNI_ISA_OPND_REG;                                                                             // | || [B.2.1] O0_K    ||
  op0.width_bits = OMNI_CISA_WIDTH_64;                                                                               // | || [B.2.1] O0_W    ||
  op1.reg_slot = OMNI_CISA_SLOT_P5;                                                                                  // | || [B.2.1] O1_R    ||
  op1.kind = (uint8_t)OMNI_ISA_OPND_REG;                                                                             // | || [B.2.1] O1_K    ||
  op1.width_bits = OMNI_CISA_WIDTH_64;                                                                               // | || [B.2.1] O1_W    ||
  {                                                                                                                  // | || [B.2.1] EN_OPN  ||
    const uint8_t a_x86 = (uint8_t)OMNI_ARCH_X86_64;                                                                 // | || [B.2.1] C_X86   ||
    const uint8_t a_a64 = (uint8_t)OMNI_ARCH_AARCH64;                                                                // | || [B.2.1] C_A64   ||
    const uint8_t a_rv64 = (uint8_t)OMNI_ARCH_RISCV64;                                                               // | || [B.2.1] C_RV64  ||
    const uint8_t w64 = OMNI_CISA_WIDTH_64;                                                                          // | || [B.2.1] C_W64   ||
    const uint8_t wt = (uint8_t)OMNI_ISA_WALL_TRAP;                                                                  // | || [B.2.1] C_WT    ||
    const uint8_t ws = (uint8_t)OMNI_ISA_WALL_SAT;                                                                   // | || [B.2.1] C_WS    ||
    const uint16_t op_add = (uint16_t)OMNI_ISA_OP_ADD;                                                               // | || [B.2.1] C_ADD   ||
    const omnicode_isa_operand_t *const no_op = (const omnicode_isa_operand_t *)OMNI_NULL;                           // | || [B.2.1] C_NO    ||
    ok = ok                                                                                                          // | || [B.2.1] EN_0    ||
        && (omni_isa_encode_native(op_add, a_x86, w64, wt, &op0, &op1, &inst, &err)                                  // | || [B.2.1] EX_X8A  ||
            == OMNI_ISA_OPCODES_PROCEED)                                                                             // | || [B.2.1] EX_X8B  ||
        && (inst.byte_len == OMNI_CISA_X86_LEN_3)                                                                    // | || [B.2.1] EX_X8L  ||
        && (inst.hw_encoding_word == OMNI_CISA_X86_ADD_RAX_RCX)                                                      // | || [B.2.1] EX_X8V  ||
        && ((inst.flags & OMNI_ISA_ENC_FLAG_WX_PASSIVE) != 0U)                                                       // | || [B.2.1] EX_X8W  ||
        && (omni_isa_encode_native(op_add, a_a64, w64, wt, &op0, &op1, &inst, &err)                                  // | || [B.2.1] EX_A6A  ||
            == OMNI_ISA_OPCODES_PROCEED)                                                                             // | || [B.2.1] EX_A6B  ||
        && (inst.byte_len == OMNI_CISA_WORD_LEN_4)                                                                   // | || [B.2.1] EX_A6L  ||
        && (inst.hw_encoding_word == OMNI_CISA_A64_ADD_X0_X1)                                                        // | || [B.2.1] EX_A6V  ||
        && (omni_isa_encode_native(op_add, a_rv64, w64, wt, &op0, &op1, &inst, &err)                                 // | || [B.2.1] EX_RVA  ||
            == OMNI_ISA_OPCODES_PROCEED)                                                                             // | || [B.2.1] EX_RVB  ||
        && (inst.byte_len == OMNI_CISA_WORD_LEN_4)                                                                   // | || [B.2.1] EX_RVL  ||
        && (inst.hw_encoding_word == OMNI_CISA_RV64_ADD_A0_A1)                                                       // | || [B.2.1] EX_RVV  ||
        && (omni_isa_encode_native((uint16_t)OMNI_ISA_OP_AWAIT, a_x86, w64, wt, no_op, no_op, &inst,                 // | || [B.2.1] E0_X8A  ||
                                   &err) == OMNI_ISA_OPCODES_PROCEED)                                                // | || [B.2.1] E0_X8B  ||
        && (inst.byte_len == OMNI_CISA_X86_LEN_2)                                                                    // | || [B.2.1] E0_X8L  ||
        && (inst.hw_encoding_word == (uint32_t)OMNI_X86_PAUSE_W)                                                     // | || [B.2.1] E0_X8W  ||
        && (omni_isa_encode_native((uint16_t)OMNI_ISA_OP_FENCE, a_a64, w64, wt, no_op, no_op, &inst,                 // | || [B.2.1] E0_A6A  ||
                                   &err) == OMNI_ISA_OPCODES_PROCEED)                                                // | || [B.2.1] E0_A6B  ||
        && (inst.hw_encoding_word == (uint32_t)OMNI_A64_DSB_SY_W)                                                    // | || [B.2.1] E0_A6V  ||
        && (omni_isa_encode_native((uint16_t)OMNI_ISA_OP_HALT, a_rv64, w64, wt, no_op, no_op, &inst,                 // | || [B.2.1] E0_RVA  ||
                                   &err) == OMNI_ISA_OPCODES_PROCEED)                                                // | || [B.2.1] E0_RVB  ||
        && (inst.hw_encoding_word == (uint32_t)OMNI_RV64_EBREAK_W)                                                   // | || [B.2.1] E0_RVV  ||
        && (omni_isa_encode_native(OMNI_CISA_FENCE_PG_F3, a_x86, w64, wt, &op0, &op1, &inst, &err)                   // | || [B.2.1] EF_H1   ||
            == OMNI_ISA_OPCODES_HALT)                                                                                // | || [B.2.1] EF_H2   ||
        && (err == (uint16_t)OMNI_ISA_OPCODES_ERR_SENTINEL_LOCK)                                                     // | || [B.2.1] EF_H3   ||
        && (omni_isa_encode_native(op_add, OMNI_CISA_ARCH_BAD, w64, wt, &op0, &op1, &inst, &err)                     // | || [B.2.1] EB_A1   ||
            == OMNI_ISA_OPCODES_ROLLBACK)                                                                            // | || [B.2.1] EB_A2   ||
        && (err == (uint16_t)OMNI_ISA_OPCODES_ERR_ENCODE_BOUNDS)                                                     // | || [B.2.1] EB_A3   ||
        && (omni_isa_query_lowering(op_add, a_x86, w64, ws, &plan, &err)                                             // | || [B.2.1] QL_OK1  ||
            == OMNI_ISA_OPCODES_PROCEED)                                                                             // | || [B.2.1] QL_OK2  ||
        && (plan.seq_len >= (uint8_t)OMNI_CISA_ONE_U) && (plan.total_min_bytes > 0U)                                 // | || [B.2.1] QL_OK3  ||
        && (omni_isa_query_lowering(op_add, a_x86, OMNI_CISA_WIDTH_BAD, wt, &plan, &err)                             // | || [B.2.1] QL_BD1  ||
            == OMNI_ISA_OPCODES_ROLLBACK);                                                                           // | || [B.2.1] QL_BD2  ||
    {                                                                                                                // | || [B.2.1] EX_ENC  ||
      omnicode_isa_operand_t imm_op = {OMNI_CISA_IMM_42, 0,                                                          // | || [B.2.1] IM_OP1  ||
                                       (uint8_t)OMNI_ISA_OPND_IMM, w64, 0U, 0U};                                     // | || [B.2.1] IM_OP2  ||
      uint8_t emit_buf[OMNI_CISA_APPEND_CAP_4] = {0U, 0U, 0U, 0U};                                                   // | || [B.2.1] AP_BUF  ||
      size_t cur = 0U;                                                                                               // | || [B.2.1] AP_CUR  ||
      ok = ok                                                                                                        // | || [B.2.1] NB_0    ||
          && (omni_isa_encode_native((uint16_t)OMNI_ISA_OP_NEGATE, a_x86, w64,                                       // | || [B.2.1] NG_X1A  ||
                                     wt, &op0, no_op, &inst, &err)                                                   // | || [B.2.1] NG_X1B  ||
              == OMNI_ISA_OPCODES_PROCEED)                                                                           // | || [B.2.1] NG_X2   ||
          && (inst.byte_len == OMNI_CISA_X86_LEN_3)                                                                  // | || [B.2.1] NG_XL   ||
          && (inst.hw_encoding_word == OMNI_CISA_X86_NEG_RAX)                                                        // | || [B.2.1] NG_XW   ||
          && ((inst.flags & OMNI_ISA_ENC_FLAG_UNARY) != 0U)                                                          // | || [B.2.1] NG_XF   ||
          && (omni_isa_append_inst_bytes(&inst, emit_buf, sizeof(emit_buf), &cur, &err)                              // | || [B.2.1] AP_1A   ||
              == OMNI_ISA_OPCODES_PROCEED)                                                                           // | || [B.2.1] AP_1B   ||
          && (cur == (size_t)OMNI_CISA_X86_LEN_3)                                                                    // | || [B.2.1] AP_1C   ||
          && (omni_isa_append_inst_bytes(&inst, emit_buf, sizeof(emit_buf), &cur, &err)                              // | || [B.2.1] AP_2A   ||
              == OMNI_ISA_OPCODES_ROLLBACK)                                                                          // | || [B.2.1] AP_2B   ||
          && (err == (uint16_t)OMNI_ISA_OPCODES_ERR_ENCODE_BOUNDS)                                                   // | || [B.2.1] AP_2E   ||
          && (cur == (size_t)OMNI_CISA_X86_LEN_3) && (emit_buf[OMNI_CISA_X86_LEN_3] == 0U)                           // | || [B.2.1] AP_2Z   ||
          && (omni_isa_encode_native((uint16_t)OMNI_ISA_OP_NEGATE, a_a64, w64,                                       // | || [B.2.1] NG_A1A  ||
                                     wt, &op0, no_op, &inst, &err)                                                   // | || [B.2.1] NG_A1B  ||
              == OMNI_ISA_OPCODES_PROCEED)                                                                           // | || [B.2.1] NG_A2   ||
          && (inst.hw_encoding_word == OMNI_CISA_A64_NEG_X0)                                                         // | || [B.2.1] NG_AW   ||
          && (omni_isa_encode_native((uint16_t)OMNI_ISA_OP_NEGATE, a_rv64, w64,                                      // | || [B.2.1] NG_R1A  ||
                                     wt, &op0, no_op, &inst, &err)                                                   // | || [B.2.1] NG_R1B  ||
              == OMNI_ISA_OPCODES_PROCEED)                                                                           // | || [B.2.1] NG_R2   ||
          && (inst.hw_encoding_word == OMNI_CISA_RV64_NEG_A0)                                                        // | || [B.2.1] NG_RW   ||
          && (omni_isa_encode_native((uint16_t)OMNI_ISA_OP_BIND, a_x86, w64,                                         // | || [B.2.1] BI_X1A  ||
                                     wt, &op0, &imm_op, &inst, &err)                                                 // | || [B.2.1] BI_X1B  ||
              == OMNI_ISA_OPCODES_PROCEED)                                                                           // | || [B.2.1] BI_X2   ||
          && (inst.byte_len == OMNI_CISA_X86_LEN_7)                                                                  // | || [B.2.1] BI_XL   ||
          && (inst.hw_encoding_word == (uint32_t)OMNI_CISA_IMM_42)                                                   // | || [B.2.1] BI_XW   ||
          && (inst.bytes[0] == OMNI_CISA_X86_MOVI_B0)                                                                // | || [B.2.1] BI_XB0  ||
          && (inst.bytes[1] == OMNI_CISA_X86_MOVI_B1)                                                                // | || [B.2.1] BI_XB1  ||
          && (inst.bytes[OMNI_CISA_X86_LEN_2] == OMNI_CISA_X86_MOVI_B2)                                              // | || [B.2.1] BI_XB2  ||
          && (inst.bytes[OMNI_CISA_X86_LEN_3] == OMNI_CISA_X86_MOVI_B3)                                              // | || [B.2.1] BI_XB3  ||
          && ((inst.flags & OMNI_ISA_ENC_FLAG_REG_IMM) != 0U)                                                        // | || [B.2.1] BI_XF   ||
          && (omni_isa_encode_native((uint16_t)OMNI_ISA_OP_BIND, a_a64, w64,                                         // | || [B.2.1] BI_A1A  ||
                                     wt, &op0, &imm_op, &inst, &err)                                                 // | || [B.2.1] BI_A1B  ||
              == OMNI_ISA_OPCODES_PROCEED)                                                                           // | || [B.2.1] BI_A2   ||
          && (inst.hw_encoding_word == OMNI_CISA_A64_MOVZ_X0_42)                                                     // | || [B.2.1] BI_AW   ||
          && (omni_isa_encode_native((uint16_t)OMNI_ISA_OP_BIND, a_rv64, w64,                                        // | || [B.2.1] BI_R1A  ||
                                     wt, &op0, &imm_op, &inst, &err)                                                 // | || [B.2.1] BI_R1B  ||
              == OMNI_ISA_OPCODES_PROCEED)                                                                           // | || [B.2.1] BI_R2   ||
          && (inst.hw_encoding_word == OMNI_CISA_RV64_ADDI_A0_42);                                                   // | || [B.2.1] BI_RW   ||
    }                                                                                                                // | || [B.2.1] EE_ENC  ||
  }                                                                                                                  // | || [B.2.1] EN_CLS  ||
  return ok;                                                                                                       // ==| || [B.2.1] S2_RET  ||
}                                                                                                                    // | || [B.2.1] END_S2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: <Triangle> Leaves 1..2: CSR @-4 TrapSyndrome & 24B DAR 3-Grace Escalation | Z=0 SYN_DAR ]--------------+ || [B.3] SYN_DAR   ||
// || | DOC: WHAT - Verifies 64b CSR @-4 pack/unpack/supervisor latch, guest reject, 3-grace DAR & Academy Trial mode.  | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Ensures hardware traps record truthfully in @-4 & escalate cleanly to Double-Lock after 3 retries.  | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Packs traps into RegBank @-4, exercises attempts 0..3 + NULL:TRIP & checks ticket parity tamper.    | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: CSR @-4 Syndrome & Passive 24B DAR Period-of-Grace Verification Suite ]---------------------------- | || [B.3.1] SD_FN   ||
/** @brief Suite 3: verify Leaf 1 CSR @-4 TrapSyndrome & Leaf 2 24B DAR 3-grace / Double-Lock. */                    // | || [B.3.1] DOC_S3  ||
OMNI_NODISCARD static inline bool c_isa_test_leaves1_2_syn_dar_(void) OMNI_NOEXCEPT {                                // | || [B.3.1] FN_S3   ||
  omnicode_regbank_t bank;                                                                                           // | || [B.3.1] BNK     ||
  omnicode_trap_syndrome_t syn_irq;                                                                                  // | || [B.3.1] S_IRQ   ||
  omnicode_trap_syndrome_t syn_hlt;                                                                                  // | || [B.3.1] S_HLT   ||
  omnicode_trap_syndrome_t syn_rd;                                                                                   // | || [B.3.1] S_RD    ||
  omnicode_dar_ticket_t tkt;                                                                                         // | || [B.3.1] TKT     ||
  const omnicode_isa_dar_cfg_t dcfg = omni_isa_dar_fallback_cfg();                                                   // | || [B.3.1] DCFG    ||
  uint16_t err = 0U;                                                                                                 // | || [B.3.1] ERR     ||
  bool ok = true;                                                                                                    // | || [B.3.1] OK_V    ||
  omni_memzero_fixed(&bank, sizeof(bank));                                                                           // | || [B.3.1] Z_BNK   ||
  omni_memzero_fixed(&syn_irq, sizeof(syn_irq));                                                                     // | || [B.3.1] Z_SI    ||
  omni_memzero_fixed(&syn_hlt, sizeof(syn_hlt));                                                                     // | || [B.3.1] Z_SH    ||
  omni_memzero_fixed(&syn_rd, sizeof(syn_rd));                                                                       // | || [B.3.1] Z_SR    ||
  omni_memzero_fixed(&tkt, sizeof(tkt));                                                                             // | || [B.3.1] Z_TKT   ||
  {                                                                                                                  // | || [B.3.1] SD_OPN  ||
    const uint8_t a_x86 = (uint8_t)OMNI_ARCH_X86_64;                                                                 // | || [B.3.1] C_X86   ||
    const uint8_t a_a64 = (uint8_t)OMNI_ARCH_AARCH64;                                                                // | || [B.3.1] C_A64   ||
    const uint8_t p_sup = (uint8_t)OMNI_REG_PRIV_SUPERVISOR;                                                         // | || [B.3.1] C_SUP   ||
    const uint8_t p_gst = (uint8_t)OMNI_REG_PRIV_GUEST;                                                              // | || [B.3.1] C_GST   ||
    const uint8_t r_mic = (uint8_t)OMNI_ISA_RING_MICRO;                                                              // | || [B.3.1] C_MIC   ||
    const uint8_t r_mac = (uint8_t)OMNI_ISA_RING_MACRO;                                                              // | || [B.3.1] C_MAC   ||
    const uint16_t op_add = (uint16_t)OMNI_ISA_OP_ADD;                                                               // | || [B.3.1] C_ADD   ||
    const uint16_t op_hlt = (uint16_t)OMNI_ISA_OP_HALT;                                                              // | || [B.3.1] C_HLT   ||
    const uint16_t e_unk = (uint16_t)OMNI_ISA_OPCODES_ERR_UNKNOWN_OP;                                                // | || [B.3.1] C_UNK   ||
    const uint16_t e_dbl = (uint16_t)OMNI_ISA_DAR_ERR_DOUBLE_HALT;                                                   // | || [B.3.1] C_DBL   ||
    const uint8_t s_irq = (uint8_t)OMNI_TRAP_IRQ_PREEMPT;                                                            // | || [B.3.1] C_SIQ   ||
    const uint8_t s_nul = (uint8_t)OMNI_SENTINEL_NULL;                                                               // | || [B.3.1] C_SNL   ||
    const uint8_t m_tri = (uint8_t)OMNI_MODE_ACADEMY_TRIAL;                                                          // | || [B.3.1] C_MTR   ||
    const uint8_t v_irq = OMNI_CISA_HW_VEC_IRQ;                                                                      // | || [B.3.1] C_VIQ   ||
    const uint8_t v_pf = OMNI_CISA_HW_VEC_PF;                                                                        // | || [B.3.1] C_VPF   ||
    ok = ok                                                                                                          // | || [B.3.1] SD_0    ||
        && (omni_isa_syndrome_pack(s_irq, a_x86, true, false, p_sup, e_unk, op_add, v_irq,                           // | || [B.3.1] PK_IQ1  ||
                                   &syn_irq, &err) == OMNI_ISA_SYNDROME_PROCEED)                                     // | || [B.3.1] PK_IQ2  ||
        && (omni_isa_syndrome_unpack(syn_irq.raw_word, &syn_rd, &err) == OMNI_ISA_SYNDROME_PROCEED)                  // | || [B.3.1] UP_IQ1  ||
        && (syn_rd.sentinel_byte == s_irq)                                                                           // | || [B.3.1] UP_IQ2  ||
        && (syn_rd.opcode_id == op_add) && (syn_rd.hw_vector == v_irq)                                               // | || [B.3.1] UP_IQ3  ||
        && (omni_isa_syndrome_pack(OMNI_CISA_BAD_SENT, a_x86, true, true, p_sup, e_unk, op_add,                      // | || [B.3.1] PK_BD1  ||
                                   v_pf, &syn_rd, &err) == OMNI_ISA_SYNDROME_ROLLBACK)                               // | || [B.3.1] PK_BD2  ||
        && (err == (uint16_t)OMNI_ISA_SYNDROME_ERR_NON_SENTINEL)                                                     // | || [B.3.1] PK_BD3  ||
        && (omni_isa_syndrome_pack(s_nul, a_x86, true, true, p_sup, e_dbl, op_hlt, v_pf,                             // | || [B.3.1] PK_HR1  ||
                                   &syn_rd, &err) == OMNI_ISA_SYNDROME_ROLLBACK)                                     // | || [B.3.1] PK_HR2  ||
        && (omni_isa_syndrome_latch_regbank(&bank, &syn_irq, p_gst, &err)                                            // | || [B.3.1] LT_GS1  ||
            == OMNI_ISA_SYNDROME_ROLLBACK)                                                                           // | || [B.3.1] LT_GS1B ||
        && (err == (uint16_t)OMNI_ISA_SYNDROME_ERR_CSR_SLOT_FAULT)                                                   // | || [B.3.1] LT_GS2  ||
        && (omni_isa_syndrome_latch_regbank(&bank, &syn_irq, p_sup, &err)                                            // | || [B.3.1] LT_SP1  ||
            == OMNI_ISA_SYNDROME_PROCEED)                                                                            // | || [B.3.1] LT_SP1B ||
        && (omni_isa_syndrome_read_regbank(&bank, &syn_rd, &err) == OMNI_ISA_SYNDROME_PROCEED)                       // | || [B.3.1] RD_SP1  ||
        && (syn_rd.raw_word == syn_irq.raw_word);                                                                    // | || [B.3.1] RD_SP2  ||
    ok = ok                                                                                                          // | || [B.3.1] DR_0    ||
        && (omni_isa_dar_prescribe(&syn_irq, r_mic, OMNI_CISA_ATT_0, m_tri, &dcfg, &tkt, &err)                       // | || [B.3.1] DR_A0A  ||
            == OMNI_ISA_DAR_PROCEED)                                                                                 // | || [B.3.1] DR_A0B  ||
        && (tkt.halt_class == (uint8_t)OMNI_ISA_HALT_SINGLE_HALT_ROLLBACK)                                           // | || [B.3.1] DR_A0H  ||
        && (tkt.recovery_verb == (uint8_t)OMNI_ISA_DAR_VERB_RETRY_STEP)                                              // | || [B.3.1] DR_A0V  ||
        && ((tkt.mode_flags & m_tri) != 0U) && (tkt.escalate_operator == 0U)                                         // | || [B.3.1] DR_A0M  ||
        && (omni_isa_dar_validate_ticket(&tkt, &err) == OMNI_ISA_DAR_PROCEED)                                        // | || [B.3.1] DR_V0   ||
        && (omni_isa_dar_prescribe(&syn_irq, r_mic, OMNI_CISA_ATT_1, 0U, &dcfg, &tkt, &err)                          // | || [B.3.1] DR_A1A  ||
            == OMNI_ISA_DAR_PROCEED)                                                                                 // | || [B.3.1] DR_A1B  ||
        && (omni_isa_dar_prescribe(&syn_irq, r_mic, OMNI_CISA_ATT_2, 0U, &dcfg, &tkt, &err)                          // | || [B.3.1] DR_A2A  ||
            == OMNI_ISA_DAR_PROCEED)                                                                                 // | || [B.3.1] DR_A2B  ||
        && (omni_isa_dar_prescribe(&syn_irq, r_mic, OMNI_CISA_ATT_3, 0U, &dcfg, &tkt, &err)                          // | || [B.3.1] DR_A3A  ||
            == OMNI_ISA_DAR_HALT)                                                                                    // | || [B.3.1] DR_A3B  ||
        && (err == e_dbl)                                                                                            // | || [B.3.1] DR_A3E  ||
        && (tkt.halt_class == (uint8_t)OMNI_ISA_HALT_DOUBLE_HALT_LOCK)                                               // | || [B.3.1] DR_A3H  ||
        && (tkt.recovery_verb == (uint8_t)OMNI_ISA_DAR_VERB_LOCK_OPERATOR)                                           // | || [B.3.1] DR_A3V  ||
        && (tkt.escalate_operator == 1U)                                                                             // | || [B.3.1] DR_A3X  ||
        && (omni_isa_dar_validate_ticket(&tkt, &err) == OMNI_ISA_DAR_HALT)                                           // | || [B.3.1] DR_V3   ||
        && (omni_isa_dar_prescribe(&syn_irq, OMNI_CISA_RING_OOB, OMNI_CISA_ATT_0, 0U, &dcfg,                         // | || [B.3.1] DR_RG1  ||
                                   &tkt, &err) == OMNI_ISA_DAR_ROLLBACK)                                             // | || [B.3.1] DR_RG2  ||
        && (err == (uint16_t)OMNI_ISA_DAR_ERR_RING_OR_GRACE);                                                        // | || [B.3.1] DR_RG3  ||
    ok = ok                                                                                                          // | || [B.3.1] HL_0    ||
        && (omni_isa_syndrome_pack(s_nul, a_a64, false, true, p_sup, e_dbl, op_hlt, v_pf,                            // | || [B.3.1] PK_HL1  ||
                                   &syn_hlt, &err) == OMNI_ISA_SYNDROME_PROCEED)                                     // | || [B.3.1] PK_HL2  ||
        && (omni_isa_dar_prescribe(&syn_hlt, r_mac, OMNI_CISA_ATT_0, 0U, &dcfg, &tkt, &err)                          // | || [B.3.1] DR_HL1  ||
            == OMNI_ISA_DAR_HALT) && (err == e_dbl);                                                                 // | || [B.3.1] DR_HL2  ||
  }                                                                                                                  // | || [B.3.1] SD_CLS  ||
  tkt.ticket_magic = OMNI_CISA_BAD_MAGIC;                                                                            // | || [B.3.1] TK_TMP  ||
  ok = ok && (omni_isa_dar_validate_ticket(&tkt, &err) == OMNI_ISA_DAR_ROLLBACK)                                     // | || [B.3.1] TK_RB1  ||
      && (err == (uint16_t)OMNI_ISA_DAR_ERR_TICKET_PARITY);                                                          // | || [B.3.1] TK_RB2  ||
  {                                                                                                                  // | || [B.3.1] EX_SD   ||
    omnicode_trap_syndrome_t syn_b = {0ULL, 0U, 0U, 0U, 0U, 0U};                                                     // | || [B.3.1] SYN_B   ||
    omnicode_trap_syndrome_t syn_w = {0ULL, 0U, 0U, 0U, 0U, 0U};                                                     // | || [B.3.1] SYN_W   ||
    omnicode_dar_ticket_t st0 = {0ULL, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U};                                  // | || [B.3.1] ST_0    ||
    omnicode_dar_ticket_t st1 = {0ULL, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U};                                  // | || [B.3.1] ST_1    ||
    omnicode_dar_ticket_t st2 = {0ULL, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U};                                  // | || [B.3.1] ST_2    ||
    omnicode_dar_ticket_t st3 = {0ULL, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U};                                  // | || [B.3.1] ST_3    ||
    omnicode_dar_ticket_t st4 = {0ULL, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U};                                  // | || [B.3.1] ST_4    ||
    ok = ok                                                                                                          // | || [B.3.1] EX_SD0  ||
        && (omni_isa_syndrome_pack_canonical(                                                                        // | || [B.3.1] PC_B0   ||
                (uint8_t)OMNI_TRAP_BOUNDS, (uint8_t)OMNI_ARCH_X86_64, true,                                          // | || [B.3.1] PC_B1   ||
                (uint8_t)OMNI_REG_PRIV_SUPERVISOR, (uint16_t)OMNI_ISA_OPCODES_ERR_UNKNOWN_OP,                        // | || [B.3.1] PC_B2   ||
                (uint16_t)OMNI_ISA_OP_ADD, OMNI_CISA_HW_VEC_PF, &syn_b, &err)                                        // | || [B.3.1] PC_B3   ||
            == OMNI_ISA_SYNDROME_PROCEED)                                                                            // | || [B.3.1] PC_B4   ||
        && (omni_isa_syndrome_extract_arch(&syn_b) == (uint8_t)OMNI_ARCH_X86_64)                                     // | || [B.3.1] EX_AB   ||
        && omni_isa_syndrome_is_recoverable(&syn_b)                                                                  // | || [B.3.1] RC_B    ||
        && (omni_isa_syndrome_pack_canonical(                                                                        // | || [B.3.1] PC_W0   ||
                (uint8_t)OMNI_TRAP_WATCHDOG, (uint8_t)OMNI_ARCH_AARCH64, false,                                      // | || [B.3.1] PC_W1   ||
                (uint8_t)OMNI_REG_PRIV_SUPERVISOR, (uint16_t)OMNI_ISA_DAR_ERR_DOUBLE_HALT,                           // | || [B.3.1] PC_W2   ||
                (uint16_t)OMNI_ISA_OP_HALT, OMNI_CISA_HW_VEC_PF, &syn_w, &err)                                       // | || [B.3.1] PC_W3   ||
            == OMNI_ISA_SYNDROME_PROCEED)                                                                            // | || [B.3.1] PC_W4   ||
        && (omni_isa_syndrome_extract_arch(&syn_w) == (uint8_t)OMNI_ARCH_AARCH64)                                    // | || [B.3.1] EX_AW   ||
        && !omni_isa_syndrome_is_recoverable(&syn_w)                                                                 // | || [B.3.1] RC_W    ||
        && (omni_isa_dar_prescribe(&syn_b, (uint8_t)OMNI_ISA_RING_MICRO, OMNI_CISA_ATT_0,                            // | || [B.3.1] SP_P0A  ||
                                   0U, &dcfg, &st0, &err) == OMNI_ISA_DAR_PROCEED)                                   // | || [B.3.1] SP_P0B  ||
        && (omni_isa_dar_remaining_grace(&st0) == OMNI_CISA_REM_GRACE_3)                                             // | || [B.3.1] SP_RM3  ||
        && (omni_isa_dar_step_ticket(&st0, &dcfg, &st1, &err) == OMNI_ISA_DAR_PROCEED)                               // | || [B.3.1] SP_01   ||
        && (st1.attempt_idx == OMNI_CISA_ATT_1)                                                                      // | || [B.3.1] SP_AT1  ||
        && (omni_isa_dar_remaining_grace(&st1) == OMNI_CISA_REM_GRACE_2)                                             // | || [B.3.1] SP_RM2  ||
        && (omni_isa_dar_step_ticket(&st1, &dcfg, &st2, &err) == OMNI_ISA_DAR_PROCEED)                               // | || [B.3.1] SP_12   ||
        && (st2.attempt_idx == OMNI_CISA_ATT_2)                                                                      // | || [B.3.1] SP_AT2  ||
        && (omni_isa_dar_remaining_grace(&st2) == OMNI_CISA_REM_GRACE_1)                                             // | || [B.3.1] SP_RM1  ||
        && (omni_isa_dar_step_ticket(&st2, &dcfg, &st3, &err) == OMNI_ISA_DAR_HALT)                                  // | || [B.3.1] SP_23   ||
        && (st3.attempt_idx == OMNI_CISA_ATT_3) && (omni_isa_dar_remaining_grace(&st3) == 0U)                        // | || [B.3.1] SP_RM0  ||
        && (st3.halt_class == (uint8_t)OMNI_ISA_HALT_DOUBLE_HALT_LOCK)                                               // | || [B.3.1] SP_3LK  ||
        && (err == (uint16_t)OMNI_ISA_DAR_ERR_DOUBLE_HALT)                                                           // | || [B.3.1] SP_3E   ||
        && (omni_isa_dar_step_ticket(&st3, &dcfg, &st4, &err) == OMNI_ISA_DAR_HALT)                                  // | || [B.3.1] SP_34   ||
        && (err == (uint16_t)OMNI_ISA_DAR_ERR_DOUBLE_HALT) && (st4.ticket_magic == 0U)                               // | || [B.3.1] SP_4Z   ||
        && (omni_isa_dar_step_ticket(&tkt, &dcfg, &st4, &err) == OMNI_ISA_DAR_ROLLBACK);                             // | || [B.3.1] SP_BD   ||
  }                                                                                                                  // | || [B.3.1] EE_SD   ||
  return ok;                                                                                                       // ==| || [B.3.1] S3_RET  ||
}                                                                                                                    // | || [B.3.1] END_S3  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// || +---[ B.4: {Circle} Leaf 3 Frame: 256B FRM5 Capture, CSR @-9 Tag, 3-ISA Align, W+X & Scrub | Z=0 FRAME ]----------+ || [B.4] FRAME     ||
// || | DOC: WHAT - Verifies 256B trap frame capture, CSR @-9 tag, 3-ISA PC/SP alignment, W+X HALT, restore & scrub.    | || [B.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees traps never leak registers, never resume into W+X pages & leave zero residual bytes.     | || [B.4] DOC_WHY   ||
// || | DOC: HOW  - Captures seeded RegBank, verifies CSR @-9 latch, probes align/W+X faults, restores & checks 256B 0. | || [B.4] DOC_HOW   ||
// || | ---[ B.4.1: 256-Byte Trap Frame Capture, Alignment, W+X Lock, Restore & Volatile Scrub Suite ]----------------- | || [B.4.1] FRM_FN  ||
/** @brief Suite 4: verify Leaf 3 256B FRM5 capture, CSR @-9, 3-ISA align, W+X lock & scrub. */                      // | || [B.4.1] DOC_S4  ||
OMNI_NODISCARD static inline bool c_isa_test_leaf3_frame_(void) OMNI_NOEXCEPT {                                      // | || [B.4.1] FN_S4   ||
  omnicode_regbank_t src_bank;                                                                                       // | || [B.4.1] SRC_BK  ||
  omnicode_regbank_t live_bank;                                                                                      // | || [B.4.1] LIV_BK  ||
  omnicode_regbank_t rest_bank;                                                                                      // | || [B.4.1] RST_BK  ||
  omnicode_trap_syndrome_t syn;                                                                                      // | || [B.4.1] SYN     ||
  omnicode_trap_frame_t frame;                                                                                       // | || [B.4.1] FRM     ||
  const uint8_t *raw_bytes = (const uint8_t *)&frame;                                                                // | || [B.4.1] RAW_P   ||
  uint64_t read_val = 0ULL;                                                                                          // | || [B.4.1] RD_VAL  ||
  uint64_t tag_val = 0ULL;                                                                                           // | || [B.4.1] TG_VAL  ||
  uint16_t err = 0U;                                                                                                 // | || [B.4.1] ERR     ||
  size_t i = 0U;                                                                                                     // | || [B.4.1] IDX     ||
  uint8_t nonzero = 0U;                                                                                              // | || [B.4.1] NZ_ACC  ||
  bool ok = true;                                                                                                    // | || [B.4.1] OK_V    ||
  omni_memzero_fixed(&src_bank, sizeof(src_bank));                                                                   // | || [B.4.1] Z_SBK   ||
  omni_memzero_fixed(&live_bank, sizeof(live_bank));                                                                 // | || [B.4.1] Z_LBK   ||
  omni_memzero_fixed(&rest_bank, sizeof(rest_bank));                                                                 // | || [B.4.1] Z_RBK   ||
  omni_memzero_fixed(&syn, sizeof(syn));                                                                             // | || [B.4.1] Z_SYN   ||
  omni_isa_frame_init(&frame);                                                                                       // | || [B.4.1] F_INI   ||
  {                                                                                                                  // | || [B.4.1] FR_OPN  ||
    const uint8_t a_x86 = (uint8_t)OMNI_ARCH_X86_64;                                                                 // | || [B.4.1] C_X86   ||
    const uint8_t a_a64 = (uint8_t)OMNI_ARCH_AARCH64;                                                                // | || [B.4.1] C_A64   ||
    const uint8_t a_rv64 = (uint8_t)OMNI_ARCH_RISCV64;                                                               // | || [B.4.1] C_RV64  ||
    const uint8_t p_sup = (uint8_t)OMNI_REG_PRIV_SUPERVISOR;                                                         // | || [B.4.1] C_SUP   ||
    const uint8_t p_gst = (uint8_t)OMNI_REG_PRIV_GUEST;                                                              // | || [B.4.1] C_GST   ||
    const uint64_t pc_ok = OMNI_ISA_FRAME_PROBE_PC_OK;                                                               // | || [B.4.1] C_PC    ||
    const uint64_t sp_ok = OMNI_ISA_FRAME_PROBE_SP_OK;                                                               // | || [B.4.1] C_SP    ||
    const uint8_t rx = OMNI_ISA_FRAME_PROBE_RX;                                                                      // | || [B.4.1] C_RX    ||
    const uint16_t e_aln = (uint16_t)OMNI_ISA_FRAME_ERR_RETURN_ALIGN;                                                // | || [B.4.1] C_ALN   ||
    ok = ok && (frame.frame_magic == (uint32_t)OMNI_ISA_FRAME_MAGIC)                                                 // | || [B.4.1] F_MG    ||
        && omni_regbank_write(&src_bank, OMNI_CISA_SLOT_P4, OMNI_CISA_REG_SEED_VAL)                                  // | || [B.4.1] W_P4    ||
        && (omni_isa_syndrome_pack((uint8_t)OMNI_TRAP_BOUNDS, a_a64, true, true, p_sup, e_aln,                       // | || [B.4.1] PK_S1   ||
                                   (uint16_t)OMNI_ISA_OP_LOAD, OMNI_CISA_HW_VEC_PF, &syn, &err)                      // | || [B.4.1] PK_S2   ||
            == OMNI_ISA_SYNDROME_PROCEED);                                                                           // | || [B.4.1] PK_S3   ||
    ok = ok                                                                                                          // | || [B.4.1] AL_0    ||
        && (omni_isa_frame_check_return_align(a_x86, OMNI_CISA_PC_ODD, sp_ok, rx, &err)                              // | || [B.4.1] AL_X8A  ||
            == OMNI_ISA_FRAME_PROCEED)                                                                               // | || [B.4.1] AL_X8B  ||
        && (omni_isa_frame_check_return_align(a_a64, OMNI_CISA_PC_2B, sp_ok, rx, &err)                               // | || [B.4.1] AL_A6A  ||
            == OMNI_ISA_FRAME_ROLLBACK) && (err == e_aln)                                                            // | || [B.4.1] AL_A6B  ||
        && (omni_isa_frame_check_return_align(a_rv64, OMNI_CISA_PC_2B, sp_ok, rx, &err)                              // | || [B.4.1] AL_RVA  ||
            == OMNI_ISA_FRAME_PROCEED)                                                                               // | || [B.4.1] AL_RVB  ||
        && (omni_isa_frame_check_return_align(a_rv64, OMNI_CISA_PC_ODD, sp_ok, rx, &err)                             // | || [B.4.1] AL_RBA  ||
            == OMNI_ISA_FRAME_ROLLBACK) && (err == e_aln)                                                            // | || [B.4.1] AL_RBB  ||
        && (omni_isa_frame_check_return_align(a_x86, pc_ok, OMNI_CISA_SP_BAD, rx, &err)                              // | || [B.4.1] AL_SPA  ||
            == OMNI_ISA_FRAME_ROLLBACK) && (err == e_aln)                                                            // | || [B.4.1] AL_SPB  ||
        && (omni_isa_frame_check_return_align(a_x86, pc_ok, sp_ok, OMNI_ISA_FRAME_PROBE_WX, &err)                    // | || [B.4.1] AL_WXA  ||
            == OMNI_ISA_FRAME_HALT) && (err == (uint16_t)OMNI_ISA_FRAME_ERR_WX_LOCK);                                // | || [B.4.1] AL_WXB  ||
    ok = ok                                                                                                          // | || [B.4.1] CP_0    ||
        && (omni_isa_frame_capture(&src_bank, &live_bank, &syn, pc_ok, sp_ok, OMNI_CISA_FAULT_ADDR,                  // | || [B.4.1] CP_G1   ||
                                   OMNI_CISA_FRAME_TAG_1, a_a64, rx, p_gst, &frame, &err)                            // | || [B.4.1] CP_G2   ||
            == OMNI_ISA_FRAME_ROLLBACK)                                                                              // | || [B.4.1] CP_G3   ||
        && (err == (uint16_t)OMNI_ISA_FRAME_ERR_CORRUPT_FRAME)                                                       // | || [B.4.1] CP_GE   ||
        && (omni_isa_frame_capture(&src_bank, &live_bank, &syn, pc_ok, sp_ok, OMNI_CISA_FAULT_ADDR,                  // | || [B.4.1] CP_S1   ||
                                   OMNI_CISA_FRAME_TAG_1, a_a64, rx, p_sup, &frame, &err)                            // | || [B.4.1] CP_S2   ||
            == OMNI_ISA_FRAME_PROCEED)                                                                               // | || [B.4.1] CP_S3   ||
        && omni_regbank_read(&live_bank, (int8_t)OMNI_ISA_FRAME_CSR_SLOT_ABS, &tag_val)                              // | || [B.4.1] TG_RD   ||
        && (tag_val == OMNI_CISA_FRAME_TAG_1)                                                                        // | || [B.4.1] TG_EQ   ||
        && (omni_isa_frame_validate(&frame, &err) == OMNI_ISA_FRAME_PROCEED)                                         // | || [B.4.1] F_VAL   ||
        && (omni_isa_frame_restore_regbank(&frame, &rest_bank, &err) == OMNI_ISA_FRAME_PROCEED)                      // | || [B.4.1] F_RST   ||
        && omni_regbank_read(&rest_bank, OMNI_CISA_SLOT_P4, &read_val)                                               // | || [B.4.1] R_P4    ||
        && (read_val == OMNI_CISA_REG_SEED_VAL);                                                                     // | || [B.4.1] R_EQ    ||
  }                                                                                                                  // | || [B.4.1] FR_CLS  ||
  frame.priv_flags = OMNI_ISA_FRAME_PROBE_WX;                                                                        // | || [B.4.1] F_WX    ||
  ok = ok && (omni_isa_frame_validate(&frame, &err) == OMNI_ISA_FRAME_HALT)                                          // | || [B.4.1] F_WXH   ||
      && (err == (uint16_t)OMNI_ISA_FRAME_ERR_WX_LOCK);                                                              // | || [B.4.1] F_WXE   ||
  {                                                                                                                  // | || [B.4.1] EX_FRM  ||
    omnicode_aligned_regbank_t src_ab;                                                                               // | || [B.4.1] AB_SRC  ||
    omnicode_aligned_regbank_t liv_ab;                                                                               // | || [B.4.1] AB_LIV  ||
    omnicode_aligned_regbank_t rst_ab;                                                                               // | || [B.4.1] AB_RST  ||
    omnicode_trap_frame_t frm_a;                                                                                     // | || [B.4.1] FRM_A   ||
    omnicode_trap_frame_t frm_b;                                                                                     // | || [B.4.1] FRM_B   ||
    uint64_t h1 = 0ULL;                                                                                              // | || [B.4.1] FNV_1   ||
    uint64_t h2 = 0ULL;                                                                                              // | || [B.4.1] FNV_2   ||
    uint64_t aval = 0ULL;                                                                                            // | || [B.4.1] AB_VAL  ||
    omni_aligned_regbank_init(&src_ab);                                                                              // | || [B.4.1] AI_SRC  ||
    omni_aligned_regbank_init(&liv_ab);                                                                              // | || [B.4.1] AI_LIV  ||
    omni_aligned_regbank_init(&rst_ab);                                                                              // | || [B.4.1] AI_RST  ||
    omni_isa_frame_init(&frm_a);                                                                                     // | || [B.4.1] FI_A    ||
    omni_isa_frame_init(&frm_b);                                                                                     // | || [B.4.1] FI_B    ||
    rst_ab.pad[0] = OMNI_CISA_PAD_CANARY;                                                                            // | || [B.4.1] PD_CN   ||
    ok = ok && omni_aligned_regbank_write(&src_ab, OMNI_CISA_SLOT_P4, OMNI_CISA_REG_SEED_VAL)                        // | || [B.4.1] AW_P4   ||
        && (omni_isa_frame_capture_aligned(&src_ab, &liv_ab, &syn,                                                   // | || [B.4.1] CA_1A   ||
                                           OMNI_ISA_FRAME_PROBE_PC_OK, OMNI_ISA_FRAME_PROBE_SP_OK,                   // | || [B.4.1] CA_2A   ||
                                           OMNI_CISA_FAULT_ADDR, OMNI_CISA_FRAME_TAG_1,                              // | || [B.4.1] CA_2B   ||
                                           (uint8_t)OMNI_ARCH_AARCH64, OMNI_ISA_FRAME_PROBE_RX,                      // | || [B.4.1] CA_3    ||
                                           (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &frm_a, &err)                          // | || [B.4.1] CA_4    ||
            == OMNI_ISA_FRAME_PROCEED);                                                                              // | || [B.4.1] CA_5    ||
    frm_b = frm_a;                                                                                                   // | || [B.4.1] FRM_CP  ||
    h1 = omni_isa_frame_fnv1a64(&frm_a);                                                                             // | || [B.4.1] FNV_H1  ||
    h2 = omni_isa_frame_fnv1a64(&frm_b);                                                                             // | || [B.4.1] FNV_H2  ||
    ok = ok && omni_isa_frame_ct_equal(&frm_a, &frm_b) && (h1 != 0ULL) && (h1 == h2);                                // | || [B.4.1] CT_OK   ||
    frm_b.fault_addr ^= 1ULL;                                                                                        // | || [B.4.1] FLP_FA  ||
    ok = ok && !omni_isa_frame_ct_equal(&frm_a, &frm_b) && (omni_isa_frame_fnv1a64(&frm_b) != h1)                    // | || [B.4.1] CT_BAD  ||
        && (omni_isa_frame_restore_aligned(&frm_a, &rst_ab, &err) == OMNI_ISA_FRAME_PROCEED)                         // | || [B.4.1] RA_OK   ||
        && omni_aligned_regbank_pad_is_zero(&rst_ab)                                                                 // | || [B.4.1] PD_ZRO  ||
        && omni_aligned_regbank_read(&rst_ab, OMNI_CISA_SLOT_P4, &aval)                                              // | || [B.4.1] RA_RD   ||
        && (aval == OMNI_CISA_REG_SEED_VAL);                                                                         // | || [B.4.1] RA_EQ   ||
    omni_isa_frame_scrub(&frm_a);                                                                                    // | || [B.4.1] SC_A    ||
    omni_isa_frame_scrub(&frm_b);                                                                                    // | || [B.4.1] SC_B    ||
    omni_aligned_regbank_scrub(&src_ab);                                                                             // | || [B.4.1] SC_AS   ||
    omni_aligned_regbank_scrub(&liv_ab);                                                                             // | || [B.4.1] SC_AL   ||
    omni_aligned_regbank_scrub(&rst_ab);                                                                             // | || [B.4.1] SC_AR   ||
  }                                                                                                                  // | || [B.4.1] EE_FRM  ||
  omni_isa_frame_scrub(&frame);                                                                                      // | || [B.4.1] F_SCR   ||
  for (i = 0U; i < sizeof(frame); ++i) { nonzero = (uint8_t)(nonzero | raw_bytes[i]); }                              // | || [B.4.1] F_ZLP   ||
  ok = ok && (nonzero == 0U);                                                                                        // | || [B.4.1] F_ZOK   ||
  return ok;                                                                                                       // ==| || [B.4.1] S4_RET  ||
}                                                                                                                    // | || [B.4.1] END_S4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.4] END       ||
// ||   + - [ B.5: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.5] WHY       ||
// ||   : For Everyday Builders: Runs four clean Floor 3B checks proving paged opcodes, 3-CPU native machine bytes,     : || [B.5] HUMAN     ||
// ||   :   64-bit CSR @-4 fault records, calm 3-retry DAR tickets & 256-byte scrubbed trap frames work with zero heap. : || [B.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Executes 7-pass DAG staging (0x00..0x0F), 16-mask sweep (5 coherent),   : || [B.5] ENGINE    ||
// ||   :   128B ISA5 validation, 30 codes, 29+paged ops, 3-ISA encodings, @-4/@-9 privilege locks, 3-grace DAR & W^X.  : || [B.5] ENGINE+   ||
// ||   : @body_contract class=c_probe | domain=tests | archetype=operational | subsystems=4 | no_leak=true             : || [B.5] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.5] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Floor 3B Driver Bench   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Floor 3B Standalone Driver Bench (class=c_probe | A.0 -> A.1..A.6) | Z=0 BENCH ]------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 11 static compile-time ABI calipers (POD sizes, masks, 128B ISA5 & Rev 5).    | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : Live 4-suite driver self-audit joining B.1..B.4 in bottom-up order.           | || [A.0] STEP_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Compile-time OMNI_TRIPWIRE + 4-Signal Quad c_isa_triad_gate().                | || [A.0] STEP_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward baton 0x0F -> Track 1/2/3/5 & Wave D, 4-Signal Quad & DAR_MAP.        | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : VALID + SOUND convergence summary bound to Block 5 C.3 PROOF_CARD.            | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      WHY/Contract : Z=-1 dual WHY & @audit_contract (static_asserts=12, self_audit=true).         | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (11 Static ABI Calipers Across Leaves 0..3 & Hub) | Z=0 VERIFY ]------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 11 static compile-time ABI calipers covering POD sizes, masks, ISA5 magic & 128B/256B parity. | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops any C99..C++23 struct padding or constant drift before the probe binary even links.           | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Emits 11 OMNI_STATIC_ASSERT pins matching data/abi/isa/isa.toml 1:1.                                | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (11 calipers pass) | 0=AWAIT (hold) | -1=ROLLBACK (n/a) | NULL=HALT (compile fail)      | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Eleven Compile-Time Floor 3B ABI Size & Mask Calipers ]-------------------------------------------- | || [A.1.1] CALIPER ||
OMNI_STATIC_ASSERT(OMNI_ISA_INTERFACE_REV == OMNI_CISA_TEST_REV, cisa_rev5, "Rev 5 lock");                           // | || [A.1] SA_01     ||
OMNI_STATIC_ASSERT(OMNI_ISA_BEDROCK_LIMB_BIT == OMNI_U_CONST(0x0100), cisa_lmb, "Limb 0x0100");                      // | || [A.1] SA_02     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_isa_op_desc_t) == OMNI_ISA_OP_DESC_BYTES, cisa_opd16, "16B");                     // | || [A.1] SA_03     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_isa_page_desc_t) == OMNI_ISA_PAGE_DESC_BYTES, cisa_pgd16, "16B");                 // | || [A.1] SA_04     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_isa_operand_t) == OMNI_ISA_OPERAND_BYTES, cisa_opn16, "16B");                     // | || [A.1] SA_05     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_mach_inst_t) == OMNI_ISA_MACH_INST_BYTES, cisa_mch32, "32B");                     // | || [A.1] SA_06     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_isa_lowering_plan_t) == OMNI_ISA_LOWERING_PLAN_BYTES,                             // | || [A.1] SA_07A    ||
                   cisa_pln16, "plan 16B");                                                                          // | || [A.1] SA_07     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_trap_syndrome_t) == OMNI_ISA_SYNDROME_POD_BYTES,                                  // | || [A.1] SA_08A    ||
                   cisa_syn16, "syn 16B");                                                                           // | || [A.1] SA_08     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_dar_ticket_t) == OMNI_ISA_DAR_TICKET_BYTES, cisa_dar24, "24B");                   // | || [A.1] SA_09     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_trap_frame_t) == OMNI_ISA_FRAME_POD_BYTES, cisa_frm256, "256B");                  // | || [A.1] SA_10     ||
OMNI_STATIC_ASSERT((OMNI_ISA_SPEC_TABLE_MAGIC == OMNI_U_CONST(0x49534135))                                           // | || [A.1] SA_11A    ||
                       && (sizeof(omnicode_isa_spec_table_t) == OMNI_ISA_SPEC_TABLE_BYTES),                          // | || [A.1] SA_11B    ||
                   cisa_isa5_128, "ISA5 128B");                                                                      // | || [A.1] SA_11     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Live 4-Suite Driver Self-Audit) | Z=0 VALIDATE ]--------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Runs all four Floor 3B suites (B.1 Hub/DAG, B.2 Opcodes, B.3 Syndrome/DAR, B.4 256B Frame).         | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Supplies one authoritative live SOUND witness consumed by A.3 triad gate and Block 5 main().        | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Executes B.1..B.4 in monotonic bottom-up order and supports optional VALIDATE_ONLY compile flag.    | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (4/4 suites pass) | 0=AWAIT (hold) | -1=ROLLBACK (suite err) | NULL=HALT (sa false)     | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Bottom-Up Four-Suite Live Driver Self-Audit ]------------------------------------------------------ | || [A.2.1] SELF_AD ||
/** @brief Live driver self-audit executing all 4 Floor 3B suites (Hub + Leaves 0..3). */                            // | || [A.2] DOC_SA    ||
OMNI_NODISCARD static inline bool c_isa_driver_self_audit(void) OMNI_NOEXCEPT {                                      // | || [A.2] FN_SA     ||
#ifdef OMNI_ISA_TEST_VALIDATE_ONLY                                                                                   // | || [A.2] VAL_IF    ||
  return c_isa_test_staged_and_hub_() && c_isa_test_leaf0_opcodes_()                                                 // | || [A.2] VAL_1     ||
      && c_isa_test_leaves1_2_syn_dar_() && c_isa_test_leaf3_frame_();                                               // | || [A.2] VAL_2     ||
#else                                                                                                                // | || [A.2] VAL_EL    ||
  return c_isa_test_staged_and_hub_() && c_isa_test_leaf0_opcodes_()                                                 // | || [A.2] SA_1      ||
      && c_isa_test_leaves1_2_syn_dar_() && c_isa_test_leaf3_frame_();                                             // ==| || [A.2] SA_2      ||
#endif                                                                                                               // | || [A.2] VAL_EN    ||
}                                                                                                                    // | || [A.2] END_SA    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live 4-Signal Quad Catch/Throw/Tripwire Gate | AUDIT --> CLOSING ]----------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks compile-time OMNI_TRIPWIRE and live 4-Signal Quad gate for Block 5 main() verdict.            | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Maps Floor 3B driver audit verdicts cleanly onto +1/0/-1/-2 so CTest sees exact failure causes.     | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Chains OMNI_TRIPWIRE_GATE, OMNI_THROW_IF, OMNI_CLEAR_IF & OMNI_CATCH_OR over driver self-audit.     | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (4 suites clear) | 0=AWAIT (hold) | -1=ROLLBACK (v==RBK) | NULL=HALT (sa false/HALT)    | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Compile-Time Sealed-Mask Tripwire & Live 4-Signal Quad Driver Gate ]------------------------------- | || [A.3.1] QUAD_GT ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_ISA_SEALED == OMNI_U_CONST(1)) && (OMNI_ISA_MASK_ALL == OMNI_U_CONST(0x0F)),                               // | || [A.3] WIRE_2    ||
    c_isa_driver_sealed_wire,                                                                                        // | || [A.3] WIRE_3    ||
    "Tripwire: Standalone C ISA driver must verify Floor 3B 0x0F mask & SEALED=1"                                    // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/** @brief Evaluate C ISA verdict through 4-Signal Quad (+1, 0, -1, -2). */                                          // | || [A.3] DOC_TG    ||
OMNI_NODISCARD static inline int c_isa_triad_gate(enum omnicode_c_isa_verdict v) OMNI_NOEXCEPT {                     // | || [A.3] FN_TG     ||
  OMNI_TRIPWIRE_GATE(c_isa_driver_self_audit(), (int)OMNI_CISA_HALT);                                                // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(v == OMNI_CISA_HALT, (int)OMNI_CISA_HALT);                                                           // | || [A.3] TG_HALT   ||
  OMNI_THROW_IF(v == OMNI_CISA_ROLLBACK, (int)OMNI_CISA_ROLLBACK);                                                   // | || [A.3] TG_THROW  ||
  OMNI_CLEAR_IF(v == OMNI_CISA_PROCEED, (int)OMNI_CISA_PROCEED);                                                     // | || [A.3] TG_CLEAR  ||
  return OMNI_CATCH_OR(v == OMNI_CISA_AWAIT, (int)OMNI_CISA_AWAIT, (int)OMNI_CISA_ROLLBACK);                       // ==| || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] END_TG    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR_MAP | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Maps Floor 3B probe verdicts 1-layer-up to Track 1/2/3/5 & Wave D and publishes DAR_MAP 1..4.       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Localizes paged opcode, CSR @-4, DAR 3-grace, 256B frame or Hub DAG faults to shard error codes.    | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Binds 4-Signal Quad (0xF6/0xF5/0xF4/0xF3/0xF9) and 4 DAR_MAP entries covering T0.F3B.* cleanly.     | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (Floor 3B clear) | 0=AWAIT (hold/miss) | -1=ROLLBACK (0xF9) | NULL=HALT (0xF3/FF)       | || [A.4] T4_COND   ||
// || | ---[ A.4.1: 4-Signal Quad Mapping (0xF6 CLEAR / 0xF5 CATCH / 0xF4 THROW / 0xF3 TRIPWIRE) ]--------------------- | || [A.4.1] SIGNALS ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF4/F8/F9/FB RBK) | NULL:TRIP (0xF3/FF)    | || [A.4] SIG_QUD   ||
// || | ---[ A.4.2: DAR_MAP 1..4 Fault Localization Ledger (data/abi/error_codes/isa.toml T0.F3B.*) ]------------------ | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 | target=isa/opcodes.h       | res=R20 | code=T0.F3B.OPC.SENTINEL_COLLISION_OR_LOCK | 0xF3   | || [A.4] DAR_VFY   ||
// || | DAR_MAP 2: sec=A.2 | target=isa/syndrome.h      | res=R10 | code=T0.F3B.SYN.CSR_TRUTH_SLOT_FAULT | 0xF8         | || [A.4] DAR_VAL   ||
// || | DAR_MAP 3: sec=A.3 | target=isa/dar.h           | res=R15 | code=T0.F3B.DAR.DOUBLE_HALT_ESCALATION | 0xF3       | || [A.4] DAR_ASR   ||
// || | DAR_MAP 4: sec=A.4 | target=isa/frame+isa.h     | res=R5  | code=T0.F3B.FRM.WX_OR_FRAME_LOCK_BREACH | 0xF3      | || [A.4] DAR_EMR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Summary (Valid vs Sound Verdict) | Z=0 PROOF ]-------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes A.1..A.4 driver verification into a single VALID + SOUND Proof Sheet for Block 5.       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Confirms static pins, Leaves 0..3 + Hub Flight Cards, encodings & DAR map converge before exit 0.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Publishes live PROOF_SHEET verdict bound to C.3 PROOF_CARD and C.1 omni_c_isa_test_is_ready().      | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid + Sound Convergence Proof Sheet ]------------------------------------------------------------ | || [A.5.1] SHEET   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & @audit_contract Handshake (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms standalone Floor 3B ISA, 3-CPU encoder, DAR & frame checks pass all 6 builds. : || [A.6] HUMAN     ||
// ||   : For Systems Programmers & Architects: External SOUND Floor 3B DAR cell locking 11 static pins, 1 tripwire,    : || [A.6] ENGINE    ||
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
// || | - [class]   c_probe      : Standalone Floor 3B polyglot probe closing (PLAY->PROJECT->RECORD->COMMIT->WITNESS). | || [C.0] CLASS     ||
// || | - [C.1]     [PLAY] [EXEC]: omni_c_isa_test_is_ready() & main() emitting TRACK0_C_ISA_OK banner.                 | || [C.0] ITEM_1    ||
// || | - [C.2]     [PROJECT]    : 4 Safe-Stop T4 exits (Macro CPI- : Micro -SI) & Double/Triple-Rail reverse walk.     | || [C.0] ITEM_2    ||
// || | - [C.3]     [RECORD]     : PROOF_CARD, OMNI_C_ISA_DRIVER_ID & OMNI_C_ISA_TEST_SEALED latch.                     | || [C.0] ITEM_3    ||
// || | - [C.4]     [COMMIT]     : Commit Gate Law (pass_on/rest; non-zero exit on fault) & @closing_contract.          | || [C.0] ITEM_4    ||
// || | - [C.5]     [WITNESS]    : Dual-Audience WHY, 4 twin-rail witnesses & Triadic 3rd Key witness.                  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Readiness Probe & Standalone Polyglot Entrypoint | Z=+1 EXECUTION ]----------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Exports omni_c_isa_test_is_ready() & main() gating all 4 suites + Floor 3B Hub readiness.           | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives CTest floor3_isa one deterministic PASS/FAIL stdout witness token across 6 dialects.          | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Calls c_isa_triad_gate(PROCEED) & single-tip readiness probe, returning 0 on +1:PROCEED else 1.     | || [C.1] DOC_HOW   ||
/** @brief Live Block 5 probe proving Floor 3B 0x0F mask, SEALED=1, frame tip & Hub are ready. */                    // | || [C.1] DOC_RDY   ||
OMNI_NODISCARD static inline bool omni_c_isa_test_is_ready(void) OMNI_NOEXCEPT {                                     // | || [C.1] FN_RDY    ||
  return (OMNI_ISA_ACTIVE_MASK == OMNI_ISA_MASK_ALL)                                                                 // | || [C.1] RDY_1     ||
      && (OMNI_ISA_SEALED == OMNI_U_CONST(1))                                                                        // | || [C.1] RDY_2     ||
      && omni_isa_is_ready();                                                                                      // ==| || [C.1] RDY_3     ||
}                                                                                                                    // | || [C.1] END_RDY   ||
/** @brief Execute standalone Floor 3B C/C++ ISA probe across 7 passes & 4 DAR suites. */                            // | || [C.1] DOC_MAIN  ||
int main(void) {                                                                                                     // | || [C.1] MAIN_FN   ||
  if ((c_isa_triad_gate(OMNI_CISA_PROCEED) != (int)OMNI_CISA_PROCEED)                                                // | || [C.1] GATE_CK1  ||
      || !omni_c_isa_test_is_ready()) {                                                                              // | || [C.1] GATE_CK2  ||
    (void)printf("TRACK0_C_ISA_FAIL gate=-2\n");                                                                     // | || [C.1] ERR_PRN   ||
    return 1;                                                                                                        // | || [C.1] ERR_RET   ||
  }                                                                                                                  // | || [C.1] END_CHK   ||
  (void)printf(                                                                                                      // | || [C.1] OK_PRN1   ||
      "TRACK0_C_ISA_OK (+1:PROCEED | rev=%u | limb=0x%04X | leaves=%u | "                                            // | || [C.1] OK_PRN2A  ||
      "coh=%u/%u | ops=%u+paged | spec=%uB)\n",                                                                      // | || [C.1] OK_PRN2B  ||
      (unsigned)OMNI_ISA_INTERFACE_REV,                                                                              // | || [C.1] OK_PRN3   ||
      (unsigned)OMNI_ISA_BEDROCK_LIMB_BIT,                                                                           // | || [C.1] OK_PRN4   ||
      (unsigned)OMNI_ISA_LEAF_COUNT,                                                                                 // | || [C.1] OK_PRN5   ||
      (unsigned)OMNI_ISA_COHERENT_STATES,                                                                            // | || [C.1] OK_PRN6   ||
      (unsigned)OMNI_ISA_MASK_SPACE,                                                                                 // | || [C.1] OK_PRN7   ||
      (unsigned)OMNI_ISA_SEED_OP_COUNT,                                                                              // | || [C.1] OK_PRN8   ||
      (unsigned)OMNI_ISA_SPEC_TABLE_BYTES);                                                                          // | || [C.1] OK_PRN9   ||
  return 0;                                                                                                          // | || [C.1] OK_RET    ||
}                                                                                                                    // | || [C.1] END_MAIN  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 outcomes and couples Macro CPI- clarity with Micro -SI driver control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures CTest distinguishes partial 0:AWAIT holds from -1:ROLLBACK failures or NULL:HALT aborts.    | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 documents Double-Rail CPI-<->-SI & Triple-Rail reverse walk.        | || [C.2] DOC_HOW   ||
// || | - proceed_pos1  : +1:PROCEED  ( 7 staged passes 0x00..0x0F, Leaves 0..3 + Hub Cards & 6 C/C++ probes exit 0 )   | || [C.2] POS_1     ||
// || | - await_0       : 0:AWAIT     ( Partial stage 0x00..0x07 or fallback/config inquiry holds calmly at 0:AWAIT )   | || [C.2] POS_2     ||
// || | - rollback_neg1 : -1:ROLLBACK ( Any opcode, reg, CSR, DAR parity, align or ISA5 table mismatch exits 1 )        | || [C.2] POS_3     ||
// || | - halt_null     : NULL:HALT   ( Static ABI pin, tripwire, sentinel fence, Double-Lock or W+X breach aborts )    | || [C.2] POS_4     ||
// || | - double_rail   : Macro CPI- (+1:CLEAR..NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) across Leaves 0..3+Hub.| || [C.2] DBL_RL    ||
// || | - triple_rail   : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler.         | || [C.2] TRP_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Driver Identity & Completion Latch | Z=0 RECORD ]---------------------------------+ || [C.3] RECORD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3, B.4] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                         | || [C.3] PC_REF    ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | BATONS=[ctest:floor3_isa, verify/playtest_abi.rs, tests/system/bedrock]       | || [C.3] PC_BAT    ||
/** @brief Canonical Track 0 Floor 3B standalone ISA probe identity matching Block 1 @id. */                         // | || [C.3] DOC_ID    ||
#define OMNI_C_ISA_DRIVER_ID "omnicode.track0.tests.unit.bedrock.c_isa"                                              // | || [C.3] SEAL_ID   ||
/** @brief Compile-time standalone Floor 3B driver Block 5 completion latch (1 = sealed). */                         // | || [C.3] DOC_SL    ||
#define OMNI_C_ISA_TEST_SEALED OMNI_U_CONST(1)                                                                       // | || [C.3] SEAL_FLAG ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Exits 0 strictly on +1:PROCEED (0x0F sealed & 4 suites clear); exits 1 on -1:ROLLBACK/NULL:HALT.  : || [C.4] LAW_1     ||
// ||   : @closing_contract class=c_probe | archetype=c_test_driver | role=test_driver | seal_macro=true                : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=false | extern_c_close=false           : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=main_exec | commit_mode=pass_on | witness_states=4            : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | no_leak=true                            : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Prints one clear confirmation line once Floor 3B opcodes, 3-CPU native bytes, @-4      : || [C.5] HUMAN     ||
// ||   :   syndrome records, 3-retry DAR tickets & scrubbed 256B trap frames pass across all six compilers with 0 heap.: || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Consumers: Returns exit 0 and TRACK0_C_ISA_OK banner to CTest and Rust suites.      : || [C.5] ENGINE    ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 6 standards, 7 passes & Leaves 0..3 + Hub Cards clear.       : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR/CATCH:AWAIT; partial stage 0x00..0x07 or fallback held calmly idle.   : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- THROW:ROLLBACK; opcode, reg, CSR, DAR parity, align or ISA5 fault exits 1.  : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; static pin, tripwire, sentinel fence, Double-Lock or W+X aborts. : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Jeremiah 2:25 (open:WEB) [C78.40[-0000]]                                                 : || [C.5] THIRD_REF ||
// ||   :   "Withhold your foot from being unshod, and your throat from thirst: but you said, It is in vain; no, for I  : || [C.5] THIRD_TXT ||
// ||   :    have loved strangers, and after them will I go."                                                           : || [C.5] THIRD_TX2 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
